//! Lumi core (`vendors/lumi`): expected values from herdsman-converters 26.125.0's
//! `lumi.fromZigbee.*`, run in node on the same messages.

use serde_json::json;

use super::*;

fn meta<'a>(
    reg: &'a Registry,
    def: &'a Definition,
    dev: &'a DeviceRecord,
    options: &'a Payload,
    state: &'a Payload,
) -> Meta<'a> {
    Meta {
        store: reg.store(),
        endpoint_name: None,
        endpoints: &def.endpoints,
        model: &def.model,
        device: dev,
        options,
        state,
        message: state,
    }
}

fn lumi(reg: &Registry, model_id: &str) -> (Arc<Definition>, DeviceRecord) {
    let def = reg.find(Some(model_id), Some("LUMI")).expect("definition");
    (def, device(model_id))
}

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
    let m = meta(&reg, &def, &dev, &options, &empty);
    let report = msg("genBasic", "attributeReport", json!({"65281": {"1": 3100}}));
    assert_eq!(
        Json::Object(reg.convert_from_zigbee(&def, &report, &m)),
        json!({"voltage": 3100, "battery": 86})
    );
    // a lookup miss throws in herdsman ("Key '5' not found in: [0, 1]"): nothing is published
    let report = json!({"65281": {"512": 5}});
    assert_eq!(
        convert(&reg, &def, &dev, msg("genBasic", "attributeReport", report)),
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
fn lumi_action_of_mini_and_rocker_switches() {
    let reg = registry();
    let (def, dev) = lumi(&reg, "lumi.sensor_switch.aq2");
    let on_off = |data: Json| cmd("genOnOff", "attributeReport", 1, 1, data);
    assert_eq!(
        convert(&reg, &def, &dev, on_off(json!({"onOff": 1}))),
        json!({"action": "single"})
    );
    assert_eq!(
        convert(&reg, &def, &dev, on_off(json!({"32768": 2}))),
        json!({"action": "double"})
    );
    assert_eq!(
        convert(&reg, &def, &dev, on_off(json!({"32768": 7}))),
        json!({})
    );
    let (def, dev) = lumi(&reg, "lumi.sensor_86sw2");
    let both = cmd("genOnOff", "attributeReport", 3, 1, json!({"onOff": 0}));
    assert_eq!(
        convert(&reg, &def, &dev, both),
        json!({"action": "single_both"})
    );
}

#[test]
fn lumi_action_multistate_lookups_and_dedup() {
    let reg = registry();
    let (def, dev) = lumi(&reg, "lumi.sensor_switch.aq2");
    let state = |ep: u8, tsn: u8, v: i64| {
        cmd(
            "genMultistateInput",
            "attributeReport",
            ep,
            tsn,
            json!({"presentValue": v}),
        )
    };
    assert_eq!(
        convert(&reg, &def, &dev, state(1, 10, 0)),
        json!({"action": "hold"})
    );
    // the same transaction is processed once
    assert_eq!(convert(&reg, &def, &dev, state(1, 10, 0)), json!({}));
    assert_eq!(
        convert(&reg, &def, &dev, state(1, 11, 255)),
        json!({"action": "release"})
    );
    // 18 is only shake on WXKG12LM; `{action: undefined}` elsewhere
    assert_eq!(convert(&reg, &def, &dev, state(1, 12, 18)), json!({}));
    let (def, dev) = lumi(&reg, "lumi.sensor_switch.aq3");
    assert_eq!(
        convert(&reg, &def, &dev, state(1, 13, 18)),
        json!({"action": "shake"})
    );
    // wall switch buttons by endpoint; an endpoint without a button publishes nothing
    let (def, dev) = lumi(&reg, "lumi.remote.b286acn02");
    assert_eq!(
        convert(&reg, &def, &dev, state(2, 14, 2)),
        json!({"action": "double_right"})
    );
    assert_eq!(convert(&reg, &def, &dev, state(4, 15, 2)), json!({}));
}

#[test]
fn lumi_prevent_reset_answers_the_reset_question() {
    let reg = registry();
    let (def, dev) = lumi(&reg, "lumi.sensor_86sw1");
    let empty = Payload::new();
    let m = meta(&reg, &def, &dev, &empty, &empty);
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

fn timer_ms(actions: &[Action], key: &str) -> Vec<u64> {
    actions
        .iter()
        .filter_map(|a| match a {
            Action::Timer { key: k, ms, .. } if k == key => Some(*ms),
            _ => None,
        })
        .collect()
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
    let m = meta(&reg, &def, &dev, &empty, &empty);
    let actions = reg.respond(&def, &report(65636), &m);
    assert_eq!(timer_ms(&actions, "occupancy_timer_1"), [62_000]);
    // occupancy_timeout counts when at least the detection interval; no_occupancy_since restarts
    let options = data(json!({"occupancy_timeout": 45, "no_occupancy_since": [10, 60]}));
    let state = data(json!({"detection_interval": 30}));
    let m = meta(&reg, &def, &dev, &options, &state);
    let actions = reg.respond(&def, &report(200_000), &m);
    assert_eq!(timer_ms(&actions, "occupancy_timer_1"), [45_000]);
    assert_eq!(timer_ms(&actions, "no_occupancy_since_1"), [10_000, 60_000]);
    let options = data(json!({"occupancy_timeout": 20}));
    let m = meta(&reg, &def, &dev, &options, &state);
    assert_eq!(
        timer_ms(&reg.respond(&def, &report(65600), &m), "occupancy_timer_1"),
        [32_000]
    );
    // P1 defaults to 30 s
    let (def, dev) = lumi(&reg, "lumi.motion.ac02");
    let m = meta(&reg, &def, &dev, &empty, &empty);
    assert_eq!(
        timer_ms(&reg.respond(&def, &report(65536), &m), "occupancy_timer_1"),
        [32_000]
    );
    // high precision sensor: msOccupancySensing, nothing for 0
    let (def, dev) = lumi(&reg, "lumi.motion.agl04");
    let m = meta(&reg, &def, &dev, &empty, &empty);
    let occ = |v: i64| {
        msg(
            "msOccupancySensing",
            "attributeReport",
            json!({"occupancy": v}),
        )
    };
    assert_eq!(
        convert(&reg, &def, &dev, occ(1)),
        json!({"occupancy": true})
    );
    assert_eq!(
        timer_ms(&reg.respond(&def, &occ(1), &m), "occupancy_timer_1"),
        [62_000]
    );
    assert_eq!(convert(&reg, &def, &dev, occ(0)), json!({}));
    assert!(reg.respond(&def, &occ(0), &m).is_empty());
    // RTCGQ11LM: illuminance counts as motion, 90 s
    let (def, dev) = lumi(&reg, "lumi.sensor_motion.aq2");
    let m = meta(&reg, &def, &dev, &empty, &empty);
    let lux = msg(
        "msIlluminanceMeasurement",
        "attributeReport",
        json!({"measuredValue": 20}),
    );
    assert_eq!(
        convert(&reg, &def, &dev, lux.clone()),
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
