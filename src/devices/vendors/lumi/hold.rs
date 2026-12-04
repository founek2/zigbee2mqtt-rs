//! herdsman `lumi.fromZigbee.lumi_action_WXKG01LM`: the Mi wireless switch reports only a press
//! (`onOff: 0`) and a release (`onOff: 1`), or the click count of a multi click. A press without
//! a release within `hold_timeout` is a `hold`; the release after it is a `release` with its
//! duration. A hold expires after `hold_timeout_expire` when no release arrives.

use std::sync::Arc;

use serde_json::json;

use crate::devices::action::DeviceActions;
use crate::devices::converters::{fz, msg_processed, num, option_number};
use crate::devices::exposes::{Expose, access};
use crate::devices::{Action, Extend, MessageType, Payload, RespondImpl, Responder, number_json};
use crate::util::now_ms;

const TYPES: [MessageType; 2] = [MessageType::AttributeReport, MessageType::ReadResponse];
const STORE: &str = "lumi_wxkg01lm";

/// herdsman's `globalStore` values `timer` (a hold timer runs) and `hold` (time of the hold).
#[derive(Default)]
struct Press {
    timer: bool,
    hold: Option<i64>,
}

fn timer_key(endpoint: u8) -> String {
    format!("lumi_wxkg01lm_{endpoint}")
}

fn expire_key(endpoint: u8) -> String {
    format!("lumi_wxkg01lm_expire_{endpoint}")
}

fn action(name: &str) -> Payload {
    Payload::from_iter([("action".into(), json!(name))])
}

/// herdsman `options.x || default`: an unset or zero option is the default.
fn option_ms(meta: &crate::devices::Meta, name: &str, default: f64) -> u64 {
    let v = option_number(meta, name).filter(|v| *v != 0.0 && v.is_finite());
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a timeout in ms, clamped to be non-negative"
    )]
    let ms = v.unwrap_or(default).max(0.0) as u64;
    ms
}

fn options() -> Vec<Expose> {
    vec![
        Expose::numeric("hold_timeout", access::SET)
            .with_value_min(json!(0))
            .with_description(
                "The WXKG01LM only reports a button press and release.By default, a hold action is published when there is at least 1000 ms between both events. It could be that due to delays in the network the release message is received late. This causes a single click to be identified as a hold action. If you are experiencing this you can try experimenting with this option (e.g. set it to 2000) (value is in ms).",
            ),
        Expose::numeric("hold_timeout_expire", access::SET)
            .with_value_min(json!(0))
            .with_description(
                "Sometimes it happens that the button does not send a release. To avoid problems a release is automatically send after a timeout. The default timeout is 4000 ms, you can increase it with this option (value is in ms).",
            ),
    ]
}

/// The release of a press: `release` (with the hold's duration) or `single`.
fn release(meta: &crate::devices::Meta) -> Option<Payload> {
    let (hold, timer) = meta
        .store
        .with(&meta.device.ieee_addr, STORE, |s: &mut Press| {
            let r = (s.hold.take(), s.timer);
            s.timer = false;
            r
        });
    if let Some(start) = hold {
        let mut p = action("release");
        p.insert(
            "action_duration".into(),
            number_json((now_ms() - start) as f64),
        );
        return Some(p);
    }
    timer.then(|| action("single"))
}

/// The hold timer fired: publish `hold`, remember when, and forget it after `expire_ms`.
fn hold_fired(ieee: String, endpoint: u8, expire_ms: u64) -> Action {
    Action::ForDevice(DeviceActions(Arc::new(move |_, store, _| {
        store.with(&ieee, STORE, |s: &mut Press| {
            s.timer = false;
            s.hold = Some(now_ms());
        });
        let forget = ieee.clone();
        vec![
            Action::PublishState(action("hold")),
            Action::Timer {
                key: expire_key(endpoint),
                ms: expire_ms,
                action: Box::new(Action::ForDevice(DeviceActions(Arc::new(
                    move |_, store, _| {
                        store.with(&forget, STORE, |s: &mut Press| s.hold = None);
                        vec![]
                    },
                )))),
            },
        ]
    })))
}

pub fn fz_action_wxkg01lm() -> Extend {
    let convert = fz(
        "genOnOff",
        TYPES,
        options(),
        Arc::new(|msg, meta| {
            if msg_processed(msg, meta) {
                return None;
            }
            match num(&msg.data, "onOff") {
                Some(0.0) => {
                    meta.store
                        .with(&meta.device.ieee_addr, STORE, |s: &mut Press| {
                            s.timer = true;
                        });
                    None
                }
                Some(1.0) => release(meta),
                _ => {
                    let name = match num(&msg.data, "32768") {
                        Some(1.0) => "single",
                        Some(2.0) => "double",
                        Some(3.0) => "triple",
                        Some(4.0) => "quadruple",
                        _ => "many",
                    };
                    Some(action(name))
                }
            }
        }),
    );
    let responder = Responder {
        cluster: "genOnOff".into(),
        types: TYPES.to_vec(),
        respond: RespondImpl::Native(Arc::new(|msg, meta| match num(&msg.data, "onOff") {
            // a duplicate press was not recorded by the converter: no timer
            Some(0.0)
                if meta
                    .store
                    .with(&meta.device.ieee_addr, STORE, |s: &mut Press| s.timer) =>
            {
                let expire = option_ms(meta, "hold_timeout_expire", 4000.0);
                vec![Action::Timer {
                    key: timer_key(msg.endpoint),
                    ms: option_ms(meta, "hold_timeout", 1000.0),
                    action: Box::new(hold_fired(
                        meta.device.ieee_addr.clone(),
                        msg.endpoint,
                        expire,
                    )),
                }]
            }
            Some(1.0) => vec![Action::CancelTimers {
                key: timer_key(msg.endpoint),
            }],
            _ => vec![],
        })),
    };
    Extend {
        from_zigbee: vec![convert],
        responders: vec![responder],
        ..Default::default()
    }
}
