use super::*;

fn settings(yaml: &str) -> Settings {
    serde_yaml::from_str(yaml).unwrap()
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
    assert_eq!(changed, ["advanced.log_level", "health.interval"]);
    assert_eq!(c.settings.advanced.log_level, "debug");
    assert_eq!(c.settings.health.interval, 5.0);
    assert_eq!(
        c.settings.mqtt.server, "mqtt://a",
        "untouched settings survive"
    );
    assert!(c.dirty, "written by the controller's persistence");
    c.write_now().unwrap();
    let saved = Config::load(&c.path).unwrap();
    assert_eq!(saved.settings.advanced.log_level, "debug");
    // null removes a key
    let changed = c
        .apply_options(json!({"health": null}).as_object().unwrap())
        .unwrap();
    assert_eq!(changed, ["health"]);
    assert_eq!(c.settings.health.interval, 10.0);
}

#[test]
fn groups() {
    let mut c = config("groups", "devices:\n  '0x01':\n    friendly_name: lamp\n");
    assert_eq!(c.add_group("living", None).unwrap(), 1);
    assert_eq!(c.add_group("kitchen", Some(5)).unwrap(), 5);
    assert_eq!(c.add_group("hall", None).unwrap(), 2);
    assert!(c.add_group("lamp", None).is_err(), "device name");
    assert!(c.add_group("living", None).is_err(), "group name");
    assert!(c.add_group("x", Some(5)).is_err(), "ID in use");
    assert!(c.add_group("bad/1", None).is_err());
    assert_eq!(c.resolve_group("kitchen"), Some(5));
    assert_eq!(c.resolve_group("5"), Some(5));
    c.rename_group(5, "cooking").unwrap();
    assert_eq!(c.group_name(5), "cooking");
    assert!(c.rename_device("0x01", "living").is_err(), "group name");
    c.set_group_options(1, json!({"optimistic": false}).as_object().unwrap())
        .unwrap();
    assert!(!c.group(1).optimistic());
    c.remove_group(1).unwrap();
    assert_eq!(c.resolve_group("living"), None);
    c.write_now().unwrap();
    let saved = Config::load(&c.path).unwrap();
    assert_eq!(saved.group_name(5), "cooking");
}

#[test]
fn invalid_options_are_rejected() {
    let mut c = config("invalid", "advanced:\n  channel: 15\n");
    let options = json!({"advanced": {"channel": "eleven"}});
    assert!(c.apply_options(options.as_object().unwrap()).is_err());
    assert_eq!(c.settings.advanced.channel, 15);
    assert!(!c.dirty, "nothing to write");
    assert_eq!(Config::load(&c.path).unwrap().settings.advanced.channel, 15);
}

#[test]
fn homeassistant_bool_or_object() {
    assert!(!settings("{}").homeassistant.enabled);
    let s = settings("homeassistant: true").homeassistant;
    assert!(s.enabled);
    assert_eq!(s.discovery_topic, "homeassistant");
    assert_eq!(s.status_topic, "homeassistant/status");
    let s = settings("homeassistant:\n  discovery_topic: ha\n  legacy_action_sensor: true")
        .homeassistant;
    assert!(s.enabled, "an object without `enabled` is enabled");
    assert_eq!(
        (s.discovery_topic.as_str(), s.legacy_action_sensor),
        ("ha", true)
    );
    assert!(
        !settings("homeassistant:\n  enabled: false")
            .homeassistant
            .enabled
    );
}

#[test]
fn frontend_settings_bool_or_object() {
    assert!(!settings("{}").frontend.enabled);
    assert!(settings("frontend: true").frontend.enabled);
    let f = settings("frontend:\n  port: 8081").frontend;
    assert!(
        f.enabled && f.port == 8081,
        "an object without `enabled` is enabled"
    );
    assert!(
        !settings("frontend:\n  enabled: false\n  port: 8081")
            .frontend
            .enabled
    );
}

/// zigbee2mqtt `acceptJoiningDeviceHandler`: a non-empty passlist wins over the blocklist.
#[test]
fn joining_follows_passlist_then_blocklist() {
    let open = settings("{}");
    assert!(open.accepts_joining("0x01"));
    let blocked = settings("blocklist: ['0x01']");
    assert!(!blocked.accepts_joining("0x01"));
    assert!(blocked.accepts_joining("0x02"));
    let passed = settings("passlist: ['0x02']\nblocklist: ['0x02']");
    assert!(passed.accepts_joining("0x02"));
    assert!(!passed.accepts_joining("0x01"));
}

/// zigbee2mqtt `settings.blockDevice`: the device is appended to `blocklist`, which is saved.
#[test]
fn block_device_appends_to_blocklist() {
    let mut c = config("block", "blocklist:\n  - '0x01'\n");
    c.block_device("0x02").unwrap();
    assert_eq!(c.settings.blocklist, ["0x01", "0x02"]);
    let mut c = config("block-new", "{}\n");
    c.block_device("0x03").unwrap();
    assert_eq!(c.settings.blocklist, ["0x03"]);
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
