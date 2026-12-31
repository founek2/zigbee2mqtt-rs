//! The expected errors are ajv's (zigbee2mqtt 2.14.4's schema, `allErrors: true`, worded
//! `${instancePath.substring(1)} ${message}` as `settings.ts` does), run on the same settings.

use std::path::PathBuf;

use serde_json::json;

use super::super::EnvVars;
use super::*;

/// A configuration of `yaml`, in a directory of its own.
fn config(name: &str, yaml: &str) -> (PathBuf, Config) {
    config_with_env(name, yaml, &[])
}

fn config_with_env(name: &str, yaml: &str, vars: &[(&str, &str)]) -> (PathBuf, Config) {
    let dir = std::env::temp_dir().join(format!("z2m-rs-schema-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("configuration.yaml"), yaml).unwrap();
    let env = EnvVars::from_vars(vars.iter().copied());
    let c = Config::load_with_env(&dir.join("configuration.yaml"), env).unwrap();
    (dir, c)
}

/// The errors `validate` refuses the start with.
fn start_errors(name: &str, yaml: &str) -> Vec<String> {
    let (dir, c) = config(name, yaml);
    let errors = match c.validate() {
        Ok(()) => vec![],
        Err(ConfigError::Invalid(errors)) => errors,
        Err(e) => panic!("{e}"),
    };
    let _ = std::fs::remove_dir_all(dir);
    errors
}

#[test]
fn ranges_are_checked_like_ajv() {
    let yaml = "mqtt:\n  server: x\nadvanced:\n  log_directories_to_keep: 0\nota:\n  default_maximum_data_size: 200\navailability:\n  active:\n    timeout: 0\n";
    assert_eq!(
        start_errors("ranges", yaml),
        [
            "availability/active/timeout must be >= 1",
            "ota/default_maximum_data_size must be <= 100",
            "advanced/log_directories_to_keep must be >= 5",
        ]
    );
    let yaml = "mqtt:\n  server: x\n  maximum_packet_size: 10\nhealth:\n  interval: 0.5\n";
    assert_eq!(
        start_errors("ranges-2", yaml),
        [
            "mqtt/maximum_packet_size must be >= 20",
            "health/interval must be >= 1"
        ]
    );
    let yaml = "mqtt:\n  server: x\nadvanced:\n  adapter_concurrent: 0\n  transmit_power: 5\nfrontend:\n  websocket_ping_interval: -1\nota:\n  update_check_interval: 0\n  image_block_request_timeout: 1\n  image_block_response_delay: 1\navailability:\n  active:\n    timeout: 10\n    max_jitter: 1\n    pause_on_backoff_gt: -1\n  passive:\n    timeout: 0\n";
    assert_eq!(
        start_errors("ranges-3", yaml),
        [
            "availability/active/max_jitter must be >= 1000",
            "availability/active/pause_on_backoff_gt must be >= 0",
            "availability/passive/timeout must be >= 1",
            "ota/update_check_interval must be >= 1",
            "ota/image_block_request_timeout must be >= 10000",
            "ota/image_block_response_delay must be >= 50",
            "frontend/websocket_ping_interval must be >= 0",
            "advanced/adapter_concurrent must be >= 1",
        ]
    );
}

/// The request of the plan: answered with ajv's first error, and nothing changes.
#[test]
fn a_request_is_refused_with_the_first_error() {
    let yaml = "mqtt:\n  server: x\n";
    let (dir, mut c) = config("apply", yaml);
    let options = json!({"advanced": {"channel": 99, "pan_id": 70000},
                         "mqtt": {"keepalive": 2, "version": 5},
                         "frontend": {"base_url": "x"}});
    let e = c.apply_options(options.as_object().unwrap()).unwrap_err();
    assert_eq!(
        e.to_string(),
        "frontend/base_url must match pattern \"^\\/.*\""
    );
    assert_eq!(c.settings().advanced.channel, 11);
    assert_eq!(
        c.raw,
        serde_yaml::from_str::<serde_yaml::Value>(yaml).unwrap()
    );
    assert!(c.take_dirty().unwrap().is_empty(), "nothing is written");

    // the same settings at start: every error
    let yaml = "mqtt:\n  server: x\n  keepalive: 2\n  version: 5\nfrontend:\n  base_url: x\nadvanced:\n  channel: 99\n  pan_id: 70000\n";
    assert_eq!(
        start_errors("apply-start", yaml),
        [
            "frontend/base_url must match pattern \"^\\/.*\"",
            "advanced/pan_id must be string",
            "advanced/pan_id must be <= 65534",
            "advanced/pan_id must match exactly one schema in oneOf",
            "advanced/channel must be <= 26",
        ]
    );
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn pan_id_is_a_string_or_a_number_in_range() {
    let errors = |value: &str| {
        start_errors(
            "pan-id",
            &format!("mqtt:\n  server: x\nadvanced:\n  pan_id: {value}\n"),
        )
    };
    assert!(errors("GENERATE").is_empty());
    assert!(errors("6754").is_empty());
    let one_of = "advanced/pan_id must match exactly one schema in oneOf";
    assert_eq!(
        errors("-1"),
        [
            "advanced/pan_id must be string",
            "advanced/pan_id must be >= 1",
            one_of
        ]
    );
    assert_eq!(
        errors("true"),
        [
            "advanced/pan_id must be string",
            "advanced/pan_id must be number",
            one_of
        ]
    );
}

#[test]
fn required_keys_are_checked_at_start_only() {
    assert_eq!(
        start_errors("required-root", "advanced:\n  channel: 15\n"),
        [" must have required property 'mqtt'"]
    );
    assert_eq!(
        start_errors("required-server", "mqtt:\n  base_topic: z\n"),
        ["mqtt must have required property 'server'"]
    );
    // without a broker zigbee2mqtt-rs needs no server
    assert!(start_errors("required-no-mqtt", "mqtt:\n  enabled: false\n").is_empty());
    assert_eq!(
        start_errors(
            "required-timeout",
            "mqtt:\n  server: x\navailability:\n  active: {}\n"
        ),
        ["availability/active must have required property 'timeout'"]
    );
    // a variable sets it, as zigbee2mqtt applies them before it validates
    let vars = [("ZIGBEE2MQTT_CONFIG_MQTT_SERVER", "mqtt://broker")];
    let (dir, c) = config_with_env("required-env", "mqtt:\n  base_topic: z\n", &vars);
    assert!(c.validate().is_ok());
    let _ = std::fs::remove_dir_all(dir);

    // zigbee2mqtt `apply` leaves `required` errors out
    let (dir, mut c) = config("required-apply", "mqtt:\n  base_topic: z\n");
    let options = json!({"advanced": {"log_level": "debug"}});
    assert!(c.apply_options(options.as_object().unwrap()).is_ok());
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn entity_keys_adapter_and_friendly_name() {
    let yaml =
        "mqtt:\n  server: x\ndevices:\n  '0x1':\n    retain: true\nserial:\n  adapter: foo\n";
    assert_eq!(
        start_errors("keys", yaml),
        [
            "serial/adapter must be equal to one of the allowed values",
            "devices must match pattern \"^0x[\\d\\w]{16}$\"",
            "devices property name must be valid",
            "devices/0x1 must have required property 'friendly_name'",
        ]
    );
    let yaml = "mqtt:\n  server: x\ngroups:\n  ' g':\n    friendly_name: a\n  '1':\n    friendly_name: b\n";
    assert_eq!(
        start_errors("group-keys", yaml),
        [
            "groups must match pattern \"^[\\w].*$\"",
            "groups property name must be valid"
        ]
    );
    let yaml = "mqtt:\n  server: x\nserial:\n  adapter: zstack\n";
    assert!(start_errors("adapter", yaml).is_empty());
}

/// zigbee2mqtt `validate`'s own checks, once the schema is satisfied.
#[test]
fn names_and_icons_are_checked_when_the_schema_holds() {
    let yaml = "mqtt:\n  server: x\n  version: 4\ndevices:\n  '0x00124b0000000001':\n    friendly_name: lamp\n    icon: lamp.png\n  '0x00124b0000000002':\n    friendly_name: lamp\n    icon: device_icons/a.png\n  '0x00124b0000000003':\n    friendly_name: hall/1\n    retention: 10\ngroups:\n  '1':\n    friendly_name: lamp\n";
    assert_eq!(
        start_errors("entities", yaml),
        [
            "Device icon of 'lamp' should start with 'device_icons/', got 'lamp.png'",
            "Duplicate friendly_name 'lamp' found",
            "Friendly name cannot end with a \"/DIGIT\" ('hall/1')",
            "Duplicate friendly_name 'lamp' found",
            "MQTT retention requires protocol version 5",
        ]
    );
}

/// Every check of ours that the schema has, with the schema's values (zigbee2mqtt's
/// `settings.schema.json`, fetched with the web UI; without it the test checks nothing).
#[test]
fn the_checks_use_the_schema_s_values() {
    let file = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../assets/settings.schema.json"
    );
    let Ok(text) = std::fs::read_to_string(file) else {
        return;
    };
    let schema: Json = serde_json::from_str(&text).unwrap();
    let properties = &schema["properties"];
    assert_eq!(
        properties["frontend"]["properties"]["base_url"]["pattern"],
        BASE_URL_PATTERN
    );
    assert_eq!(
        properties["devices"]["propertyNames"]["pattern"],
        DEVICE_KEY_PATTERN
    );
    assert_eq!(
        properties["groups"]["propertyNames"]["pattern"],
        GROUP_KEY_PATTERN
    );
    assert_eq!(
        properties["serial"]["properties"]["adapter"]["enum"],
        json!(ADAPTERS)
    );
    let sections: Vec<&String> = properties.as_object().unwrap().keys().collect();
    assert_eq!(sections, SECTIONS, "ajv reports in the schema's order");
    let pan_id = &properties["advanced"]["properties"]["pan_id"]["oneOf"][1];
    assert_eq!(
        (pan_id["minimum"].clone(), pan_id["maximum"].clone()),
        (json!(1), json!(65534))
    );
}

/// zigbee2mqtt 2.x: `homeassistant`, `availability` and `frontend` are objects (ajv's errors in
/// the schema's order); the settings migration turns the booleans of older files into objects.
#[test]
fn sections_must_be_objects() {
    let yaml = "version: 5\nmqtt:\n  server: x\nfrontend: true\nhomeassistant: true\navailability: false\n";
    assert_eq!(
        start_errors("objects", yaml),
        [
            "homeassistant must be object",
            "availability must be object",
            "frontend must be object",
        ]
    );
    let (dir, mut c) = config("objects-apply", "mqtt:\n  server: x\n");
    let e = c
        .apply_options(json!({"availability": true}).as_object().unwrap())
        .unwrap_err();
    assert_eq!(e.to_string(), "availability must be object");
    assert!(c.take_dirty().unwrap().is_empty(), "nothing is written");
    let _ = std::fs::remove_dir_all(dir);
}
