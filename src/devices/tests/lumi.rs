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

#[test]
fn lumi_click_and_operation_modes() {
    let reg = registry();
    let (def, dev) = lumi(&reg, "lumi.remote.acn008");
    let r = set_with(
        &reg,
        &def,
        &dev,
        json!({}),
        json!({"click_mode": "fast"}),
        "click_mode",
    )
    .unwrap();
    assert_eq!(
        r.actions,
        vec![Action::Zcl(ZclAction::Write {
            endpoint: None,
            cluster: "manuSpecificLumi".into(),
            attributes: vec![("293".into(), Some(0x20), json!(1))],
            manufacturer_code: Some(0x115f),
            disable_response: false,
        })]
    );
    assert_eq!(r.state, data(json!({"click_mode": "fast"})));
    let (def, dev) = lumi(&reg, "lumi.remote.b28ac1");
    let msg = json!({"operation_mode": "Event"});
    let r = set_with(&reg, &def, &dev, json!({}), msg, "operation_mode").unwrap();
    assert_eq!(
        r.actions,
        vec![Action::Zcl(ZclAction::Write {
            endpoint: Some(1),
            cluster: "manuSpecificLumi".into(),
            attributes: vec![("mode".into(), None, json!(1))],
            manufacturer_code: Some(0x115f),
            disable_response: false,
        })]
    );
    assert_eq!(r.state, data(json!({"operation_mode": "event"})));
}

#[test]
fn lumi_opple_hold_assumes_a_release_after_5_s() {
    let reg = registry();
    let (def, dev) = lumi(&reg, "lumi.remote.b286acn03");
    let empty = Payload::new();
    let m = meta(&reg, &def, &dev, &empty, &empty);
    let hold = cmd(
        "genMultistateInput",
        "attributeReport",
        2,
        30,
        json!({"presentValue": 0}),
    );
    assert_eq!(
        convert(&reg, &def, &dev, hold.clone()),
        json!({"action": "button_2_hold"})
    );
    assert_eq!(
        reg.respond(&def, &hold, &m),
        vec![
            Action::CancelTimers {
                key: "lumi_opple_hold_2".into()
            },
            Action::Timer {
                key: "lumi_opple_hold_2".into(),
                ms: 5000,
                action: Box::new(Action::PublishState(data(
                    json!({"action": "button_2_release"})
                ))),
            },
        ]
    );
    // a single press only cancels a pending release
    let single = cmd(
        "genMultistateInput",
        "attributeReport",
        2,
        31,
        json!({"presentValue": 1}),
    );
    assert_eq!(reg.respond(&def, &single, &m).len(), 1);
}

