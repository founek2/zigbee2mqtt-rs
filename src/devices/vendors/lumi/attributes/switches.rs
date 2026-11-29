//! Switch and plug keys of `numericAttributes2Payload` (`0x0200` and up).

use anyhow::Result;
use serde_json::{Value as Json, json};

use super::{Cx, names, one};
use crate::devices::utils::{assert_number, get_from_lookup};
use crate::devices::{Payload, number_json, precision_round};
use crate::js;

pub(super) fn switch_keys(cx: &Cx, k: u32, v: &Json, p: &mut Payload) -> Result<()> {
    let flag = |p: &mut Payload, key: &str| {
        p.insert(key.into(), json!(one(v)));
    };
    match k {
        512 if cx.is(&["ZNCZ15LM", "QBCZ14LM", "QBCZ15LM", "SP-EUC01"]) => {
            p.insert(
                "button_lock".into(),
                json!(if one(v) { "OFF" } else { "ON" }),
            );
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
            p.insert(
                "overload_protection".into(),
                number_json(precision_round(assert_number(v, None)?, 2)),
            );
        }
        550 => {
            let mode = if one(v) { "relay_and_usb" } else { "relay" };
            p.insert("button_switch_mode".into(), json!(mode));
        }
        // aqara z1 lock relay
        645 => flag(p, "lock_relay"),
        1028 => {
            let table = if cx.meta.options.get("invert_cover").is_some_and(js::truthy) {
                names(&[(0, "stopped"), (1, "closing"), (2, "opening")])
            } else {
                names(&[(0, "stopped"), (1, "opening"), (2, "closing")])
            };
            p.insert("motor_state".into(), get_from_lookup(v, &table)?.clone());
            p.insert("running".into(), json!(js::truthy(v)));
        }
        1289 => {
            let m = get_from_lookup(v, &names(&[(1, "dual_ct"), (2, "rgb"), (3, "rgbw")]))?.clone();
            p.insert("dimmer_mode".into(), m);
        }
        _ => {}
    }
    Ok(())
}
