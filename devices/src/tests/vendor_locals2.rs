//! More local converters of vendor files (yale ZYA-C4-MOD-S, owon PC321, plugwise, stelpro,
//! perenio, devi, linptech, niko, xyzroe, atlantic), translated in `rhaiport/translations/local_converters.py`: expected values from
//! herdsman-converters 26.125.0, run in node on the same messages.

use serde_json::json;

use super::*;

fn set(
    reg: &Registry,
    def: &Definition,
    dev: &DeviceRecord,
    key: &str,
    value: Json,
) -> anyhow::Result<SetResult> {
    set_with(reg, def, dev, json!({}), json!({ key: value }), key)
}

#[test]
fn yale_c4_alarms_and_settings() {
    let reg = registry();
    let mut dev = device("");
    dev.model_id = None;
    dev.manuf_name = Some("Yale".into());
    dev.manuf_id = Some(43690);
    dev.device_type = DeviceType::EndDevice;
    dev.power_source = Some("Battery".into());
    for (id, inputs) in [(1u8, vec![0u16, 9, 10, 257, 64512, 1]), (196, vec![1])] {
        dev.ep_list.push(id);
        let ep = dev.endpoint_mut(id);
        (ep.prof_id, ep.dev_id, ep.in_cluster_list) = (Some(260), Some(10), inputs);
    }
    let def = def_of(&reg, &dev, "ZYA-C4-MOD-S");
    let alarm = |code: u8| {
        msg(
            "genAlarms",
            "commandAlarm",
            json!({"clusterid": 64512, "alarmcode": code}),
        )
    };
    assert_eq!(
        convert(&reg, &def, &dev, alarm(161)),
        json!({"alarm": "tamper_alarm_keypad_attempts", "tamper": true, "battery_low": false})
    );
    // an unknown alarm code throws: nothing is published
    assert_eq!(convert(&reg, &def, &dev, alarm(7)), json!({}));
    let dev_arc = Arc::new(dev.test_copy());
    let meta = Meta::new(&def, &dev_arc, reg.store(), &EMPTY, &EMPTY);
    let reads = reg.respond(&def, &alarm(161), &meta);
    assert!(format!("{reads:?}").contains("batteryLevel"), "{reads:?}");

    let attributes = msg(
        "manuSpecificAssaDoorLock",
        "readResponse",
        json!({"autoLockTime": 60, "batteryLevel": 12, "volume": 2, "language": 3, "wrongCodeAttempts": 0}),
    );
    assert_eq!(
        convert(&reg, &def, &dev, attributes),
        json!({"auto_lock_time": "60seconds", "battery": 12, "battery_low": true, "volume": "low",
               "lock_mode": "french"})
    );
    let r = set(&reg, &def, &dev, "auto_lock_time", json!("2minutes")).unwrap();
    assert_eq!(
        write_of(&r.actions[0]),
        (
            "manuSpecificAssaDoorLock",
            &("autoLockTime".into(), Some(0x20), json!(120)),
            None
        )
    );
    assert_eq!(Json::Object(r.state), json!({"auto_lock_time": "2minutes"}));
}

