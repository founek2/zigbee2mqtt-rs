//! herdsman `lumi.fromZigbee.lumi_action` (genOnOff reports of buttons) and
//! `lumi_action_multistate` (genMultistateInput: cubes, wireless and wall switches).

use std::sync::Arc;

use serde_json::json;

use crate::devices::converters::{fz, msg_processed, num};
use crate::devices::{
    Action, Extend, FromZigbee, MessageType, Payload, REPORT, RespondImpl, Responder, ZclMessage,
    number_json,
};

fn action(a: impl Into<String>) -> Payload {
    let mut p = Payload::new();
    p.insert("action".into(), json!(a.into()));
    p
}

/// Per endpoint: whether the last action was a hold, and the action to publish before a release.
#[derive(Default)]
struct HoldState {
    hold: std::collections::HashMap<u8, bool>,
    pending: std::collections::HashMap<u8, String>,
}

/// `lumi_action` (`genOnOff` `attributeReport`), with the responder publishing the extra action
/// of a release (QBKG03LM / QBKG22LM / QBKG04LM / QBKG21LM): `hold_release` after a hold, else
/// `single`, before the returned `release`.
pub fn fz_action() -> Extend {
    let convert = fz(
        "genOnOff",
        [MessageType::AttributeReport],
        vec![],
        Arc::new(|msg, meta| {
            let model = meta.model;
            let data = &msg.data;
            let wall = [
                "QBKG04LM", "QBKG11LM", "QBKG21LM", "QBKG03LM", "QBKG12LM", "QBKG22LM",
            ];
            if wall.contains(&model) && data.get("61440").is_some_and(crate::util::js_truthy) {
                return None;
            }
            if model == "WXKG11LM" {
                return wxkg11lm_clicks(data);
            }
            if ["QBKG21LM", "QBKG04LM"].contains(&model) && msg.endpoint != 4 {
                return None;
            }
            let mapping: &[(u8, &str)] = match model {
                "QBKG03LM" | "QBKG12LM" | "QBKG22LM" => &[(4, "left"), (5, "right"), (6, "both")],
                "WXKG02LM_rev1" | "WXKG02LM_rev2" | "WXKG07LM" => {
                    &[(1, "left"), (2, "right"), (3, "both")]
                }
                _ => &[],
            };
            let hold_release = ["QBKG03LM", "QBKG22LM", "QBKG04LM", "QBKG21LM"].contains(&model);
            let name = match (hold_release, num(data, "onOff")) {
                (true, Some(0.0)) => "hold",
                (true, Some(1.0)) => "release",
                (true, Some(2.0)) => "double",
                (false, Some(0.0 | 1.0)) => "single",
                // `${undefined}`
                _ => "undefined",
            };
            let button = mapping
                .iter()
                .find(|(ep, _)| *ep == msg.endpoint)
                .map_or(String::new(), |(_, b)| format!("_{b}"));
            meta.store.with(
                &meta.device.ieee_addr,
                "lumi_action",
                |s: &mut HoldState| {
                    let was_hold = s.hold.insert(msg.endpoint, name == "hold") == Some(true);
                    if name == "release" {
                        let first = if was_hold { "hold_release" } else { "single" };
                        s.pending.insert(msg.endpoint, format!("{first}{button}"));
                    }
                },
            );
            Some(action(format!("{name}{button}")))
        }),
    );
    let responder = Responder {
        cluster: "genOnOff".into(),
        types: vec![MessageType::AttributeReport],
        respond: RespondImpl::Native(Arc::new(|msg, meta| {
            let pending = meta.store.with(
                &meta.device.ieee_addr,
                "lumi_action",
                |s: &mut HoldState| s.pending.remove(&msg.endpoint),
            );
            pending
                .map(|a| vec![Action::PublishBefore(action(a))])
                .unwrap_or_default()
        })),
    };
    Extend {
        from_zigbee: vec![convert],
        responders: vec![responder],
        ..Default::default()
    }
}

fn wxkg11lm_clicks(data: &Payload) -> Option<Payload> {
    let clicks = if data.get("onOff").is_some_and(crate::util::js_truthy) {
        Some(1.0)
    } else if data.get("32768").is_some_and(crate::util::js_truthy) {
        num(data, "32768")
    } else {
        None
    };
    let name = match clicks? {
        1.0 => "single",
        2.0 => "double",
        3.0 => "triple",
        4.0 => "quadruple",
        _ => return None,
    };
    Some(action(name))
}

