//! The steps of zigbee2mqtt's settings migration (`migrateToTwo` .. `migrateToFive`), with its
//! notes word for word.

use std::path::Path;

use serde_json::Value as Json;
use serde_yaml::{Mapping, Value};

use model::util::FileWrite;
use protocol::js;

use super::rules::{Addition, Change, Handler, NoteIfWas, Removal, Step, Transfer};
use super::{KeyPath, get, set};
use crate::config::ConfigResult;
use crate::device_icon;

fn path(keys: &[&str]) -> KeyPath {
    keys.iter().map(|k| (*k).to_owned()).collect()
}

fn version_change(version: u8) -> Change {
    Change {
        path: path(&["version"]),
        note: format!("Migrated settings to version {version}"),
        previous: None,
        value: Value::from(version),
    }
}

/// The step from `version` to the next one, for the document `raw`.
pub(super) fn step(version: u8, raw: &Value) -> Step {
    match version {
        1 => to_two(raw),
        2 => to_three(),
        3 => to_four(),
        _ => to_five(),
    }
}

const HA_LEGACY_TRIGGERS: &str = "Action and click sensors have been removed (homeassistant.legacy_triggers setting). This means all sensor.*_action and sensor.*_click entities are removed. Use the MQTT device trigger instead.";
const HA_LEGACY_ENTITY_ATTRIBUTES: &str = "Entity attributes (homeassistant.legacy_entity_attributes setting) has been removed. This means that entities discovered by Zigbee2MQTT will no longer have entity attributes (Home Assistant entity attributes are accessed via e.g. states.binary_sensor.my_sensor.attributes).";
const OTA_IKEA_TEST_URL: &str =
    "Due to the OTA rework, the ota.ikea_ota_use_test_url option has been removed.";
const RETRIEVE_STATE: &str = "Retrieve state option ((devices|groups).xyz.retrieve_state setting)";

/// zigbee2mqtt `migrateToTwo`.
fn to_two(raw: &Value) -> Step {
    let transfer = |from: &[&str], to: &[&str], note| Transfer {
        path: path(from),
        new_path: path(to),
        note,
    };
    let transfers = vec![
        transfer(
            &["advanced", "homeassistant_discovery_topic"],
            &["homeassistant", "discovery_topic"],
            "HA discovery_topic was moved from advanced.homeassistant_discovery_topic to homeassistant.discovery_topic.",
        ),
        transfer(
            &["advanced", "homeassistant_status_topic"],
            &["homeassistant", "status_topic"],
            "HA status_topic was moved from advanced.homeassistant_status_topic to homeassistant.status_topic.",
        ),
        transfer(
            &["advanced", "baudrate"],
            &["serial", "baudrate"],
            "Baudrate was moved from advanced.baudrate to serial.baudrate.",
        ),
        transfer(
            &["advanced", "rtscts"],
            &["serial", "rtscts"],
            "RTSCTS was moved from advanced.rtscts to serial.rtscts.",
        ),
        transfer(
            &["experimental", "transmit_power"],
            &["advanced", "transmit_power"],
            "Transmit power was moved from experimental.transmit_power to advanced.transmit_power.",
        ),
        transfer(
            &["experimental", "output"],
            &["advanced", "output"],
            "Output was moved from experimental.output to advanced.output.",
        ),
        transfer(&["ban"], &["blocklist"], "ban was renamed to passlist."),
        transfer(
            &["whitelist"],
            &["passlist"],
            "whitelist was renamed to passlist.",
        ),
    ];
    let changes = vec![Change {
        path: path(&["advanced", "log_level"]),
        note: "Log level 'warn' has been renamed to 'warning'.".into(),
        previous: Some(Value::from("warn")),
        value: Value::from("warning"),
    }];
    let additions = vec![Addition {
        path: path(&["version"]),
        note: "Migrated settings to version 2".into(),
        value: Value::from(2),
    }];
    Step {
        transfers,
        changes,
        additions,
        removals: removals_to_two(raw),
        specials: vec![],
    }
}