#[test]
fn lumi_opple_command_mode_actions() {
    let reg = registry();
    let (def, dev) = lumi(&reg, "lumi.remote.b686opcn01");
    let c = |cluster: &str, t: &str, tsn: u8, data: Json| cmd(cluster, t, 1, tsn, data);
    assert_eq!(
        convert(&reg, &def, &dev, c("genOnOff", "commandOn", 40, json!({}))),
        json!({"action": "button_2_single"})
    );
    assert_eq!(
        convert(&reg, &def, &dev, c("genOnOff", "commandOff", 41, json!({}))),
        json!({"action": "button_1_single"})
    );
    let step = c("genLevelCtrl", "commandStep", 42, json!({"stepmode": 0}));
    assert_eq!(
        convert(&reg, &def, &dev, step),
        json!({"action": "button_4_single"})
    );
    let mv = c("genLevelCtrl", "commandMove", 43, json!({"movemode": 1}));
    assert_eq!(
        convert(&reg, &def, &dev, mv),
        json!({"action": "button_3_hold"})
    );
    let stop = convert(
        &reg,
        &def,
        &dev,
        c("genLevelCtrl", "commandStop", 44, json!({})),
    );
    assert_eq!(stop["action"], "button_3_release");
    assert!(stop["action_duration"].is_u64());
    let ct = c(
        "lightingColorCtrl",
        "commandStepColorTemp",
        45,
        json!({"stepmode": 1}),
    );
    assert_eq!(
        convert(&reg, &def, &dev, ct),
        json!({"action": "button_5_single"})
    );
    let hold = c(
        "lightingColorCtrl",
        "commandMoveColorTemp",
        46,
        json!({"movemode": 3}),
    );
    assert_eq!(
        convert(&reg, &def, &dev, hold),
        json!({"action": "button_6_hold"})
    );
    let release = c(
        "lightingColorCtrl",
        "commandMoveColorTemp",
        47,
        json!({"movemode": 0}),
    );
    let r = convert(&reg, &def, &dev, release);
    assert_eq!(r["action"], "button_6_release");
    assert_eq!(r["duration"], r["action_duration"]);
    // WXCJKG12LM: double clicks of buttons 3 and 4
    let (def, dev) = lumi(&reg, "lumi.remote.b486opcn01");
    let ct = c(
        "lightingColorCtrl",
        "commandStepColorTemp",
        48,
        json!({"stepmode": 3}),
    );
    assert_eq!(
        convert(&reg, &def, &dev, ct),
        json!({"action": "button_4_double"})
    );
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

fn lumi_write(attr: &str, data_type: u8, value: Json) -> Action {
    Action::Zcl(ZclAction::Write {
        endpoint: None,
        cluster: "manuSpecificLumi".into(),
        attributes: vec![(attr.into(), Some(data_type), value)],
        manufacturer_code: Some(0x115f),
        disable_response: false,
    })
}

#[test]
fn lumi_wall_switch_settings() {
    let reg = registry();
    let (def, dev) = lumi(&reg, "lumi.switch.b2naus01");
    let set = |key: &str, value: Json| {
        set_with(&reg, &def, &dev, json!({}), json!({key: value}), key).unwrap()
    };
    // operation mode: also the nested {state} syntax, no state published
    let r = set("operation_mode", json!({"state": "decoupled"}));
    assert_eq!(r.actions, vec![lumi_write("512", 0x20, json!(0))]);
    assert!(r.state.is_empty());
    let r = set("power_outage_memory", json!(true));
    assert_eq!(r.actions, vec![lumi_write("513", 0x10, json!(1))]);
    assert_eq!(r.state, data(json!({"power_outage_memory": true})));
    let r = set("flip_indicator_light", json!("on"));
    assert_eq!(r.actions, vec![lumi_write("240", 0x20, json!(1))]);
    let (def2, dev2) = lumi(&reg, "lumi.switch.b1laus01");
    let r = set_with(
        &reg,
        &def2,
        &dev2,
        json!({}),
        json!({"mode_switch": "quick_mode"}),
        "mode_switch",
    )
    .unwrap();
    assert_eq!(r.actions, vec![lumi_write("4", 0x21, json!(1))]);
    // the power read goes to the endpoint with genAnalogInput
    let mut dev = dev;
    dev.ep_list = vec![1, 2, 21];
    dev.endpoint_mut(21).in_cluster_list = vec![0x000c];
    let meta = Meta {
        store: reg.store(),
        endpoint_name: None,
        endpoints: &def.endpoints,
        model: &def.model,
        device: &dev,
        options: &Payload::new(),
        state: &Payload::new(),
        message: &Payload::new(),
    };
    assert_eq!(
        reg.convert_get(&def, "power", &meta).unwrap(),
        vec![Action::Zcl(ZclAction::Read {
            endpoint: Some(21),
            cluster: "genAnalogInput".into(),
            attributes: vec!["presentValue".into()],
            manufacturer_code: None,
        })]
    );
    // operation mode report with the endpoint name
    let report = cmd(
        "manuSpecificLumi",
        "attributeReport",
        2,
        1,
        json!({"512": 1}),
    );
    assert_eq!(
        convert(&reg, &def, &dev, report),
        json!({"operation_mode_bottom": "control_relay"})
    );
}

#[test]
fn lumi_action_release_publishes_the_extra_action_first() {
    let reg = registry();
    let (def, dev) = lumi(&reg, "lumi.ctrl_neutral2");
    let empty = Payload::new();
    let m = meta(&reg, &def, &dev, &empty, &empty);
    let press = |v: i64| cmd("genOnOff", "attributeReport", 4, 1, json!({"onOff": v}));
    let before = |a: &str| vec![Action::PublishBefore(data(json!({"action": a})))];
    // hold, then release: hold_release before release
    assert_eq!(
        convert(&reg, &def, &dev, press(0)),
        json!({"action": "hold_left"})
    );
    assert!(reg.respond(&def, &press(0), &m).is_empty());
    assert_eq!(
        Json::Object(reg.convert_from_zigbee(&def, &press(1), &m)),
        json!({"action": "release_left"})
    );
    assert_eq!(
        reg.respond(&def, &press(1), &m),
        before("hold_release_left")
    );
    // a release without a hold: single first
    assert_eq!(
        Json::Object(reg.convert_from_zigbee(&def, &press(1), &m)),
        json!({"action": "release_left"})
    );
    assert_eq!(reg.respond(&def, &press(1), &m), before("single_left"));
}

#[test]
fn lumi_basic_operation_mode() {
    let reg = registry();
    let (def, dev) = lumi(&reg, "lumi.ctrl_neutral2");
    let report = msg(
        "genBasic",
        "attributeReport",
        json!({"65314": 18, "65315": 254}),
    );
    assert_eq!(
        convert(&reg, &def, &dev, report),
        json!({"operation_mode_left": "control_left_relay", "operation_mode_right": "decoupled"})
    );
    // control_relay of the right button
    let message = data(json!({"operation_mode": "control_relay"}));
    let empty = Payload::new();
    let m = Meta {
        endpoint_name: Some("right"),
        message: &message,
        ..meta(&reg, &def, &dev, &empty, &empty)
    };
    let r = reg
        .convert_set(&def, "operation_mode", &json!("control_relay"), &m)
        .unwrap();
    assert_eq!(
        r.actions,
        vec![Action::Zcl(ZclAction::Write {
            endpoint: Some(1),
            cluster: "genBasic".into(),
            attributes: vec![("65315".into(), Some(0x20), json!(0x22))],
            manufacturer_code: Some(0x115f),
            disable_response: false,
        })]
    );
    assert_eq!(
        r.state,
        data(json!({"operation_mode": "control_right_relay"}))
    );
}

#[test]
fn lumi_modern_switch_extends() {
    let reg = registry();
    let (def, dev) = lumi(&reg, "lumi.switch.acn049");
    // lumiAction with endpoint names
    let state = |ep: u8, v: i64| {
        cmd(
            "genMultistateInput",
            "attributeReport",
            ep,
            1,
            json!({"presentValue": v}),
        )
    };
    assert_eq!(
        convert(&reg, &def, &dev, state(2, 0)),
        json!({"action": "hold_bottom"})
    );
    // a value missing from the lookup publishes nothing
    assert_eq!(convert(&reg, &def, &dev, state(1, 7)), json!({}));
    let empty = Payload::new();
    let set = |key: &str, value: Json, endpoint: Option<&str>| {
        let message = data(json!({key: value}));
        let m = Meta {
            endpoint_name: endpoint,
            message: &message,
            ..meta(&reg, &def, &dev, &empty, &empty)
        };
        reg.convert_set(&def, key, &value, &m).unwrap()
    };
    let r = set("power_on_behavior", json!("previous"), None);
    assert_eq!(r.actions, vec![lumi_write("1303", 0x20, json!(1))]);
    assert_eq!(r.state, data(json!({"power_on_behavior": "previous"})));
    // the pipeline postfixes the state with the endpoint name, like zigbee2mqtt
    let r = set("lock_relay", json!(true), Some("top"));
    assert_eq!(r.actions, vec![lumi_write("645", 0x20, json!(1))]);
    assert_eq!(r.state, data(json!({"lock_relay": true})));
    let r = set("click_mode", json!("multi"), None);
    assert_eq!(r.actions, vec![lumi_write("646", 0x20, json!(2))]);
}

#[test]
fn lumi_slider_knob_and_prevent_leave() {
    let reg = registry();
    let (def, dev) = lumi(&reg, "lumi.switch.acn056");
    let slide = msg(
        "manuSpecificLumi",
        "attributeReport",
        json!({"652": 4, "561": 120, "562": 30}),
    );
    assert_eq!(
        convert(&reg, &def, &dev, slide),
        json!({"action_slide_time": 120, "action_slide_speed": 30, "action": "slider_up"})
    );
    let (def, dev) = lumi(&reg, "lumi.switch.rkna01");
    // 0x82: rotation (2) with the button pressed (bit 7)
    let rotate = msg(
        "manuSpecificLumi",
        "attributeReport",
        json!({"570": 0x82, "558": 15, "563": 5}),
    );
    assert_eq!(
        convert(&reg, &def, &dev, rotate),
        json!({"action": "rotation", "action_rotation_button_state": "pressed",
               "action_rotation_angle": 15, "action_rotation_percent": 5})
    );
    let (def, dev) = lumi(&reg, "lumi.switch.agl009");
    let empty = Payload::new();
    let m = meta(&reg, &def, &dev, &empty, &empty);
    let leave = msg("manuSpecificLumi", "attributeReport", json!({"252": false}));
    assert_eq!(
        reg.respond(&def, &leave, &m),
        vec![Action::Zcl(ZclAction::Write {
            endpoint: Some(1),
            cluster: "manuSpecificLumi".into(),
            attributes: vec![("252".into(), Some(0x10), json!(true))],
            manufacturer_code: Some(0x115f),
            disable_response: false,
        })]
    );
}

#[test]
fn lumi_smart_panel_settings() {
    let reg = registry();
    let (def, dev) = lumi(&reg, "lumi.switch.n4acn4");
    let report = json!({"533": 1, "531": 3, "548": [5, 72, 105], "555": 9});
    assert_eq!(
        convert(
            &reg,
            &def,
            &dev,
            msg("manuSpecificLumi", "attributeReport", report)
        ),
        json!({"theme": "concise", "standby_enabled": true, "switch_2_icon": "5", "switch_2_text": "Hi"})
    );
    let set =
        |key: &str, value: Json| set_with(&reg, &def, &dev, json!({}), json!({key: value}), key);
    let r = set("font_size", json!("large")).unwrap();
    assert_eq!(r.actions, vec![lumi_write("535", 0x20, json!(5))]);
    let r = set(
        "switch_1_text_icon",
        json!({"switch_1_icon": "3", "switch_1_text": "Ok"}),
    )
    .unwrap();
    assert_eq!(
        r.actions,
        vec![lumi_write("547", 0x41, json!([3, 79, 107]))]
    );
    assert_eq!(
        r.state,
        data(json!({"switch_1_icon": "3", "switch_1_text": "Ok"}))
    );
    // no text throws in herdsman ("".text.split)
    assert!(set("switch_1_text_icon", json!({"switch_1_icon": "3"})).is_err());
}
