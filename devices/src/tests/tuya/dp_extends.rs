//! `tuya.modernExtend.dpBinary` / `dpNumeric` / `dpEnumLookup` / `dpLight` and
//! `tuya.combineActions` (lib/tuya.ts `getHandlersForDP`), through the ported definitions.

use serde_json::json;

use super::*;

fn bool_dp(dp: u8, value: bool) -> Json {
    json!({"dp": dp, "datatype": 1, "data": [u8::from(value)]})
}

fn enum_dp(dp: u8, value: u8) -> Json {
    json!({"dp": dp, "datatype": 4, "data": [value]})
}

/// `sendDataPoint*` with sequence 1 (uint16, little endian on the wire), as `getHandlersForDP`
/// sends (`useGlobalSequence` unset).
fn assert_seq_1(actions: &[Action]) {
    for a in actions {
        let (_, _, payload) = command_of(a);
        assert_eq!(&payload[..2], &[1, 0], "sequence");
    }
}

/// TS0601_garage_door_opener: `dpBinary` (`from`: `valueOn[0]` when the value is `valueOn[1]`,
/// else `valueOff[0]`), `dpNumeric`, a read-only `dpEnumLookup`.
#[test]
fn garage_door_opener_datapoints() {
    let reg = registry();
    let dev = tuya_device("TS0601", "_TZE200_nklqjk62");
    let def = def_of(&reg, &dev, "TS0601_garage_door_opener");
    let report = |dps| convert(&reg, &def, &dev, report(dps));
    // garage_door_contact: valueOn [true, false], valueOff [false, true]
    assert_eq!(
        report(json!([
            bool_dp(1, true),
            bool_dp(3, false),
            value_dp(2, 300),
            enum_dp(12, 1)
        ])),
        json!({"trigger": true, "garage_door_contact": true, "countdown": 300, "status": "Run Time Alarm"})
    );
    assert_eq!(
        report(json!([bool_dp(3, true)])),
        json!({"garage_door_contact": false})
    );

    let r = set_with(
        &reg,
        &def,
        &dev,
        json!({}),
        json!({"trigger": true}),
        "trigger",
    )
    .unwrap();
    assert_seq_1(&r.actions);
    assert_eq!(frames(&r.actions), [vec![1, 1, 0, 1, 1]]);
    assert_eq!(r.state, data(json!({"trigger": true})));
    let r = set_with(
        &reg,
        &def,
        &dev,
        json!({}),
        json!({"countdown": 60}),
        "countdown",
    )
    .unwrap();
    assert_eq!(frames(&r.actions), [vec![2, 2, 0, 4, 0, 0, 0, 60]]);
    assert_eq!(r.state, data(json!({"countdown": 60})));
    // read only: no toZigbee
    assert!(reg.find_converter(&def, "status").is_none());
    assert!(reg.find_converter(&def, "garage_door_contact").is_none());
}

/// TS0601_dimmer_2: `dpLight` per endpoint (`brightness_l1`, `scale(0, 254, 0, 1000)` through
/// `mapNumberRange`), `dpNumeric` with an endpoint, `dpEnumLookup` without one.
#[test]
fn dimmer_2_datapoints_per_endpoint() {
    let reg = registry();
    let dev = with_endpoints(tuya_device("TS0601", "_TZE200_fjjbhx9d"), &[(1, &[], &[])]);
    let def = def_of(&reg, &dev, "TS0601_dimmer_2");
    assert_eq!(
        convert(
            &reg,
            &def,
            &dev,
            report(json!([
                bool_dp(1, true),
                value_dp(2, 500),
                value_dp(12, 30),
                enum_dp(14, 2)
            ]))
        ),
        json!({"state_l1": "ON", "brightness_l1": 127, "countdown_l2": 30, "power_on_behavior": "previous"})
    );

    let (actions, state) =
        set_routed(&reg, &def, &dev, Some("l2"), "brightness", json!(254)).unwrap();
    assert_seq_1(&actions);
    assert_eq!(frames(&actions), [vec![8, 2, 0, 4, 0, 0, 3, 232]]);
    assert_eq!(state, data(json!({"brightness_l2": 254})));
    let (actions, _) = set_routed(&reg, &def, &dev, Some("l1"), "state", json!("OFF")).unwrap();
    assert_eq!(frames(&actions), [vec![1, 1, 0, 1, 0]]);
    let (actions, state) =
        set_routed(&reg, &def, &dev, None, "power_on_behavior", json!("on")).unwrap();
    assert_eq!(frames(&actions), [vec![14, 4, 0, 1, 1]]);
    assert_eq!(state, data(json!({"power_on_behavior": "on"})));
    let err = set_routed(&reg, &def, &dev, None, "power_on_behavior", json!("x")).unwrap_err();
    assert!(
        err.to_string()
            .contains("Key 'x' not found in: [off, on, previous]"),
        "{err}"
    );
}

