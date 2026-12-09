//! Lumi switch and remote actions.

use serde_json::{Value as Json, json};

use super::*;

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
    let dev = &Arc::new(dev.test_copy());
    let m = meta(&reg, &def, dev, &empty, &empty);
    let hold = cmd(
        "genMultistateInput",
        "attributeReport",
        2,
        30,
        json!({"presentValue": 0}),
    );
    assert_eq!(
        convert(&reg, &def, dev, hold.clone()),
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
fn lumi_action_release_publishes_the_extra_action_first() {
    let reg = registry();
    let (def, dev) = lumi(&reg, "lumi.ctrl_neutral2");
    let empty = Payload::new();
    let dev = &Arc::new(dev.test_copy());
    let m = meta(&reg, &def, dev, &empty, &empty);
    let press = |v: i64| cmd("genOnOff", "attributeReport", 4, 1, json!({"onOff": v}));
    let before = |a: &str| vec![Action::PublishBefore(data(json!({"action": a})))];
    // hold, then release: hold_release before release
    assert_eq!(
        convert(&reg, &def, dev, press(0)),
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
    let dev = &Arc::new(dev.test_copy());
    let m = meta(&reg, &def, dev, &empty, &empty)
        .for_set(&message)
        .with_endpoint(Some("right"));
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

/// `lumi_action_WXKG01LM`: press / release make `single`, a press held past `hold_timeout`
/// (default 1000 ms) makes `hold` and then `release` with its duration; the hold expires after
/// `hold_timeout_expire` (default 4000 ms); `32768` carries the click count.
#[test]
fn wxkg01lm_click_hold_release() {
    let reg = registry();
    let (def, dev) = lumi(&reg, "lumi.sensor_switch");
    let empty = Payload::new();
    let on_off = |tsn: u8, v: i64| cmd("genOnOff", "attributeReport", 1, tsn, json!({"onOff": v}));
    let dev = &Arc::new(dev.test_copy());
    let m = meta(&reg, &def, dev, &empty, &empty);

    assert_eq!(convert(&reg, &def, dev, on_off(1, 0)), json!({}));
    assert_eq!(
        timer_ms(&reg.respond(&def, &on_off(1, 0), &m), "lumi_wxkg01lm_1"),
        [1000]
    );
    assert_eq!(
        convert(&reg, &def, dev, on_off(2, 1)),
        json!({"action": "single"})
    );
    assert!(matches!(
        reg.respond(&def, &on_off(2, 1), &m).as_slice(),
        [Action::CancelTimers { key }] if key == "lumi_wxkg01lm_1"
    ));

    // held: the timer publishes `hold`, the release then `release`
    let options = data(json!({"hold_timeout": 2000, "hold_timeout_expire": 6000}));
    let dev = &Arc::new(dev.test_copy());
    let m = meta(&reg, &def, dev, &options, &empty);
    assert_eq!(convert(&reg, &def, dev, on_off(3, 0)), json!({}));
    let actions = reg.respond(&def, &on_off(3, 0), &m);
    assert_eq!(timer_ms(&actions, "lumi_wxkg01lm_1"), [2000]);
    let Some(Action::Timer { action, .. }) = actions.first() else {
        panic!("{actions:?}")
    };
    let Action::ForDevice(f) = action.as_ref() else {
        panic!("{action:?}")
    };
    let fired = (f.0)(dev, reg.store(), &Payload::new());
    assert_eq!(
        fired[0],
        Action::PublishState(data(json!({"action": "hold"})))
    );
    assert_eq!(timer_ms(&fired, "lumi_wxkg01lm_expire_1"), [6000]);
    let released = convert(&reg, &def, dev, on_off(4, 1));
    assert_eq!(released["action"], "release");
    assert!(released["action_duration"].as_f64().unwrap() >= 0.0);
    // the hold is over: another release publishes nothing
    assert_eq!(convert(&reg, &def, dev, on_off(5, 1)), json!({}));

    let clicks = |tsn: u8, n: i64| cmd("genOnOff", "attributeReport", 1, tsn, json!({"32768": n}));
    assert_eq!(
        convert(&reg, &def, dev, clicks(6, 2)),
        json!({"action": "double"})
    );
    assert_eq!(
        convert(&reg, &def, dev, clicks(7, 4)),
        json!({"action": "quadruple"})
    );
    assert_eq!(
        convert(&reg, &def, dev, clicks(8, 7)),
        json!({"action": "many"})
    );
}
