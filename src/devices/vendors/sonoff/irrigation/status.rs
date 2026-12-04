//! `irrigationScheduleStatus` (0x501f): the running schedule, 15 bytes when it starts or waits,
//! 21 bytes (with the actual end and amount) while it runs or when it ended.

use std::sync::Arc;

use serde_json::{Map, Value as Json, json};

use crate::database::DeviceRecord;
use crate::devices::converters::fz;
use crate::devices::exposes::{Expose, access};
use crate::devices::{Action, Extend, GetImpl, Payload, REPORT, ToZigbee, ZclAction, number_json};
use crate::js;
use crate::util::local_utc_offset_secs;

use super::super::CLUSTER;
use super::super::time::format_device_time;
use super::units::{amount_unit, bytes, composite_endpoints, from_endpoints, liters_per, unified};

const KEY: &str = "irrigation_schedule_status";
const STATUSES: [&str; 4] = ["start", "end", "running", "standby"];
const MODES: [&str; 3] = ["duration", "capacity", "duration_with_interval"];

fn exposes(
    has_flow_meter: bool,
    names: Option<&[String]>,
    device: Option<&DeviceRecord>,
) -> Vec<Expose> {
    let values = |v: &[&str]| v.iter().map(|s| json!(s)).collect();
    let text = |name: &str, d: &str| Expose::text(name, access::STATE).with_description(d);
    let modes: &[&str] = if has_flow_meter {
        &MODES
    } else {
        &["duration", "duration_with_interval"]
    };
    let mut base = Expose::composite(KEY, KEY, access::STATE_GET)
        .with_description("Irrigation schedule execution status")
        .with_feature(
            Expose::enumeration("schedule_status", access::STATE, values(&STATUSES))
                .with_description("Schedule status"),
        )
        .with_feature(
            Expose::numeric("schedule_index", access::STATE).with_description("Schedule index"),
        )
        .with_feature(
            Expose::enumeration(
                "schedule_type",
                access::STATE,
                values(&["automatic", "manual"]),
            )
            .with_description("Schedule type"),
        )
        .with_feature(
            Expose::enumeration("irrigation_mode", access::STATE, values(modes))
                .with_description("Irrigation mode"),
        )
        .with_feature(text("start_time", "Schedule start time"))
        .with_feature(text("expected_end_time", "Expected end time"))
        .with_feature(text("actual_end_time", "Actual end time"));
    if has_flow_meter {
        let units: &[&str] = if device.is_none() || unified(device) {
            &["us_gallon", "liter", "imperial_gallon"]
        } else {
            &["us_gallon", "liter"]
        };
        let amount = |name: &str, d: &str| Expose::numeric(name, access::STATE).with_description(d);
        base = base
            .with_feature(
                Expose::enumeration("irrigation_amount_unit", access::STATE, values(units))
                    .with_description("Irrigation amount unit"),
            )
            .with_feature(amount(
                "expected_irrigation_amount",
                "Expected irrigation amount",
            ))
            .with_feature(amount(
                "actual_irrigation_amount",
                "Actual irrigation amount",
            ));
    }
    let mut out = composite_endpoints(base, names);
    if has_flow_meter {
        let session = Expose::numeric("actual_irrigation_amount", access::STATE)
            .with_unit("L")
            .with_description(
                "Water volume reported for the current irrigation session; resets at session start",
            );
        out.extend(crate::devices::extends::expose_endpoints(session, names));
    }
    out
}