#[test]
fn owon_pc321_and_plugwise_valve() {
    let reg = registry();
    let dev = device("PC321");
    let def = def_of(&reg, &dev, "PC321");
    let report = msg(
        "seMetering",
        "attributeReport",
        json!({"owonL1Energy": 12345, "owonL2PhaseVoltage": 2301, "owonL3PhaseCurrent": 1500,
               "owonL1PowerFactor": 98, "12547": 2000, "owonReactivePowerSum": 0, "8451": 7}),
    );
    let out = convert(&reg, &def, &dev, report);
    for (key, value) in [
        ("energy_l1", json!(12.345)),
        ("voltage_l2", json!(230.1)),
        ("current_l3", json!(1.5)),
        ("power_reactive", json!(7)),
        ("current", json!(2)),
        ("power_factor_l1", json!(0.98)),
    ] {
        assert_eq!(out[key], value, "{key}");
    }

    let dev = device("106-03");
    let def = def_of(&reg, &dev, "106-03");
    let report = msg(
        "hvacThermostat",
        "attributeReport",
        json!({"pIHeatingDemand": 42.4, "plugwiseCurrentHeatingSetpoint": 2050, "plugwiseTDiff": 3,
               "16386": 1, "plugwiseValvePosition": 30}),
    );
    assert_eq!(
        convert(&reg, &def, &dev, report),
        json!({"pi_heating_demand": 42, "current_heating_setpoint": 20.5, "plugwise_t_diff": 3,
               "error_status": 1, "valve_position": 30})
    );
    let r = set(&reg, &def, &dev, "force", json!("high")).unwrap();
    assert_eq!(
        write_of(&r.actions[0]),
        (
            "hvacThermostat",
            &("plugwisePushForce".into(), Some(0x23), json!(393_216)),
            Some(4466)
        )
    );
    let r = set(&reg, &def, &dev, "valve_position", json!(40)).unwrap();
    assert_eq!(r.actions.len(), 2);
    assert!(r.state.is_empty());
}

#[test]
fn stelpro_ht402_and_perenio_switch_type() {
    let reg = registry();
    let dev = device("HT402");
    let def = def_of(&reg, &dev, "HT402");
    let report = msg(
        "hvacThermostat",
        "attributeReport",
        json!({"stelproSystemMode": 5, "pIHeatingDemand": 50, "power": 300, "energy": 1500}),
    );
    assert_eq!(
        convert(&reg, &def, &dev, report),
        json!({"pi_heating_demand": 20, "system_mode": "auto", "running_state": "heat", "power": 300,
               "energy": 1.5})
    );
    let r = set(&reg, &def, &dev, "peak_demand_icon", json!(2)).unwrap();
    assert_eq!(
        write_of(&r.actions[0]),
        (
            "hvacThermostat",
            &("peakDemandIcon".into(), Some(0x21), json!(7200)),
            None
        )
    );
    assert_eq!(Json::Object(r.state), json!({"peak_demand_icon": 2}));
    let e = set(&reg, &def, &dev, "peak_demand_icon", json!(20))
        .unwrap_err()
        .to_string();
    assert!(
        e.starts_with("Runtime error: Peak demand duration must be between 0 and 18 hours"),
        "{e}"
    );
    let r = set(&reg, &def, &dev, "outdoor_temperature_display", json!(-5)).unwrap();
    assert_eq!(
        write_of(&r.actions[0]),
        (
            "hvacThermostat",
            &("stelproOutdoorTemp".into(), Some(0x29), json!(-500)),
            None
        )
    );

    // the Ki thermostats share the converter; a running state from 10 % heating demand
    for model_id in ["ST218", "STZB402+", "MaestroStat", "SMT402AD", "SORB"] {
        let dev = device(model_id);
        let def = reg.find_device(&dev).expect(model_id);
        let report = msg(
            "hvacThermostat",
            "attributeReport",
            json!({"stelproSystemMode": 5, "pIHeatingDemand": 25}),
        );
        assert_eq!(
            convert(&reg, &def, &dev, report),
            json!({"pi_heating_demand": 10, "system_mode": "auto", "running_state": "heat"}),
            "{model_id}"
        );
    }

    let dev = device("PEHWE20");
    let def = def_of(&reg, &dev, "PEHWE20");
    let report = msg(
        "genMultistateValue",
        "attributeReport",
        json!({"presentValue": 204}),
    );
    assert_eq!(
        convert(&reg, &def, &dev, report),
        json!({"switch_type_l1": "maintained_toggle"})
    );
    let r = set(&reg, &def, &dev, "switch_type", json!("momentary_press")).unwrap();
    assert_eq!(
        write_of(&r.actions[0]),
        (
            "genMultistateValue",
            &("presentValue".into(), Some(0x21), json!(220)),
            None
        )
    );
}

