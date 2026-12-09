//! Lumi wall switch, knob and panel settings.

use serde_json::{Value as Json, json};

use super::*;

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
    let dev = Arc::new(dev);
    let meta = Meta::new(&def, &dev, reg.store(), &EMPTY, &EMPTY).for_set(&EMPTY);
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
        let dev = &Arc::new(dev.test_copy());
        let m = meta(&reg, &def, dev, &empty, &empty)
            .for_set(&message)
            .with_endpoint(endpoint);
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
    let dev = &Arc::new(dev.test_copy());
    let m = meta(&reg, &def, dev, &empty, &empty);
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

/// FP1E (devices/lumi.ts): `fp1eSpatialLearning` writes 343 = 1 (uint8) and `fp1eRestartDevice`
/// 232 = 0 (boolean), both with `manufacturerOptions.lumi`, publishing nothing.
#[test]
fn lumi_fp1e_triggers() {
    let reg = registry();
    let (def, dev) = lumi(&reg, "lumi.sensor_occupy.agl1");
    let set = |key: &str, value: &str| {
        set_with(&reg, &def, &dev, json!({}), json!({key: value}), key).unwrap()
    };
    let r = set("spatial_learning", "Start Learning");
    assert_eq!(r.actions, vec![lumi_write("343", 0x20, json!(1))]);
    assert!(r.state.is_empty());
    let r = set("restart_device", "Restart Device");
    assert_eq!(r.actions, vec![lumi_write("232", 0x10, json!(0))]);
    assert!(r.state.is_empty());
    // `addManuSpecificLumiCluster`: the manufacturer code is the cluster's, so reads of
    // attribute IDs it doesn't name (presence, 322) get it too
    let lumi = def.custom_clusters.iter().find(|c| c.id == 0xfcc0);
    assert_eq!(lumi.and_then(|c| c.manufacturer_code), Some(0x115f));
}
