//! Lumi motion sensors only report motion: `lumi_occupancy`, `lumi_occupancy_illuminance` and
//! `lumi_illuminance` publish `occupancy: false` themselves after a timeout.

use std::sync::Arc;

use serde_json::{Value as Json, json};

use crate::devices::converters::{fz, num, occupancy_timers, option_number};
use crate::devices::exposes::presets;
use crate::devices::{Extend, Meta, Payload, REPORT, RespondImpl, Responder, number_json};

/// The state's `detection_interval` (else `default`); the `occupancy_timeout` option when it is at
/// least that, else the interval + 2 s.
fn timeout(meta: &Meta, default: f64) -> f64 {
    let interval = meta
        .state
        .get("detection_interval")
        .map_or(default, |v| match v {
            Json::Number(n) => n.as_f64().unwrap_or(f64::NAN),
            Json::String(s) => s.trim().parse().unwrap_or(f64::NAN),
            Json::Null => 0.0,
            Json::Bool(b) => f64::from(u8::from(*b)),
            _ => f64::NAN,
        });
    match option_number(meta, "occupancy_timeout") {
        Some(o) if o >= interval => o,
        _ => interval + 2.0,
    }
}

fn extend(
    cluster: &str,
    options: Vec<crate::devices::exposes::Expose>,
    detected: fn(&Payload) -> bool,
    payload: fn(&Payload) -> Payload,
    timeout_secs: fn(&Meta) -> f64,
) -> Extend {
    let from_zigbee = fz(
        cluster,
        REPORT,
        options,
        Arc::new(move |msg, _| detected(&msg.data).then(|| payload(&msg.data))),
    );
    let responder = Responder {
        cluster: cluster.into(),
        types: REPORT.to_vec(),
        respond: RespondImpl::Native(Arc::new(move |msg, meta| {
            if !detected(&msg.data) {
                return vec![];
            }
            occupancy_timers(meta, msg.endpoint, timeout_secs(meta))
        })),
    };
    Extend {
        from_zigbee: vec![from_zigbee],
        responders: vec![responder],
        ..Default::default()
    }
}

fn occupied() -> Payload {
    Payload::from_iter([("occupancy".into(), json!(true))])
}

/// `lumi_occupancy` (`msOccupancySensing`, RTCGQ13LM): timeout from `detection_interval`
/// (default 60 s).
pub fn occupancy() -> Extend {
    extend(
        "msOccupancySensing",
        vec![
            presets::occupancy_timeout_2(),
            presets::no_occupancy_since_true(),
        ],
        |data| num(data, "occupancy") == Some(1.0),
        |_| occupied(),
        |meta| timeout(meta, 60.0),
    )
}

/// `lumi_occupancy_illuminance` (`manuSpecificLumi` `illuminance`): the illuminance is offset by
/// 65536, values above 130536 come in the dark (zigbee2mqtt#12596).
pub fn occupancy_illuminance() -> Extend {
    extend(
        "manuSpecificLumi",
        vec![
            presets::occupancy_timeout_2(),
            presets::no_occupancy_since_true(),
        ],
        |data| data.contains_key("illuminance"),
        |data| {
            let raw = num(data, "illuminance").unwrap_or(f64::NAN);
            let illuminance = if raw > 130_536.0 { 0.0 } else { raw - 65536.0 };
            let mut p = occupied();
            p.insert("illuminance".into(), number_json(illuminance));
            p
        },
        |meta| {
            let default = if meta.model == "RTCGQ14LM" {
                30.0
            } else {
                60.0
            };
            timeout(meta, default)
        },
    )
}

/// `lumi_illuminance` (`msIlluminanceMeasurement`, RTCGQ11LM): there is no illuminance without
/// movement, so it also counts as occupancy (`fz.occupancy_with_timeout`, default 90 s).
pub fn illuminance() -> Extend {
    extend(
        "msIlluminanceMeasurement",
        vec![],
        |_| true,
        |data| {
            let mut p = occupied();
            // `payload.illuminance = undefined` is left out
            if let Some(v) = data.get("measuredValue") {
                p.insert("illuminance".into(), v.clone());
            }
            p
        },
        |meta| option_number(meta, "occupancy_timeout").unwrap_or(90.0),
    )
}
