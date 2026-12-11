//! Local converters of small vendor files (acova, bituo_technik, centralite, ctm, keen_home,
//! climax, javis, leviton, miele, multir, slacky_diy, vesternet), translated in `hand_locals.py`: expected values from herdsman-converters 26.125.0, run in
//! node on the same messages.

use serde_json::json;

use super::*;

#[test]
fn acova_system_modes() {
    let reg = registry();
    let dev = device("ALCANTARA2 D1.00P1.01Z1.00\u{0}\u{0}\u{0}\u{0}\u{0}\u{0}");
    let def = def_of(&reg, &dev, "ALCANTARA2");
    let report = |data: Json| msg("hvacThermostat", "attributeReport", data);
    assert_eq!(
        convert(
            &reg,
            &def,
            &dev,
            report(json!({"systemMode": 3, "localTemp": 2150, "occupiedHeatingSetpoint": 2000}))
        ),
        json!({"local_temperature": null, "occupied_heating_setpoint": 20, "system_mode": "auto"})
    );

    let set = |value: &str| {
        set_with(
            &reg,
            &def,
            &dev,
            json!({}),
            json!({ "system_mode": value }),
            "system_mode",
        )
        .unwrap()
    };
    for (value, mode) in [("away_or_vacation", 4), ("cool", 3)] {
        let r = set(value);
        assert_eq!(
            write_of(&r.actions[0]),
            (
                "hvacThermostat",
                &("systemMode".into(), Some(0x30), json!(mode)),
                None
            )
        );
        assert_eq!(Json::Object(r.state), json!({ "system_mode": value }));
    }

    let dev = device("TAFFETAS2 D1.00P1.03Z1.00");
    let def = def_of(&reg, &dev, "TAFFETAS2/PERCALE2");
    assert_eq!(
        convert(
            &reg,
            &def,
            &dev,
            report(json!({"systemMode": 4, "localTemp": 2150}))
        ),
        json!({"local_temperature": 21.5, "system_mode": "heat"})
    );
}

#[test]
fn bituo_total_power_and_phase_energies() {
    let reg = registry();
    let dev = cached(
        device("SDM02X"),
        "seMetering",
        json!({"multiplier": 1, "divisor": 1000}),
    );
    let def = def_of(&reg, &dev, "SDM02-U01");
    let power = msg(
        "haElectricalMeasurement",
        "attributeReport",
        json!({"totalActivePower": 120, "totalReactivePower": -5, "totalApparentPower": 130}),
    );
    let out = convert(&reg, &def, &dev, power);
    for (key, value) in [
        ("total_power", 120),
        ("total_power_reactive", -5),
        ("total_power_apparent", 130),
    ] {
        assert_eq!(out[key], json!(value), "{key}");
    }

    let energy = json!({
        "currentTier1SummDelivered": 12345, "currentTier2SummReceived": 50,
        "currentTier3SummDelivered": 7,
    });
    let out = convert(
        &reg,
        &def,
        &dev,
        msg("seMetering", "attributeReport", energy),
    );
    for (key, value) in [
        ("energy_phase_a", 12.345),
        ("produced_energy_phase_b", 0.05),
        ("energy_phase_c", 0.007),
    ] {
        assert_eq!(out[key], json!(value), "{key}");
    }

    // without a cached multiplier and divisor herdsman multiplies by `null`
    let dev = device("SDM02X");
    let report = msg(
        "seMetering",
        "attributeReport",
        json!({"currentTier1SummDelivered": 12345}),
    );
    assert_eq!(
        convert(&reg, &def, &dev, report)["energy_phase_a"],
        json!(0)
    );
}

#[test]
fn ctm_group_and_keen_pressure() {
    let reg = registry();
    let dev = device("mTouch Bryter");
    let def = def_of(&reg, &dev, "mTouch_Bryter");
    let report = msg("ctmGroupConfig", "attributeReport", json!({"groupId": 5}));
    assert_eq!(convert(&reg, &def, &dev, report), json!({"group_id": 5}));

    let dev = device("SV01-410-MP-1.0");
    let def = def_of(&reg, &dev, "SV01");
    let pressure = |data: Json| {
        convert(
            &reg,
            &def,
            &dev,
            msg("msPressureMeasurement", "attributeReport", data),
        )
    };
    assert_eq!(
        pressure(json!({"measuredValue": 1013})),
        json!({"pressure": 1013})
    );
    // 101.325 in the converter, rounded to the pressure's default precision afterwards
    assert_eq!(pressure(json!({"32": 101_325})), json!({"pressure": 101.3}));
}

#[test]
fn centralite_heat_pump_mode() {
    let reg = registry();
    let dev = device("3156105");
    let def = def_of(&reg, &dev, "3156105");
    let report = || {
        msg(
            "hvacThermostat",
            "attributeReport",
            json!({"runningState": 5, "ctrlSeqeOfOper": 6}),
        )
    };
    let sequence = "cooling_and_heating_4-pipes";
    let options = json!({"heat_pump_mode": true});
    assert_eq!(
        convert_with(&reg, &def, &dev, options, report()),
        json!({"control_sequence_of_operation": sequence, "running_state": "fan_only"})
    );
    assert_eq!(
        convert(&reg, &def, &dev, report()),
        json!({"control_sequence_of_operation": sequence, "running_state": "heat"})
    );
}

