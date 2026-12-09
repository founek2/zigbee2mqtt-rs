//! Slacky-DIY's local extends (src/devices/slacky_diy.ts) ported to the vendor base module
//! devices/slacky_diy/base/local.rhai. Expected values follow herdsman-converters 26.125.0.

use serde_json::{Value as Json, json};

use super::*;

fn write(endpoint: Option<u8>, cluster: &str, attribute: &str, ty: u8, value: Json) -> Action {
    Action::Zcl(ZclAction::Write {
        endpoint,
        cluster: cluster.into(),
        attributes: vec![(attribute.into(), Some(ty), value)],
        manufacturer_code: None,
        disable_response: false,
    })
}

fn set(model_id: &str, model: &str, message: Json, key: &str) -> SetResult {
    let reg = registry();
    let dev = device(model_id);
    let def = def_of(&reg, &dev, model);
    set_with(&reg, &def, &dev, json!({}), message, key).unwrap()
}

/// localActionExtend: presentValue through the lookup, postfixed with the endpoint name; 300 is
/// "N/A"; unknown values publish nothing.
#[test]
fn local_action_from_multistate_input() {
    let reg = registry();
    let dev = tuya_device("TS0042-z-SlD", "Slacky-DIY");
    let def = def_of(&reg, &dev, "TS0042-z-SlD");
    let report = |endpoint, tsn, value: Json| {
        let m = cmd(
            "genMultistateInput",
            "attributeReport",
            endpoint,
            tsn,
            json!({ "presentValue": value }),
        );
        convert(&reg, &def, &dev, m)
    };
    assert_eq!(report(2, 1, json!(1)), json!({"action": "single_2"}));
    assert_eq!(report(1, 2, json!(255)), json!({"action": "release_1"}));
    assert_eq!(report(1, 3, json!(300)), json!({"action": "N/A"}));
    assert_eq!(report(1, 4, json!(7)), json!({}));
}

/// localActionExtend configure: `reporting: false` only binds genMultistateInput on the named
/// endpoints; the default also configures reporting of presentValue {10, 0, 1} and reads it.
#[test]
fn local_action_configure() {
    let reg = registry();
    let dev = tuya_device("TS0042-z-SlD", "Slacky-DIY");
    let def = def_of(&reg, &dev, "TS0042-z-SlD");
    let binds: Vec<_> = def
        .configure
        .iter()
        .filter(|a| {
            matches!(a, Action::ForEachEndpoint { actions, .. }
                if matches!(&actions[0], Action::Zcl(ZclAction::Bind { cluster, .. }) if cluster == "genMultistateInput"))
        })
        .collect();
    assert_eq!(binds.len(), 1);
    let Action::ForEachEndpoint { endpoints, .. } = binds[0] else {
        unreachable!()
    };
    assert_eq!(
        endpoints,
        &EndpointSelector::Names(vec!["1".into(), "2".into()])
    );

    let dev = device("TS0001_power-SlD");
    let def = def_of(&reg, &dev, "TS0001_power-SlD");
    let steps = flat_configure(&def);
    let report = steps.iter().position(|a| {
        matches!(a, Action::Zcl(ZclAction::ConfigureReporting { cluster, attribute, min: 10, max: 0, change, .. })
            if cluster == "genMultistateInput" && attribute == "presentValue" && change == &json!(1))
    });
    let report = report.expect("presentValue reporting");
    assert!(
        matches!(&steps[report - 1], Action::Zcl(ZclAction::Bind { cluster, .. }) if cluster == "genMultistateInput")
    );
    assert_eq!(
        steps[report + 1],
        Action::Optional(Box::new(native_read(
            "genMultistateInput",
            &["presentValue"]
        )))
    );
}

/// energyResetExtend: seMetering command 0x80 without payload, no state.
#[test]
fn energy_reset_command() {
    let r = set(
        "TS011F-SlD",
        "TS011F_plug-SlD",
        json!({"energy_reset": "reset"}),
        "energy_reset",
    );
    assert_eq!(command_of(&r.actions[0]), ("seMetering", 0x80, &[][..]));
    assert!(r.state.is_empty());
}

/// elMeter: tiers through fz.metering (with multiplier / divisor), status bits, battery life,
/// readPeriod only from read responses.
#[test]
fn el_meter_from_zigbee() {
    let reg = registry();
    let dev = device("ElectricityMeter_DIY");
    let def = def_of(&reg, &dev, "Electricity Meter TLSR8258");
    let report =
        |tsn, t: &str, data: Json| convert(&reg, &def, &dev, cmd("seMetering", t, 1, tsn, data));
    assert_eq!(
        report(
            1,
            "attributeReport",
            json!({"currentTier2SummDelivered": 1234, "status": 6})
        ),
        json!({"energy_tier_2": 1234, "battery_low": true, "tamper": true})
    );
    assert_eq!(
        report(
            2,
            "attributeReport",
            json!({"remainingBattLife": 87, "deviceName": "CE102M", "readPeriod": 30})
        ),
        json!({"battery_life": 87, "model_name": "CE102M"})
    );
    assert_eq!(
        report(3, "readResponse", json!({"readPeriod": 30, "status": 0})),
        json!({"device_measurement_preset": 30, "battery_low": false, "tamper": false})
    );
}

