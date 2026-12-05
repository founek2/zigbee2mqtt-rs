//! Irrigation history (`readSWVZFRecord`): command 0x00 `readRecord` asks for the past 24 hours
//! (hourly), 30 days (daily, in 3 or 5 packets) or 6 months (monthly) of irrigation duration and
//! volume. herdsman keeps the requests and the packets in module caches for 5 seconds; here they
//! live in the converter store.

use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;
use std::time::{Duration, Instant};

use serde_json::{Map, Value as Json, json};

use crate::devices::converters::fz;
use crate::devices::exposes::{Expose, access};
use crate::devices::utils::assert_object;
use crate::devices::{
    Action, Extend, MessageType, Meta, Payload, SetImpl, SetResult, ToZigbee, ZclAction,
};
use crate::util::local_utc_offset_secs;

use super::super::CLUSTER;
use super::super::helpers::{parse_raw_command, state};
use super::super::time::{UTC_EPOCH, format_utc, parse_iso_with_offset, shift_months};

const KEY: &str = "read_swvzf_records";
const STORE: &str = "sonoff_swvzf_records";
const TYPES: [&str; 3] = ["24_hours", "30_days", "6_months"];
const EXPIRE: Duration = Duration::from_secs(5);

#[derive(Clone, Copy)]
struct Request {
    start_utc: i64,
    offset: i64,
    updated: Instant,
}

/// Requests per sub command and the packets of a multi packet answer (one per device).
#[derive(Default)]
struct Reads {
    requests: HashMap<u8, Request>,
    packets: Option<(BTreeMap<u8, Vec<Json>>, Instant)>,
}

/// The shape of one answer: channels and whether there is a volume.
#[derive(Clone, Copy)]
struct Shape {
    has_flow_meter: bool,
    channels: usize,
}

impl Shape {
    /// `parseHistoryRecords`: `sub` 0 has 3 byte records (minutes, volume u16), the others 5
    /// (minutes u16, volume u24); intervals start at `start`.
    fn records(self, sub: u8, data: &[u8], start: i64, offset: i64) -> Vec<Json> {
        let size = if sub == 0 { 3 } else { 5 };
        let interval = size * self.channels;
        let mut out = vec![];
        let mut from = start;
        for chunk in data.chunks_exact(interval) {
            let to = match sub {
                0 => from + 3600,
                1 => from + 86400,
                _ => shift_months(from, 1, offset),
            };
            for (c, r) in chunk.chunks_exact(size).enumerate() {
                let (duration, volume) = if sub == 0 {
                    (u32::from(r[0]), u32::from(u16::from_be_bytes([r[1], r[2]])))
                } else {
                    (
                        u32::from(u16::from_be_bytes([r[0], r[1]])),
                        u32::from_be_bytes([0, r[2], r[3], r[4]]),
                    )
                };
                let mut record = Map::new();
                record.insert("duration".into(), json!(duration));
                record.insert("start".into(), json!(format_utc(from, offset)));
                record.insert("end".into(), json!(format_utc(to, offset)));
                if self.channels == 2 {
                    record.insert("channel".into(), json!((c + 1).to_string()));
                }
                if self.has_flow_meter {
                    record.insert("volume".into(), json!(volume));
                }
                out.push(Json::Object(record));
            }
            from = to;
        }
        out
    }
}

/// The aligned record bytes of at most `max` intervals.
fn aligned(payload: &[u8], max: usize, interval: usize) -> &[u8] {
    let sliced = &payload[..payload.len().min(max * interval)];
    &sliced[..sliced.len() - sliced.len() % interval]
}

/// `cacheMultiPacketRecords`: the combined records once packets 0..expected all arrived.
fn collect(
    reads: &mut Reads,
    index: u8,
    records: Vec<Json>,
    expected: u8,
    sub: u8,
    now: Instant,
) -> Option<Json> {
    let fresh = reads
        .packets
        .as_ref()
        .is_some_and(|(_, t)| now - *t <= EXPIRE);
    if !fresh {
        reads.packets = Some((BTreeMap::new(), now));
    }
    let (packets, updated) = reads.packets.as_mut()?;
    packets.insert(index, records);
    *updated = now;
    if !(0..expected).all(|i| packets.contains_key(&i)) {
        return None;
    }
    let combined: Vec<Json> = (0..expected)
        .flat_map(|i| packets.remove(&i).unwrap_or_default())
        .collect();
    reads.packets = None;
    reads.requests.remove(&sub);
    Some(Json::Array(combined))
}

