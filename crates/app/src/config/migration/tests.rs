//! zigbee2mqtt's `test/settingsMigration.test.ts`: its cases, with its settings and expected
//! results.

use std::path::PathBuf;

use serde_json::{Value as Json, json};

use super::*;

/// A data directory holding `yaml` as `configuration.yaml`.
fn data_dir(name: &str, yaml: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("z2m-rs-migration-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("configuration.yaml"), yaml).unwrap();
    dir
}

/// Migrates `yaml` up to `last`: the settings written, as JSON, and the notes of the last step.
fn migrated(name: &str, yaml: &str, last: u8) -> (Json, String) {
    let dir = data_dir(name, yaml);
    migrate(&dir.join("configuration.yaml"), last).unwrap();
    (settings(&dir), notes(&dir, last))
}

fn settings(dir: &Path) -> Json {
    let text = std::fs::read_to_string(dir.join("configuration.yaml")).unwrap();
    serde_yaml::from_str(&text).unwrap()
}

fn notes(dir: &Path, last: u8) -> String {
    let file = dir.join(format!("migration-{}-to-{last}.log", last - 1));
    std::fs::read_to_string(file).unwrap_or_default()
}

const BASE: &str = "mqtt:\n  server: mqtt://localhost\n";

#[test]
fn fails_on_unsupported_version() {
    for (version, shown) in [("0", "0"), ("99999", "99999"), ("'5'", "5"), ("~", "null")] {
        let dir = data_dir("unsupported", &format!("version: {version}\n{BASE}"));
        let error = migrate_if_necessary(&dir.join("configuration.yaml")).unwrap_err();
        assert_eq!(
            error.to_string(),
            format!(
                "Your configuration.yaml has an unsupported version {shown}, expected one of \
                 undefined,2,3,4,5."
            )
        );
    }
}

#[test]
fn the_current_version_is_left_alone() {
    let dir = data_dir("current", &format!("version: 5\nfrontend: true\n{BASE}"));
    let migrated = migrate_if_necessary(&dir.join("configuration.yaml")).unwrap();
    assert!(migrated.notes.is_empty());
    assert_eq!(
        std::fs::read_dir(&dir).unwrap().count(),
        1,
        "nothing written"
    );
}

#[test]
fn v1_to_v2_only_adds_the_version() {
    let yaml = "homeassistant: false\nmqtt:\n  base_topic: zigbee2mqtt\n  server: mqtt://localhost\n\
                devices:\n  '0x18fc2600000d7ae2':\n    friendly_name: bosch_radiator\n\
                groups:\n  1:\n    friendly_name: group_1\n    retain: false\n";
    let (got, notes) = migrated("only-version", yaml, 2);
    assert_eq!(
        got,
        json!({"homeassistant": false, "mqtt": {"base_topic": "zigbee2mqtt", "server": "mqtt://localhost"},
               "devices": {"0x18fc2600000d7ae2": {"friendly_name": "bosch_radiator"}},
               "groups": {"1": {"friendly_name": "group_1", "retain": false}}, "version": 2})
    );
    let dir = std::env::temp_dir().join(format!(
        "z2m-rs-migration-only-version-{}",
        std::process::id()
    ));
    assert!(dir.join("configuration_backup_v1.yaml").exists());
    assert_eq!(
        notes,
        "[ADDITION] Migrated settings to version 2\r\n\r\n\
         For more details, see https://github.com/Koenkk/zigbee2mqtt/discussions/24198"
    );
}

/// zigbee2mqtt "remove all"
#[test]
fn v1_to_v2_removes_every_retired_setting() {
    let yaml = "permit_join: true\n\
        homeassistant: {legacy_triggers: true, legacy_entity_attributes: true}\n\
        ota: {ikea_ota_use_test_url: true}\n\
        advanced: {homeassistant_legacy_triggers: true, homeassistant_legacy_entity_attributes: true, \
          ikea_ota_use_test_url: true, legacy_api: true, legacy_availability_payload: true, \
          soft_reset_timeout: 12, report: true, availability_timeout: 65, \
          availability_blocklist: [abcd, efgh], availability_passlist: [abcd], \
          availability_blacklist: [abcd, efgh], availability_whitelist: [abcd, efgh]}\n\
        device_options: {legacy: true}\n\
        devices:\n  '0x18fc2600000d7ae2': {friendly_name: bosch_radiator, retrieve_state: true}\n\
        groups:\n  15071: {friendly_name: group_tradfri_remote, retrieve_state: true}\n  \
          12: {friendly_name: thermostat_group, devices: ['0x0017880104e45521', '0x0017880104e45524']}\n\
        external_converters: [zyx.js]\n";
    let (got, notes) = migrated("remove-all", &format!("{BASE}{yaml}"), 2);
    assert_eq!(
        got,
        json!({"mqtt": {"server": "mqtt://localhost"}, "homeassistant": {}, "ota": {}, "advanced": {},
               "device_options": {},
               "devices": {"0x18fc2600000d7ae2": {"friendly_name": "bosch_radiator"}},
               "groups": {"15071": {"friendly_name": "group_tradfri_remote"},
                          "12": {"friendly_name": "thermostat_group"}},
               "version": 2})
    );
    for text in [
        "homeassistant.legacy_triggers",
        "homeassistant.legacy_entity_attributes",
        "ota.ikea_ota_use_test_url",
        "permit_join",
        "advanced.legacy_api",
        "advanced.legacy_availability_payload",
        "advanced.soft_reset_timeout",
        "advanced.report",
        "advanced.availability_timeout",
        "advanced.availability_blocklist",
        "advanced.availability_passlist",
        "advanced.availability_blacklist",
        "advanced.availability_whitelist",
        "device_options.legacy",
        "(devices|groups).xyz.retrieve_state",
        "groups.xyz.devices",
        "External converters are now automatically loaded",
    ] {
        assert!(notes.contains(text), "{text}: {notes}");
    }
}

/// zigbee2mqtt "remove partial": a retired setting that changed nothing isn't noted
#[test]
fn v1_to_v2_notes_only_what_mattered() {
    let yaml = "advanced: {legacy_api: true, legacy_availability_payload: false, \
                soft_reset_timeout: 16, availability_passlist: []}\n";
    let (got, notes) = migrated("remove-partial", &format!("{BASE}{yaml}"), 2);
    assert_eq!(got["advanced"], json!({}));
    assert!(notes.contains("advanced.legacy_api"));
    assert!(notes.contains("advanced.soft_reset_timeout"));
    assert!(
        !notes.contains("advanced.legacy_availability_payload"),
        "was false"
    );
    assert!(
        !notes.contains("advanced.availability_passlist"),
        "an empty array"
    );
    assert!(!notes.contains("retrieve_state"));
}

#[test]
fn v1_to_v2_renames_the_warn_log_level() {
    const NOTE: &str = "Log level 'warn' has been renamed to 'warning'.";
    for (level, after, noted) in [
        ("warn", "warning", true),
        ("warning", "warning", false),
        ("info", "info", false),
    ] {
        let yaml = format!("{BASE}advanced:\n  log_level: {level}\n");
        let (got, notes) = migrated("log-level", &yaml, 2);
        assert_eq!(got["advanced"], json!({"log_level": after}));
        assert_eq!(
            notes.contains(&format!("[CHANGE] {NOTE}")),
            noted,
            "{level}"
        );
    }
}

/// zigbee2mqtt "transfer all"
#[test]
fn v1_to_v2_moves_settings() {
    let yaml = "serial:\n  port: /dev/dummy\n  rtscts: true\n\
        advanced: {homeassistant_discovery_topic: ha_disc, homeassistant_status_topic: ha_stat, \
          baudrate: 115200, rtscts: true}\n\
        experimental: {transmit_power: 12, output: attribute}\n\
        ban: [abcd]\nwhitelist: [efgh]\n";
    let (got, notes) = migrated("transfer-all", &format!("{BASE}{yaml}"), 2);
    assert_eq!(
        got,
        json!({"mqtt": {"server": "mqtt://localhost"},
               "serial": {"port": "/dev/dummy", "rtscts": true, "baudrate": 115200},
               "advanced": {"transmit_power": 12, "output": "attribute"},
               "blocklist": ["abcd"], "passlist": ["efgh"],
               "homeassistant": {"discovery_topic": "ha_disc", "status_topic": "ha_stat"},
               "version": 2})
    );
    for note in [
        "HA discovery_topic was moved from advanced.homeassistant_discovery_topic to homeassistant.discovery_topic.",
        "HA status_topic was moved from advanced.homeassistant_status_topic to homeassistant.status_topic.",
        "Baudrate was moved from advanced.baudrate to serial.baudrate.",
        "RTSCTS was moved from advanced.rtscts to serial.rtscts.",
        "Transmit power was moved from experimental.transmit_power to advanced.transmit_power.",
        "Output was moved from experimental.output to advanced.output.",
        "ban was renamed to passlist.",
        "whitelist was renamed to passlist.",
        "The entire experimental section was removed.",
    ] {
        assert!(notes.contains(note), "{note}: {notes}");
    }
}

/// zigbee2mqtt "transfer partial": a value already at the new place stays, arrays are joined
#[test]
fn v1_to_v2_keeps_the_newer_value() {
    let yaml = "homeassistant: {discovery_topic: ha_disc_newer}\n\
        serial:\n  port: /dev/dummy\n  rtscts: true\n\
        advanced: {homeassistant_discovery_topic: ha_disc, baudrate: 115200, rtscts: true}\n\
        ban: [abcd]\nblocklist: [efgh]\n";
    let (got, notes) = migrated("transfer-partial", &format!("{BASE}{yaml}"), 2);
    assert_eq!(
        got["homeassistant"],
        json!({"discovery_topic": "ha_disc_newer"})
    );
    assert_eq!(got["advanced"], json!({}));
    assert_eq!(
        got["serial"],
        json!({"port": "/dev/dummy", "rtscts": true, "baudrate": 115200})
    );
    assert_eq!(got["blocklist"], json!(["abcd", "efgh"]));
    assert!(
        notes.contains("[TRANSFER] Baudrate was moved from advanced.baudrate to serial.baudrate.")
    );
    assert!(notes.contains("[REMOVAL] RTSCTS was moved from advanced.rtscts to serial.rtscts."));
    assert!(notes.contains("[TRANSFER] ban was renamed to passlist."));
}

#[test]
fn v1_to_v3() {
    let yaml = "homeassistant: false\nfrontend: true\navailability: {active: {timeout: 15}}\n\
                permit_join: true\nadvanced: {log_level: warn}\nexperimental: {transmit_power: 12}\n";
    let (got, _) = migrated("v1-v3", &format!("{BASE}{yaml}"), 3);
    assert_eq!(
        got,
        json!({"mqtt": {"server": "mqtt://localhost"}, "homeassistant": {"enabled": false},
               "frontend": {"enabled": true},
               "availability": {"enabled": true, "active": {"timeout": 15}},
               "advanced": {"log_level": "warning", "transmit_power": 12}, "version": 3})
    );
}

#[test]
fn v2_to_v3_sections_are_objects() {
    let yaml = format!(
        "version: 2\n{BASE}homeassistant: false\nfrontend: true\navailability: {{active: {{timeout: 15}}}}\n"
    );
    let (got, notes) = migrated("v2-v3", &yaml, 3);
    assert_eq!(got["homeassistant"], json!({"enabled": false}));
    assert_eq!(got["frontend"], json!({"enabled": true}));
    assert_eq!(
        got["availability"],
        json!({"enabled": true, "active": {"timeout": 15}})
    );
    assert_eq!(got["version"], 3);
    for section in ["homeassistant", "frontend", "availability"] {
        assert!(notes.contains(&format!(
            "[SPECIAL] Property '{section}' is now always an object."
        )));
    }
    // a section that isn't there isn't added
    let (got, notes) = migrated(
        "v2-v3-unset",
        &format!("version: 2\n{BASE}homeassistant: false\n"),
        3,
    );
    assert_eq!(got.get("frontend"), None);
    assert_eq!(got.get("availability"), None);
    assert!(!notes.contains("Property 'frontend'"));
    // `enabled: false` stays, in its place
    let (got, _) = migrated(
        "v2-v3-off",
        &format!("version: 2\n{BASE}frontend: {{port: 1, enabled: false}}\n"),
        3,
    );
    assert_eq!(got["frontend"], json!({"enabled": false, "port": 1}));
}

#[test]
fn v3_to_v4_saves_icons_as_files() {
    let yaml = format!(
        "version: 3\n{BASE}devices:\n  \
         '0x123127fffe8d96bc': {{friendly_name: '0x847127fffe8d96bc', icon: device_icons/08a9016bbc0657cf5f581ae9c19c31a5.png}}\n  \
         '0x223127fffe8d96bc': {{friendly_name: '0x223127fffe8d96bc', icon: 'data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAJ'}}\n  \
         '0x323127fffe8d96bc': {{friendly_name: '0x323127fffe8d96bc'}}\n"
    );
    let (got, notes) = migrated("v3-v4", &yaml, 4);
    assert_eq!(
        got["devices"],
        json!({
            "0x123127fffe8d96bc": {"friendly_name": "0x847127fffe8d96bc",
                                   "icon": "device_icons/08a9016bbc0657cf5f581ae9c19c31a5.png"},
            "0x223127fffe8d96bc": {"friendly_name": "0x223127fffe8d96bc",
                                   "icon": "device_icons/effcad234beeb56ea7c457cf2d36d10b.png"},
            "0x323127fffe8d96bc": {"friendly_name": "0x323127fffe8d96bc"},
        })
    );
    let dir = std::env::temp_dir().join(format!("z2m-rs-migration-v3-v4-{}", std::process::id()));
    assert!(
        dir.join("device_icons/effcad234beeb56ea7c457cf2d36d10b.png")
            .exists()
    );
    assert!(notes.contains("[SPECIAL] Device icons are now saved as images."));
}

#[test]
fn v4_to_v5_resets_the_ota_states() {
    let dir = data_dir("v4-v5", &format!("version: 4\n{BASE}"));
    let state = json!({
        "0x000b57fffec6a5b2": {"state": "ON", "brightness": 50, "color_temp": 370, "linkquality": 99},
        "0x0017880104e45517": {"brightness": 255, "update": {"state": "idle"}},
        "1": {"state": "ON", "update": {"state": "available", "installed_version": 1, "latest_version": 2}},
    });
    std::fs::write(dir.join("state.json"), state.to_string()).unwrap();
    let v2 = json!({"0x0017880104e45517": {
        "brightness": {"value": 255, "timestamp": 1},
        "update": {"value": {"state": "idle"}, "timestamp": 1},
    }});
    std::fs::write(dir.join("state-v2.json"), v2.to_string()).unwrap();
    let result = migrate(&dir.join("configuration.yaml"), 5).unwrap();
    assert!(result.errors.is_empty());
    assert_eq!(settings(&dir)["version"], 5);
    let read = |name| -> Json {
        serde_json::from_str(&std::fs::read_to_string(dir.join(name)).unwrap()).unwrap()
    };
    assert_eq!(
        read("state.json"),
        json!({
            "0x000b57fffec6a5b2": {"state": "ON", "brightness": 50, "color_temp": 370, "linkquality": 99},
            "0x0017880104e45517": {"brightness": 255},
            "1": {"state": "ON"},
        })
    );
    assert_eq!(
        read("state-v2.json"),
        json!({"0x0017880104e45517": {"brightness": {"value": 255, "timestamp": 1}}})
    );
    assert!(
        notes(&dir, 5).contains("[SPECIAL] Reset all cached OTA states due to internal changes.")
    );
}

/// zigbee2mqtt "handles errors gracefully"
#[test]
fn v4_to_v5_goes_on_without_a_readable_state() {
    let dir = data_dir("v4-v5-error", &format!("version: 4\n{BASE}"));
    std::fs::write(dir.join("state.json"), "notjson").unwrap();
    let result = migrate(&dir.join("configuration.yaml"), 5).unwrap();
    assert_eq!(settings(&dir)["version"], 5);
    assert_eq!(result.errors.len(), 1);
    assert!(
        result.errors[0].starts_with("Failed to write state to '"),
        "{:?}",
        result.errors
    );
}

/// A 1.x file is brought to the current version, one step and backup at a time.
#[test]
fn v1_to_the_current_version() {
    let yaml = format!("{BASE}frontend:\n  port: 8081\nadvanced:\n  baudrate: 115200\n");
    let dir = data_dir("v1-v5", &yaml);
    let result = migrate_if_necessary(&dir.join("configuration.yaml")).unwrap();
    let got = settings(&dir);
    assert_eq!(got["version"], 5);
    assert_eq!(got["frontend"], json!({"enabled": true, "port": 8081}));
    assert_eq!(got["serial"], json!({"baudrate": 115200}));
    for n in 1..=4 {
        let backup = std::fs::read_to_string(dir.join(format!("configuration_backup_v{n}.yaml")));
        assert_eq!(backup.unwrap(), yaml, "the file as it was, v{n}");
    }
    let logs: Vec<_> = (result.notes.iter())
        .map(|p| p.file_name().unwrap().to_string_lossy().into_owned())
        .collect();
    assert_eq!(
        logs,
        [
            "migration-1-to-2.log",
            "migration-2-to-3.log",
            "migration-3-to-4.log",
            "migration-4-to-5.log"
        ]
    );
    // the migrated file is read like any other
    let config = crate::config::Config::load(&dir.join("configuration.yaml")).unwrap();
    assert!(config.settings().frontend.enabled);
}
