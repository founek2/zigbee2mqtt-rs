//! Devices of several vendors whose herdsman definitions have local converters, ported as script
//! closures; those a vendor's definitions share are in its base module
//! (`devices/<vendor>/base/local.rhai`: Schneider Electric, Lutron, CTM Lyng, Custom devices (DiY)).
//! Expected values follow the converters of herdsman-converters 26.125.0.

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

/// waxman.ts `convertAlerts`: a present alert 0x82 is the low battery, any other present one is
/// water; recovered alerts (presence 0) count for nothing, and a scalar `aalert` is a list of one.
#[test]
fn waxman_alerts_split_water_and_battery() {
    let reg = registry();
    let dev = device("leakSMART Water Sensor V2");
    let def = def_of(&reg, &dev, "8840100H");
    let alerts = |kind: &str, aalert: Json| {
        let count = aalert.as_array().map_or(1, Vec::len);
        let m = msg(
            "haApplianceEventsAlerts",
            kind,
            json!({"alertscount": count, "aalert": aalert}),
        );
        convert(&reg, &def, &dev, m)
    };
    // raw 0x1182 is herdsman's captured low battery alert
    assert_eq!(
        alerts("commandGetAlertsRsp", json!([0x1182])),
        json!({"water_leak": false, "battery_low": true})
    );
    assert_eq!(
        alerts("commandAlertsNotification", json!([0x2181, 0x0182])),
        json!({"water_leak": true, "battery_low": false})
    );
    assert_eq!(
        alerts("commandAlertsNotification", json!(0x1182)),
        json!({"water_leak": false, "battery_low": true})
    );
    assert_eq!(
        alerts("commandGetAlertsRsp", json!([])),
        json!({"water_leak": false, "battery_low": false})
    );

    // the get sends getAlerts (command 0, no payload)
    let dev = Arc::new(dev);
    let meta = Meta::new(&def, &dev, reg.store(), &EMPTY, &EMPTY).for_set(&EMPTY);
    let actions = reg.convert_get(&def, "water_leak", &meta).unwrap();
    assert_eq!(
        command_of(&actions[0]),
        ("haApplianceEventsAlerts", 0, &[][..])
    );
}

/// The scene buttons of Paulmann / Müller Licht / Paul Neuhaus remotes write genBasic attribute
/// 0x4005 of the coordinator: `scene_<value>`, with the action group.
#[test]
fn remote_scene_buttons_are_genbasic_writes() {
    let reg = registry();
    let dev = device("RemoteControl");
    let def = def_of(&reg, &dev, "500.67");
    let m = ZclMessage {
        group_id: 5,
        ..msg("genBasic", "write", json!({"16389": 3}))
    };
    assert_eq!(
        convert(&reg, &def, &dev, m),
        json!({"action": "scene_3", "action_group": 5})
    );
}

/// namron.ts: `commandButtonEvent` of the custom cluster (decoded from the frame here) gives
/// `hold` for code 4 and `double` for code 8; other codes are covered by the genOnOff / level
/// commands.
#[test]
fn namron_button_event_from_the_frame() {
    let reg = registry();
    let dev = device("4512797");
    let def = def_of(&reg, &dev, "4512797");
    let event = |code: u8| {
        // cluster specific, manufacturer specific, server to client: frame control, manufacturer
        // code, sequence number, command 0, button, code
        let frame = [0x1d, 0x5c, 0x13, 0x07, 0x00, 0x01, code];
        convert(&reg, &def, &dev, raw_msg("namronPrivateE004", &frame))
    };
    assert_eq!(event(8), json!({"action": "double"}));
    assert_eq!(event(4), json!({"action": "hold"}));
    assert_eq!(event(1), json!({}));
    // without the manufacturer code
    let frame = [0x19, 0x07, 0x00, 0x01, 0x04];
    assert_eq!(
        convert(&reg, &def, &dev, raw_msg("namronPrivateE004", &frame)),
        json!({"action": "hold"})
    );
}

/// fzLocal.EKO09738_metering: fz.metering with the power divided by 1000; Develco SMRZB-332
/// ignores reports with a zero `currentSummDelivered`.
#[test]
fn metering_variants() {
    let reg = registry();
    let report = || {
        msg(
            "seMetering",
            "attributeReport",
            json!({"instantaneousDemand": 1500}),
        )
    };
    let plain = device("SMRZB-332");
    let plain_def = def_of(&reg, &plain, "SMRZB-332");
    let native = convert(&reg, &plain_def, &plain, report());
    let power = native["power"].as_f64().expect("power");

    let dev = device("SOCKET/OUTLET/2");
    let def = def_of(&reg, &dev, "EKO09738");
    assert_eq!(
        convert(&reg, &def, &dev, report())["power"].as_f64(),
        Some(power / 1000.0)
    );

    let zero = msg(
        "seMetering",
        "attributeReport",
        json!({"instantaneousDemand": 1500, "currentSummDelivered": 0}),
    );
    assert_eq!(convert(&reg, &plain_def, &plain, zero), json!({}));
}