/// The 30 day packet `index`: its record bytes and day offset, `None` when malformed.
fn thirty_days(shape: Shape, index: u8, payload: &[u8]) -> Option<(Vec<u8>, i64)> {
    let invalid = |what: String| {
        tracing::info!("readSWVZFRecord invalid {what}");
        None
    };
    let day_count = usize::from(*payload.first()?);
    if shape.channels == 1 {
        if index > 2 {
            return None;
        }
        if index < 2 {
            if !payload.len().is_multiple_of(5) {
                return invalid(format!(
                    "30_days payloadLen={} recordIndex={index}",
                    payload.len()
                ));
            }
            if payload.len() / 5 != 10 {
                return invalid(format!(
                    "fixed dayCount={} recordIndex={index}",
                    payload.len() / 5
                ));
            }
            return Some((payload.to_vec(), i64::from(index) * 10));
        }
        if !(payload.len() - 1).is_multiple_of(5) {
            return invalid(format!(
                "30_days payloadLen={} recordIndex=2",
                payload.len()
            ));
        }
        if !(8..=11).contains(&day_count) {
            return invalid(format!("dayCount={day_count} recordIndex=2"));
        }
        let actual = (payload.len() - 1) / 5;
        if actual != day_count {
            tracing::info!(
                "readSWVZFRecord dayCount mismatch dayCount={day_count} actualCount={actual} recordIndex=2"
            );
            return None;
        }
        return Some((payload[1..].to_vec(), 20));
    }
    if index > 4 {
        return None;
    }
    let interval = 10;
    if index < 4 {
        if payload.len() < 7 * interval {
            return invalid(format!(
                "30_days payloadLen={} recordIndex={index}",
                payload.len()
            ));
        }
        return Some((payload[..7 * interval].to_vec(), i64::from(index) * 7));
    }
    if day_count > 3 {
        return invalid(format!("dayCount={day_count} recordIndex=4"));
    }
    let expected = 1 + day_count * interval;
    if payload.len() < expected {
        return invalid(format!(
            "30_days payloadLen={} recordIndex=4",
            payload.len()
        ));
    }
    Some((payload[1..expected].to_vec(), 28))
}

/// The hourly records of the past 24 hours: one packet, or two (12 hours each) from the dual valve.
fn twenty_four_hours(
    shape: Shape,
    reads: &mut Reads,
    request: Request,
    index: u8,
    payload: &[u8],
    now: Instant,
) -> Option<Payload> {
    let (expected, per_packet) = if shape.channels == 2 {
        (2, 12)
    } else {
        (1, 24)
    };
    if index >= expected {
        return None;
    }
    let data = aligned(payload, per_packet, shape.channels * 3);
    if data.is_empty() {
        return None;
    }
    if shape.channels == 2 {
        let start = request.start_utc + i64::from(index) * 12 * 3600;
        let combined = collect(
            reads,
            index,
            shape.records(0, data, start, request.offset),
            expected,
            0,
            now,
        )?;
        return Some(state("24_hours_records", combined));
    }
    reads.requests.remove(&0);
    Some(state(
        "24_hours_records",
        Json::Array(shape.records(0, data, request.start_utc, request.offset)),
    ))
}

/// One `readRecord` answer `[sub, status, index, records..]`.
fn on_answer(shape: Shape, reads: &mut Reads, body: &[u8]) -> Option<Payload> {
    let (&sub, &status, &index) = (body.first()?, body.get(1)?, body.get(2)?);
    let payload = &body[3..];
    if sub > 2 || status > 3 {
        return None;
    }
    if status != 0 {
        if sub == 1 {
            reads.packets = None;
        }
        let reason = [
            "",
            "timestamp_invalid",
            "watering_amount_invalid",
            "irrigation_duration_invalid",
        ][usize::from(status)];
        tracing::error!(
            "readSWVZFRecord invalid status={status}==={reason} subCmd={sub} recordIndex={index}"
        );
        return None;
    }
    let now = Instant::now();
    if reads
        .requests
        .get(&sub)
        .is_some_and(|r| now - r.updated > EXPIRE)
    {
        reads.requests.remove(&sub);
    }
    let Some(request) = reads.requests.get(&sub).copied() else {
        tracing::error!(
            "readSWVZFRecord missing request context for subCmd={sub}; it may have timed out, please try again"
        );
        return None;
    };
    let records = |data: &[u8], start: i64| shape.records(sub, data, start, request.offset);
    match sub {
        0 => twenty_four_hours(shape, reads, request, index, payload, now),
        2 => {
            let data = aligned(payload, 6, shape.channels * 5);
            if index != 0 || data.is_empty() {
                return None;
            }
            reads.requests.remove(&sub);
            Some(state(
                "180_days_records",
                Json::Array(records(data, request.start_utc)),
            ))
        }
        _ => {
            let (data, day_offset) = thirty_days(shape, index, payload)?;
            let list = records(&data, request.start_utc + day_offset * 86400);
            let expected = if shape.channels == 2 { 5 } else { 3 };
            Some(state(
                "30_days_records",
                collect(reads, index, list, expected, sub, now)?,
            ))
        }
    }
}

