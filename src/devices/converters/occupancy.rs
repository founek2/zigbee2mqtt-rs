//! Occupancy sensors that only report motion: herdsman `fz.occupancy_with_timeout` and the timers
//! it starts (`occupancy: false` after a timeout, `utils.noOccupancySince(.., "start")`).

use std::sync::Arc;

use serde_json::json;

use crate::devices::converters::{fz, num};
use crate::devices::exposes::presets;
use crate::devices::{Action, Extend, Meta, Payload, REPORT, RespondImpl, Responder};
use protocol::js;

/// `options[key] != null ? Number(options[key]) : ..`: `None` when unset or `null`, otherwise
/// JavaScript's `Number` (NaN for a value that isn't numeric).
pub(crate) fn option_number(meta: &Meta, key: &str) -> Option<f64> {
    meta.options
        .get(key)
        .filter(|v| !v.is_null())
        .map(js::number)
}

/// The timers of a detected occupancy on `endpoint`: `{occupancy: false}` after `timeout_secs`
/// (none for 0), restarting `no_occupancy_since` when that option is set.
pub(crate) fn occupancy_timers(meta: &Meta, endpoint: u8, timeout_secs: f64) -> Vec<Action> {
    let mut actions = clear_after("occupancy", endpoint, timeout_secs);
    actions.extend(no_occupancy_since(meta, endpoint, true));
    actions
}

/// `{<property>: false}` after `timeout_secs` under the timer `<property>_timer_<endpoint>`
/// (cancelling the running one; none for 0).
pub(crate) fn clear_after(property: &str, endpoint: u8, timeout_secs: f64) -> Vec<Action> {
    let payload = Payload::from_iter([(property.into(), json!(false))]);
    publish_after(
        format!("{property}_timer_{endpoint}"),
        timeout_secs,
        payload,
    )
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