fn removals_to_two(raw: &Value) -> Vec<Removal> {
    use NoteIfWas::{Defined, NonEmptyArray, True};
    let removal = |keys: &[&str], note, note_if| Removal {
        path: path(keys),
        note,
        note_if,
    };
    let mut removals = vec![
        removal(
            &["homeassistant", "legacy_triggers"],
            HA_LEGACY_TRIGGERS,
            True,
        ),
        removal(
            &["homeassistant", "legacy_entity_attributes"],
            HA_LEGACY_ENTITY_ATTRIBUTES,
            True,
        ),
        removal(
            &["advanced", "homeassistant_legacy_triggers"],
            HA_LEGACY_TRIGGERS,
            True,
        ),
        removal(
            &["advanced", "homeassistant_legacy_entity_attributes"],
            HA_LEGACY_ENTITY_ATTRIBUTES,
            True,
        ),
        removal(
            &["permit_join"],
            "The permit_join setting has been removed, use the frontend or MQTT to permit joining.",
            True,
        ),
        removal(&["ota", "ikea_ota_use_test_url"], OTA_IKEA_TEST_URL, True),
        removal(
            &["advanced", "ikea_ota_use_test_url"],
            OTA_IKEA_TEST_URL,
            True,
        ),
        removal(
            &["advanced", "legacy_api"],
            "The MQTT legacy API has been removed (advanced.legacy_api setting). See link below for affected topics.",
            True,
        ),
        removal(
            &["advanced", "legacy_availability_payload"],
            "Due to the removal of advanced.legacy_availability_payload, zigbee2mqtt/bridge/state will now always be a JSON object ({\"state\":\"online\"} or {\"state\":\"offline\"})",
            True,
        ),
        removal(
            &["advanced", "soft_reset_timeout"],
            "Removed deprecated: Soft reset feature (advanced.soft_reset_timeout setting)",
            Defined,
        ),
        removal(
            &["advanced", "report"],
            "Removed deprecated: Report feature (advanced.report setting)",
            True,
        ),
        removal(
            &["advanced", "availability_timeout"],
            "Removed deprecated: advanced.availability_timeout availability settings",
            Defined,
        ),
        removal(
            &["advanced", "availability_blocklist"],
            "Removed deprecated: advanced.availability_blocklist availability settings",
            NonEmptyArray,
        ),
        removal(
            &["advanced", "availability_passlist"],
            "Removed deprecated: advanced.availability_passlist availability settings",
            NonEmptyArray,
        ),
        removal(
            &["advanced", "availability_blacklist"],
            "Removed deprecated: advanced.availability_blacklist availability settings",
            NonEmptyArray,
        ),
        removal(
            &["advanced", "availability_whitelist"],
            "Removed deprecated: advanced.availability_whitelist availability settings",
            NonEmptyArray,
        ),
        removal(
            &["device_options", "legacy"],
            "Removed everything that was enabled through device_options.legacy. See link below for affected devices.",
            True,
        ),
        removal(
            &["experimental"],
            "The entire experimental section was removed.",
            Defined,
        ),
        removal(
            &["external_converters"],
            "External converters are now automatically loaded from the 'data/external_converters' directory without requiring settings to be set. Make sure your external converters are still needed (might be supported out-of-the-box now), and if so, move them to that directory.",
            NonEmptyArray,
        ),
    ];
    let keys = |section: &str| -> Vec<String> {
        (raw.get(section).and_then(Value::as_mapping).into_iter())
            .flat_map(Mapping::keys)
            .filter_map(super::key_name)
            .collect()
    };
    for key in keys("devices") {
        removals.push(Removal {
            path: vec!["devices".into(), key, "retrieve_state".into()],
            note: RETRIEVE_STATE,
            note_if: True,
        });
    }
    for key in keys("groups") {
        let entry = |last: &str| vec!["groups".into(), key.clone(), last.to_owned()];
        removals.push(Removal {
            path: entry("retrieve_state"),
            note: RETRIEVE_STATE,
            note_if: True,
        });
        removals.push(Removal {
            path: entry("devices"),
            note: "Removed configuring group members through configuration.yaml (groups.xyz.devices setting). This will not impact current group members; however, you will no longer be able to add or remove devices from a group through the configuration.yaml.",
            note_if: Defined,
        });
    }
    removals
}

/// zigbee2mqtt `migrateToThree`: `homeassistant`, `frontend` and `availability` are always
/// objects.
fn to_three() -> Step {
    let special = |section: &str, handler: Handler| {
        (
            format!("Property '{section}' is now always an object."),
            handler,
        )
    };
    Step {
        changes: vec![version_change(3)],
        specials: vec![
            special("homeassistant", |raw, _, _| {
                Ok(to_object(raw, "homeassistant"))
            }),
            special("frontend", |raw, _, _| Ok(to_object(raw, "frontend"))),
            special("availability", |raw, _, _| {
                Ok(to_object(raw, "availability"))
            }),
        ],
        ..Step::default()
    }
}