/// The request: sub command, start (UTC), start and end in device seconds.
fn request(value: &Json) -> Option<(u8, i64, u32, u32)> {
    let Some(sub) = value
        .get("type")
        .and_then(Json::as_str)
        .and_then(|t| TYPES.iter().position(|x| *x == t))
    else {
        let t = value
            .get("type")
            .map_or_else(|| "undefined".into(), crate::js::string);
        tracing::error!("read_swvzf_records invalid type: {t}");
        return None;
    };
    let (Some(start), Some(end)) = (value.get("time_start"), value.get("time_end")) else {
        tracing::error!("read_swvzf_records requires time_start and time_end");
        return None;
    };
    let utc = |v: &Json, label: &str| {
        let Some(text) = v.as_str() else {
            tracing::error!("read_swvzf_records invalid {label}: expected ISO 8601 string.");
            return None;
        };
        let seconds = parse_iso_with_offset(text);
        if seconds.is_none() {
            tracing::error!(
                "read_swvzf_records invalid {label}: expected ISO 8601 datetime with timezone offset (Z or ±HH:mm)."
            );
        }
        seconds
    };
    let (start, end) = (utc(start, "time_start"), utc(end, "time_end"));
    let (start, end) = (start?, end?);
    let offset = local_utc_offset_secs();
    let device = |utc: i64| u32::try_from(utc + offset - UTC_EPOCH).ok();
    let (Some(start_device), Some(end_device)) = (device(start), device(end)) else {
        tracing::error!("read_swvzf_records time range out of supported 2000-local uint32 range");
        return None;
    };
    if end_device < start_device {
        tracing::error!("read_swvzf_records time_end earlier than time_start");
        return None;
    }
    Some((u8::try_from(sub).ok()?, start, start_device, end_device))
}

/// The record states and the request.
fn exposes(has_flow_meter: bool) -> Vec<Expose> {
    let description = if has_flow_meter {
        "Read irrigation water volume and duration in the past 24 hours, 30 days, and 6 months."
    } else {
        "Read irrigation duration in the past 24 hours, 30 days, and 6 months."
    };
    let iso = "in ISO format with timezone (e.g. YYYY-MM-DDTHH:mm:ss+08:00)";
    vec![
        Expose::text("24_hours_records", access::STATE),
        Expose::text("30_days_records", access::STATE),
        Expose::text("180_days_records", access::STATE),
        Expose::composite(KEY, KEY, access::STATE_SET)
            .with_description(description)
            .with_feature(
                Expose::enumeration(
                    "type",
                    access::SET,
                    TYPES.iter().map(|t| json!(t)).collect(),
                )
                .with_description("Reading type"),
            )
            .with_feature(
                Expose::text("time_start", access::SET)
                    .with_description(&format!("Start time {iso}")),
            )
            .with_feature(
                Expose::text("time_end", access::SET).with_description(&format!("End time {iso}")),
            )
            .with_label("Read irrigation history"),
    ]
}

/// `/set` of `read_swvzf_records`: remembers the request (its answers carry no times) and sends
/// `readRecord`.
fn send_request(shape: Shape, key: &str, value: &Json, meta: &Meta) -> anyhow::Result<SetResult> {
    assert_object(value, Some(key))?;
    let Some((sub, start_utc, start, end)) = request(value) else {
        return Ok(SetResult::default());
    };
    let offset = local_utc_offset_secs();
    meta.store
        .with::<Reads, _>(&meta.device.ieee_addr, STORE, |r| {
            r.requests.insert(
                sub,
                Request {
                    start_utc,
                    offset,
                    updated: Instant::now(),
                },
            );
            if sub == 1 || (sub == 0 && shape.channels == 2) {
                r.packets = None;
            }
        });
    let mut payload = vec![sub];
    payload.extend(start.to_be_bytes());
    payload.extend(end.to_be_bytes());
    let command = ZclAction::command(CLUSTER, 0x00, payload).disable_response(true);
    Ok(SetResult {
        actions: vec![Action::Zcl(command)],
        state: Payload::new(),
    })
}

/// `sonoffExtend.readSWVZFRecord(hasFlowMeter, dualChannel)`
pub fn read_swvzf_record(has_flow_meter: bool, dual_channel: bool) -> Extend {
    let shape = Shape {
        has_flow_meter,
        channels: if dual_channel { 2 } else { 1 },
    };
    let from_zigbee = fz(
        CLUSTER,
        [MessageType::Raw],
        vec![],
        Arc::new(move |msg, meta| {
            let (0x00, body) = parse_raw_command(msg.frame()?)? else {
                return None;
            };
            meta.store
                .with::<Reads, _>(&meta.device.ieee_addr, STORE, |r| on_answer(shape, r, body))
        }),
    );
    let set = SetImpl::Native(Arc::new(move |key, value, set| {
        send_request(shape, key, value, &set.meta)
    }));
    Extend {
        exposes: exposes(has_flow_meter),
        from_zigbee: vec![from_zigbee],
        to_zigbee: vec![ToZigbee {
            endpoints: None,
            keys: vec![KEY.into()],
            options: vec![],
            set: Some(set),
            get: None,
        }],
        ..Default::default()
    }
}
