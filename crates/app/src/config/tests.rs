use super::*;
use serde_json::json;

fn settings(yaml: &str) -> Settings {
    serde_yaml::from_str(yaml).unwrap()
}

/// The `n`th test device.
fn ieee(n: u64) -> Ieee {
    Ieee(0x0012_4b00_0000_0000 + n)
}

fn config(name: &str, yaml: &str) -> Config {
    let dir = std::env::temp_dir().join(format!("z2m-rs-config-{name}-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("configuration.yaml");
    std::fs::write(&path, yaml).unwrap();
    Config::load(&path).unwrap()
}

#[test]
fn apply_options_merges_and_saves() {
    let mut c = config(
        "merge",
        "mqtt:\n  server: mqtt://a\nadvanced:\n  log_level: info\n  channel: 15\n",
    );
    let options =
        json!({"advanced": {"log_level": "debug", "channel": 15}, "health": {"interval": 5}});
    let changed = c.apply_options(options.as_object().unwrap()).unwrap();
    assert_eq!(changed.paths, ["advanced.log_level", "health.interval"]);
    // zigbee2mqtt's schema flags `health.interval`; the unchanged `channel` doesn't count (D1)
    assert!(changed.restart && c.restart_required());
    assert_eq!(c.settings.advanced.log_level, LogLevel::Debug);
    assert_eq!(c.settings.health.interval, 5.0);
    assert_eq!(
        c.settings.mqtt.server, "mqtt://a",
        "untouched settings survive"
    );
    assert!(c.dirty, "written by the application's persistence");
    c.write_now().unwrap();
    let saved = Config::load(&c.path).unwrap();
    assert_eq!(saved.settings.advanced.log_level, LogLevel::Debug);
    // null removes a key
    let changed = c
        .apply_options(json!({"health": null}).as_object().unwrap())
        .unwrap();
    assert_eq!(changed.paths, ["health"]);
    assert_eq!(c.settings.health.interval, 10.0);
    let changed = c
        .apply_options(
            json!({"advanced": {"log_level": "info"}})
                .as_object()
                .unwrap(),
        )
        .unwrap();
    assert!(!changed.restart, "log_level is live");
    assert!(c.restart_required(), "the flag stays until a restart");
}

#[test]
fn groups() {
    let mut c = config(
        "groups",
        "devices:\n  '0x00124b0000000001':\n    friendly_name: lamp\n",
    );
    assert_eq!(c.add_group("living", None).unwrap(), 1);
    assert_eq!(c.add_group("kitchen", Some(5)).unwrap(), 5);
    assert_eq!(c.add_group("hall", None).unwrap(), 2);
    let in_use = |e: ConfigError| matches!(e, ConfigError::NameInUse(name) if name == "lamp" || name == "living");
    assert!(
        in_use(c.add_group("lamp", None).unwrap_err()),
        "device name"
    );
    assert!(
        in_use(c.add_group("living", None).unwrap_err()),
        "group name"
    );
    let e = c.add_group("x", Some(5)).unwrap_err();
    assert!(matches!(e, ConfigError::GroupIdInUse(5)), "{e:?}");
    let e = c.add_group("bad/1", None).unwrap_err();
    assert_eq!(
        e.to_string(),
        "Friendly name cannot end with a \"/DIGIT\" ('bad/1')"
    );
    assert!(matches!(e, ConfigError::Invalid(_)));
    let e = c.add_group("a+b", None).unwrap_err();
    assert_eq!(
        e.to_string(),
        "MQTT wildcard (+ and #) not allowed in friendly_name ('a+b')"
    );
    assert_eq!(c.resolve_group("kitchen"), Some(5));
    assert_eq!(c.resolve_group("5"), Some(5));
    c.rename_group(5, "cooking").unwrap();
    assert_eq!(c.group_name(5), "cooking");
    let e = c.rename_device(ieee(1), "living").unwrap_err();
    assert!(in_use(e), "group name");
    c.set_group_options(1, json!({"optimistic": false}).as_object().unwrap())
        .unwrap();
    assert!(!c.group(1).optimistic());
    c.remove_group(1).unwrap();
    assert_eq!(c.resolve_group("living"), None);
    c.write_now().unwrap();
    let saved = Config::load(&c.path).unwrap();
    assert_eq!(saved.group_name(5), "cooking");
}

/// zigbee2mqtt `getGroup` looks at the IDs before the names. Its `validate` only compares names
/// with names, so a group may be named like the ID of another one.
#[test]
fn a_group_id_goes_before_a_group_name() {
    let c = config(
        "group-ids",
        "groups:\n  '1':\n    friendly_name: '5'\n  '5':\n    friendly_name: kitchen\n  '7':\n    friendly_name: '9'\n",
    );
    assert_eq!(c.resolve_group("5"), Some(5));
    assert_eq!(c.resolve_group("kitchen"), Some(5));
    assert_eq!(c.resolve_group("1"), Some(1));
    assert_eq!(c.resolve_group("9"), Some(7), "no group has this ID");
}

/// zigbee2mqtt `changeFriendlyName` and `addGroup`: a new name is valid, and neither `getGroup` nor
/// `getDevice` finds anything with it, so it is no name, ID or address in use (its own included).
#[test]
fn a_new_name_is_valid_and_not_in_use() {
    let mut c = config(
        "new-names",
        "devices:\n  '0x00124b0000000001':\n    friendly_name: lamp\n  '0x00124b0000000002':\n    friendly_name: plug\n\
         groups:\n  '1':\n    friendly_name: living\n  '5':\n    friendly_name: kitchen\n",
    );
    let (lamp, plug) = (ieee(1).to_string(), ieee(2).to_string());
    let mut refused = ["lamp", "plug", "living", "kitchen", "1", "5", &lamp, &plug]
        .map(|name| (name, format!("friendly_name '{name}' is already in use")))
        .to_vec();
    // the names of zigbee2mqtt's own tests of `device/rename`
    refused.extend([
        (
            "living_room/blinds#",
            "MQTT wildcard (+ and #) not allowed in friendly_name ('living_room/blinds#')".into(),
        ),
        (
            "bulb_new_name/1",
            "Friendly name cannot end with a \"/DIGIT\" ('bulb_new_name/1')".into(),
        ),
    ]);
    for (name, error) in refused {
        let e = c.rename_device(ieee(1), name).expect_err(name);
        assert_eq!(e.to_string(), error, "device/rename");
        let e = c.rename_group(1, name).expect_err(name);
        assert_eq!(e.to_string(), error, "group/rename");
        let e = c.add_group(name, None).expect_err(name);
        assert_eq!(e.to_string(), error, "group/add");
    }
    // an ID and an address that nothing has
    c.rename_group(1, "9").unwrap();
    c.rename_device(ieee(1), &ieee(3).to_string()).unwrap();
    assert_eq!(c.resolve_group("9"), Some(1));
    assert_eq!(c.resolve(&ieee(3).to_string()), Some(ieee(1)));
}

/// zigbee2mqtt `ensureInSettings`: a device or group of the database missing from the settings
/// is added under its address or ID as name; the default bind group never is.
#[test]
fn database_entities_are_ensured_in_settings() {
    let mut c = config(
        "ensure",
        "devices:\n  '0x00124b0000000001':\n    friendly_name: lamp\ngroups:\n  '1':\n    friendly_name: living\n",
    );
    for id in [1, 3, 901] {
        c.ensure_group(id).unwrap();
    }
    c.ensure_device(ieee(1)).unwrap();
    c.ensure_device(ieee(2)).unwrap();
    assert_eq!(c.group_name(1), "living");
    assert!(c.settings.groups.contains_key("3"));
    assert_eq!(c.group_name(3), "3");
    assert!(!c.settings.groups.contains_key("901"));
    assert_eq!(c.friendly_name(ieee(1)), "lamp");
    assert!(c.settings.devices.contains_key("0x00124b0000000002"));
    c.write_now().unwrap();
    let saved = Config::load(&c.path).unwrap();
    assert!(saved.settings.groups.contains_key("3"));
    assert_eq!(saved.friendly_name(ieee(2)), "0x00124b0000000002");
}

/// zigbee2mqtt `settings.apply`: the first ajv error, `${instancePath} ${message}` (the path
/// `/`-separated); serde's messages for other errors follow the path after a colon.
#[test]
fn invalid_options_are_rejected() {
    let mut c = config("invalid", "advanced:\n  channel: 15\n");
    let error = |c: &mut Config, options: Json| {
        c.apply_options(options.as_object().unwrap())
            .unwrap_err()
            .to_string()
    };
    assert_eq!(
        error(&mut c, json!({"advanced": {"last_seen": "nope"}})),
        "advanced/last_seen must be equal to one of the allowed values"
    );
    assert_eq!(
        error(&mut c, json!({"advanced": {"log_level": "verbose"}})),
        "advanced/log_level must be equal to one of the allowed values"
    );
    let text = error(&mut c, json!({"advanced": {"channel": "eleven"}}));
    assert!(text.starts_with("advanced/channel: invalid type"), "{text}");
    let text = error(
        &mut c,
        json!({"devices": {"0x00124b0000000001": {"disabled": "yes"}}}),
    );
    assert!(
        text.starts_with("devices/0x00124b0000000001/disabled: invalid type"),
        "{text}"
    );
    // device options: the same check, and nothing changed
    let ieee = Ieee(0x0012_4b00_0000_0001);
    let options = json!({"disabled": "yes"});
    let text = c
        .set_device_options(ieee, options.as_object().unwrap())
        .unwrap_err()
        .to_string();
    assert!(
        text.starts_with("devices/0x00124b0000000001/disabled: "),
        "{text}"
    );
    assert_eq!(c.device(ieee).disabled, None);
    assert_eq!(c.settings.advanced.channel, 15);
    assert!(!c.dirty, "nothing to write");
    assert_eq!(Config::load(&c.path).unwrap().settings.advanced.channel, 15);
}

#[test]
fn homeassistant_is_an_object() {
    assert!(!settings("{}").homeassistant.enabled);
    let s = settings("homeassistant:\n  enabled: true").homeassistant;
    assert!(s.enabled);
    assert_eq!(s.discovery_topic, "homeassistant");
    assert_eq!(s.status_topic, "homeassistant/status");
    let s = settings("homeassistant:\n  discovery_topic: ha\n  legacy_action_sensor: true")
        .homeassistant;
    assert!(!s.enabled, "zigbee2mqtt 2.x: off without `enabled: true`");
    assert_eq!(
        (s.discovery_topic.as_str(), s.legacy_action_sensor),
        ("ha", true)
    );
}

#[test]
fn frontend_is_an_object() {
    assert!(!settings("{}").frontend.enabled);
    assert!(settings("frontend:\n  enabled: true").frontend.enabled);
    let f = settings("frontend:\n  port: 8081").frontend;
    assert!(
        !f.enabled && f.port == 8081,
        "zigbee2mqtt 2.x: off without `enabled: true`"
    );
}

/// zigbee2mqtt `acceptJoiningDeviceHandler`: a non-empty passlist wins over the blocklist.
#[test]
fn joining_follows_passlist_then_blocklist() {
    let open = settings("{}");
    assert!(open.accepts_joining(ieee(1)));
    let blocked = settings("blocklist: ['0x00124b0000000001']");
    assert!(!blocked.accepts_joining(ieee(1)));
    assert!(blocked.accepts_joining(ieee(2)));
    let passed = settings("passlist: ['0x00124b0000000002']\nblocklist: ['0x00124b0000000002']");
    assert!(passed.accepts_joining(ieee(2)));
    assert!(!passed.accepts_joining(ieee(1)));
    // compared as strings, like zigbee2mqtt
    let upper = settings("blocklist: ['0x00124B0000000001']");
    assert!(upper.accepts_joining(ieee(1)));
}

/// zigbee2mqtt `settings.blockDevice`: the device is appended to `blocklist`, which is saved.
#[test]
fn block_device_appends_to_blocklist() {
    let mut c = config("block", "blocklist:\n  - '0x00124b0000000001'\n");
    c.block_device(ieee(2)).unwrap();
    assert_eq!(
        c.settings.blocklist,
        ["0x00124b0000000001", "0x00124b0000000002"]
    );
    let mut c = config("block-new", "{}\n");
    c.block_device(ieee(3)).unwrap();
    assert_eq!(c.settings.blocklist, ["0x00124b0000000003"]);
}

/// `map_options.graphviz.colors`: zigbee2mqtt's defaults, overridden color by color.
#[test]
fn map_colors_default_per_color() {
    let colors = settings(
        "map_options:\n  graphviz:\n    colors:\n      fill:\n        router: '#123456'\n",
    )
    .map_options
    .graphviz
    .colors;
    assert_eq!(colors.fill.router, "#123456");
    assert_eq!(colors.fill.coordinator, "#e04e5d");
    assert_eq!(colors.font.enddevice, "#000000");
    assert_eq!(colors.line.inactive, "#994444");
}

pub(super) fn config_env(name: &str, yaml: &str, vars: &[(&str, &str)]) -> Config {
    let dir = std::env::temp_dir().join(format!("z2m-rs-env-{name}-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("configuration.yaml");
    std::fs::write(&path, yaml).unwrap();
    Config::load_with_env(&path, EnvVars::from_vars(vars.iter().copied())).unwrap()
}

/// zigbee2mqtt `applyEnvironmentVariables`: the setting's path, upper case, joined by `_` (keys
/// with `_` included); values parsed by the type of the setting.
#[test]
fn environment_variables_override_settings() {
    let c = config_env(
        "override",
        "serial:\n  port: /dev/ttyUSB0\nmqtt:\n  base_topic: z2m\n",
        &[
            ("ZIGBEE2MQTT_CONFIG_SERIAL_PORT", "/dev/ttyACM0"),
            ("ZIGBEE2MQTT_CONFIG_MQTT_BASE_TOPIC", "zigbee"),
            ("ZIGBEE2MQTT_CONFIG_ADVANCED_LOG_LEVEL", "debug"),
            // JavaScript `value * 1`
            ("ZIGBEE2MQTT_CONFIG_FRONTEND_PORT", "0x1f91"),
            ("ZIGBEE2MQTT_CONFIG_SERIAL_BAUDRATE", " 115200 "),
            ("ZIGBEE2MQTT_CONFIG_HEALTH_INTERVAL", "2.5"),
            // `value.toLowerCase() === "true"`
            ("ZIGBEE2MQTT_CONFIG_HOMEASSISTANT_ENABLED", "TRUE"),
            ("ZIGBEE2MQTT_CONFIG_SERIAL_RTSCTS", "yes"),
            // several types: `JSON.parse`, else the text
            ("ZIGBEE2MQTT_CONFIG_ADVANCED_PAN_ID", "6755"),
            ("ZIGBEE2MQTT_CONFIG_ADVANCED_EXT_PAN_ID", "GENERATE"),
            ("ZIGBEE2MQTT_CONFIG_BLOCKLIST", r#"["0x0017880104e45517"]"#),
            (
                "ZIGBEE2MQTT_CONFIG_MAP_OPTIONS_GRAPHVIZ_COLORS_FILL_ROUTER",
                "#000000",
            ),
            // empty: ignored, like zigbee2mqtt
            ("ZIGBEE2MQTT_CONFIG_MQTT_SERVER", ""),
        ],
    );
    let s = &c.settings;
    assert_eq!(s.serial.port.as_deref(), Some("/dev/ttyACM0"));
    assert_eq!(s.mqtt.base_topic, "zigbee");
    assert_eq!(s.advanced.log_level, LogLevel::Debug);
    assert_eq!(s.frontend.port, 8081);
    assert_eq!(s.serial.baudrate, Some(115_200));
    assert_eq!(s.health.interval, 2.5);
    assert!(s.homeassistant.enabled);
    assert_eq!(s.serial.rtscts, Some(false));
    assert_eq!(s.advanced.pan_id, json!(6755));
    assert_eq!(s.advanced.ext_pan_id, json!("GENERATE"));
    assert_eq!(s.blocklist, ["0x0017880104e45517"]);
    assert_eq!(s.map_options.graphviz.colors.fill.router, "#000000");
    assert_eq!(s.mqtt.server, "mqtt://localhost:1883");
    // a section missing from the file: the variable sets the port, the frontend stays disabled
    assert!(!s.frontend.enabled);
}

#[test]
fn environment_variables_are_not_written() {
    let mut c = config_env(
        "not-written",
        "mqtt:\n  server: mqtt://a\n",
        &[("ZIGBEE2MQTT_CONFIG_MQTT_SERVER", "mqtt://b")],
    );
    assert_eq!(c.settings.mqtt.server, "mqtt://b");
    let options = json!({"advanced": {"log_level": "debug"}});
    c.apply_options(options.as_object().unwrap()).unwrap();
    assert_eq!(
        c.settings.mqtt.server, "mqtt://b",
        "the variable still wins"
    );
    assert_eq!(c.settings.advanced.log_level, LogLevel::Debug);
    c.write_now().unwrap();
    let written = std::fs::read_to_string(&c.path).unwrap();
    assert!(written.contains("mqtt://a"), "{written}");
    assert!(!written.contains("mqtt://b"), "{written}");
    // bridge/info shows the values in effect, secrets still removed
    let c = config_env(
        "info",
        "mqtt:\n  server: mqtt://a\n  password: file\n",
        &[
            ("ZIGBEE2MQTT_CONFIG_MQTT_SERVER", "mqtt://b"),
            ("ZIGBEE2MQTT_CONFIG_MQTT_PASSWORD", "env"),
            ("ZIGBEE2MQTT_CONFIG_FRONTEND_PORT", "8081"),
        ],
    );
    let info = c.info_json();
    assert_eq!(info["mqtt"]["server"], "mqtt://b");
    assert!(info["mqtt"].get("password").is_none());
    assert_eq!(info["frontend"]["port"], 8081);
}

/// What zigbee2mqtt refuses to start with is [`ConfigError::Invalid`] (its `onboarding.ts`
/// lists them); a file that can't be read or parsed names the file.
#[test]
fn load_errors_are_typed() {
    let dir = std::env::temp_dir().join(format!("z2m-rs-load-errors-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("configuration.yaml");
    let load = |yaml: &str| {
        std::fs::write(&path, yaml).unwrap();
        Config::load_with_env(&path, EnvVars::default())
            .err()
            .unwrap()
    };
    let e = load("advanced:\n  last_seen: nope\n");
    let ConfigError::Invalid(errors) = &e else {
        panic!("not invalid: {e:?}");
    };
    assert_eq!(
        errors,
        &["advanced/last_seen must be equal to one of the allowed values"]
    );
    let e = load("advanced: [\n");
    assert!(
        matches!(
            e,
            ConfigError::File {
                op: FileOp::Parse,
                ..
            }
        ),
        "{e:?}"
    );
    let e = load("mqtt:\n  password: '!secret password'\n");
    let ConfigError::File { op, label, .. } = &e else {
        panic!("not a file: {e:?}");
    };
    assert_eq!(
        (*op, label.as_deref()),
        (FileOp::Read, Some("mqtt.password"))
    );
    std::fs::remove_file(&path).unwrap();
    let e = Config::load_with_env(&path, EnvVars::default())
        .err()
        .unwrap();
    assert!(
        matches!(
            e,
            ConfigError::File {
                op: FileOp::Read,
                label: None,
                ..
            }
        ),
        "{e:?}"
    );
    let env = EnvVars::from_vars([("ZIGBEE2MQTT_CONFIG_FRONTEND_PORT", "abc")]);
    std::fs::write(&path, "").unwrap();
    let e = Config::load_with_env(&path, env).err().unwrap();
    assert!(matches!(e, ConfigError::Invalid(_)), "a variable: {e:?}");
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn environment_variable_errors_and_unused() {
    let dir = std::env::temp_dir().join(format!("z2m-rs-env-errors-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("configuration.yaml");
    std::fs::write(&path, "").unwrap();
    let env = EnvVars::from_vars([("ZIGBEE2MQTT_CONFIG_FRONTEND_PORT", "abc")]);
    let err = format!("{:#}", Config::load_with_env(&path, env).err().unwrap());
    assert!(
        err.ends_with("ZIGBEE2MQTT_CONFIG_FRONTEND_PORT: 'abc' is not a number"),
        "{err}"
    );
    let env = EnvVars::from_vars([("ZIGBEE2MQTT_CONFIG_FRONTEND_PORT", "70000")]);
    let err = format!("{:#}", Config::load_with_env(&path, env).err().unwrap());
    assert!(err.ends_with("'70000' is not a valid u16"), "{err}");

    let c = config_env(
        "unused",
        "",
        &[
            ("ZIGBEE2MQTT_CONFIG_ADVANCED_LOG_CONSOLE_JSON", "true"),
            (
                "ZIGBEE2MQTT_CONFIG_ADVANCED_LOG_OUTPUT",
                r#"["console","syslog"]"#,
            ),
            (
                "ZIGBEE2MQTT_CONFIG_ADVANCED_LOG_SYSLOG",
                r#"{"host":"logs","type":"5424"}"#,
            ),
            ("ZIGBEE2MQTT_CONFIG_SERIAL_PORT", "/dev/x"),
            ("OTHER_VARIABLE", "x"),
        ],
    );
    assert_eq!(
        c.env.unused(&c.applied).collect::<Vec<_>>(),
        ["ZIGBEE2MQTT_CONFIG_ADVANCED_LOG_CONSOLE_JSON"]
    );
    let advanced = &c.settings.advanced;
    assert_eq!(advanced.log_output, [LogOutput::Console, LogOutput::Syslog]);
    let syslog = advanced.log_syslog.as_ref().unwrap();
    assert_eq!((syslog.host(), syslog.rfc3164()), ("logs", false));
}

/// A variable can be a `!secret` reference, like a value in the file.
#[test]
fn environment_variable_secret_references() {
    let dir = std::env::temp_dir().join(format!("z2m-rs-env-secret-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        dir.join("secret.yaml"),
        "password: s3cret\nkey: [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16]\n",
    )
    .unwrap();
    let path = dir.join("configuration.yaml");
    std::fs::write(&path, "mqtt:\n  password: plain\n").unwrap();
    let env = EnvVars::from_vars([
        ("ZIGBEE2MQTT_CONFIG_MQTT_PASSWORD", "!secret password"),
        ("ZIGBEE2MQTT_CONFIG_ADVANCED_NETWORK_KEY", "!secret key"),
    ]);
    let c = Config::load_with_env(&path, env).unwrap();
    assert_eq!(c.settings.mqtt.password.as_deref(), Some("s3cret"));
    assert_eq!(
        c.settings.advanced.network_key,
        json!([1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16])
    );
}

/// zigbee2mqtt `model/device.ts`: `{...settings.device_options, ...deviceOptions}`.
#[test]
fn device_options_are_defaults_of_every_device() {
    let c = config(
        "device-options",
        "device_options:\n  retain: true\n  debounce: 1\n  qos: 1\n  friendly_name: x\n\
         devices:\n  '0x00124b0000000001':\n    friendly_name: lamp\n    qos: 2\n    retain: false\n",
    );
    let lamp = c.device(ieee(1));
    assert_eq!(lamp.friendly_name.as_deref(), Some("lamp"));
    assert_eq!(lamp.retain, Some(false), "the device's own option wins");
    assert_eq!(lamp.options["qos"], json!(2));
    assert_eq!(lamp.options["debounce"], json!(1));
    let other = c.device(ieee(2));
    assert_eq!(other.retain, Some(true));
    assert_eq!(
        other.friendly_name, None,
        "names only come from the device's entry"
    );
    assert_eq!(other.options["qos"], json!(1));
}

/// The merged settings are derived once per change: a change of a device's options or of
/// `device_options` reaches the next lookup, a lookup taken before keeps its values.
#[test]
fn merged_device_settings_follow_changes() {
    let mut c = config(
        "device-options-change",
        "device_options:\n  qos: 1\ndevices:\n  '0x00124b0000000001':\n    debounce: 1\n",
    );
    let before = c.device(ieee(1));
    assert!(
        Arc::ptr_eq(&before, &c.device(ieee(1))),
        "not rebuilt per lookup"
    );
    c.set_device_options(ieee(1), json!({"debounce": 2}).as_object().unwrap())
        .unwrap();
    assert_eq!(c.device(ieee(1)).options["debounce"], json!(2));
    assert_eq!(before.options["debounce"], json!(1));
    c.apply_options(json!({"device_options": {"qos": 2}}).as_object().unwrap())
        .unwrap();
    assert_eq!(c.device(ieee(1)).options["qos"], json!(2));
    assert_eq!(c.device(ieee(2)).options["qos"], json!(2));
    // only an entry written exactly as herdsman writes the address names a device
    let mut c = config(
        "device-options-key",
        "devices:\n  '0X00124B0000000001':\n    debounce: 1\n",
    );
    assert!(c.device(ieee(1)).options.is_empty());
    c.set_device_options(ieee(1), json!({"debounce": 3}).as_object().unwrap())
        .unwrap();
    assert_eq!(c.device(ieee(1)).options["debounce"], json!(3));
}

#[test]
fn bridge_info_reports_the_settings_in_effect() {
    let c = config("info-defaults", "");
    let info = c.info_json();
    let a = &info["advanced"];
    assert_eq!(
        (&a["cache_state"], &a["elapsed"], &a["output"]),
        (&json!(true), &json!(false), &json!("json"))
    );
    assert!(
        a.get("adapter_concurrent").is_none(),
        "zigbee2mqtt: undefined"
    );
    assert_eq!(a["cache_state_save_interval"], 300);
    assert_eq!(info["mqtt"]["keepalive"], 60);
    // zigbee2mqtt: 1048576 (a known difference)
    assert_eq!(info["mqtt"]["maximum_packet_size"], 268_435_456);
    let c = config(
        "info-set",
        "advanced:\n  cache_state: false\n  output: attribute_and_json\n  elapsed: true\n  \
         adapter_concurrent: 4\n  transmit_power: -3\n  log_output: [console, file]\n\
         mqtt:\n  force_disable_retain: true\n  include_device_information: true\n\
         device_options:\n  retain: true\n",
    );
    assert!(!c.settings.advanced.cache_state);
    assert_eq!(c.settings.advanced.output, Output::AttributeAndJson);
    let info = c.info_json();
    let a = &info["advanced"];
    assert_eq!(a["cache_state"], false);
    assert_eq!(a["output"], "attribute_and_json");
    assert_eq!(a["elapsed"], true);
    assert_eq!(a["adapter_concurrent"], 4);
    assert_eq!(a["transmit_power"], -3);
    assert_eq!(a["log_output"], json!(["console", "file"]));
    assert_eq!(a["log_file"], "log.log");
    assert_eq!(a["log_syslog"], json!({}), "zigbee2mqtt's default");
    let data = c.path.parent().unwrap().display();
    assert_eq!(a["log_directory"], format!("{data}/log/%TIMESTAMP%"));
    assert_eq!(info["mqtt"]["force_disable_retain"], true);
    assert_eq!(info["device_options"], json!({"retain": true}));
}

/// zigbee2mqtt `settings.validate`: "MQTT retention requires protocol version 5", also for a
/// `retention` from `device_options`.
#[test]
fn retention_requires_mqtt_5() {
    let devices = "devices:\n  '0x00124b0000000001':\n    friendly_name: lamp\n";
    let yaml = format!("{devices}device_options:\n  retention: 60\n");
    let c = config("retention4", &yaml);
    assert_eq!(c.device(ieee(1)).delivery().expiry, Some(60));
    assert_eq!(
        c.check_mqtt_retention().unwrap_err().to_string(),
        "MQTT retention requires protocol version 5"
    );
    let c = config("retention5", &format!("mqtt:\n  version: 5\n{yaml}"));
    assert!(c.check_mqtt_retention().is_ok());
    assert!(
        config("noretention", devices)
            .check_mqtt_retention()
            .is_ok()
    );
}

/// zigbee2mqtt entity options `retain` / `qos` / `retention` (`getObjectProperty(entity.options,
/// "qos", 0)`); `qos` from `device_options` too, a value outside 0..=2 is ignored.
#[test]
fn delivery_of_entity_states() {
    let yaml = "device_options:\n  qos: 1\ndevices:\n  '0x00124b0000000001':\n    retain: true\n    qos: 2\n  \
                '0x00124b0000000002':\n    retention: 60\n  '0x00124b0000000003':\n    qos: 7\n";
    let c = config("delivery", yaml);
    let d = |n| c.device(ieee(n)).delivery();
    let expected = |retain, qos, expiry| Delivery {
        retain,
        qos,
        expiry,
    };
    assert_eq!(d(1), expected(true, 2, None));
    assert_eq!(d(2), expected(false, 1, Some(60)));
    assert_eq!(d(3), expected(false, 0, None));
    assert_eq!(c.group(5).delivery(), Delivery::default());
}

/// `bridge/request/options` can't set `frontend.package_dir`, whose files the frontend serves
/// without the auth token: an error, nothing changed. Other frontend settings still change.
#[test]
fn options_that_only_the_file_may_set_are_rejected() {
    let mut c = config_env(
        "file-only",
        "frontend:\n  port: 8080\nadvanced:\n  log_level: info\n",
        &[],
    );
    for options in [
        json!({"frontend": {"package_dir": "/"}}),
        json!({"frontend": {"port": 8080, "package_dir": "/"}, "advanced": {"log_level": "debug"}}),
    ] {
        let err = c.apply_options(options.as_object().unwrap()).unwrap_err();
        assert_eq!(
            err.to_string(),
            "Setting 'frontend.package_dir' can only be set in configuration.yaml"
        );
        assert_eq!(
            c.settings.advanced.log_level,
            LogLevel::Info,
            "nothing changed"
        );
        assert_eq!(c.settings.frontend.package_dir, None);
        assert!(!c.dirty);
    }
    let options = json!({"frontend": {"port": 9090}});
    c.apply_options(options.as_object().unwrap()).unwrap();
    assert_eq!(c.settings.frontend.port, 9090);
}

/// `bridge/request/options` can't change a setting a `ZIGBEE2MQTT_CONFIG_*` variable sets (the
/// variable would win as soon as the settings are derived again): an error, nothing changed.
#[test]
fn options_set_by_environment_variables_are_rejected() {
    let mut c = config_env(
        "options",
        "mqtt:\n  base_topic: z2m\nadvanced:\n  log_level: info\n",
        &[("ZIGBEE2MQTT_CONFIG_MQTT_BASE_TOPIC", "from_env")],
    );
    for (options, path) in [
        (json!({"mqtt": {"base_topic": "other"}}), "mqtt.base_topic"),
        (json!({"mqtt": null}), "mqtt"),
        (
            json!({"mqtt": {"base_topic": "other"}, "advanced": {"log_level": "debug"}}),
            "mqtt.base_topic",
        ),
    ] {
        let err = c.apply_options(options.as_object().unwrap()).unwrap_err();
        assert_eq!(
            err.to_string(),
            format!(
                "Setting '{path}' is set by the environment variable \
                 ZIGBEE2MQTT_CONFIG_MQTT_BASE_TOPIC, it can't be changed"
            )
        );
        assert_eq!(
            c.settings.advanced.log_level,
            LogLevel::Info,
            "nothing changed"
        );
        assert!(!c.dirty);
    }
    assert_eq!(c.settings.mqtt.base_topic, "from_env");
    // other settings still change
    let changed = c
        .apply_options(json!({"mqtt": {"keepalive": 30}}).as_object().unwrap())
        .unwrap();
    assert_eq!(changed.paths, ["mqtt.keepalive"]);
}

/// zigbee2mqtt-rs `advanced.cache_state_save_interval`: from the file or its environment
/// variable, which wins.
#[test]
fn cache_state_save_interval_from_file_or_env() {
    let c = config(
        "save-interval",
        "advanced:\n  cache_state_save_interval: 60\n",
    );
    assert_eq!(c.settings.advanced.cache_state_save_interval, 60);
    let c = config_env(
        "save-interval",
        "advanced:\n  cache_state_save_interval: 60\n",
        &[(
            "ZIGBEE2MQTT_CONFIG_ADVANCED_CACHE_STATE_SAVE_INTERVAL",
            "900",
        )],
    );
    assert_eq!(c.settings.advanced.cache_state_save_interval, 900);
    assert_eq!(c.info_json()["advanced"]["cache_state_save_interval"], 900);
}

/// js-yaml reads `1:` as the key `"1"` and an integer beyond 64 bits as a number; zigbee2mqtt
/// writes the file back with the key quoted.
#[test]
fn yaml_that_js_yaml_reads_loads() {
    let mut c = config(
        "js-yaml",
        "groups:\n  1:\n    friendly_name: kitchen\n  2:\n    friendly_name: hall\n    big: 123456789012345678901234567890\n",
    );
    assert_eq!(c.group_name(1), "kitchen");
    assert_eq!(c.resolve_group("hall"), Some(2));
    c.rename_group(1, "dining").unwrap();
    c.write_now().unwrap();
    let text = std::fs::read_to_string(&c.path).unwrap();
    assert!(text.contains("'1':\n    friendly_name: dining"), "{text}");
    assert!(text.contains("'2':"), "{text}");
    assert_eq!(Config::load(&c.path).unwrap().group_name(1), "dining");
}
