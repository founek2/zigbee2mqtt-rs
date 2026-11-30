//! Tuya power measurement: `tuya.fz.TS011F_electrical_measurement` and
//! `tuya.modernExtend.electricityMeasurementPoll`.

use std::sync::Arc;

use serde_json::{Value as Json, json};

use crate::devices::converters::{fz_electrical_measurement, read};
use crate::devices::exposes::presets;
use crate::devices::{
    Action, DeviceCondition, Extend, FromZigbee, FzImpl, Meta, Payload, Poll, RespondImpl,
    Responder, ZclMessage,
};

/// Which measurements a poll reads: always, never, or on matching devices (herdsman's
/// `(device) => ...` predicates).
#[derive(Clone, Debug, Default, PartialEq)]
pub enum PollWhen {
    Always,
    #[default]
    Never,
    If(DeviceCondition),
}

impl PollWhen {
    pub(super) fn wrap(&self, action: Action) -> Option<Action> {
        match self {
            Self::Always => Some(action),
            Self::Never => None,
            Self::If(condition) => Some(Action::IfDevice {
                condition: condition.clone(),
                actions: vec![action],
                otherwise: vec![],
            }),
        }
    }
}

/// `tuya.modernExtend.electricityMeasurementPoll({electricalMeasurement, metering})`
pub fn electricity_measurement_poll(
    electrical_measurement: &PollWhen,
    metering: &PollWhen,
) -> Extend {
    let actions = [
        electrical_measurement.wrap(read(
            "haElectricalMeasurement",
            &["rmsVoltage", "rmsCurrent", "activePower"],
        )),
        metering.wrap(read("seMetering", &["currentSummDelivered"])),
    ]
    .into_iter()
    .flatten()
    .map(|a| a.with_default_endpoint(1))
    .collect();
    Extend {
        options: vec![presets::measurement_poll_interval()],
        poll: vec![Poll {
            interval_secs: 60,
            option: Some("measurement_poll_interval".into()),
            actions,
        }],
        ..Default::default()
    }
}

/// `tuya.fz.TS011F_electrical_measurement` as an extend (converter + responder), e.g. for
/// `m.electricityMeter({fzElectricalMeasurement})`.
pub fn ts011f_electrical_measurement() -> Extend {
    let (fz, responder) = fz_ts011f_electrical_measurement();
    Extend {
        from_zigbee: vec![fz],
        responders: vec![responder],
        ..Default::default()
    }
}

/// `(state key, haElectricalMeasurement attribute ID)` whose 0 values are delayed.
const DELAYED: [(&str, u16); 3] = [("power", 0x050b), ("current", 0x0508), ("voltage", 0x0505)];
const ELECTRICAL_MEASUREMENT: u16 = 0x0b04;

/// `tuya.fz.TS011F_electrical_measurement`: `fz.electrical_measurement`, but a 0 is only
/// published when no other value follows within twice the minimum reporting interval + 1 s (it
/// may be an invalid measurement), and power is 0 while the plug is off. The responder runs the
/// timers.
pub fn fz_ts011f_electrical_measurement() -> (FromZigbee, Responder) {
    let base = fz_electrical_measurement();
    let FzImpl::Native(inner) = base.convert.clone() else {
        unreachable!("fz_electrical_measurement is native")
    };
    let respond_inner = inner.clone();
    let fz = FromZigbee {
        convert: FzImpl::Native(Arc::new(move |msg, meta| {
            let mut result = inner(msg, meta).unwrap_or_default();
            for (key, _) in DELAYED {
                if result.get(key).and_then(Json::as_f64) == Some(0.0) {
                    result.remove(key);
                }
            }
            // the device takes long to report power 0; when off it can be assumed
            if meta.state.get("state").and_then(Json::as_str) == Some("OFF") {
                result.insert("power".into(), json!(0));
            }
            (!result.is_empty()).then_some(result)
        })),
        ..base.clone()
    };
    let responder = Responder {
        cluster: base.cluster,
        types: base.types,
        respond: RespondImpl::Native(Arc::new(move |msg, meta| {
            let result = respond_inner(msg, meta).unwrap_or_default();
            zero_timers(&result, msg, meta)
        })),
    };
    (fz, responder)
}

fn zero_timers(result: &Payload, msg: &ZclMessage, meta: &Meta) -> Vec<Action> {
    let mut actions = vec![];
    for (key, attribute) in DELAYED {
        let Some(value) = result.get(key) else {
            continue;
        };
        let timer = format!("ts011f_zero_{key}_{}", msg.endpoint);
        actions.push(Action::CancelTimers { key: timer.clone() });
        if value.as_f64() != Some(0.0) {
            continue;
        }
        let min = min_report_interval(meta, msg.endpoint, attribute).unwrap_or(5);
        let mut payload = Payload::from_iter([(key.to_string(), value.clone())]);
        // with no current there is no power either
        if key == "current" {
            payload.insert("power".into(), json!(0));
        }
        actions.push(Action::Timer {
            key: timer,
            ms: (min * 2 + 1) * 1000,
            action: Box::new(Action::PublishState(payload)),
        });
    }
    actions
}

/// The configured minimum reporting interval of a haElectricalMeasurement attribute.
fn min_report_interval(meta: &Meta, endpoint: u8, attribute: u16) -> Option<u64> {
    meta.device
        .endpoint(endpoint)?
        .configured_reportings
        .iter()
        .find(|r| r["cluster"] == json!(ELECTRICAL_MEASUREMENT) && r["attrId"] == json!(attribute))?
        .get("minRepIntval")?
        .as_u64()
}