/// elMeter sets: write and return the state; `readAfterWriteTime: 250` reads back only
/// `device_measurement_preset`, the one converter with a convertGet. Tier gets read
/// currentTierNSummDelivered.
#[test]
fn el_meter_to_zigbee() {
    let model = ("ElectricityMeter_DIY", "Electricity Meter TLSR8258");
    let r = set(
        model.0,
        model.1,
        json!({"device_measurement_preset": 30}),
        "device_measurement_preset",
    );
    assert_eq!(
        r.actions,
        vec![
            write(None, "seMetering", "readPeriod", 0x20, json!(30)),
            Action::Delayed {
                ms: 250,
                action: Box::new(native_read("seMetering", &["readPeriod"])),
            },
        ]
    );
    assert_eq!(
        Json::Object(r.state),
        json!({"device_measurement_preset": 30})
    );

    let r = set(
        model.0,
        model.1,
        json!({"device_password_preset": 1234}),
        "device_password_preset",
    );
    assert_eq!(
        r.actions,
        vec![write(
            None,
            "seMetering",
            "devicePassword",
            0x42,
            json!("1234")
        )]
    );
    assert_eq!(
        Json::Object(r.state),
        json!({"device_password_preset": 1234})
    );

    let reg = registry();
    let dev = device(model.0);
    let def = def_of(&reg, &dev, model.1);
    let dev = Arc::new(dev);
    let meta = Meta::new(&def, &dev, reg.store(), &EMPTY, &EMPTY).for_set(&EMPTY);
    assert_eq!(
        reg.convert_get(&def, "energy_tier_3", &meta).unwrap(),
        vec![native_read("seMetering", &["currentTier3SummDelivered"])]
    );
}

/// electricityDeviceModel: writes the lookup value, then reads the divisors and multipliers.
#[test]
fn electricity_device_model_set() {
    let r = set(
        "ElectricityMeter_DIY",
        "Electricity Meter TLSR8258",
        json!({"device_model_preset": "MERCURY-206"}),
        "device_model_preset",
    );
    assert_eq!(
        r.actions,
        vec![
            write(None, "seMetering", "deviceModel", 0x30, json!(3)),
            native_read("seMetering", &["divisor", "multiplier"]),
            native_read(
                "haElectricalMeasurement",
                &["acPowerDivisor", "acPowerMultiplier"]
            ),
            native_read(
                "haElectricalMeasurement",
                &["acCurrentDivisor", "acCurrentMultiplier"]
            ),
            native_read(
                "haElectricalMeasurement",
                &["acVoltageDivisor", "acVoltageMultiplier"]
            ),
        ]
    );
    assert_eq!(
        Json::Object(r.state),
        json!({"device_model_preset": "MERCURY-206"})
    );
}

/// waterPreset: each preset that is set and >= 0, `parseInt`ed, to seMetering of endpoint 3.
#[test]
fn water_preset_writes() {
    let r = set(
        "Watermeter_TLSR8258",
        "Watermeter_TLSR8258",
        json!({"preset": {"hot_water_preset": 12.7, "step_water_preset": 5}}),
        "preset",
    );
    assert_eq!(
        r.actions,
        vec![
            write(Some(3), "seMetering", "61440", 0x23, json!(12)),
            write(Some(3), "seMetering", "61442", 0x21, json!(5)),
        ]
    );
    assert!(r.state.is_empty());
}

/// air_extend: brightness through moveToLevel; features_sensors writes 0xf009 only for the
/// lookup values 1..3.
#[test]
fn air_extends() {
    let model = ("AirQ_Monitor_S01", "AirQ_Monitor_S01");
    let r = set(model.0, model.1, json!({"brightness": 100}), "brightness");
    assert_eq!(
        command_of(&r.actions[0]),
        ("genLevelCtrl", 0, &[100u8, 0, 0, 0, 0][..])
    );
    assert_eq!(Json::Object(r.state), json!({"brightness": 100}));

    let r = set(
        model.0,
        model.1,
        json!({"features_sensors": {"features": "co2_factory_reset"}}),
        "features_sensors",
    );
    assert_eq!(
        r.actions,
        vec![write(
            Some(1),
            "hvacUserInterfaceCfg",
            "61449",
            0x30,
            json!(2)
        )]
    );
    assert_eq!(
        Json::Object(r.state),
        json!({"features_sensors": "co2_factory_reset"})
    );

    let r = set(
        model.0,
        model.1,
        json!({"features_sensors": {"features": "nothing"}}),
        "features_sensors",
    );
    assert!(r.actions.is_empty() && r.state.is_empty());
}
