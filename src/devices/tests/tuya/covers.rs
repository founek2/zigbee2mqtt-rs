//! Tuya datapoint covers: herdsman's `legacy.fromZigbee.tuya_cover`,
//! `legacy.toZigbee.tuya_cover_control` / `tuya_cover_options` and TS0601_cover_1's tilt.

use serde_json::{Value as Json, json};

use super::*;

fn report(dps: Json) -> ZclMessage {
    msg(
        "manuSpecificTuya",
        "commandDataReport",
        json!({"seq": 1, "dpValues": dps}),
    )
}

/// A VALUE datapoint (4 bytes, big endian).
fn value_dp(dp: u8, value: u32) -> Json {
    json!({"dp": dp, "datatype": 2, "data": value.to_be_bytes()})
}

fn cover(reg: &Registry, manufacturer: &str) -> (Arc<Definition>, DeviceRecord) {
    let dev = tuya_device("TS0601", manufacturer);
    let def = reg.find_device(&dev).expect("TS0601_cover_1");
    (def, dev)
}

/// The datapoint frame after the sequence number: `[dp, type, len_hi, len_lo, data..]`.
fn frames(actions: &[Action]) -> Vec<Vec<u8>> {
    actions
        .iter()
        .map(|a| {
            let (cluster, id, payload) = command_of(a);
            assert_eq!((cluster, id), ("manuSpecificTuya", 0x00));
            payload[2..].to_vec()
        })
        .collect()
}

#[test]
fn legacy_cover_reports_position_like_herdsman() {
    let reg = registry();
    let (def, dev) = cover(&reg, "_TZE200_5zbp6j0u");
    let state = |dps| convert(&reg, &def, &dev, report(dps));
    assert_eq!(
        state(json!([value_dp(2, 30)])),
        json!({"running": true, "position": 30, "state": "OPEN"})
    );
    assert_eq!(
        state(json!([value_dp(3, 0)])),
        json!({"running": false, "position": 0, "state": "CLOSE"})
    );
    // not calibrated yet: no position
    assert_eq!(state(json!([value_dp(3, 0xc8)])), json!({"running": false}));
    assert_eq!(
        state(json!([value_dp(105, 200)])),
        json!({"motor_speed": 200})
    );
    // only _TZE204_wzre8hu2 has a slat angle
    assert_eq!(state(json!([value_dp(21, 45)])), json!({}));

    // coverPositionInvert
    let (def, dev) = cover(&reg, "_TZE200_xuzcvlku");
    assert_eq!(
        convert(&reg, &def, &dev, report(json!([value_dp(3, 30)]))),
        json!({"running": false, "position": 70, "state": "OPEN"})
    );
}

/// Not all covers report arrival: `running: false` is published 3 s after the last move report.
#[test]
fn legacy_cover_running_timer() {
    let reg = registry();
    let (def, dev) = cover(&reg, "_TZE200_5zbp6j0u");
    let empty = Payload::new();
    let meta = tuya_meta(&reg, &def, &dev, &empty, None);
    let cancel = Action::CancelTimers {
        key: "running_timer_1".into(),
    };
    assert_eq!(
        reg.respond(&def, &report(json!([value_dp(2, 30)])), &meta),
        vec![
            cancel.clone(),
            Action::Timer {
                key: "running_timer_1".into(),
                ms: 3000,
                action: Box::new(Action::PublishState(Payload::from_iter([(
                    "running".into(),
                    json!(false)
                )]))),
            }
        ]
    );
    assert_eq!(
        reg.respond(&def, &report(json!([value_dp(3, 30)])), &meta),
        vec![cancel]
    );
}

#[test]
fn legacy_cover_control_and_options_like_herdsman() {
    let reg = registry();
    let (def, dev) = cover(&reg, "_TZE200_5zbp6j0u");
    let set = |payload: Json, key: &str| set_with(&reg, &def, &dev, json!({}), payload, key);
    let r = set(json!({"position": 30}), "position").unwrap();
    assert_eq!(frames(&r.actions), [vec![2, 2, 0, 4, 0, 0, 0, 30]]);
    assert!(r.state.is_empty());
    // default state enums: close 2, open 0, stop 1
    let r = set(json!({"state": "CLOSE"}), "state").unwrap();
    assert_eq!(frames(&r.actions), [vec![1, 4, 0, 1, 2]]);
    let r = set(json!({"state": "stop"}), "state").unwrap();
    assert_eq!(frames(&r.actions), [vec![1, 4, 0, 1, 1]]);
    assert_eq!(
        set(json!({"position": 101}), "position")
            .unwrap_err()
            .to_string(),
        "Tuya_cover_control: Curtain motor position is out of range"
    );
    assert_eq!(
        set(json!({"state": "TOGGLE"}), "state")
            .unwrap_err()
            .to_string(),
        "Tuya_cover_control: Invalid command received"
    );
    let r = set(
        json!({"options": {"reverse_direction": true, "motor_speed": 120}}),
        "options",
    )
    .unwrap();
    assert_eq!(
        frames(&r.actions),
        [vec![5, 4, 0, 1, 1], vec![105, 2, 0, 4, 0, 0, 0, 120]]
    );
    assert_eq!(
        set(json!({"options": {"motor_speed": 256}}), "options")
            .unwrap_err()
            .to_string(),
        "Tuya_cover_control: Motor speed is out of range"
    );

    // coverPositionInvert, coverStateOverride
    let (def, dev) = cover(&reg, "_TZE200_wmcdj3aq");
    let set = |payload: Json, key: &str| set_with(&reg, &def, &dev, json!({}), payload, key);
    let r = set(json!({"position": 30}), "position").unwrap();
    assert_eq!(frames(&r.actions), [vec![2, 2, 0, 4, 0, 0, 0, 70]]);
    let r = set(json!({"state": "CLOSE"}), "state").unwrap();
    assert_eq!(frames(&r.actions), [vec![1, 4, 0, 1, 0]]);
}

/// `TS0601_cover_1_tilt`: the slat angle on datapoint 21, 0-180°.
#[test]
fn ts0601_cover_1_tilt_like_herdsman() {
    let reg = registry();
    let (def, dev) = cover(&reg, "_TZE204_wzre8hu2");
    assert_eq!(
        convert(&reg, &def, &dev, report(json!([value_dp(21, 45)]))),
        json!({"tilt": 25, "flip_angle": 45})
    );
    assert_eq!(
        convert(&reg, &def, &dev, report(json!([value_dp(21, 250)]))),
        json!({"tilt": 100, "flip_angle": 180})
    );
    let set = |payload: Json, key: &str| set_with(&reg, &def, &dev, json!({}), payload, key);
    let r = set(json!({"tilt": 50}), "tilt").unwrap();
    assert_eq!(frames(&r.actions), [vec![21, 2, 0, 4, 0, 0, 0, 90]]);
    assert_eq!(Json::Object(r.state), json!({"tilt": 50, "flip_angle": 90}));
    let r = set(json!({"flip_angle": 200}), "flip_angle").unwrap();
    assert_eq!(frames(&r.actions), [vec![21, 2, 0, 4, 0, 0, 0, 180]]);
    assert_eq!(
        Json::Object(r.state),
        json!({"tilt": 100, "flip_angle": 180})
    );
    assert!(
        set(json!({"tilt": "abc"}), "tilt")
            .unwrap_err()
            .to_string()
            .contains("'tilt' is not a number, got string (abc)")
    );
}
