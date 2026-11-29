//! Opple wireless switches in command mode (WXCJKG12LM / WXCJKG13LM): level and color temperature
//! commands turned back into button actions (`lumi_action_step`, `_move`, `_stop`,
//! `_step_color_temp`, `_move_color_temp`).

use std::collections::HashMap;
use std::sync::Arc;
use std::time::Instant;

use serde_json::json;

use crate::devices::converters::{fz, msg_processed, num};
use crate::devices::{FromZigbee, MessageType, Meta, Payload, ZclMessage};

/// The button held per endpoint and since when (herdsman `globalStore` key `button`).
type Held = HashMap<u8, (String, Instant)>;

fn hold(meta: &Meta, msg: &ZclMessage, button: &str) {
    meta.store.with(
        &meta.device.ieee_addr,
        "lumi_opple_button",
        |h: &mut Held| {
            h.insert(msg.endpoint, (button.to_string(), Instant::now()));
        },
    );
}

/// The held button and the milliseconds since it was pressed; it stays stored, as in herdsman.
fn held(meta: &Meta, msg: &ZclMessage) -> Option<(String, u64)> {
    meta.store.with(
        &meta.device.ieee_addr,
        "lumi_opple_button",
        |h: &mut Held| {
            h.get(&msg.endpoint).map(|(b, start)| {
                let ms = u64::try_from(start.elapsed().as_millis()).unwrap_or(u64::MAX);
                (b.clone(), ms)
            })
        },
    )
}

fn action(a: String) -> Payload {
    Payload::from_iter([("action".into(), json!(a))])
}

fn command(
    cluster: &str,
    name: &str,
    convert: fn(&ZclMessage, &Meta) -> Option<Payload>,
) -> FromZigbee {
    fz(
        cluster,
        [MessageType::command(name)],
        vec![],
        Arc::new(move |msg, meta| {
            if msg_processed(msg, meta) {
                return None;
            }
            convert(msg, meta)
        }),
    )
}

/// `lumi_action_step`: step down is button 4, up button 3.
pub fn fz_action_step() -> FromZigbee {
    command("genLevelCtrl", "step", |msg, _| {
        let button = if num(&msg.data, "stepmode") == Some(0.0) {
            "4"
        } else {
            "3"
        };
        Some(action(format!("button_{button}_single")))
    })
}

/// `lumi_action_move`: holding button 4 (down) or 3.
pub fn fz_action_move() -> FromZigbee {
    command("genLevelCtrl", "move", |msg, meta| {
        let button = if num(&msg.data, "movemode") == Some(0.0) {
            "4"
        } else {
            "3"
        };
        hold(meta, msg, button);
        Some(action(format!("button_{button}_hold")))
    })
}

/// `lumi_action_stop`: the release of the held button, with how long it was held.
pub fn fz_action_stop() -> FromZigbee {
    command("genLevelCtrl", "stop", |msg, meta| {
        let (button, ms) = held(meta, msg)?;
        let mut p = action(format!("button_{button}_release"));
        p.insert("action_duration".into(), json!(ms));
        Some(p)
    })
}

/// `lumi_action_step_color_temp`: double clicks of buttons 3 / 4 on WXCJKG12LM, single clicks of
/// buttons 5 / 6 on WXCJKG13LM.
pub fn fz_action_step_color_temp() -> FromZigbee {
    command("lightingColorCtrl", "stepColorTemp", |msg, meta| {
        let up = num(&msg.data, "stepmode") == Some(1.0);
        let a = match (meta.model == "WXCJKG12LM", up) {
            (true, true) => "3_double",
            (true, false) => "4_double",
            (false, true) => "5_single",
            (false, false) => "6_single",
        };
        Some(action(format!("button_{a}")))
    })
}

/// `lumi_action_move_color_temp`: hold of buttons 5 / 6 (`movemode` 3 is 6), released with
/// `movemode` 0. A release without a hold throws in herdsman: nothing is published.
pub fn fz_action_move_color_temp() -> FromZigbee {
    command("lightingColorCtrl", "moveColorTemp", |msg, meta| {
        let mode = num(&msg.data, "movemode");
        if mode == Some(0.0) {
            let (button, ms) = held(meta, msg)?;
            let mut p = action(format!("button_{button}_release"));
            p.insert("duration".into(), json!(ms));
            p.insert("action_duration".into(), json!(ms));
            return Some(p);
        }
        let button = if mode == Some(3.0) { "6" } else { "5" };
        hold(meta, msg, button);
        Some(action(format!("button_{button}_hold")))
    })
}
