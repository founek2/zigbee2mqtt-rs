//! Local converters of buttons, settings and sensors (the third batch of local converter ports):
//! shared ones in vendor base modules (`devices/<vendor>/base/local.rhai`: ShinaSystem, easyiot,
//! ORVIBO, Heiman, STREDA, DIYRuZ, Schneider Electric). Expected values follow the converters of
//! herdsman-converters 26.125.0.

use serde_json::{Value as Json, json};

use super::*;

fn def_of(reg: &Registry, dev: &DeviceRecord, model: &str) -> Arc<Definition> {
    let def = reg.find_device(dev).expect("definition");
    assert_eq!(def.model, model);
    def
}

fn raw_msg(cluster: &str, raw: &[u8]) -> ZclMessage {
    ZclMessage {
        raw: raw.to_vec(),
        ..msg(cluster, "raw", json!({}))
    }
}

fn write_of(a: &Action) -> (&str, &(String, Option<u8>, Json), Option<u16>) {
    match a {
        Action::Zcl(ZclAction::Write {
            cluster,
            attributes,
            manufacturer_code,
            ..
        }) => (cluster.as_str(), &attributes[0], *manufacturer_code),
        other => panic!("not a write: {other:?}"),
    }
}

/// shinasystem.ts `sihas_action` and easyiot.ts `easyiot_action`: the command is the press
/// (each vendor maps toggle / on / off differently), models with several buttons prefix the
/// endpoint.
#[test]
fn button_commands_by_model() {
    let reg = registry();
    let press = |model_id: &str, model: &str, kind: &str, endpoint: u8| {
        let dev = device(model_id);
        let def = def_of(&reg, &dev, model);
        convert(
            &reg,
            &def,
            &dev,
            cmd("genOnOff", kind, endpoint, 1, json!({})),
        )
    };
    assert_eq!(
        press("SBM300ZB2", "SBM300ZB2", "commandOff", 2),
        json!({"action": "2_single"})
    );
    assert_eq!(
        press("SBM300ZB1", "SBM300ZB1", "commandToggle", 1),
        json!({"action": "long"})
    );
    assert_eq!(
        press("ZB-WB08", "ZB-WB08", "commandOn", 3),
        json!({"action": "3_double"})
    );
    assert_eq!(
        press("ZB-WB08", "ZB-WB08", "commandToggle", 9),
        json!({"action": "undefined_single"})
    );
}

/// orvibo.ts: buttons in raw frames of cluster 23 (byte 3 the button, byte 5 the press).
#[test]
fn orvibo_raw_buttons() {
    let reg = registry();
    let dev = device("cef8701bb8664a67a83033c071ef05f2");
    let def = def_of(&reg, &dev, "T20S3Z");
    let frame = |raw: &[u8]| convert(&reg, &def, &dev, raw_msg("23", raw));
    assert_eq!(
        frame(&[25, 0, 8, 3, 0, 2]),
        json!({"action": "button_3_hold"})
    );
    assert_eq!(frame(&[25, 0, 8, 9, 0, 0]), json!({}));

    let dev = device("3c4e4fc81ed442efaf69353effcdfc5f");
    let def = def_of(&reg, &dev, "CR11S8UZ");
    assert_eq!(
        convert(&reg, &def, &dev, raw_msg("23", &[25, 0, 8, 11, 0, 3])),
        json!({"action": "button_2_release"})
    );
}

/// Status change notifications: Heiman's doorbell (`pressed` for 32768 / 32772 only), zunzunbee
/// SSWZ8T (bit 0 the press type, bits 1..8 the button).
#[test]
fn zone_status_buttons() {
    let reg = registry();
    let dev = tuya_device("DoorBell-EM", "HEIMAN");
    let def = def_of(&reg, &dev, "HS2DB");
    let notify = |tsn: u8, z: i64| {
        let m = cmd(
            "ssIasZone",
            "commandStatusChangeNotification",
            1,
            tsn,
            json!({"zonestatus": z}),
        );
        convert(&reg, &def, &dev, m)
    };
    assert_eq!(
        notify(1, 32772),
        json!({"action": "pressed", "tamper": true, "battery_low": false})
    );
    assert_eq!(notify(2, 8), json!({"tamper": false, "battery_low": true}));

    let dev = tuya_device("SSWZ8T", "zunzunbee");
    let def = def_of(&reg, &dev, "SSWZ8T");
    let report = msg("ssIasZone", "attributeReport", json!({"zoneStatus": 9}));
    assert_eq!(
        convert(&reg, &def, &dev, report),
        json!({"action": "button_3_long_press"})
    );
}

