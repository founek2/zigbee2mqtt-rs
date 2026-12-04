//! Occupancy sensors that only report motion: herdsman `fz.occupancy_with_timeout` and the timers
//! it starts (`occupancy: false` after a timeout, `utils.noOccupancySince(.., "start")`).

use std::sync::Arc;

use serde_json::{Value as Json, json};

use crate::devices::converters::{fz, num};
use crate::devices::exposes::presets;
use crate::devices::{Action, Extend, Meta, Payload, REPORT, RespondImpl, Responder};
use crate::js;

/// `Number(value)` of an option: a number, or a numeric string.
pub(crate) fn option_number(meta: &Meta, key: &str) -> Option<f64> {
    match meta.options.get(key)? {
        Json::Number(n) => n.as_f64(),
        Json::String(s) if s.trim().is_empty() => Some(0.0),
        Json::String(s) => s.trim().parse().ok(),
        Json::Bool(b) => Some(f64::from(u8::from(*b))),
        _ => None,
    }
}

/// The timers of a detected occupancy on `endpoint`: `{occupancy: false}` after `timeout_secs`
/// (none for 0), restarting `no_occupancy_since` when that option is set.
pub(crate) fn occupancy_timers(meta: &Meta, endpoint: u8, timeout_secs: f64) -> Vec<Action> {
    let mut actions = occupancy_timeout(endpoint, timeout_secs);
    actions.extend(no_occupancy_since(meta, endpoint, true));
    actions
}

/// `{occupancy: false}` after `timeout_secs` (cancelling the running one; none for 0).
fn occupancy_timeout(endpoint: u8, timeout_secs: f64) -> Vec<Action> {
    let payload = Payload::from_iter([("occupancy".into(), json!(false))]);
    publish_after(format!("occupancy_timer_{endpoint}"), timeout_secs, payload)
}

/// Publishes `payload` after `timeout_secs`, cancelling the timer running under `key` (only
/// cancelling for 0): herdsman's `clearTimeout(globalStore.getValue(..)); setTimeout(publish)`.
pub(crate) fn publish_after(key: String, timeout_secs: f64, payload: Payload) -> Vec<Action> {
    let mut actions = vec![Action::CancelTimers { key: key.clone() }];
    if timeout_secs != 0.0 {
        actions.push(Action::Timer {
            key,
            ms: millis(timeout_secs),
            action: Box::new(Action::PublishState(payload)),
        });
    }
    actions
}

/// `utils.noOccupancySince(endpoint, options, publish, start ? "start" : "stop")`: "start"
/// (re)starts a timer per `no_occupancy_since` entry, "stop" cancels them.
fn no_occupancy_since(meta: &Meta, endpoint: u8, start: bool) -> Vec<Action> {
    // `if (options?.no_occupancy_since)`: an empty list still cancels the running timers
    let Some(since) = meta
        .options
        .get("no_occupancy_since")
        .filter(|v| js::truthy(v))
    else {
        return vec![];
    };
    let key = format!("no_occupancy_since_{endpoint}");
    let mut actions = vec![Action::CancelTimers { key: key.clone() }];
    if start {
        for s in since.as_array().into_iter().flatten() {
            let Some(secs) = s.as_f64() else { continue };
            actions.push(Action::Timer {
                key: key.clone(),
                ms: millis(secs),
                action: Box::new(Action::PublishState(Payload::from_iter([(
                    "no_occupancy_since".into(),
                    s.clone(),
                )]))),
            });
        }
    }
    actions
}

/// `setTimeout` milliseconds (fractions dropped, negative as 0).
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "milliseconds of a timer, clamped at 0"
)]
fn millis(secs: f64) -> u64 {
    (secs * 1000.0).max(0.0) as u64
}

/// `fz.occupancy_with_timeout`: `{occupancy: true}` for `occupancy: 1`, cleared after the
/// `occupancy_timeout` option (default 90 s).
pub fn occupancy_with_timeout() -> Extend {
    let detected = |data: &Payload| num(data, "occupancy") == Some(1.0);
    let from_zigbee = fz(
        "msOccupancySensing",
        REPORT,
        vec![
            presets::occupancy_timeout(),
            presets::no_occupancy_since_true(),
        ],
        Arc::new(move |msg, _| {
            detected(&msg.data).then(|| Payload::from_iter([("occupancy".into(), json!(true))]))
        }),
    );
    let responder = Responder {
        cluster: "msOccupancySensing".into(),
        types: REPORT.to_vec(),
        respond: RespondImpl::Native(Arc::new(move |msg, meta| {
            if !detected(&msg.data) {
                return vec![];
            }
            let timeout = option_number(meta, "occupancy_timeout").unwrap_or(90.0);
            occupancy_timers(meta, msg.endpoint, timeout)
        })),
    };
    Extend {
        from_zigbee: vec![from_zigbee],
        responders: vec![responder],
        ..Default::default()
    }
}

/// `fz.occupancy`: sensors reporting both motion start and stop (`occupancy % 2 > 0`);
/// `no_occupancy_since` counts from the end of the motion.
pub fn fz_occupancy() -> Extend {
    let occupied = |data: &Payload| Some(num(data, "occupancy")? % 2.0 > 0.0);
    let from_zigbee = fz(
        "msOccupancySensing",
        REPORT,
        vec![presets::no_occupancy_since_false()],
        Arc::new(move |msg, _| {
            let o = occupied(&msg.data)?;
            Some(Payload::from_iter([("occupancy".into(), json!(o))]))
        }),
    );
    let responder = Responder {
        cluster: "msOccupancySensing".into(),
        types: REPORT.to_vec(),
        respond: RespondImpl::Native(Arc::new(move |msg, meta| {
            occupied(&msg.data)
                .map_or_else(Vec::new, |o| no_occupancy_since(meta, msg.endpoint, !o))
        })),
    };
    Extend {
        from_zigbee: vec![from_zigbee],
        responders: vec![responder],
        ..Default::default()
    }
}

/// `fz.ias_occupancy_alarm_1_with_timeout`: `fz.ias_occupancy_alarm_1` plus
/// `{occupancy: false}` after the `occupancy_timeout` option (default 90 s) from every message.
pub fn ias_occupancy_alarm_1_with_timeout() -> Extend {
    let types = crate::devices::command_types(["statusChangeNotification"]).to_vec();
    let mut from_zigbee = super::fz_ias_alarm_1("occupancy", false, false);
    from_zigbee.options = vec![presets::occupancy_timeout()];
    let responder = Responder {
        cluster: "ssIasZone".into(),
        types,
        respond: RespondImpl::Native(Arc::new(|msg, meta| {
            let timeout = option_number(meta, "occupancy_timeout").unwrap_or(90.0);
            occupancy_timeout(msg.endpoint, timeout)
        })),
    };
    Extend {
        from_zigbee: vec![from_zigbee],
        responders: vec![responder],
        ..Default::default()
    }
}