/// Opple switches assume a release 5 s after a hold (they send none after 5 s).
const OPPLE: [&str; 4] = ["WXKG04LM", "WXCJKG11LM", "WXCJKG12LM", "WXCJKG13LM"];

/// `lumi_action_multistate` (`genMultistateInput`), with the responder publishing the Opple
/// switches' assumed release.
pub fn fz_action_multistate() -> (FromZigbee, Responder) {
    let convert = fz(
        "genMultistateInput",
        REPORT,
        vec![],
        Arc::new(|msg, meta| {
            if msg_processed(msg, meta) {
                return None;
            }
            let value = num(&msg.data, "presentValue");
            match meta.model {
                "MFKZQ01LM" => cube(value?),
                "CTP-R01" => cube_t1_pro(value?),
                model => switch_action(model, msg, value),
            }
        }),
    );
    let responder = Responder {
        cluster: "genMultistateInput".into(),
        types: REPORT.to_vec(),
        respond: RespondImpl::Native(Arc::new(|msg, meta| {
            if !OPPLE.contains(&meta.model) {
                return vec![];
            }
            let key = format!("lumi_opple_hold_{}", msg.endpoint);
            let mut actions = vec![Action::CancelTimers { key: key.clone() }];
            if num(&msg.data, "presentValue") == Some(0.0) {
                let release = action(format!("button_{}_release", msg.endpoint));
                actions.push(Action::Timer {
                    key,
                    ms: 5000,
                    action: Box::new(Action::PublishState(release)),
                });
            }
            actions
        })),
    };
    (convert, responder)
}

/// MFKZQ01LM: side 5 has the Mi logo, side 3 the battery door.
fn cube(v: f64) -> Option<Payload> {
    let mut p = Payload::new();
    let mut set = |k: &str, n: f64| {
        p.insert(k.into(), number_json(n));
    };
    let name = match v {
        0.0 => "shake",
        1.0 => "throw",
        2.0 => "wakeup",
        3.0 => "fall",
        v if v >= 512.0 => {
            set("side", v - 512.0);
            "tap"
        }
        v if v >= 256.0 => {
            set("side", v - 256.0);
            "slide"
        }
        v if v >= 128.0 => {
            set("side", v - 128.0);
            "flip180"
        }
        v if v >= 64.0 => {
            let (from, to) = (((v - 64.0) / 8.0).floor(), v % 8.0);
            for (k, n) in [
                ("action_from_side", from),
                ("action_to_side", to),
                ("action_side", to),
                ("from_side", from),
                ("to_side", to),
                ("side", to),
            ] {
                set(k, n);
            }
            "flip90"
        }
        // `result ? result : null`: nothing to publish
        _ => return None,
    };
    let mut out = action(name);
    out.extend(p);
    Some(out)
}

/// CTP-R01 (cube T1 Pro).
fn cube_t1_pro(v: f64) -> Option<Payload> {
    let mut p = Payload::new();
    let mut set = |k: &str, n: f64| {
        p.insert(k.into(), number_json(n));
    };
    let name = match v {
        0.0 => "shake",
        1.0 => "throw",
        2.0 => "1_min_inactivity",
        4.0 => "hold",
        v if v >= 1024.0 => {
            set("side", v - 1023.0);
            "flip_to_side"
        }
        v if v >= 512.0 => {
            set("side", v - 511.0);
            "tap"
        }
        v if v >= 256.0 => {
            set("side", v - 255.0);
            "slide"
        }
        v if v >= 128.0 => {
            set("side", v - 127.0);
            set("action_from_side", 7.0 - v + 127.0);
            "flip180"
        }
        v if v >= 64.0 => {
            set("side", (v % 8.0) + 1.0);
            set("action_from_side", ((v - 64.0) / 8.0).floor() + 1.0);
            "flip90"
        }
        _ => return None,
    };
    let mut out = action(name);
    out.extend(p);
    Some(out)
}

