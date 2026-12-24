//! IAS ACE keypads and remotes: `fz.command_arm(_with_transaction)`, `fz.command_emergency` /
//! `command_panic`, `tz.arm_mode` and the answers to the keypad (`m.iasGetPanelStatusResponse`,
//! `m.iasArmCommandDefaultResponse`). Values from herdsman-converters' JavaScript.

use serde_json::{Value as Json, json};

use super::*;
use crate::{Answer, CommandKey, CommandPayload};

fn ace(command: &str, data: Json) -> ZclMessage {
    msg("ssIasAce", command, data)
}

/// The response actions (other responders add timers): (endpoint, answer).
fn answers(actions: &[Action]) -> Vec<(Option<u8>, Answer)> {
    actions
        .iter()
        .filter_map(|a| match a {
            Action::Zcl(ZclAction::Response {
                endpoint,
                cluster,
                answer,
            }) => {
                assert_eq!(cluster, "ssIasAce");
                Some((*endpoint, answer.clone()))
            }
            _ => None,
        })
        .collect()
}

fn panel(command: u8, payload: [u8; 4], tsn: Option<u8>) -> Answer {
    Answer::command(command, payload.to_vec(), tsn)
}

#[test]
fn arm_actions() {
    let reg = registry();
    let dev = device("KEYPAD001");
    let def = reg.find_device(&dev).expect("KEYPAD001");
    let arm = ace(
        "commandArm",
        json!({"armmode": 3, "code": "1234", "zoneid": 0}),
    );
    let tsn = arm.tsn;
    assert_eq!(
        convert(&reg, &def, &dev, arm),
        json!({"action": "arm_all_zones", "action_code": "1234", "action_zone": 0,
            "action_transaction": tsn})
    );
    // a mode herdsman's table doesn't name: no action
    assert_eq!(
        convert(
            &reg,
            &def,
            &dev,
            ace(
                "commandArm",
                json!({"armmode": 11, "code": "", "zoneid": 0})
            )
        ),
        json!({"action_code": "", "action_zone": 0, "action_transaction": tsn + 1})
    );
    assert_eq!(
        convert(&reg, &def, &dev, ace("commandPanic", json!({}))),
        json!({"action": "panic"})
    );
    // fz.command_arm: no transaction
    let dev = device("LDSENK09");
    let def = reg.find_device(&dev).expect("LDSENK09");
    let arm = ace(
        "commandArm",
        json!({"armmode": 0, "code": "", "zoneid": 23}),
    );
    assert_eq!(
        convert(&reg, &def, &dev, arm),
        json!({"action": "disarm", "action_code": "", "action_zone": 23})
    );
    let dev = device("TS0218");
    let def = reg.find_device(&dev).expect("TS0218");
    assert_eq!(
        convert(&reg, &def, &dev, ace("commandEmergency", json!({}))),
        json!({"action": "emergency"})
    );
}

/// `m.iasArmCommandDefaultResponse`: a default response with SUCCESS to the `arm` command, with
/// its transaction number.
#[test]
fn arm_command_default_response() {
    let reg = registry();
    let dev = device("LDSENK09");
    let def = reg.find_device(&dev).expect("LDSENK09");
    let arm = ace("commandArm", json!({"armmode": 1, "code": "", "zoneid": 0}));
    let tsn = arm.tsn;
    let d = Arc::new(dev.test_copy());
    let meta = Meta::new(&def, &d, reg.store(), &EMPTY, &EMPTY);
    assert_eq!(
        answers(&reg.respond(&def, &arm, &meta)),
        [(
            Some(1),
            Answer::Default {
                command: 0,
                status: 0,
                tsn
            }
        )]
    );
}

fn arm_mode(
    reg: &Registry,
    def: &Definition,
    dev: &DeviceRecord,
    value: Json,
) -> anyhow::Result<SetResult> {
    let message = data(json!({ "arm_mode": value.clone() }));
    let dev = &Arc::new(dev.test_copy());
    let meta = Meta::new(def, dev, reg.store(), &EMPTY, &EMPTY).for_set(&message);
    Ok(reg.convert_set(def, "arm_mode", &value, &meta)?)
}