/// `skip: tuya.skip.stateOnAndBrightnessPresent`: the state isn't sent along with a brightness
/// when the endpoint's state (`state_l1`) already is the requested one.
#[test]
fn dimmer_2_state_skipped_with_brightness() {
    let reg = registry();
    let dev = with_endpoints(tuya_device("TS0601", "_TZE200_fjjbhx9d"), &[(1, &[], &[])]);
    let def = def_of(&reg, &dev, "TS0601_dimmer_2");
    let message = data(json!({"state": "ON", "brightness": 100}));
    let set = |state: Json| {
        let state = data(state);
        set_routed_with(&reg, &def, &dev, Some("l1"), &state, &message, "state")
            .unwrap()
            .0
    };
    let r = set(json!({"state_l1": "ON"}));
    assert!(r.actions.is_empty());
    assert!(r.state.is_empty());
    let r = set(json!({"state_l1": "OFF"}));
    assert_eq!(frames(&r.actions), [vec![1, 1, 0, 1, 1]]);
}

/// `combineActions`: one `action` expose of all the actions; each datapoint publishes its own.
#[test]
fn combine_actions_merges_the_action_exposes() {
    let reg = registry();
    let dev = device("ZG-101Z");
    let def = def_of(&reg, &dev, "ZG-101Z");
    let exposes = serde_json::to_value(def.exposes_for(Some(&dev))).unwrap();
    let action = exposes
        .as_array()
        .unwrap()
        .iter()
        .find(|e| e["name"] == "action")
        .expect("action expose");
    assert_eq!(action["values"], json!(["sos", "emergency"]));
    assert_eq!(
        convert(&reg, &def, &dev, report(json!([value_dp(29, 0)]))),
        json!({"action": "emergency"})
    );
}

/// TYZGTH1CH-D1RF `dpTHZBSettings` (a MUMUBIZ base module): datapoint 0x77, 13 bytes as hex
/// text; writing turns manual mode off first (0x65, `sendData`).
#[test]
fn tyzgth1ch_d1rf_auto_settings() {
    let reg = registry();
    let dev = tuya_device("TS000F", "_TZ3218_7fiyo3kv");
    let def = def_of(&reg, &dev, "TYZGTH1CH-D1RF");
    // enabled (0x80, uint16 LE), 25.0 °C (int32 LE) ON, 1, 15.0 °C OFF
    let hex = "8000fa000000010196000000 00".replace(' ', "");
    let dp = json!([{"dp": 0x77, "datatype": 3, "data": hex.as_bytes()}]);
    let settings = json!({
        "enabled": true,
        "temp_greater_value": 25,
        "temp_greater_then": "ON",
        "temp_lower_value": 15,
        "temp_lower_then": "OFF",
    });
    assert_eq!(
        convert(&reg, &def, &dev, report(dp)),
        json!({ "auto_settings": settings })
    );

    let message = json!({ "auto_settings": settings });
    let r = set_with(&reg, &def, &dev, json!({}), message, "auto_settings").unwrap();
    let sent: Vec<_> = r.actions.iter().map(command_of).collect();
    let (cluster, id, payload) = sent[0];
    assert_eq!((cluster, id), ("manuSpecificTuya", 0x04), "sendData");
    assert_eq!(payload, &[1, 0, 0x65, 4, 0, 1, 0][..]);
    let (_, id, payload) = sent[1];
    assert_eq!(id, 0x04);
    assert_eq!(&payload[..6], &[1, 0, 0x77, 3, 0, 26][..]);
    assert_eq!(&payload[6..], hex.as_bytes());
    assert_eq!(r.state, data(json!({ "auto_settings": settings })));
}

/// ERS-10TZBVK-AA: a raw lightingColorCtrl `stopMove` (command 71) without parameters is
/// `hue_stop` (its local converter); other raw frames publish nothing.
#[test]
fn ers_10tzbvk_aa_hue_stop() {
    let reg = registry();
    let dev = tuya_device("TS004F", "_TZ3000_4fjiwweb");
    let def = def_of(&reg, &dev, "ERS-10TZBVK-AA");
    assert_eq!(
        convert(
            &reg,
            &def,
            &dev,
            raw_msg("lightingColorCtrl", &[0x01, 0x10, 71])
        ),
        json!({"action": "hue_stop"})
    );
    assert_eq!(
        convert(
            &reg,
            &def,
            &dev,
            raw_msg("lightingColorCtrl", &[0x01, 0x11, 1])
        ),
        json!({})
    );
}
