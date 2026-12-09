//! The Lumi curtain motors: `lumi.fromZigbee.lumi_curtain_*`, `lumi.toZigbee.lumi_curtain_*` and
//! `lumiReadPositionOnReport` (lib/lumi.ts).

use serde_json::{Value as Json, json};

use super::*;
use crate::protocol::zcl::specific::closures_window_covering::Stop;

const ZNCLDJ11LM: &str = "lumi.curtain";
const ZNCLDJ12LM: &str = "lumi.curtain.hagl04";
const ZNCLDJ14LM: &str = "lumi.curtain.hagl07";

fn write(cluster: &str, attribute: &str, data_type: Option<u8>, value: Json) -> ZclAction {
    ZclAction::write(cluster, vec![(attribute.into(), data_type, value)])
}

fn read_position() -> Action {
    Action::Zcl(ZclAction::read("genAnalogOutput", ["presentValue"]))
}

fn set(model_id: &str, key: &str, value: Json) -> anyhow::Result<SetResult> {
    let reg = registry();
    let (def, dev) = lumi(&reg, model_id);
    set_with(&reg, &def, &dev, json!({}), json!({ key: value }), key)
}

/// `lumi_curtain_position`: 100 is open; ZNCLDJ12LM's reports of 0 and 2 are wrong and dropped.
#[test]
fn lumi_curtain_position() {
    let reg = registry();
    let (def, dev) = lumi(&reg, ZNCLDJ12LM);
    let position = |msg_type: &str, value: f64, options: Json| {
        let options = data(options);
        let dev = &Arc::new(dev.test_copy());
        let m = meta(&reg, &def, dev, &options, &EMPTY);
        let message = msg("genAnalogOutput", msg_type, json!({"presentValue": value}));
        Json::Object(reg.convert_from_zigbee(&def, &message, &m))
    };
    assert_eq!(position("attributeReport", 2.0, json!({})), json!({}));
    assert_eq!(
        position("readResponse", 2.0, json!({})),
        json!({"position": 2, "state": "OPEN"})
    );
    assert_eq!(
        position("readResponse", 0.0, json!({})),
        json!({"position": 0, "state": "CLOSE"})
    );
    assert_eq!(
        position("attributeReport", 33.456, json!({"invert_cover": true})),
        json!({"position": 66.539_999_999_999_99, "state": "OPEN"}),
        "100 - 33.46 in JavaScript"
    );
}

/// `lumi_curtain_position_tilt`: the lift percentage as it is (100 open), `lumi_curtain_status`
/// the motor.
#[test]
fn lumi_curtain_tilt_and_status() {
    let reg = registry();
    let (def, dev) = lumi(&reg, ZNCLDJ11LM);
    let lift = |v: u64| {
        let data = json!({"currentPositionLiftPercentage": v});
        convert(
            &reg,
            &def,
            &dev,
            msg("closuresWindowCovering", "attributeReport", data),
        )
    };
    assert_eq!(lift(30), json!({"position": 30, "state": "OPEN"}));
    assert_eq!(lift(0), json!({"position": 0, "state": "CLOSE"}));
    assert_eq!(lift(101), json!({}));

    let (def, dev) = lumi(&reg, ZNCLDJ14LM);
    let status = |v: u64| {
        let data = json!({"presentValue": v});
        convert(
            &reg,
            &def,
            &dev,
            msg("genMultistateOutput", "attributeReport", data),
        )
    };
    assert_eq!(
        status(1),
        json!({"motor_state": "opening", "running": true})
    );
    assert_eq!(
        status(2),
        json!({"motor_state": "stopped", "running": false})
    );
    assert_eq!(status(7), json!({"running": false}));
}

/// `lumi_curtain_position_state`: stop by command (ZNCLDJ14LM by `genMultistateOutput`), then a
/// position read except for ZNCLDJ11LM; a position writes `genAnalogOutput.presentValue`.
#[test]
fn lumi_curtain_position_state() {
    let stop = |model_id| set(model_id, "state", json!("STOP")).unwrap();
    let r = stop(ZNCLDJ12LM);
    assert_eq!(
        r.actions,
        [
            Action::Zcl(ZclAction::cluster_command(&Stop)),
            read_position()
        ]
    );
    assert!(r.state.is_empty());
    assert_eq!(
        stop(ZNCLDJ11LM).actions,
        [Action::Zcl(ZclAction::cluster_command(&Stop))]
    );
    let multistate = write("genMultistateOutput", "presentValue", None, json!(2));
    assert_eq!(
        stop(ZNCLDJ14LM).actions,
        [Action::Zcl(multistate), read_position()]
    );

    let r = set(ZNCLDJ12LM, "state", json!("open")).unwrap();
    let to = |v: u64| Action::Zcl(write("genAnalogOutput", "presentValue", None, json!(v)));
    assert_eq!(r.actions, [to(100)]);
    assert_eq!(r.state, data(json!({"position": 100})));
    let r = set(ZNCLDJ12LM, "position", json!(40)).unwrap();
    assert_eq!(r.actions, [to(40)]);
    assert_eq!(r.state, data(json!({"position": 40})));
    assert_eq!(
        set(ZNCLDJ12LM, "state", json!("toggle"))
            .unwrap_err()
            .to_string(),
        "Key 'toggle' not found in: [open, close, on, off]"
    );
}

