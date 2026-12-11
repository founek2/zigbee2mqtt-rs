//! TERNCY (`devices/terncy/`): expected values from herdsman-converters 26.125.0's terncy.ts
//! converters, run in node on the same messages and `/set` values.

use serde_json::json;

use super::*;
use crate::{ZclCommand, ZclOptions};

const ADURO: &str = "manuSpecificClusterAduroSmart";

fn terncy(
    reg: &Registry,
    model_id: &str,
    manufacturer: Option<&str>,
) -> (Arc<Definition>, DeviceRecord) {
    let def = reg.find(Some(model_id), manufacturer).expect("definition");
    let dev = DeviceRecord {
        manuf_name: manufacturer.map(Into::into),
        ..device(model_id)
    };
    let endpoints: [(u8, &[u16], &[u16]); 4] = [
        (1, &[6], &[]),
        (2, &[6], &[]),
        (3, &[6], &[]),
        (4, &[6], &[]),
    ];
    (def, with_endpoints(dev, &endpoints))
}

fn raw_from(endpoint: u8, raw: &[u8]) -> ZclMessage {
    ZclMessage {
        endpoint,
        ..raw_msg(ADURO, raw)
    }
}

/// Whether `error` is the script's `throw` of `message` (Rhai's wrapper kept, as intended).
fn thrown(error: &anyhow::Error, message: &str) -> bool {
    error
        .to_string()
        .starts_with(&format!("Runtime error: {message} @"))
}

/// `(cluster, command ID, payload, manufacturer code)` of a command encoded with the
/// definition's custom clusters.
fn sent(def: &Definition, a: &Action) -> (String, u8, Vec<u8>, Option<u16>) {
    let Action::Zcl(ZclAction::Command(c)) = a else {
        panic!("not a command: {a:?}");
    };
    let c: &ZclCommand = c;
    let clusters = def.clusters();
    let id = clusters
        .resolve_cluster(&c.cluster)
        .expect("custom cluster");
    let (command, payload, _) = c.encode(&clusters, id).expect("encodes");
    (c.cluster.clone(), command, payload, c.manufacturer_code)
}

#[test]
fn terncy_ws01_actions_and_switch_config() {
    let reg = registry();
    let (def, dev) = terncy(&reg, "TERNCY-WS01-S2", None);
    let double = raw_from(2, &[0x0d, 0x28, 0x12, 0x10, 0x00, 0x01, 0x02]);
    assert_eq!(
        convert(&reg, &def, &dev, double),
        json!({"action": "double_l2"})
    );
    let hold = raw_from(1, &[0x0d, 0x28, 0x12, 0x11, 0x29, 0x02, 0x00, 0x34, 0x12]);
    assert_eq!(
        convert(&reg, &def, &dev, hold),
        json!({"action": "hold_l1", "action_duration": 4660})
    );
    // ws01 checks the length, ws07 publishes herdsman's NaN duration (null)
    let short = [0x0d, 0x28, 0x12, 0x11, 0x29, 0x08, 0x00];
    assert_eq!(convert(&reg, &def, &dev, raw_from(1, &short)), json!({}));
    let (ws07, ws07_dev) = terncy(&reg, "TERNCY-WS07-D3", Some("Xiaoyan"));
    assert_eq!(
        convert(&reg, &ws07, &ws07_dev, raw_from(3, &short)),
        json!({"action": "release_l3", "action_duration": null})
    );

    let (s4, s4_dev) = terncy(&reg, "TERNCY-WS01-S4", None);
    let config = ZclMessage {
        endpoint: 3,
        ..msg(
            ADURO,
            "attributeReport",
            json!({"cfgSwPureInput": true, "cfgButtonLedStatus": 1, "cfgButtonLedPolarity": 0}),
        )
    };
    assert_eq!(
        convert(&reg, &s4, &s4_dev, config),
        json!({"operation_mode_l3": "wireless", "wireless_led_status_l3": "on",
               "led_feedback_mode_l3": "positive"})
    );
}

#[test]
fn terncy_ws01_set_sends_custom_cluster_commands() {
    let reg = registry();
    let (def, dev) = terncy(&reg, "TERNCY-WS01-S2", None);
    let (actions, state) = set_routed(
        &reg,
        &def,
        &dev,
        Some("l2"),
        "operation_mode",
        json!("wireless"),
    )
    .unwrap();
    assert_eq!(state, data(json!({"operation_mode_l2": "wireless"})));
    assert_eq!(actions.len(), 1);
    assert_eq!(
        sent(&def, &actions[0]),
        (ADURO.into(), 0x1d, vec![1], Some(0x1228)),
        "enablePureInput {{value: 1}}"
    );
    let Action::Zcl(ZclAction::Command(c)) = &actions[0] else {
        unreachable!()
    };
    assert_eq!(c.endpoint, Some(2));

    let error = set_routed(&reg, &def, &dev, Some("l1"), "operation_mode", json!("foo"));
    assert!(thrown(
        &error.unwrap_err(),
        "operation_mode must be one of: control_relay, wireless"
    ));

    // the LED feedback mode is written from the coordinator's endpoint 110
    let (actions, state) = set_routed(
        &reg,
        &def,
        &dev,
        Some("l1"),
        "led_feedback_mode",
        json!("negative"),
    )
    .unwrap();
    assert_eq!(state, data(json!({"led_feedback_mode_l1": "negative"})));
    let [Action::WithOptions { options, action }] = actions.as_slice() else {
        panic!("not a write with options: {actions:?}");
    };
    assert_eq!(
        *options,
        ZclOptions {
            src_endpoint: Some(110),
            ..ZclOptions::default()
        }
    );
    let write = Action::Zcl((**action).clone());
    assert_eq!(
        write_of(&write),
        (
            ADURO,
            &("cfgButtonLedPolarity".into(), Some(0x20), json!(1)),
            Some(0x1228)
        )
    );
}

