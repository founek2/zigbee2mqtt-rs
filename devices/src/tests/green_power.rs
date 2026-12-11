//! Green Power devices: the definition herdsman-converters generates for them
//! (`generateGreenPowerDefinition`, `genericGreenPower()`), matched by model and address.
//! Expected exposes from herdsman-converters 2.14.3's bundle (`generateDefinition` of a mock
//! `GreenPower_2` device).

use serde_json::{Value as Json, json};

use super::*;
use crate::generate::generate_source;

/// A source ID no vendor definition's fingerprint claims
const IEEE: protocol::types::Ieee = protocol::types::Ieee(0x0c0f_fee1);

fn green_power() -> DeviceRecord {
    DeviceRecord {
        device_type: DeviceType::GreenPower,
        ieee_addr: IEEE,
        nwk_addr: 0xfee1,
        ep_list: vec![242],
        interview_completed: true,
        interview_state: Some(model::database::InterviewState::Successful),
        ..device("GreenPower_2")
    }
}

/// A notification of the GPD command `command_id` with frame counter `counter`.
fn notification(command_id: u8, counter: u32, command_frame: Json) -> ZclMessage {
    ZclMessage {
        endpoint: 242,
        ..msg(
            "greenPower",
            "commandNotification",
            json!({"options": 0, "srcID": 0x0c0f_fee1, "frameCounter": counter,
                "commandID": command_id, "payloadSize": 0, "commandFrame": command_frame}),
        )
    }
}

#[test]
fn green_power_devices_get_the_generic_definition() {
    let reg = registry();
    let dev = green_power();
    let def = reg.find_or_generate(&dev).expect("generated");
    assert_eq!(def.model, "GreenPower_2");
    let payload = def.payload(Some(&dev));
    assert_eq!(
        payload["description"],
        "Automatically generated definition for Green Power"
    );
    let exposes: Vec<Json> = (payload["exposes"].as_array().unwrap().iter())
        .filter(|e| e["name"] != "linkquality")
        .cloned()
        .collect();
    let expected: Json = serde_json::from_str(r#"[{"name": "payload", "label": "Payload", "access": 1, "type": "list", "property": "payload", "description": "Payload of the command", "item_type": {"name": "payload", "label": "Payload", "access": 1, "type": "numeric", "description": "Byte"}}, {"name": "action", "label": "Action", "access": 1, "type": "enum", "property": "action", "description": "Triggered action (e.g. a button click)", "category": "diagnostic", "values": ["identify", "recall_scene0", "recall_scene1", "recall_scene2", "recall_scene3", "recall_scene4", "recall_scene5", "recall_scene6", "recall_scene7", "store_scene0", "store_scene1", "store_scene2", "store_scene3", "store_scene4", "store_scene5", "store_scene6", "store_scene7", "off", "on", "toggle", "release", "move_up", "move_down", "step_up", "step_down", "level_control_stop", "move_up_with_on_off", "move_down_with_on_off", "step_up_with_on_off", "step_down_with_on_off", "move_hue_stop", "move_hue_up", "move_hue_down", "step_hue_up", "step_huw_down", "move_saturation_stop", "move_saturation_up", "move_saturation_down", "step_saturation_up", "step_saturation_down", "move_color", "step_color", "lock_door", "unlock_door", "press11", "release11", "press12", "release12", "press22", "release22", "short_press11", "short_press12", "short_press22", "press_8bit_vector", "release_8bit_vector", "attribute_reporting", "manufacture_specific_attr_reporting", "multi_cluster_reporting", "manufacturer_specific_mcluster_reporting", "request_attributes", "read_attributes_response", "zcl_tunneling", "compact_attribute_reporting", "any_sensor_command_a0_a3", "commissioning", "decommissioning", "success", "channel_request", "application_description"]}]"#).unwrap();
    assert_eq!(Json::Array(exposes), expected);

    // the definition is this device's only (its address is in the fingerprint)
    let other = DeviceRecord {
        ieee_addr: protocol::types::Ieee(0x0c0f_fee2),
        ..green_power()
    };
    let source = generate_source(&dev);
    assert!(
        source.contains(r#"ieee_addr: "^0x000000000c0ffee1$""#),
        "{source}"
    );
    let dir = std::env::temp_dir().join("z2m-rs-generate-green-power");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("generated.rhai"), &source).unwrap();
    let loaded = Registry::load_dir(&dir).expect("the generated script loads");
    // scripts compile on first use
    assert!(loaded.find_device(&dev).is_some());
    assert!(loaded.find_device(&other).is_none());
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn commands_are_actions_once_per_frame_counter() {
    let reg = registry();
    let dev = green_power();
    let def = reg.find_or_generate(&dev).unwrap();
    let toggle = || notification(0x22, 10, json!({}));
    assert_eq!(
        convert(&reg, &def, &dev, toggle()),
        json!({"action": "toggle", "payload": []})
    );
    // proxies repeat a frame: the same frame counter of the same command is dropped
    assert_eq!(convert(&reg, &def, &dev, toggle()), json!({}));
    assert_eq!(
        convert(
            &reg,
            &def,
            &dev,
            notification(0x69, 10, json!({"raw": [171, 205]}))
        ),
        json!({"action": "press_8bit_vector", "payload": [171, 205]})
    );
    assert_eq!(
        convert(&reg, &def, &dev, notification(0x7f, 11, json!({}))),
        json!({"action": "unknown_127", "payload": []})
    );
    // the commissioning commands are the coordinator's
    assert_eq!(
        convert(&reg, &def, &dev, notification(0xe2, 12, json!({}))),
        json!({})
    );
}

#[test]
fn ieee_patterns_are_anchored_addresses_with_wildcards() {
    use crate::IeeePattern;
    use protocol::types::Ieee;
    // herdsman-converters' form (Philips Hue Tap fingerprints)
    let pattern = IeeePattern::try_from("^0x00000000005.....$".to_string()).unwrap();
    assert!(pattern.matches(Ieee(0x0000_0000_0051_2345)));
    assert!(!pattern.matches(Ieee(0x0000_0000_0061_2345)));
    assert!(!pattern.matches(Ieee(0x0000_0010_0051_2345)));
    for other in ["0x00000000005.....", "^0x0000.*$", "^0x0000[0-9]$", "^abc$"] {
        assert!(IeeePattern::try_from(other.to_string()).is_err(), "{other}");
    }
}