#[test]
fn devi_floor_thermostat_and_linptech_radar() {
    let reg = registry();
    let dev = device("devi_f");
    let def = def_of(&reg, &dev, "140F1170");
    let report = msg(
        "hvacThermostat",
        "attributeReport",
        json!({"localTemp": 2100}),
    );
    assert_eq!(
        convert_in(
            &reg,
            &def,
            &dev,
            json!({"occupied_heating_setpoint": 22}),
            report
        ),
        json!({"local_temperature": 21, "floor_temperature": 21, "running_state": "heat"})
    );
    let room = msg(
        "msTemperatureMeasurement",
        "attributeReport",
        json!({"measuredValue": -32768}),
    );
    assert_eq!(
        convert(&reg, &def, &dev, room),
        json!({"room_temperature": null})
    );
    let r = set(&reg, &def, &dev, "occupied_heating_setpoint", json!(12.5)).unwrap();
    let writes: Vec<_> = r
        .actions
        .iter()
        .filter(|a| matches!(a, Action::Zcl(ZclAction::Write { .. })))
        .map(|a| write_of(a).1.2.clone())
        .collect();
    assert_eq!(writes, [json!(1500), json!(1250)]);
    assert!(
        r.actions
            .iter()
            .any(|a| matches!(a, Action::Wait { ms: 3000 }))
    );

    let dev = tuya_device("TS0225", "_TZ3218_awarhusb");
    let def = def_of(&reg, &dev, "ES1ZZ(TY)");
    let report = msg(
        "manuSpecificTuya2",
        "attributeReport",
        json!({"57354": 120, "57353": 1}),
    );
    assert_eq!(
        convert(&reg, &def, &dev, report),
        json!({"target_distance": 120, "led_indicator": true})
    );
    let r = set(&reg, &def, &dev, "motion_detection_distance", json!(300)).unwrap();
    assert_eq!(
        write_of(&r.actions[0]),
        (
            "manuSpecificTuya2",
            &("57355".into(), Some(0x21), json!(300)),
            None
        )
    );
}

#[test]
fn niko_config_and_zigusb_c6_restart() {
    let reg = registry();
    let dev = device("Connected socket outlet");
    let def = def_of(&reg, &dev, "170-33505/170-34605");
    let report = msg(
        "manuSpecificNikoConfig",
        "attributeReport",
        json!({"outletChildLock": 0, "ledEnable": 1}),
    );
    assert_eq!(
        convert(&reg, &def, &dev, report),
        json!({"child_lock": "LOCK", "led_enable": true})
    );

    let dev = device("Connectable dimmer,3-200W,2-wire");
    let def = def_of(&reg, &dev, "552-72201");
    // herdsman's definition has no meta: reading meta.multiEndpoint throws, nothing is published
    let report = msg(
        "manuSpecificNikoConfig",
        "attributeReport",
        json!({"outletLedColor": 65280, "ledState": 1}),
    );
    assert_eq!(convert(&reg, &def, &dev, report), json!({}));
    let color = msg(
        "manuSpecificNikoConfig",
        "attributeReport",
        json!({"outletLedColor": 65280}),
    );
    assert_eq!(
        convert(&reg, &def, &dev, color),
        json!({"led_color": "Blue"})
    );
    let e = set(&reg, &def, &dev, "led_color", json!("Green"))
        .unwrap_err()
        .to_string();
    assert!(
        e.starts_with("Runtime error: led_color was called with an invalid value (Green)"),
        "{e}"
    );
    let r = set(&reg, &def, &dev, "led_enable", json!(true)).unwrap();
    assert_eq!(
        r.actions[1],
        native_read("manuSpecificNikoConfig", &["outletLedColor"])
    );
    assert_eq!(Json::Object(r.state), json!({"led_enable": true}));

    let dev = device("ZigUSB_C6");
    let def = def_of(&reg, &dev, "ZigUSB_C6");
    let r = set(&reg, &def, &dev, "restart", json!(3)).unwrap();
    assert_eq!(
        command_of(&r.actions[0]),
        ("genOnOff", 0x42, &[0, 30, 0, 0, 0][..])
    );
    assert_eq!(Json::Object(r.state), json!({"restart": 3}));
}