/// LeTV.8KEY: the endpoint is the button, `presentValue` the press or the value itself.
#[test]
fn letv_buttons() {
    let reg = registry();
    let dev = device("qlwz.letv8key.10");
    let def = def_of(&reg, &dev, "LeTV.8KEY");
    let press = |endpoint: u8, v: i64| {
        let m = cmd(
            "genMultistateInput",
            "attributeReport",
            endpoint,
            1,
            json!({"presentValue": v}),
        );
        convert(&reg, &def, &dev, m)
    };
    assert_eq!(press(5, 0), json!({"action": "hold_left"}));
    assert_eq!(press(8, 2), json!({"action": "double_center"}));
    assert_eq!(press(1, 7), json!({"action": "7_back"}));
    assert_eq!(press(9, 1), json!({}));
}

/// schneider_electric.ts `wiser_dimmer_mode` / `wiser_lighting_ballast_configuration`: the
/// manufacturer specific `wiserControlMode`.
#[test]
fn wiser_dimmer_mode() {
    let reg = registry();
    let dev = device("PUCK/DIMMER/1");
    let def = def_of(&reg, &dev, "CCT5010-0001");
    let r = set_with(
        &reg,
        &def,
        &dev,
        json!({}),
        json!({"dimmer_mode": "rl"}),
        "dimmer_mode",
    )
    .unwrap();
    let (cluster, attr, manuf) = write_of(&r.actions[0]);
    assert_eq!(cluster, "lightingBallastCfg");
    assert_eq!(attr, &("wiserControlMode".into(), Some(0x30), json!(2)));
    assert_eq!(manuf, Some(4190));
    assert_eq!(Json::Object(r.state), json!({"dimmer_mode": "rl"}));

    let report = msg(
        "lightingBallastCfg",
        "attributeReport",
        json!({"wiserControlMode": 3}),
    );
    assert_eq!(
        convert(&reg, &def, &dev, report)["dimmer_mode"],
        json!("rl_led")
    );
}

/// ShinaSystem HQM-300Z: system mode and preset share `systemMode`; Zemismart KES-606US-L1:
/// tuya.tz.backlight_indicator_mode_1 under `indicator_mode`.
#[test]
fn local_set_converters() {
    let reg = registry();
    let dev = device("HQM-300Z");
    let def = def_of(&reg, &dev, "HQM-300Z");
    let r = set_with(
        &reg,
        &def,
        &dev,
        json!({}),
        json!({"preset": "away"}),
        "preset",
    )
    .unwrap();
    assert_eq!(
        write_of(&r.actions[0]).1,
        &("systemMode".into(), Some(0x30), json!(10))
    );
    assert_eq!(Json::Object(r.state), json!({"preset": "away"}));
    let report = msg(
        "hvacThermostat",
        "attributeReport",
        json!({"systemMode": 11}),
    );
    assert_eq!(
        convert(&reg, &def, &dev, report),
        json!({"system_mode": "schedule", "preset": "schedule"})
    );

    let dev = tuya_device("TS0001", "_TZ3000_w5s3mbyn");
    let def = def_of(&reg, &dev, "KES-606US-L1");
    let r = set_with(
        &reg,
        &def,
        &dev,
        json!({}),
        json!({"indicator_mode": "on/off"}),
        "indicator_mode",
    )
    .unwrap();
    let (cluster, attr, _) = write_of(&r.actions[0]);
    assert_eq!((cluster, &attr.2), ("genOnOff", &json!(2)));
    assert_eq!(Json::Object(r.state), json!({"indicator_mode": "on/off"}));
}

/// diyruz.ts `keypad20_battery`: `mainsVoltage / 10` (volts) through the "3V_2100" curve in mV,
/// so the battery is 0.
#[test]
fn diyruz_battery_curve() {
    let reg = registry();
    let dev = device("DIYRuZ_magnet");
    let def = def_of(&reg, &dev, "DIYRuZ_magnet");
    let report = msg(
        "genPowerCfg",
        "attributeReport",
        json!({"mainsVoltage": 30}),
    );
    assert_eq!(
        convert(&reg, &def, &dev, report),
        json!({"battery": 0, "voltage": 3})
    );
}