/// `tz.arm_mode` sets the panel status (`panelStatusChanged`, a new transaction) and keeps it
/// for the keypad's `getPanelStatus` (answered with its transaction); with `transaction` it
/// answers the `arm` command with `armRsp` and changes nothing.
#[test]
fn arm_mode_and_panel_status() {
    let reg = registry();
    let dev = device("KEYPAD001");
    let def = reg.find_device(&dev).expect("KEYPAD001");
    let get_panel_status = || {
        let m = ace("commandGetPanelStatus", json!({}));
        let tsn = m.tsn;
        let d = Arc::new(dev.test_copy());
        let meta = Meta::new(&def, &d, reg.store(), &EMPTY, &EMPTY);
        (answers(&reg.respond(&def, &m, &meta)), tsn)
    };
    // nothing set yet: no answer
    assert_eq!(get_panel_status().0, []);

    // exit delay of 30.4 s (rounded), audible notification 1
    let r = arm_mode(
        &reg,
        &def,
        &dev,
        json!({"mode": "exit_delay", "delay": 30.4, "audiblenotif": 1}),
    )
    .unwrap();
    assert!(r.state.is_empty());
    assert_eq!(
        answers(&r.actions),
        [(Some(1), panel(0x04, [4, 30, 1, 0], None))]
    );
    let (answer, tsn) = get_panel_status();
    match &answer[..] {
        [
            (
                Some(1),
                Answer::Command {
                    command: CommandKey::Id(0x05),
                    payload: CommandPayload::Bytes(payload),
                    tsn: Some(t),
                },
            ),
        ] => {
            assert_eq!(*t, tsn);
            // the seconds left of the delay
            assert_eq!(payload[0], 4);
            assert!((29..=30).contains(&payload[1]), "{payload:?}");
            assert_eq!(payload[2..], [1, 0]);
        }
        other => panic!("{other:?}"),
    }

    // a delay only counts for exit / entry delay; no audible notification
    let r = arm_mode(
        &reg,
        &def,
        &dev,
        json!({"mode": "arm_all_zones", "delay": 999}),
    )
    .unwrap();
    assert_eq!(
        answers(&r.actions),
        [(Some(1), panel(0x04, [3, 0, 0, 0], None))]
    );
    let (answer, tsn) = get_panel_status();
    assert_eq!(answer, [(Some(1), panel(0x05, [3, 0, 0, 0], Some(tsn)))]);

    // the answer to an arm command: notification names, the command's transaction
    let r = arm_mode(
        &reg,
        &def,
        &dev,
        json!({"mode": "invalid_code", "transaction": 12}),
    )
    .unwrap();
    assert!(r.state.is_empty());
    assert_eq!(
        answers(&r.actions),
        [(Some(1), Answer::command(0x00, vec![4], Some(12)))]
    );
    // the panel status stays
    let (answer, tsn) = get_panel_status();
    assert_eq!(answer, [(Some(1), panel(0x05, [3, 0, 0, 0], Some(tsn)))]);
}

#[test]
fn arm_mode_errors() {
    let reg = registry();
    let dev = device("KEYPAD001");
    let def = reg.find_device(&dev).expect("KEYPAD001");
    let error = |value: Json| arm_mode(&reg, &def, &dev, value).unwrap_err().to_string();
    assert_eq!(
        error(json!({"mode": "arming"})),
        "Unsupported mode: 'arming', should be one of: disarm,arm_day_zones,arm_night_zones,\
         arm_all_zones,exit_delay,entry_delay,not_ready,in_alarm,arming_stay,arming_night,arming_away"
    );
    // with a transaction: the notification names
    assert_eq!(
        error(json!({"mode": "exit_delay", "transaction": 3})),
        "Unsupported mode: 'exit_delay', should be one of: disarm,arm_day_zones,arm_night_zones,\
         arm_all_zones,invalid_code,not_ready,already_disarmed"
    );
    assert_eq!(
        error(json!({"mode": "already_disarmed"})),
        "Unsupported mode: 'already_disarmed', should be one of: disarm,arm_day_zones,\
         arm_night_zones,arm_all_zones,exit_delay,entry_delay,not_ready,in_alarm,arming_stay,\
         arming_night,arming_away"
    );
    assert_eq!(
        error(json!({})),
        "Unsupported mode: 'undefined', should be one of: disarm,arm_day_zones,arm_night_zones,\
         arm_all_zones,exit_delay,entry_delay,not_ready,in_alarm,arming_stay,arming_night,arming_away"
    );
    assert_eq!(
        error(json!({"mode": "entry_delay", "delay": 300})),
        "Invalid delay value: 300 (expected 0 to 255)"
    );
    assert_eq!(
        error(json!({"mode": "disarm", "audiblenotif": -1})),
        "Invalid audiblenotif value: -1 (expected 0 to 255)"
    );
    assert_eq!(
        error(json!("disarm")),
        r#"arm_mode is not a object, got string ("disarm")"#
    );
}

/// 3400-D: herdsman's panel status is 0x80 (armed) unless disarmed or in exit delay.
#[test]
fn arm_mode_of_the_3400_d() {
    let reg = registry();
    let dev = device("3400-D");
    let def = reg.find_device(&dev).expect("3400-D");
    for (mode, status) in [
        ("disarm", 0x00),
        ("exit_delay", 0x00),
        ("arm_day_zones", 0x80),
        ("in_alarm", 0x80),
    ] {
        let r = arm_mode(&reg, &def, &dev, json!({ "mode": mode })).unwrap();
        assert_eq!(
            answers(&r.actions),
            [(Some(1), panel(0x04, [status, 0, 0, 0], None))],
            "{mode}"
        );
    }
}

/// Develco KEYZB-110 (`develco.tz.arm_mode`): `tz.arm_mode` with `audiblenotif: 1` unless the
/// set gives one.
#[test]
fn develco_keypad_arm_mode_is_audible_by_default() {
    let reg = registry();
    let dev = device("KEPZB-110");
    let def = reg.find_device(&dev).expect("KEPZB-110");
    // the panel status the set sends
    let set = |value| {
        let r = arm_mode(&reg, &def, &dev, value).unwrap();
        answers(&r.actions)
            .into_iter()
            .map(|(_, a)| a)
            .collect::<Vec<_>>()
    };
    let sent = set(json!({"mode": "exit_delay", "delay": 30}));
    assert_eq!(sent, [panel(0x04, [4, 30, 1, 0], None)]);
    let sent = set(json!({"mode": "arm_all_zones", "audiblenotif": 0}));
    assert_eq!(sent, [panel(0x04, [3, 0, 0, 0], None)]);
    // not an object: herdsman's assertObject
    let error = arm_mode(&reg, &def, &dev, json!("arm_all_zones")).unwrap_err();
    assert!(error.to_string().contains("arm_mode"), "{error}");
}
