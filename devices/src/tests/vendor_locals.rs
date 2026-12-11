//! Local converters of small vendor files (acova, bituo_technik, centralite, ctm, keen_home),
//! translated in `hand_locals.py`: expected values from herdsman-converters 26.125.0, run in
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