/// Stello's Hilo devices use Stelpro's converters (devices/stelpro/base).
#[test]
fn stello_uses_stelpro_converters() {
    let reg = registry();
    for model in ["STLO-34", "STLO-23"] {
        let dev = device(model);
        let def = def_of(&reg, &dev, model);
        let r = set(&reg, &def, &dev, "peak_demand_icon", json!(2)).unwrap();
        assert_eq!(
            write_of(&r.actions[0]),
            (
                "hvacThermostat",
                &("peakDemandIcon".into(), Some(0x21), json!(7200)),
                None
            )
        );
    }
}

#[test]
fn atlantic_naviclim_settings() {
    let reg = registry();
    let dev = device("Adapter Zigbee FUJITSU");
    let def = def_of(&reg, &dev, "GW003-AS-IN-TE-FC");
    let atlantic = Some(4699);
    let set = |key, value| set(&reg, &def, &dev, key, value);

    let r = set("quiet_fan", json!(true)).unwrap();
    assert_eq!(
        write_of(&r.actions[0]),
        (
            "hvacFanCtrl",
            &("4096".into(), Some(0x10), json!(1)),
            atlantic
        )
    );
    assert_eq!(Json::Object(r.state), json!({"quiet_fan": true}));
    let err = set("quiet_fan", json!("true")).unwrap_err().to_string();
    assert!(
        err.contains(
            "The expression evaluated to a falsy value:\n\n  (typeof value === \"boolean\")\n"
        ),
        "{err}"
    );

    let r = set("ac_louver_position", json!("half_open")).unwrap();
    assert_eq!(
        write_of(&r.actions[0]),
        (
            "hvacThermostat",
            &("17011".into(), Some(0x30), json!(2)),
            atlantic
        )
    );
    let err = set("ac_louver_position", json!("HALF_OPEN"))
        .unwrap_err()
        .to_string();
    assert!(
        err.contains("'HALF_OPEN' not allowed, choose between: quarter_open,half_open,three_quarters_open,fully_open"),
        "{err}"
    );

    // eco: activity off, programingOperMode 4, boost off; the state is lower case
    let r = set("preset", json!("Eco")).unwrap();
    let writes: Vec<_> = r.actions.iter().map(write_of).collect();
    assert_eq!(
        writes,
        [
            (
                "hvacThermostat",
                &("17013".into(), Some(0x30), json!(0)),
                atlantic
            ),
            (
                "hvacThermostat",
                &("programingOperMode".into(), Some(0x18), json!(4)),
                None
            ),
            (
                "hvacThermostat",
                &("17008".into(), Some(0x10), json!(0)),
                atlantic
            ),
        ]
    );
    assert_eq!(Json::Object(r.state), json!({"preset": "eco"}));
    let err = set("preset", json!("away")).unwrap_err().to_string();
    assert!(
        err.contains("'away' not allowed, choose between: activity,boost,eco,none"),
        "{err}"
    );

    let r = set("swing_mode", json!("ON")).unwrap();
    assert_eq!(
        write_of(&r.actions[0]),
        (
            "hvacThermostat",
            &("17012".into(), Some(0x10), json!(1)),
            atlantic
        )
    );
    assert_eq!(Json::Object(r.state), json!({"swing_mode": "on"}));
    let err = set("swing_mode", json!(1)).unwrap_err().to_string();
    assert!(
        err.contains("'swing_mode' is not a string, got number (1)"),
        "{err}"
    );
}
