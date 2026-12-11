//! Tuya buttons and sirens: `tuya.fz.operation_mode` / `tuya.tz.operation_mode`,
//! `tuya.fz.multi_action`, `tuya.fz.switch_scene`, `m.actionEnumLookup` with `parse`, the TS0216
//! siren converters and `fz.power_source`.

use serde_json::json;

use super::*;

fn tuya_action(cmd_type: &str, tsn: u8, data: Json) -> ZclMessage {
    cmd("genOnOff", cmd_type, 1, tsn, data)
}

/// `operation_mode`: genOnOff `tuyaOperationMode` (0 command, 1 event), written to endpoint 1.
#[test]
fn ts004f_operation_mode() {
    let reg = registry();
    let dev = tuya_device("TS004F", "_TZ3000_nuombroo");
    let def = def_of(&reg, &dev, "TS004F");
    assert_eq!(
        convert(
            &reg,
            &def,
            &dev,
            msg(
                "genOnOff",
                "attributeReport",
                json!({"tuyaOperationMode": 1})
            )
        ),
        json!({"operation_mode": "event"})
    );
    let r = set_with(
        &reg,
        &def,
        &dev,
        json!({}),
        json!({"operation_mode": "Command"}),
        "operation_mode",
    )
    .unwrap();
    let (cluster, (attr, _, value), _) = write_of(&r.actions[0]);
    assert_eq!(
        (cluster, attr.as_str(), value),
        ("genOnOff", "tuyaOperationMode", &json!(0))
    );
    // `value.toLowerCase()`
    assert_eq!(r.state, data(json!({"operation_mode": "command"})));
    let err = set_with(
        &reg,
        &def,
        &dev,
        json!({}),
        json!({"operation_mode": 1}),
        "operation_mode",
    )
    .unwrap_err();
    assert!(err.to_string().contains("not a string"), "{err}");
}

/// `multi_action`: `commandTuyaAction` single / double / hold, `commandTuyaAction2` rotation.
#[test]
fn zg_101zd_multi_action() {
    let reg = registry();
    let dev = tuya_device("TS004F", "_TZ3000_abrsvsou");
    let def = def_of(&reg, &dev, "ZG-101ZD");
    let action = |cmd_type, tsn, value: u8| {
        convert(
            &reg,
            &def,
            &dev,
            tuya_action(cmd_type, tsn, json!({"value": value, "data": []})),
        )
    };
    assert_eq!(
        action("commandTuyaAction", 1, 1),
        json!({"action": "double"})
    );
    assert_eq!(action("commandTuyaAction", 2, 2), json!({"action": "hold"}));
    assert_eq!(
        action("commandTuyaAction2", 3, 1),
        json!({"action": "rotate_left"})
    );
}

/// `switch_scene`: the scene number as `action_scene`.
#[test]
fn fb21_001_switch_scene() {
    let reg = registry();
    let dev = tuya_device("TS1001", "_TYZB01_hww2py6b");
    let def = def_of(&reg, &dev, "FB21-001");
    assert_eq!(
        convert(
            &reg,
            &def,
            &dev,
            tuya_action("commandTuyaAction", 1, json!({"value": 3, "data": []}))
        ),
        json!({"action": "switch_scene", "action_scene": 3})
    );
}

/// `actionEnumLookup` with `parse: (msg, attr) => msg.data[attr][1]`.
#[test]
fn f00xn00_04_1_action_lookup_parse() {
    let reg = registry();
    let dev = tuya_device("TS1002", "_TZ3000_etufnltx");
    let def = def_of(&reg, &dev, "F00XN00-04-1");
    assert_eq!(
        convert(
            &reg,
            &def,
            &dev,
            tuya_action("commandTuyaAction", 1, json!({"value": 0, "data": [0, 2]}))
        ),
        json!({"action": "scene_2"})
    );
}

/// `tuya.fz.ts0216_siren`: `maxDuration`, the volume from attribute 2
/// (`mapNumberRange(v, 100, 10, 0, 100)`), the alarm from 61440.
#[test]
fn ts0216_siren_from_zigbee() {
    let reg = registry();
    let dev = device("TS0216");
    let def = def_of(&reg, &dev, "TS0216");
    assert_eq!(
        convert(
            &reg,
            &def,
            &dev,
            msg(
                "ssIasWd",
                "attributeReport",
                json!({"maxDuration": 30, "2": 50, "61440": 1})
            )
        ),
        json!({"duration": 30, "volume": 56, "alarm": true})
    );
    // `_TYZB01_sbpc1zrb`: `mapNumberRange(v, 100, 33, 1, 100)`, 0 stays 0
    let dev = tuya_device("TS0216", "_TYZB01_sbpc1zrb");
    let def = def_of(&reg, &dev, "GKZ-SA141");
    assert_eq!(
        convert(
            &reg,
            &def,
            &dev,
            msg("ssIasWd", "attributeReport", json!({"2": 66}))
        ),
        json!({"volume": 51})
    );
    assert_eq!(
        convert(
            &reg,
            &def,
            &dev,
            msg("ssIasWd", "attributeReport", json!({"2": 0}))
        ),
        json!({"volume": 0})
    );
}

/// `tuya.tz.ts0216_alarm`: `startWarning` with info `(2 << 4) + (1 << 2)` or 0, strobe level 3;
/// `ts0216_volume` writes attribute 2 (uint8) as `mapNumberRange(v, 0, 100, 100, 10)`.
#[test]
fn ts0216_siren_to_zigbee() {
    let reg = registry();
    let dev = device("TS0216");
    let def = def_of(&reg, &dev, "TS0216");
    let r = set_with(&reg, &def, &dev, json!({}), json!({"alarm": true}), "alarm").unwrap();
    assert_eq!(
        command_of(&r.actions[0]),
        ("ssIasWd", 0, &[0x24, 0, 0, 0, 3][..])
    );
    assert!(r.state.is_empty());
    let r = set_with(
        &reg,
        &def,
        &dev,
        json!({}),
        json!({"alarm": false}),
        "alarm",
    )
    .unwrap();
    assert_eq!(
        command_of(&r.actions[0]),
        ("ssIasWd", 0, &[0, 0, 0, 0, 3][..])
    );

    let r = set_with(&reg, &def, &dev, json!({}), json!({"volume": 50}), "volume").unwrap();
    let (cluster, (attr, datatype, value), _) = write_of(&r.actions[0]);
    assert_eq!(
        (cluster, attr.as_str(), *datatype, value),
        ("ssIasWd", "2", Some(0x20), &json!(55))
    );
    let err = set_with(
        &reg,
        &def,
        &dev,
        json!({}),
        json!({"volume": "x"}),
        "volume",
    )
    .unwrap_err();
    assert!(err.to_string().contains("not a number"), "{err}");
}

/// `fz.power_source`: the source by name; R7051 also publishes `ac_connected` (value 2).
#[test]
fn r7051_power_source() {
    let reg = registry();
    let dev = tuya_device("TS0219", "_TYZB01_ynsiasng");
    let def = def_of(&reg, &dev, "R7051");
    let report = |v: u8| {
        convert(
            &reg,
            &def,
            &dev,
            msg("genBasic", "attributeReport", json!({"powerSource": v})),
        )
    };
    assert_eq!(
        report(2),
        json!({"power_source": "mains_three_phase", "ac_connected": true})
    );
    assert_eq!(
        report(3),
        json!({"power_source": "battery", "ac_connected": false})
    );
}
