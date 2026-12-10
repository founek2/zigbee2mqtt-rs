//! Expected values from zigbee-herdsman's `Zcl.Frame.create` / `Zcl.Frame.fromBuffer` and
//! `Zcl.Utils.getCluster` with the same custom clusters.

use serde_json::json;

use super::*;
use crate::zcl::{CustomCluster, buffalo, dt};

/// `tuya.clusters.addTuyaGenOnOffCluster()` (its commands): extends herdsman's genOnOff.
fn tuya_gen_on_off() -> CustomCluster {
    CustomCluster::new(0x0006, "genOnOff", &[], None).with_commands(
        json!({
            "tuyaAction2": {"name": "tuyaAction2", "ID": 0xfc,
                            "parameters": [{"name": "value", "type": 32, "max": 255}]},
            "tuyaAction": {"name": "tuyaAction", "ID": 0xfd, "parameters": [
                {"name": "value", "type": 32, "max": 255}, {"name": "data", "type": 1008}]},
        }),
        json!({}),
    )
}

#[test]
fn a_cluster_named_like_herdsmans_extends_it() {
    let custom = [tuya_gen_on_off()];
    let clusters = Clusters::new(&custom);
    // herdsman: 1101fc03 (header 1101 + command 0xfc + value)
    assert_eq!(
        clusters
            .encode_command("genOnOff", &json!("tuyaAction2"), &json!({"value": 3}))
            .unwrap(),
        (6, 0xfc, vec![3])
    );
    // herdsman's own commands are still there: 110102
    assert_eq!(
        clusters
            .encode_command("genOnOff", &json!("toggle"), &json!({}))
            .unwrap(),
        (6, 0x02, vec![])
    );
    // 1101fd010203: tuyaAction {"value": 1, "data": [2, 3]}
    let (name, data) = clusters
        .decode_command(6, None, false, 0xfd, &[1, 2, 3])
        .unwrap();
    assert_eq!(
        (name, Json::Object(data)),
        ("tuyaAction", json!({"value": 1, "data": [2, 3]}))
    );
    // without the custom cluster herdsman can't parse it
    assert!(decode_command_of_table(0xfd).is_none());
}

fn decode_command_of_table(command: u8) -> Option<(&'static str, Map<String, Json>)> {
    crate::zcl::decode_command(6, false, command, &[1, 2, 3])
}

#[test]
fn a_cluster_with_another_name_replaces_the_one_with_its_id() {
    let custom = [
        CustomCluster::new(0x0006, "myOnOff", &[], None).with_commands(
            json!({"press": {"name": "press", "ID": 2, "parameters": [
            {"name": "button", "type": 33}]}}),
            json!({}),
        ),
    ];
    let clusters = Clusters::new(&custom);
    // herdsman: 110102e803 is myOnOff press {"button": 1000}
    let (name, data) = clusters
        .decode_command(6, None, false, 2, &[0xe8, 0x03])
        .unwrap();
    assert_eq!(
        (name, Json::Object(data)),
        ("press", json!({"button": 1000}))
    );
    assert_eq!(clusters.cluster_name(6), "myOnOff");
    // herdsman's genOnOff commands are gone
    let err = clusters
        .encode_command("6", &json!("toggle"), &json!({}))
        .unwrap_err();
    assert_eq!(err.to_string(), "Status 'UNSUP_COMMAND' myOnOff:toggle");
}

#[test]
fn the_frames_manufacturer_picks_among_clusters_sharing_an_id() {
    let cluster = |name: &str, code: u16, command: &str| {
        CustomCluster::new(0xfc00, name, &[], None)
            .manufacturer(code)
            .with_commands(
                json!({command: {"name": command, "ID": 1, "parameters": []}}),
                json!({}),
            )
    };
    let custom = [cluster("a", 0x1234, "x"), cluster("b", 0x5678, "y")];
    let clusters = Clusters::new(&custom);
    // herdsman `getCluster(0xfc00, undefined, ..)` is a, `getCluster(0xfc00, 0x5678, ..)` b
    let name = |code| clusters.commands_by_id(0xfc00, code).unwrap().name;
    assert_eq!((name(None), name(Some(0x5678))), ("a", "b"));
    let decoded = |code| {
        clusters
            .decode_command(0xfc00, code, false, 1, &[])
            .unwrap()
            .0
    };
    assert_eq!((decoded(None), decoded(Some(0x5678))), ("x", "y"));
}

/// A command with a `response`, and its response command (Zosung-like).
#[test]
fn commands_with_a_response_and_responses() {
    let custom = [
        CustomCluster::new(0xed00, "zosung", &[], None).with_commands(
            json!({"start": {"name": "start", "ID": 0, "response": 1,
                         "parameters": [{"name": "seq", "type": 33}]}}),
            json!({"ack": {"name": "ack", "ID": 1, "parameters": [
            {"name": "seq", "type": 33}, {"name": "status", "type": 32}]}}),
        ),
    ];
    let clusters = Clusters::new(&custom);
    // herdsman: 0105000201
    assert_eq!(
        clusters
            .encode_command("zosung", &json!("start"), &json!({"seq": 0x0102}))
            .unwrap(),
        (0xed00, 0, vec![0x02, 0x01])
    );
    assert!(clusters.has_response(0xed00, None, 0));
    assert!(!Clusters::default().has_response(0xed00, None, 0));
    // herdsman: 190501020100 is ack {"seq": 258, "status": 0}
    let (name, data) = clusters
        .decode_command(0xed00, None, true, 1, &[0x02, 0x01, 0x00])
        .unwrap();
    assert_eq!(
        (name, Json::Object(data)),
        ("ack", json!({"seq": 258, "status": 0}))
    );
    let err = clusters
        .encode_command("zosung", &json!("stop"), &json!({}))
        .unwrap_err();
    assert_eq!(err.to_string(), "Status 'UNSUP_COMMAND' zosung:stop");
}

#[test]
fn built_commands_serialize_in_herdsmans_shape() {
    let command = Command::new(0xfd, "tuyaAction")
        .param("value", u16::from(dt::UINT8))
        .max(255.0)
        .param("data", buffalo::BUFFER);
    assert_eq!(
        serde_json::to_value(&command).unwrap(),
        json!({"ID": 253, "name": "tuyaAction", "parameters": [
            {"name": "value", "type": 32, "max": 255.0}, {"name": "data", "type": 1008}]})
    );
    assert_eq!(command, tuya_gen_on_off().commands[1]);
}
