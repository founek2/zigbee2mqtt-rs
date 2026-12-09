//! Switch and plug keys of `numericAttributes2Payload` (`0x0200` and up).

use anyhow::Result;
use serde_json::{Value as Json, json};

use super::{Cx, names, one};
use crate::devices::utils::{assert_number, get_from_lookup};
use crate::devices::{Payload, PayloadExt, number_json, precision_round};
use protocol::js;
use protocol::types::OnOff;

pub(super) fn switch_keys(cx: &Cx, k: u32, v: &Json, p: &mut Payload) -> Result<()> {
    let flag = |p: &mut Payload, key: &str| {
        p.insert(key.into(), json!(one(v)));
    };
    match k {
        512 if cx.is(&["ZNCZ15LM", "QBCZ14LM", "QBCZ15LM", "SP-EUC01"]) => {
            p.set("button_lock", OnOff::from(!one(v)));
        }
        512 => {
            let m = get_from_lookup(v, &names(&[(1, "control_relay"), (0, "decoupled")]))?.clone();
            p.insert(cx.meta.postfix("operation_mode", cx.msg), m);
        }
        513 => flag(p, "power_outage_memory"),
        514 => flag(p, "auto_off"),
        515 => flag(p, "led_disabled_night"),
        519 => flag(p, "consumer_connected"),
        523 => {
            p.set(
                "overload_protection",
                number_json(precision_round(assert_number(v, None)?, 2)),
            );
        }
        550 => {
            let mode = if one(v) { "relay_and_usb" } else { "relay" };
            p.set("button_switch_mode", mode);
        }
        // aqara z1 lock relay
        645 => flag(p, "lock_relay"),
        1025 if cx.is(&["ZNCLBL01LM"]) => p.set("hand_open", !js::truthy(v)),
        // the curtain options: they only update once the curtain knows its position
        1025 => {
            let byte = |i: usize, b: char| v.as_str().and_then(|s| s.chars().nth(i)) == Some(b);
            let mut options = p
                .get("options")
                .and_then(Json::as_object)
                .cloned()
                .unwrap_or_default();
            options.set("reverse_direction", byte(2, '\u{1}'));
            options.set("hand_open", byte(5, '\0'));
            p.set("options", Json::Object(options));
        }
        1028 => {
            let table = if crate::devices::extends::invert_cover(cx.meta) {
                names(&[(0, "stopped"), (1, "closing"), (2, "opening")])
            } else {
                names(&[(0, "stopped"), (1, "opening"), (2, "closing")])
            };
            p.set("motor_state", get_from_lookup(v, &table)?.clone());
            p.set("running", json!(js::truthy(v)));
        }
        1289 => {
            let m = get_from_lookup(v, &names(&[(1, "dual_ct"), (2, "rgb"), (3, "rgbw")]))?.clone();
            p.set("dimmer_mode", m);
        }
        _ => {}
    }
    Ok(())
}