/// lutron.ts `custom_command_move_to_level`: a missing level is 255 (zigbee2mqtt issue 28450).
#[test]
fn lutron_missing_level_is_255() {
    let reg = registry();
    let dev = device("Z3-1BRL");
    let def = def_of(&reg, &dev, "Z3-1BRL");
    // distinct sequence numbers: herdsman drops a repeated one (hasAlreadyProcessedMessage)
    let level = |tsn: u8, data: Json| {
        let m = cmd("genLevelCtrl", "commandMoveToLevel", 1, tsn, data);
        convert(&reg, &def, &dev, m)["action_level"].clone()
    };
    assert_eq!(level(10, json!({"level": 100, "transtime": 0})), json!(100));
    assert_eq!(
        level(11, json!({"level": null, "transtime": 0})),
        json!(255)
    );
}

/// Converters setting attributes: TS0210 sensitivity (a number, stored), Müller Licht 404062
/// tint scene (manufacturer specific, no state), TS030F border (a lookup).
#[test]
fn local_set_converters() {
    let reg = registry();

    let dev = device("TS0210");
    let def = def_of(&reg, &dev, "TS0210");
    let r = set_with(
        &reg,
        &def,
        &dev,
        json!({}),
        json!({"sensitivity": "2"}),
        "sensitivity",
    )
    .unwrap();
    assert_eq!(Json::Object(r.state), json!({"sensitivity": 2}));
    assert!(
        matches!(&r.actions[0], Action::Zcl(ZclAction::Write { cluster, attributes, .. })
        if cluster == "ssIasZone" && attributes[0] == ("currentZoneSensitivityLevel".into(), Some(0x20), json!(2)))
    );

    let dev = tuya_device("TS0505B", "_TZ3210_mntza0sw");
    let def = def_of(&reg, &dev, "404062");
    let r = set_with(
        &reg,
        &def,
        &dev,
        json!({}),
        json!({"tint_scene": 4}),
        "tint_scene",
    )
    .unwrap();
    assert!(r.state.is_empty());
    assert!(
        matches!(&r.actions[0], Action::Zcl(ZclAction::Write { cluster, attributes, manufacturer_code, .. })
        if cluster == "genBasic" && attributes[0] == ("16389".into(), Some(0x20), json!(4))
            && *manufacturer_code == Some(4635))
    );

    let dev = device("TS030F");
    let def = def_of(&reg, &dev, "TS030F");
    let r = set_with(
        &reg,
        &def,
        &dev,
        json!({}),
        json!({"border": "down_delete"}),
        "border",
    )
    .unwrap();
    assert!(
        matches!(&r.actions[0], Action::Zcl(ZclAction::Write { attributes, .. })
        if attributes[0] == ("57345".into(), Some(0x30), json!(3)))
    );
    let err = set_with(
        &reg,
        &def,
        &dev,
        json!({}),
        json!({"border": "left"}),
        "border",
    );
    assert!(
        err.unwrap_err()
            .to_string()
            .contains("Key 'left' not found")
    );
}

/// Button lookups: Konke 2AJZ4KPKEY (no action for other values), KK-TQ-J01W scenes
/// (getFromLookup), Leviton ZS057-D0Z (the state of the level).
#[test]
fn local_lookups() {
    let reg = registry();
    let dev = device("3AFE170100510001");
    let def = def_of(&reg, &dev, "2AJZ4KPKEY");
    let onoff = |v: i64| {
        convert(
            &reg,
            &def,
            &dev,
            msg("genOnOff", "attributeReport", json!({"onOff": v})),
        )
    };
    assert_eq!(onoff(129), json!({"action": "double"}));
    assert_eq!(onoff(1), json!({}));

    let dev = device("3AFE241000040002");
    let def = def_of(&reg, &dev, "KK-TQ-J01W");
    let recall = msg(
        "genScenes",
        "commandRecall",
        json!({"groupid": 0, "sceneid": 243}),
    );
    assert_eq!(
        convert(&reg, &def, &dev, recall),
        json!({"action": "triangle"})
    );

    let dev = device("ZS057");
    let def = def_of(&reg, &dev, "ZS057-D0Z");
    let level = msg(
        "genLevelCtrl",
        "attributeReport",
        json!({"currentLevel": 0}),
    );
    assert_eq!(convert(&reg, &def, &dev, level)["state"], json!("OFF"));
}
