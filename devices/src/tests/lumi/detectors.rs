//! Smoke / gas detectors, vibration sensors and locks; expected payloads from herdsman's
//! `lumi_smoke`, `lumi_gas_sensitivity`, `lumi_vibration_analog`, `lumi_door_lock_report` and
//! `lumi_lock_report` run in node on the same data.

use serde_json::json;

use super::*;

fn convert_with(
    reg: &Registry,
    def: &Definition,
    dev: &DeviceRecord,
    options: Json,
    m: ZclMessage,
) -> Json {
    let (options, state) = (data(options), Payload::new());
    let dev = &Arc::new(dev.test_copy());
    let meta = meta(reg, def, dev, &options, &state);
    Json::Object(reg.convert_from_zigbee(def, &m, &meta))
}

#[test]
fn smoke_test_bit_and_gas_sensitivity() {
    let reg = registry();
    let (def, dev) = lumi(&reg, "lumi.sensor_smoke");
    let status = msg(
        "ssIasZone",
        "commandStatusChangeNotification",
        json!({"zonestatus": 3}),
    );
    assert_eq!(
        convert(&reg, &def, &dev, status),
        json!({"smoke": true, "tamper": false, "battery_low": false, "supervision_reports": false,
               "restore_reports": false, "trouble": false, "ac_status": false, "test": true,
               "battery_defect": false})
    );
    let r = set_with(
        &reg,
        &def,
        &dev,
        json!({}),
        json!({"sensitivity": "HIGH"}),
        "sensitivity",
    )
    .unwrap();
    assert_eq!(r.state, data(json!({"sensitivity": "high"})));
    assert!(
        matches!(&r.actions[0], Action::Zcl(ZclAction::Write { cluster, attributes, .. })
        if cluster == "ssIasZone" && attributes[0] == ("65521".into(), Some(0x23), json!(0x0403_0000)))
    );

    let (def, dev) = lumi(&reg, "lumi.sensor_natgas");
    let report = msg(
        "ssIasZone",
        "attributeReport",
        json!({"65520": "0x02030000"}),
    );
    assert_eq!(convert(&reg, &def, &dev, report)["sensitivity"], "high");
    let r = set_with(
        &reg,
        &def,
        &dev,
        json!({}),
        json!({"selftest": ""}),
        "selftest",
    )
    .unwrap();
    assert!(
        matches!(&r.actions[0], Action::Zcl(ZclAction::Write { attributes, .. })
        if attributes[0].2 == json!(0x0301_0000))
    );
}

#[test]
fn smart_detector_buzzer_and_gas_sensitivity() {
    let reg = registry();
    let (def, dev) = lumi(&reg, "lumi.sensor_smoke.acn03");
    let r = set_with(
        &reg,
        &def,
        &dev,
        json!({}),
        json!({"buzzer": "alarm"}),
        "buzzer",
    )
    .unwrap();
    let written: Vec<_> = r
        .actions
        .iter()
        .filter_map(|a| match a {
            Action::Zcl(ZclAction::Write { attributes, .. }) => Some(attributes[0].clone()),
            _ => None,
        })
        .collect();
    // JY-GZ-01AQ uses 0x013E, then the manual mute flag 0x0126 = 0
    assert_eq!(
        written,
        [
            ("318".into(), Some(0x23), json!(15361)),
            ("294".into(), Some(0x20), json!(0))
        ]
    );
    let (def, dev) = lumi(&reg, "lumi.sensor_gas.acn02");
    let r = set_with(
        &reg,
        &def,
        &dev,
        json!({}),
        json!({"gas_sensitivity": "10%lel"}),
        "gas_sensitivity",
    )
    .unwrap();
    assert_eq!(r.state, data(json!({"gas_sensitivity": "10%LEL"})));
    let e = set_with(
        &reg,
        &def,
        &dev,
        json!({}),
        json!({"gas_sensitivity": "5%LEL"}),
        "gas_sensitivity",
    )
    .unwrap_err();
    assert_eq!(e.to_string(), "Key '5%LEL' not found in: [15%LEL, 10%LEL]");
}

#[test]
fn vibration_analog_axes_and_timer() {
    let reg = registry();
    let (def, dev) = lumi(&reg, "lumi.vibration.aq1");
    let report = |data: Json| msg("closuresDoorLock", "attributeReport", data);
    let m = report(json!({"85": 1, "1285": 0x00ab_1234, "1288": 0x0003_fff0_0010_u64, "1283": 7}));
    assert_eq!(
        convert_with(&reg, &def, &dev, json!({"vibration_timeout": 0}), m.clone()),
        json!({"action": "vibration", "vibration": true, "angle": 7, "strength": 4779,
               "x_axis": 16, "y_axis": -16, "z_axis": 3, "angle_x": 45, "angle_y": -45,
               "angle_z": 8, "angle_x_absolute": 45, "angle_y_absolute": 135})
    );
    let calibrated = convert_with(
        &reg,
        &def,
        &dev,
        json!({"x_calibration": 2}),
        report(json!({"1288": 0x0003_fff0_0010_u64})),
    );
    assert_eq!(
        calibrated,
        json!({"x_axis": 18, "y_axis": -16, "z_axis": 3, "angle_x": 48, "angle_y": -41,
               "angle_z": 7, "angle_x_absolute": 42, "angle_y_absolute": 131})
    );
    // `vibration: false` after the default 90 s, restarted by each vibration
    let (empty, state) = (Payload::new(), Payload::new());
    let dev = &Arc::new(dev.test_copy());
    let actions = reg.respond(&def, &m, &meta(&reg, &def, dev, &empty, &state));
    assert_eq!(timer_ms(&actions, "vibration_timer_1"), [90_000]);
    assert!(matches!(&actions[0], Action::CancelTimers { key } if key == "vibration_timer_1"));
}

