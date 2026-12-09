//! herdsman-converters' generic converters (scenes, `read`, `write`, `command`, `zclcommand`,
//! `reset`), ahead of every definition's own.

use serde_json::json;

use super::*;
use crate::devices::{Action, ZclAction};

fn set(key: &str, value: Json) -> anyhow::Result<Vec<Action>> {
    // a Tuya TS0601: its datapoint converters must not consume the generic keys
    let reg = registry();
    let dev = tuya_device("TS0601", "_TZE284_0zaf1cr8");
    let def = reg.find_device(&dev).expect("TS0601");
    let message = json!({ key: value });
    set_with(&reg, &def, &dev, json!({}), message, key).map(|r| r.actions)
}

#[test]
fn generic_converters_come_first() {
    let reg = registry();
    let def = reg.find(Some("TS011F"), Some("_TZ3000_2iiimqs9")).unwrap();
    let keys: Vec<&str> = def.to_zigbee[..11]
        .iter()
        .map(|t| t.keys[0].as_str())
        .collect();
    assert_eq!(
        keys,
        [
            "scene_store",
            "scene_recall",
            "scene_add",
            "scene_remove",
            "scene_remove_all",
            "scene_rename",
            "read",
            "write",
            "command",
            "reset",
            "zclcommand"
        ]
    );
}

#[test]
fn read_and_write() {
    assert_eq!(
        set(
            "read",
            json!({"cluster": "genBasic", "attributes": ["modelId", 4], "state_property": "basic"})
        )
        .unwrap(),
        [Action::ReadResult {
            action: Box::new(ZclAction::read("genBasic", ["modelId", "4"])),
            state_property: Some("basic".into()),
        }]
    );
    assert_eq!(
        set(
            "write",
            json!({"cluster": 6, "payload": {"onTime": 10, "16387": {"value": 1, "type": 48}},
                   "options": {"manufacturerCode": 4107}})
        )
        .unwrap(),
        [ZclAction::write(
            "6",
            vec![
                ("onTime".into(), None, json!(10)),
                ("16387".into(), Some(48), json!(1)),
            ]
        )
        .manufacturer(4107)
        .into()]
    );
}

#[test]
fn commands_are_encoded_from_the_herdsman_table() {
    assert_eq!(
        set(
            "command",
            json!({"cluster": "genLevelCtrl", "command": "moveToLevel",
                   "payload": {"level": 100, "transtime": 5}})
        )
        .unwrap(),
        [ZclAction::command("genLevelCtrl", 0, vec![100, 5, 0]).into()]
    );
    assert_eq!(
        set(
            "command",
            json!({"cluster": "genOnOff", "command": "toggle"})
        )
        .unwrap(),
        [ZclAction::command("genOnOff", 2, vec![]).into()]
    );
    assert_eq!(
        set(
            "zclcommand",
            json!({"cluster": "genIdentify", "command": "identify", "payload": {"identifytime": 3},
                   "options": {"disableDefaultResponse": true}})
        )
        .unwrap(),
        [ZclAction::command("genIdentify", 0, vec![3, 0])
            .disable_response(true)
            .into()]
    );
    assert_eq!(
        set("reset", json!("")).unwrap(),
        [ZclAction::command("genBasic", 0, vec![]).into()]
    );
}

#[test]
fn errors_like_herdsman() {
    let err = |key, value| set(key, value).unwrap_err().to_string();
    assert_eq!(
        err("read", json!("genBasic")),
        r#"read is not a object, got string ("genBasic")"#
    );
    assert_eq!(
        err("command", json!({"cluster": "genNothing", "command": "on"})),
        "Status 'UNSUPPORTED_CLUSTER' genNothing"
    );
    assert_eq!(
        err(
            "command",
            json!({"cluster": "genOnOff", "command": "dance"})
        ),
        "Status 'UNSUP_COMMAND' genOnOff:dance"
    );
}

/// `tz.currentsummdelivered` / `tz.electrical_measurement_power` (getters only): read from
/// `determineEndpoint(entity, meta, cluster)`, the first endpoint with the input cluster.
#[test]
fn metering_getters_read_from_the_cluster_endpoint() {
    let reg = registry();
    let dev = with_endpoints(
        device("Smart plug Zigbee SE"),
        &[(1, &[0x0006], &[]), (2, &[0x0702, 0x0b04], &[])],
    );
    let def = def_of(&reg, &dev, "552-80698");
    let dev = Arc::new(dev);
    let meta = Meta::new(&def, &dev, reg.store(), &EMPTY, &EMPTY).for_set(&EMPTY);
    let get = |key: &str| reg.convert_get(&def, key, &meta).expect("get");
    assert_eq!(
        get("energy"),
        [Action::Zcl(
            ZclAction::read("seMetering", ["currentSummDelivered"]).endpoint(Some(2))
        )]
    );
    assert_eq!(
        get("power"),
        [Action::Zcl(
            ZclAction::read("haElectricalMeasurement", ["activePower"]).endpoint(Some(2))
        )]
    );
    // set is not supported
    assert!(set_with(&reg, &def, &dev, json!({}), json!({"energy": 1}), "energy").is_err());
}