#[test]
fn terncy_dim003_settings() {
    let reg = registry();
    let (def, dev) = terncy(&reg, "DIM003", Some("Xiaoyan"));
    let set = |state: Json, key: &str, value: Json| {
        set_with(&reg, &def, &dev, state, json!({ key: value }), key)
    };
    let r = set(
        json!({"color_temperature_range_max_kelvin": 6500}),
        "color_temperature_range_min_kelvin",
        json!(2700),
    )
    .unwrap();
    assert_eq!(
        Json::Object(r.state),
        json!({"color_temperature_range_min_kelvin": 2700, "color_temperature_range_max_kelvin": 6500})
    );
    // setColorTempRange {min: 154, max: 370}
    assert_eq!(
        sent(&def, &r.actions[0]),
        (
            "terncyDimmerLightEffect".into(),
            3,
            vec![154, 0, 0x72, 0x01],
            Some(0x1228)
        )
    );
    let r = set(
        json!({}),
        "color_temperature_range_max_kelvin",
        json!("5000"),
    )
    .unwrap();
    assert_eq!(
        Json::Object(r.state),
        json!({"color_temperature_range_min_kelvin": 1600, "color_temperature_range_max_kelvin": 5000})
    );
    assert_eq!(
        sent(&def, &r.actions[0]).2,
        vec![200, 0, 0x71, 0x02],
        "{{min: 200, max: 625}}"
    );
    assert!(thrown(
        &set(json!({}), "color_temperature_range_min_kelvin", json!(8000)).unwrap_err(),
        "color_temperature_range_min_kelvin must be lower than color_temperature_range_max_kelvin"
    ));

    // powerCalibration {mode: 0, current: 1000, reserved: 0}
    let r = set(json!({}), "rated_max_current_ma", json!(1000.4)).unwrap();
    assert_eq!(Json::Object(r.state), json!({"rated_max_current_ma": 1000}));
    assert_eq!(
        sent(&def, &r.actions[0]),
        (
            "terncyDimmerPower".into(),
            8,
            vec![0, 0xe8, 0x03, 0, 0, 0, 0, 0, 0],
            Some(0x1228)
        )
    );
    assert!(thrown(
        &set(json!({}), "rated_max_current_ma", json!("x")).unwrap_err(),
        "rated_max_current_ma must be a number from 120 to 4950"
    ));

    let r = set(json!({}), "color_temperature_io_reversed", json!("ON")).unwrap();
    assert_eq!(
        Json::Object(r.state),
        json!({"color_temperature_io_reversed": true})
    );
    assert_eq!(
        write_of(&r.actions[0]),
        (
            "terncyDimmerLightEffect",
            &("xyRevertColorTempGpio".into(), Some(0x10), json!(true)),
            Some(0x1228)
        )
    );
    let r = set(json!({}), "light_up_curve", json!("slow_start")).unwrap();
    assert_eq!(
        Json::Object(r.state),
        json!({"light_up_curve": "slow_start"})
    );
    assert_eq!(
        write_of(&r.actions[0]),
        (
            "terncyDimmerLightEffect",
            &("xyLightUpCurve".into(), Some(0x20), json!(2)),
            Some(0x1228)
        )
    );

    let report = msg(
        "terncyDimmerLightEffect",
        "attributeReport",
        json!({"xyLightUpCurve": 1}),
    );
    assert_eq!(
        convert(&reg, &def, &dev, report),
        json!({"light_up_curve": "uniform"})
    );
}

#[test]
fn terncy_raw_clicks_motion_and_knob() {
    let reg = registry();
    let (def, dev) = terncy(&reg, "TERNCY-PP01", None);
    let motion = raw_from(1, &[13, 40, 18, 105, 4, 167, 0, 7]);
    assert_eq!(
        convert(&reg, &def, &dev, motion.clone()),
        json!({"occupancy": true, "action_side": "right", "side": "right"})
    );
    // fz.occupancy_with_timeout's timer: occupancy false after the 90 s default
    let dev_arc = Arc::new(dev.test_copy());
    let meta = Meta::new(&def, &dev_arc, reg.store(), &EMPTY, &EMPTY);
    let timers: Vec<_> = reg
        .respond(&def, &motion, &meta)
        .into_iter()
        .filter_map(|a| match a {
            Action::Timer { key, ms, .. } => Some((key, ms)),
            _ => None,
        })
        .collect();
    assert_eq!(timers, [("occupancy_timer_1".to_string(), 90_000)]);
    let click = raw_from(1, &[13, 40, 18, 104, 0, 8, 1]);
    assert!(reg.respond(&def, &click, &meta).is_empty());
    assert_eq!(
        convert(&reg, &def, &dev, click),
        json!({"action": "single"})
    );

    let (def, dev) = terncy(&reg, "TERNCY-SD01", None);
    let knob = msg(ADURO, "attributeReport", json!({"terncyRotation": 30}));
    assert_eq!(
        convert(&reg, &def, &dev, knob),
        json!({"action": "rotate", "action_direction": "clockwise", "action_number": 2.5})
    );
}