fn action_name(model: &str, v: f64) -> Option<&'static str> {
    let opple_like = [
        "WXKG13LM",
        "WXKG04LM",
        "WXCJKG11LM",
        "WXCJKG12LM",
        "WXCJKG13LM",
    ];
    #[expect(
        clippy::cast_possible_truncation,
        reason = "lookup keys are small integers"
    )]
    let k = (v.fract() == 0.0).then_some(v as i64)?;
    Some(match k {
        0 => "hold",
        1 => "single",
        2 => "double",
        3 => "triple",
        255 => "release",
        16 if model == "WXKG12LM" => "hold",
        17 if model == "WXKG12LM" => "release",
        18 if model == "WXKG12LM" => "shake",
        5 if opple_like.contains(&model) => "quintuple",
        6 if opple_like.contains(&model) => "many",
        _ => return None,
    })
}

fn button_lookup(model: &str) -> Option<&'static [(u8, &'static str)]> {
    Some(match model {
        "WXKG02LM_rev2" | "WXKG07LM" | "WXKG15LM" | "WXKG17LM" | "WXKG22LM" => {
            &[(1, "left"), (2, "right"), (3, "both")]
        }
        "QBKG12LM" | "QBKG24LM" => &[(5, "left"), (6, "right"), (7, "both")],
        "QBKG39LM" | "QBKG41LM" | "WS-EUK02" | "WS-EUK04" | "QBKG18LM" | "QBKG20LM"
        | "QBKG28LM" | "QBKG31LM" | "ZNQBKG25LM" => &[(41, "left"), (42, "right"), (51, "both")],
        "QBKG25LM" | "QBKG26LM" | "QBKG29LM" | "QBKG32LM" | "QBKG33LM" | "QBKG34LM"
        | "ZNQBKG31LM" | "ZNQBKG26LM" => &[
            (41, "left"),
            (42, "center"),
            (43, "right"),
            (51, "left_center"),
            (52, "left_right"),
            (53, "center_right"),
            (61, "all"),
        ],
        "ZNQBKG39LM" => &[(1, "top"), (2, "bottom")],
        "ZNQBKG40LM" => &[(1, "top"), (2, "center"), (3, "bottom")],
        "ZNQBKG41LM" => &[(1, "top"), (2, "center"), (3, "bottom"), (4, "wireless")],
        "WS-USC02" | "WS-USC04" => &[(41, "top"), (42, "bottom"), (51, "both")],
        _ => return None,
    })
}

/// Mini switches, Opple and wall switches.
fn switch_action(model: &str, msg: &ZclMessage, value: Option<f64>) -> Option<Payload> {
    // `${undefined}` where the lookup has no entry
    let name = value
        .and_then(|v| action_name(model, v))
        .unwrap_or("undefined");
    if OPPLE.contains(&model) {
        return Some(action(format!("button_{}_{name}", msg.endpoint)));
    }
    match button_lookup(model) {
        Some(buttons) => {
            let (_, button) = buttons.iter().find(|(ep, _)| *ep == msg.endpoint)?;
            Some(action(format!("{name}_{button}")))
        }
        // `{action: undefined}`: the key disappears when serialized, nothing to publish
        None if name == "undefined" => None,
        None => Some(action(name)),
    }
}

/// `lumi_action_on` / `lumi_action_off`: Opple switches in command mode, `on` is the second
/// button's single press and `off` the first's.
pub fn fz_action_command(on: bool) -> FromZigbee {
    let (command, name) = if on {
        ("on", "button_2_single")
    } else {
        ("off", "button_1_single")
    };
    fz(
        "genOnOff",
        [MessageType::command(command)],
        vec![],
        Arc::new(move |msg, meta| (!msg_processed(msg, meta)).then(|| action(name))),
    )
}

/// `lumi_action_analog` (`genAnalogInput`): the cubes' rotation angle, left below 0.
pub fn fz_action_analog() -> FromZigbee {
    fz(
        "genAnalogInput",
        REPORT,
        vec![],
        Arc::new(|msg, meta| {
            if !["MFKZQ01LM", "CTP-R01"].contains(&meta.model) {
                return None;
            }
            // `undefined < 0` is false; `Math.floor(undefined * 100)` is NaN (null)
            let value = num(&msg.data, "presentValue").unwrap_or(f64::NAN);
            let turn = if value < 0.0 {
                "rotate_left"
            } else {
                "rotate_right"
            };
            let angle = number_json((value * 100.0).floor() / 100.0);
            let mut p = action(turn);
            if meta.model == "MFKZQ01LM" {
                p.insert("angle".into(), angle.clone());
            }
            p.insert("action_angle".into(), angle);
            Some(p)
        }),
    )
}