/// `lumi_curtain_options`: ZNCLDJ11LM writes the 1025 buffer twice, ZNCLDJ12LM three flags.
#[test]
fn lumi_curtain_options() {
    let basic = |attribute: u16, data_type: u8, value: Json| {
        Action::Zcl(
            write("genBasic", &attribute.to_string(), Some(data_type), value).manufacturer(0x115f),
        )
    };
    let r = set(
        ZNCLDJ11LM,
        "options",
        json!({"reverse_direction": true, "hand_open": false}),
    )
    .unwrap();
    assert_eq!(
        r.actions,
        [
            basic(1025, 0x42, json!([7, 0, 2, 0, 1, 4, 1, 0x12])),
            basic(1025, 0x42, json!([7, 0, 8, 0, 1, 4, 1, 0x12])),
        ]
    );
    assert_eq!(
        r.state,
        data(json!({"options": {"reverse_direction": true, "hand_open": false}}))
    );
    let r = set(ZNCLDJ12LM, "options", json!({"reset_move": true})).unwrap();
    assert_eq!(
        r.actions,
        [
            basic(65320, 0x10, json!(false)),
            basic(65321, 0x10, json!(false)),
            basic(65319, 0x10, json!(0)),
        ]
    );
    assert_eq!(
        r.state,
        data(
            json!({"options": {"reverse_direction": false, "hand_open": true, "reset_move": true}})
        )
    );
    assert_eq!(
        set(ZNCLDJ12LM, "options", json!(1))
            .unwrap_err()
            .to_string(),
        "undefined is not a object, got number (1)"
    );
}

/// `numericAttributes2Payload` key 1025: the options buffer of ZNCLDJ11LM.
#[test]
fn lumi_curtain_options_report() {
    let reg = registry();
    let (def, dev) = lumi(&reg, ZNCLDJ11LM);
    let report = json!({"1025": "\u{7}\u{0}\u{1}\u{0}\u{0}\u{0}\u{0}\u{12}"});
    assert_eq!(
        convert(&reg, &def, &dev, msg("genBasic", "attributeReport", report)),
        json!({"options": {"reverse_direction": true, "hand_open": true}})
    );
}

/// `lumiReadPositionOnReport`: ZNCLDJ12LM re-reads after every position report, ZNCLDJ11LM
/// when attribute 1028 says the motor stopped.
#[test]
fn lumi_curtain_read_position_on_report() {
    let reg = registry();
    let respond = |model_id: &str, message: ZclMessage| {
        let (def, mut dev) = lumi(&reg, model_id);
        dev.ep_list = vec![1];
        let dev = &Arc::new(dev.test_copy());
        let m = meta(&reg, &def, dev, &EMPTY, &EMPTY);
        reg.respond(&def, &message, &m)
    };
    let read = Action::Optional(Box::new(Action::Zcl(
        ZclAction::read("genAnalogOutput", ["presentValue"]).endpoint(1),
    )));
    let report = msg(
        "genAnalogOutput",
        "attributeReport",
        json!({"presentValue": 2}),
    );
    assert_eq!(respond(ZNCLDJ12LM, report), std::slice::from_ref(&read));
    let stopped = msg("genBasic", "attributeReport", json!({"1028": 0}));
    assert_eq!(respond(ZNCLDJ11LM, stopped), [read]);
    let moving = msg("genBasic", "attributeReport", json!({"1028": 1}));
    assert_eq!(respond(ZNCLDJ11LM, moving), []);
}

/// `lumi_curtain_limits_calibration_ZNCLDJ14LM`: open / close move the motor to an end.
#[test]
fn lumi_curtain_limits_calibration() {
    let r = set(ZNCLDJ14LM, "limits_calibration", json!("open")).unwrap();
    let open = write("genMultistateOutput", "presentValue", None, json!(1)).manufacturer(0x115f);
    assert_eq!(r.actions, [Action::Zcl(open)]);
    assert!(r.state.is_empty());
    let r = set(ZNCLDJ14LM, "hand_open", json!(true)).unwrap();
    let hand_open = write("manuSpecificLumi", "curtainHandOpen", None, json!(0));
    assert_eq!(r.actions, [Action::Zcl(hand_open.manufacturer(0x115f))]);
}