/// zigbee2mqtt `changeToObject`: `true` / `false` becomes `{enabled: ..}`, anything else
/// `{enabled: true, ..value}`. Whether the section was there.
fn to_object(raw: &mut Value, section: &str) -> bool {
    let key = path(&[section]);
    let Some(previous) = get(raw, &key).cloned() else {
        return false;
    };
    let mut object = Mapping::new();
    match previous {
        Value::Bool(enabled) => {
            object.insert("enabled".into(), Value::Bool(enabled));
        }
        previous => {
            object.insert("enabled".into(), Value::Bool(true));
            for (k, v) in previous.as_mapping().into_iter().flatten() {
                object.insert(k.clone(), v.clone());
            }
        }
    }
    set(raw, &key, Value::Mapping(object), false)
}

/// zigbee2mqtt `migrateToFour`: device icons given as base64 are saved as image files.
fn to_four() -> Step {
    Step {
        changes: vec![version_change(4)],
        specials: vec![("Device icons are now saved as images.".into(), save_icons)],
        ..Step::default()
    }
}

/// zigbee2mqtt `saveBase64DeviceIconsAsImage`.
fn save_icons(raw: &mut Value, data_dir: &Path, _: &mut Vec<String>) -> ConfigResult<bool> {
    let Some(devices) = raw.get_mut("devices").and_then(Value::as_mapping_mut) else {
        return Ok(false);
    };
    let mut changed = false;
    for device in devices.values_mut() {
        let Some(icon) = device.get("icon").and_then(Value::as_str) else {
            continue;
        };
        let Some(base64) = device_icon::match_base64(icon) else {
            continue;
        };
        let saved = device_icon::save_now(data_dir, &base64).map_err(anyhow::Error::from)?;
        if let Some(entry) = device.as_mapping_mut() {
            entry.insert("icon".into(), Value::String(saved));
            changed = true;
        }
    }
    Ok(changed)
}

/// zigbee2mqtt `migrateToFive`: the cached OTA states are reset.
fn to_five() -> Step {
    Step {
        changes: vec![version_change(5)],
        specials: vec![(
            "Reset all cached OTA states due to internal changes.".into(),
            reset_ota_states,
        )],
        ..Step::default()
    }
}

/// zigbee2mqtt `resetOtaStates`: the `update` of each entry of `state.json` is removed; the
/// same is done to zigbee2mqtt-rs's `state-v2.json`. Whether a file was rewritten; a file that
/// can't be read or written is an error that doesn't stop the migration.
fn reset_ota_states(
    _: &mut Value,
    data_dir: &Path,
    errors: &mut Vec<String>,
) -> ConfigResult<bool> {
    let mut changed = false;
    for (name, pretty) in [("state.json", false), ("state-v2.json", true)] {
        let file = data_dir.join(name);
        if !file.exists() {
            continue;
        }
        match without_updates(&file, pretty) {
            Ok(()) => changed = true,
            Err(e) => errors.push(format!(
                "Failed to write state to '{}' ({e:#})",
                file.display()
            )),
        }
    }
    Ok(changed)
}

fn without_updates(file: &Path, pretty: bool) -> anyhow::Result<()> {
    let mut state: Json = serde_json::from_str(&std::fs::read_to_string(file)?)?;
    for entry in state
        .as_object_mut()
        .into_iter()
        .flat_map(|m| m.values_mut())
    {
        let Some(entry) = entry.as_object_mut() else {
            continue;
        };
        // zigbee2mqtt: `if (entry.update) delete entry.update` (`state-v2.json` keeps a
        // `{value, timestamp}` per property)
        let update = entry.get("update");
        let update = if pretty {
            update.and_then(|u| u.get("value"))
        } else {
            update
        };
        if update.is_some_and(js::truthy) {
            entry.remove("update");
        }
    }
    let text = if pretty {
        serde_json::to_string_pretty(&state)?
    } else {
        serde_json::to_string(&state)?
    };
    FileWrite::new(file.to_path_buf(), text).write()?;
    Ok(())
}
