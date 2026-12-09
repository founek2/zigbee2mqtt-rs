//! Lumi sensors and the cube.

use serde_json::{Value as Json, json};

use super::*;

#[test]
fn lumi_basic_struct_of_door_and_leak_sensors() {
    let reg = registry();
    let (def, dev) = lumi(&reg, "lumi.sensor_magnet.aq2");
    // trigger count above 16 bit comes through other Lumi routers: 65541 -> 5 - 1
    let report =
        json!({"65281": {"1": 2955, "3": 26, "4": 424, "5": 9, "6": 65541, "10": 0, "100": 1}});
    assert_eq!(
        convert(&reg, &def, &dev, msg("genBasic", "attributeReport", report)),
        json!({"voltage": 2955, "battery": 70, "device_temperature": 26, "power_outage_count": 8,
               "trigger_count": 4, "contact": false})
    );
    // options.battery_voltage_range overrides the definition's range
    let options = data(json!({"battery_voltage_range": {"min": 2500, "max": 3200}}));
    let empty = Payload::new();
    let dev = &Arc::new(dev.test_copy());
    let m = meta(&reg, &def, dev, &options, &empty);
    let report = msg("genBasic", "attributeReport", json!({"65281": {"1": 3100}}));
    assert_eq!(
        Json::Object(reg.convert_from_zigbee(&def, &report, &m)),
        json!({"voltage": 3100, "battery": 86})
    );
    // a lookup miss throws in herdsman ("Key '5' not found in: [0, 1]"): nothing is published
    let report = json!({"65281": {"512": 5}});
    assert_eq!(
        convert(&reg, &def, dev, msg("genBasic", "attributeReport", report)),
        json!({})
    );

    let (def, dev) = lumi(&reg, "lumi.sensor_wleak.aq1");
    let report = json!({"65281": {"1": 2900, "3": 24, "5": 3, "6": 7, "100": 1}});
    assert_eq!(
        convert(&reg, &def, &dev, msg("genBasic", "attributeReport", report)),
        json!({"voltage": 2900, "battery": 33, "device_temperature": 24, "power_outage_count": 2,
               "trigger_count": 6})
    );
}

#[test]
fn lumi_prevent_reset_answers_the_reset_question() {
    let reg = registry();
    let (def, dev) = lumi(&reg, "lumi.sensor_86sw1");
    let empty = Payload::new();
    let dev = &Arc::new(dev.test_copy());
    let m = meta(&reg, &def, dev, &empty, &empty);
    let ask = msg(
        "genBasic",
        "attributeReport",
        json!({"65520": [0xaa, 0x10, 0x05, 0x41, 0x87, 0x01, 0x01, 0x10, 0x00]}),
    );
    assert_eq!(
        reg.respond(&def, &ask, &m),
        vec![Action::Zcl(ZclAction::Write {
            endpoint: Some(1),
            cluster: "genBasic".into(),
            attributes: vec![(
                "65520".into(),
                Some(0x41),
                json!([0xaa, 0x10, 0x05, 0x41, 0x47, 0x01, 0x01, 0x10, 0x01])
            )],
            manufacturer_code: Some(0x115f),
            disable_response: false,
        })]
    );
    let other = msg(
        "genBasic",
        "attributeReport",
        json!({"65520": [0xaa, 0x10, 0x05, 0x41, 0x47]}),
    );
    assert!(reg.respond(&def, &other, &m).is_empty());
}