#[test]
fn climax_keypad_and_vesternet_battery() {
    let reg = registry();
    let dev = device("KP-ACE_00.00.03.12TC");
    let def = def_of(&reg, &dev, "KP-23EL-ZBS-ACE");
    let status = msg(
        "ssIasZone",
        "commandStatusChangeNotification",
        json!({"zonestatus": 0x2c}),
    );
    assert_eq!(
        convert(&reg, &def, &dev, status),
        json!({"tamper": true, "battery_low": true, "restore_reports": true})
    );

    let mut dev = device("ZGRC-KEY-013");
    dev.sw_build_id = Some("2.7.6_r25".into());
    let def = def_of(&reg, &dev, "VES-ZB-REM-013");
    let battery = || {
        msg(
            "genPowerCfg",
            "attributeReport",
            json!({"batteryPercentageRemaining": 87}),
        )
    };
    assert_eq!(
        convert(&reg, &def, &dev, battery()),
        json!({"battery": 43.5})
    );
    dev.sw_build_id = Some("2.5.3_r20".into());
    assert_eq!(convert(&reg, &def, &dev, battery()), json!({"battery": 87}));
}

#[test]
fn javis_unlock_then_lock() {
    let reg = registry();
    let dev = device("JAVISLOCK");
    let def = def_of(&reg, &dev, "JS-SLK2-ZB");
    let report = msg(
        "genBasic",
        "attributeReport",
        json!({"16896": "zk\u{1}\u{7}\u{0}\u{2}é"}),
    );
    assert_eq!(
        convert(&reg, &def, &dev, report.clone()),
        json!({"action": "unlock", "action_user": 7, "action_source": 2,
               "action_source_name": "rfid_card_unlock"})
    );
    let dev = Arc::new(dev.test_copy());
    let meta = Meta::new(&def, &dev, reg.store(), &EMPTY, &EMPTY);
    let actions = reg.respond(&def, &report, &meta);
    assert!(matches!(&actions[1], Action::Timer { key, ms: 2000, .. } if key == "lock"));
}

#[test]
fn leviton_restores_execute_if_off_after_a_mains_cycle() {
    let reg = registry();
    let dev = device("DG3HL");
    let def = def_of(&reg, &dev, "DG3HL-1BW");
    let dev = Arc::new(dev.test_copy());
    let state = data(json!({"level_config": {"execute_if_off": true}}));
    let meta = Meta::new(&def, &dev, reg.store(), &EMPTY, &state);
    let mut report = msg(
        "genLevelCtrl",
        "attributeReport",
        json!({"currentLevel": 100}),
    );
    report.tsn = 1;
    let actions = reg.respond(&def, &report, &meta);
    assert_eq!(
        write_of(&actions[0]),
        (
            "genLevelCtrl",
            &("options".into(), Some(0x18), json!(1)),
            None
        )
    );
    report.tsn = 2;
    assert!(reg.respond(&def, &report, &meta).is_empty());
}

#[test]
fn multir_warning_and_slacky_model_number() {
    let reg = registry();
    let dev = device("MIR-SR100");
    let def = def_of(&reg, &dev, "MIR-SR100");
    let set = |value: Json| {
        set_with(
            &reg,
            &def,
            &dev,
            json!({}),
            json!({ "warning": value }),
            "warning",
        )
    };
    let value =
        json!({"mode": "fire", "strobe": "ON", "strobe_duty_cycle": 5, "strobe_level": "high"});
    let r = set(value.clone()).unwrap();
    assert_eq!(
        command_of(&r.actions[0]),
        ("ssIasWd", 0, &[37, 10, 0, 50, 2][..])
    );
    assert_eq!(Json::Object(r.state), json!({ "warning": value }));
    let r = set(json!({})).unwrap();
    assert_eq!(
        command_of(&r.actions[0]),
        ("ssIasWd", 0, &[49, 10, 0, 0, 2][..])
    );
    let e = set(json!({"mode": "nope"})).unwrap_err().to_string();
    assert!(
        e.contains("Key 'nope' not found in: [stop, burglar, fire, emergency, police_panic, fire_panic, emergency_panic]"),
        "{e}"
    );

    let dev = device("TS0203-z20-SlD");
    let def = def_of(&reg, &dev, "TS0203-z-Sld");
    let key = "door_device_number";
    let r = set_with(&reg, &def, &dev, json!({}), json!({ key: "model_3" }), key).unwrap();
    assert_eq!(
        write_of(&r.actions[0]),
        (
            "genOnOffSwitchCfg",
            &("61442".into(), Some(0x30), json!(3)),
            None
        )
    );
    assert_eq!(Json::Object(r.state), json!({ key: "model_3" }));
}

#[test]
fn miele_hob_zones() {
    let reg = registry();
    let mut dev = device("");
    dev.model_id = None;
    dev.manuf_id = Some(4393);
    for id in [210, 212, 213, 214, 216] {
        dev.ep_list.push(id);
        let ep = dev.endpoint_mut(id);
        (ep.prof_id, ep.dev_id) = (Some(0xc51e), Some(0x0052));
    }
    let def = def_of(&reg, &dev, "KM6839");
    let mut hob = vec![0u8; 60];
    hob[8] = 7;
    hob[11] = 110;
    hob[57] = 2;
    hob[15] = 0x80;
    hob[59] = 0x17;
    let report = msg("64770", "attributeReport", json!({ "32": hob }));
    assert_eq!(
        convert(&reg, &def, &dev, report),
        json!({
            "zone_count": 4, "active_zones": 4, "hob_power": 36, "extractor_demand": 68,
            "zone_0_state": "ON", "zone_0_power": 4, "zone_0_mode": "normal",
            "zone_1_state": "ON", "zone_1_power": 0, "zone_1_mode": "keep_warm_plus",
            "zone_2_state": "ON", "zone_2_power": 9, "zone_2_mode": "twin_booster_2",
            "zone_3_state": "ON", "zone_3_power": 0, "zone_3_mode": "tempcontrol_fry_1",
        })
    );
}