#[test]
fn door_lock_reports() {
    let reg = registry();
    let (def, dev) = lumi(&reg, "lumi.lock.acn02");
    let report = |data: Json| msg("closuresDoorLock", "attributeReport", data);
    let chars = |b: &[u32]| {
        json!(
            b.iter()
                .filter_map(|c| char::from_u32(*c))
                .collect::<String>()
        )
    };
    assert_eq!(
        convert(
            &reg,
            &def,
            &dev,
            report(json!({"65526": chars(&[0, 0, 0, 3, 0x11])}))
        ),
        json!({"action": "reverse_lock_cancel", "state": "LOCK", "reverse": "UNLOCK"})
    );
    assert_eq!(
        convert(
            &reg,
            &def,
            &dev,
            report(json!({"65296": chars(&[0, 0, 0, 1, 0x10, 0, 5])}))
        ),
        json!({"action": "finger_open_admin_id5", "action_user": 5})
    );
    let (def, dev) = lumi(&reg, "lumi.lock.aq1");
    assert_eq!(
        convert(&reg, &def, &dev, report(json!({"65297": 0x3000_0400}))),
        json!({"data": "30000400", "action_action": "finger_not_match", "action_repeat": 3})
    );
    let (def, dev) = lumi(&reg, "lumi.lock.v1");
    let key = |v: i64| msg("genBasic", "attributeReport", json!({"65328": v}));
    assert_eq!(
        convert(&reg, &def, &dev, key(0x12_0105)),
        json!({"inserted": 5})
    );
    assert_eq!(
        convert(&reg, &def, &dev, key(0x11_0300)),
        json!({"keyerror": true, "inserted": 0})
    );
}

/// `lumiBattery` with `voltageToPercentage` ({2850, 3000}: 2950 mV is 67 %), and `lumiP1Battery`
/// with the `battery_voltage_range` option.
#[test]
fn lumi_and_p1_battery() {
    let reg = registry();
    let (def, dev) = lumi(&reg, "lumi.remote.rkba01");
    let report = msg("manuSpecificLumi", "attributeReport", json!({"1": 2950}));
    assert_eq!(
        convert(&reg, &def, &dev, report),
        json!({"voltage": 2950, "battery": 67})
    );

    let (def, dev) = lumi(&reg, "lumi.magnet.ac01");
    let power = msg(
        "genPowerCfg",
        "attributeReport",
        json!({"batteryVoltage": 30}),
    );
    assert_eq!(
        convert(&reg, &def, &dev, power.clone()),
        json!({"voltage": 3000, "battery": 100})
    );
    let custom = convert_with(
        &reg,
        &def,
        &dev,
        json!({"battery_voltage_range": {"min": 2000, "max": 4000}}),
        power,
    );
    assert_eq!(custom, json!({"voltage": 3000, "battery": 50}));
    let r = set_with(
        &reg,
        &def,
        &dev,
        json!({}),
        json!({"detection_distance": "20MM"}),
        "detection_distance",
    )
    .unwrap();
    assert!(
        matches!(&r.actions[..], [Action::Zcl(ZclAction::Write { attributes, .. }), Action::Zcl(ZclAction::Read { .. })]
        if attributes[0] == ("268".into(), Some(0x20), json!(2)))
    );
}

/// `lumiOutageCountRestoreBindReporting`: an outage count (element 5 of `0x00F7`, minus one)
/// above `meta.outageCount` records it and restores the bindings.
#[test]
fn outage_count_restores_bindings() {
    let reg = registry();
    let (def, mut dev) = lumi(&reg, "lumi.airmonitor.acn01");
    // `0x00F7` struct: index 5, uint16 (0x21), value 3 -> two outages
    let report = msg(
        "manuSpecificLumi",
        "attributeReport",
        json!({"247": [5, 0x21, 3, 0]}),
    );
    let (empty, state) = (Payload::new(), Payload::new());
    let snapshot = Arc::new(dev.test_copy());
    let actions = reg.respond(&def, &report, &meta(&reg, &def, &snapshot, &empty, &state));
    let [step] = actions.as_slice() else {
        panic!("{actions:?}")
    };
    assert_eq!(
        device_actions(&reg, &def, &dev, &Payload::new(), step),
        [
            Action::set_device_field(DeviceField::Meta("outageCount".into()), 2),
            Action::Restore(Restore::BindingsAndReporting)
        ]
    );
    dev.meta.insert("outageCount".into(), json!(2));
    assert!(device_actions(&reg, &def, &dev, &Payload::new(), step).is_empty());
}