#[test]
fn lumi_occupancy_timers_follow_detection_interval_and_options() {
    let reg = registry();
    let (def, dev) = lumi(&reg, "lumi.motion.agl02");
    let empty = Payload::new();
    let report = |lux: i64| {
        msg(
            "manuSpecificLumi",
            "attributeReport",
            json!({"illuminance": lux}),
        )
    };
    // illuminance offset by 65536; default detection interval 60 s + 2
    assert_eq!(
        convert(&reg, &def, &dev, report(65636)),
        json!({"occupancy": true, "illuminance": 100})
    );
    let dev = &Arc::new(dev.test_copy());
    let m = meta(&reg, &def, dev, &empty, &empty);
    let actions = reg.respond(&def, &report(65636), &m);
    assert_eq!(timer_ms(&actions, "occupancy_timer_1"), [62_000]);
    // occupancy_timeout counts when at least the detection interval; no_occupancy_since restarts
    let options = data(json!({"occupancy_timeout": 45, "no_occupancy_since": [10, 60]}));
    let state = data(json!({"detection_interval": 30}));
    let dev = &Arc::new(dev.test_copy());
    let m = meta(&reg, &def, dev, &options, &state);
    let actions = reg.respond(&def, &report(200_000), &m);
    assert_eq!(timer_ms(&actions, "occupancy_timer_1"), [45_000]);
    assert_eq!(timer_ms(&actions, "no_occupancy_since_1"), [10_000, 60_000]);
    let options = data(json!({"occupancy_timeout": 20}));
    let dev = &Arc::new(dev.test_copy());
    let m = meta(&reg, &def, dev, &options, &state);
    assert_eq!(
        timer_ms(&reg.respond(&def, &report(65600), &m), "occupancy_timer_1"),
        [32_000]
    );
    // P1 defaults to 30 s
    let (def, dev) = lumi(&reg, "lumi.motion.ac02");
    let dev = &Arc::new(dev.test_copy());
    let m = meta(&reg, &def, dev, &empty, &empty);
    assert_eq!(
        timer_ms(&reg.respond(&def, &report(65536), &m), "occupancy_timer_1"),
        [32_000]
    );
    // high precision sensor: msOccupancySensing, nothing for 0
    let (def, dev) = lumi(&reg, "lumi.motion.agl04");
    let dev = &Arc::new(dev.test_copy());
    let m = meta(&reg, &def, dev, &empty, &empty);
    let occ = |v: i64| {
        msg(
            "msOccupancySensing",
            "attributeReport",
            json!({"occupancy": v}),
        )
    };
    assert_eq!(convert(&reg, &def, dev, occ(1)), json!({"occupancy": true}));
    assert_eq!(
        timer_ms(&reg.respond(&def, &occ(1), &m), "occupancy_timer_1"),
        [62_000]
    );
    assert_eq!(convert(&reg, &def, dev, occ(0)), json!({}));
    assert!(reg.respond(&def, &occ(0), &m).is_empty());
    // RTCGQ11LM: illuminance counts as motion, 90 s
    let (def, dev) = lumi(&reg, "lumi.sensor_motion.aq2");
    let dev = &Arc::new(dev.test_copy());
    let m = meta(&reg, &def, dev, &empty, &empty);
    let lux = msg(
        "msIlluminanceMeasurement",
        "attributeReport",
        json!({"measuredValue": 20}),
    );
    assert_eq!(
        convert(&reg, &def, dev, lux.clone()),
        json!({"occupancy": true, "illuminance": 20})
    );
    assert_eq!(
        timer_ms(&reg.respond(&def, &lux, &m), "occupancy_timer_1"),
        [90_000]
    );
}

#[test]
fn lumi_motion_settings_write_manu_specific_lumi() {
    let reg = registry();
    let (def, dev) = lumi(&reg, "lumi.motion.ac02");
    let write = |attr: &str, value: Json| {
        Action::Zcl(ZclAction::Write {
            endpoint: None,
            cluster: "manuSpecificLumi".into(),
            attributes: vec![(attr.into(), Some(0x20), value)],
            manufacturer_code: Some(0x115f),
            disable_response: false,
        })
    };
    for (key, value, attr, written, state) in [
        ("detection_interval", json!(30), "258", json!(30), json!(30)),
        (
            "motion_sensitivity",
            json!("HIGH"),
            "268",
            json!(3),
            json!("high"),
        ),
        (
            "trigger_indicator",
            json!(true),
            "338",
            json!(1),
            json!(true),
        ),
    ] {
        let r = set_with(&reg, &def, &dev, json!({}), json!({key: value}), key).unwrap();
        assert_eq!(r.actions, vec![write(attr, written)], "{key}");
        assert_eq!(r.state, data(json!({key: state})), "{key}");
    }
    let bad = json!({"motion_sensitivity": "max"});
    assert!(set_with(&reg, &def, &dev, json!({}), bad, "motion_sensitivity").is_err());
}

#[test]
fn lumi_cube_rotation() {
    let reg = registry();
    let (def, dev) = lumi(&reg, "lumi.sensor_cube");
    let rot = msg(
        "genAnalogInput",
        "attributeReport",
        json!({"presentValue": -12.3456}),
    );
    assert_eq!(
        convert(&reg, &def, &dev, rot),
        json!({"action": "rotate_left", "angle": -12.35, "action_angle": -12.35})
    );
    let flip = cmd(
        "genMultistateInput",
        "attributeReport",
        2,
        50,
        json!({"presentValue": 72}),
    );
    assert_eq!(
        convert(&reg, &def, &dev, flip),
        json!({"action": "flip90", "action_from_side": 1, "action_to_side": 0, "action_side": 0,
               "from_side": 1, "to_side": 0, "side": 0})
    );
}

#[test]
fn t1_weather_sensor_battery_and_pressure() {
    let reg = registry();
    let (def, dev) = lumi(&reg, "lumi.sensor_ht.agl02");
    // m.battery voltageToPercentage
    let power = msg(
        "genPowerCfg",
        "attributeReport",
        json!({"batteryVoltage": 29}),
    );
    assert_eq!(
        convert(&reg, &def, &dev, power),
        json!({"voltage": 2900, "battery": 33})
    );
    // m.pressure with lumi_pressure: unrealistic values are dropped
    let p = |v: i64| {
        msg(
            "msPressureMeasurement",
            "attributeReport",
            json!({"measuredValue": v}),
        )
    };
    assert_eq!(
        convert(&reg, &def, &dev, p(1013)),
        json!({"pressure": 1013})
    );
    assert_eq!(convert(&reg, &def, &dev, p(300)), json!({}));
}