/// The status of an attribute value: the status object and the session volume in liters
/// (`None` when the device doesn't track it, `Some(Null)` when unknown).
fn parse(has_flow_meter: bool, a: &[u8], device: &DeviceRecord) -> Option<(Json, Option<Json>)> {
    let (&status, &index) = (a.first()?, a.get(1)?);
    let starting = status == 0 || status == 3;
    let running = status == 1 || status == 2;
    if !starting && !running {
        return None;
    }
    let need = if starting { 15 } else { 21 };
    if a.len() < need {
        let which = if starting {
            "start/standby"
        } else {
            "end/running"
        };
        tracing::error!(
            "irrigationScheduleStatus invalid length={}, expected>={need} for {which}",
            a.len()
        );
        return None;
    }
    let offset = local_utc_offset_secs();
    let time = |i: usize| {
        json!(format_device_time(
            i64::from(i32::from_be_bytes([a[i], a[i + 1], a[i + 2], a[i + 3]])),
            offset
        ))
    };
    let be16 = |i: usize| u16::from_be_bytes([a[i], a[i + 1]]);
    let mode = MODES.get(usize::from(a[3])).copied();
    let mode = if has_flow_meter {
        mode.unwrap_or("duration")
    } else if mode == Some("duration_with_interval") {
        "duration_with_interval"
    } else {
        "duration"
    };
    let mut s = Map::new();
    s.insert(
        "schedule_status".into(),
        json!(STATUSES[usize::from(status)]),
    );
    s.insert("schedule_index".into(), json!(index));
    if let Some(t) = ["automatic", "manual"].get(usize::from(a[2])) {
        s.insert("schedule_type".into(), json!(t));
    }
    s.insert("irrigation_mode".into(), json!(mode));
    s.insert("start_time".into(), time(4));
    s.insert("expected_end_time".into(), time(8));
    s.insert(
        "actual_end_time".into(),
        if starting { Json::Null } else { time(12) },
    );
    let unit_at = if starting { 12 } else { 16 };
    let unit = amount_unit(a[unit_at], Some(device));
    let actual = (!starting).then(|| be16(19));
    let mut session = None;
    if has_flow_meter {
        if let Some(unit) = unit {
            s.insert("irrigation_amount_unit".into(), json!(unit));
        }
        s.insert(
            "expected_irrigation_amount".into(),
            json!(be16(unit_at + 1)),
        );
        s.insert(
            "actual_irrigation_amount".into(),
            actual.map_or(Json::Null, |v| json!(v)),
        );
        session = Some(match (actual, unit) {
            (Some(v), Some(u)) => number_json(f64::from(v) * liters_per(u)),
            _ => Json::Null,
        });
    }
    Some((Json::Object(s), session))
}

/// `sonoffExtend.irrigationScheduleStatus(hasFlowMeter, endpointNames)`
pub fn irrigation_schedule_status(
    has_flow_meter: bool,
    endpoint_names: Option<Vec<String>>,
) -> Extend {
    let names = endpoint_names.clone();
    let from_zigbee = fz(
        CLUSTER,
        REPORT,
        vec![],
        Arc::new(move |msg, meta| {
            let value = msg
                .data
                .get("irrigationScheduleStatus")
                .filter(|v| js::truthy(v))?;
            if !from_endpoints(names.as_deref(), meta, msg) {
                return None;
            }
            let (status, session) = parse(has_flow_meter, &bytes(value)?, meta.device)?;
            let mut out = Payload::new();
            if let Some(session) = session {
                out.insert(meta.postfix("actual_irrigation_amount", msg), session);
            }
            out.insert(meta.postfix(KEY, msg), status);
            Some(out)
        }),
    );
    let read = Action::Zcl(ZclAction::read(CLUSTER, ["irrigationScheduleStatus"]));
    let names = endpoint_names.clone();
    Extend {
        dynamic_exposes: vec![Arc::new(move |device, _| {
            exposes(has_flow_meter, names.as_deref(), device)
        })],
        from_zigbee: vec![from_zigbee],
        to_zigbee: vec![ToZigbee {
            endpoints: endpoint_names,
            keys: vec![KEY.into()],
            options: vec![],
            set: None,
            get: Some(GetImpl::Native(Arc::new(move |_, _| {
                Ok(vec![read.clone()])
            }))),
        }],
        ..Default::default()
    }
}
