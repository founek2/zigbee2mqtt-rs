//! Temperature control history (`trvzbtTemperatureControlHistory` /
//! `tpWgzbaTemperatureControlHistory`): command 0x0e `readTemperatureControlHistory` asks for a
//! day (hourly values), a month (daily) or half a year (monthly); the device answers with packets
//! of temperature, heating percentage and target temperature values, published together once
//! all arrived. herdsman keeps the request and the packets in module caches for 30 seconds; here
//! they live in the converter store.

use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;
use std::time::{Duration, Instant};

use anyhow::{Result, bail};
use serde_json::{Value as Json, json};

use crate::devices::converters::fz;
use crate::devices::exposes::{Expose, access};
use crate::devices::utils::assert_object;
use crate::devices::{
    Extend, FromZigbee, MessageType, NativeSet, SetMeta, SetResult, ToZigbee, number_json,
};
use crate::js;
use crate::util::local_utc_offset_secs;

use super::super::time::{UTC_EPOCH, format_utc, iso_offset, parse_iso_with_offset, shift_months};
use super::{Panel, command, parse_raw_command, state};

const COMMAND: u8 = 0x0e;
const KEY: &str = "read_temperature_control_history";
const RESULT_KEY: &str = "temperature_control_history";
const STORE: &str = "sonoff_temperature_control_history";
const TYPES: [&str; 3] = ["day", "month", "half_year"];
const VALUE_OFFSET: usize = 9;
const TIMEOUT: Duration = Duration::from_secs(30);

/// A read in progress (herdsman's request cache entry, with its response cache entry).
struct HistoryRead {
    kind: &'static str,
    start_utc: i64,
    display_offset: i64,
    start: String,
    end: String,
    updated: Instant,
    responses: Option<Responses>,
}

/// The packets received so far: packet number → (data type, values).
struct Responses {
    total: u16,
    packets: BTreeMap<u16, (u8, Vec<f64>)>,
    updated: Instant,
}

/// Reads per sub command.
type HistoryReads = HashMap<u8, HistoryRead>;

/// `getSonoff*TemperatureControlHistoryIntervalEnd`
fn interval_end(kind: &str, start: i64, offset: i64) -> i64 {
    match kind {
        "day" => start + 3600,
        "month" => start + 86400,
        _ => shift_months(start, 1, offset),
    }
}

/// `buildSonoff*TemperatureControlHistoryData`: one record per value from the requested start;
/// a missing value (NaN) still takes its interval.
fn records(read: &HistoryRead, values: &[f64]) -> Json {
    let mut start = read.start_utc;
    let mut out = vec![];
    for &value in values {
        let end = interval_end(read.kind, start, read.display_offset);
        if !value.is_nan() {
            out.push(json!({
                "value": number_json(value),
                "start_time": format_utc(start, read.display_offset),
                "end_time": format_utc(end, read.display_offset),
            }));
        }
        start = end;
    }
    Json::Array(out)
}

/// `buildSonoff*TemperatureControlHistoryResult`
fn result(read: &HistoryRead, responses: &Responses) -> Json {
    let mut by_type: BTreeMap<u8, Vec<f64>> = BTreeMap::new();
    for (data_type, values) in responses.packets.values() {
        by_type.entry(*data_type).or_default().extend(values);
    }
    let data = |t: u8| records(read, by_type.get(&t).map_or(&[][..], Vec::as_slice));
    json!({
        "type": read.kind,
        "time_range": {"start": read.start, "end": read.end},
        "temperature_data": data(0),
        "heat_percentage_data": data(1),
        "target_temperature_data": data(2),
    })
}

/// Handles one response packet `[sub, status, total u16, current u16, data type, _, _, values..]`.
fn on_response(panel: Panel, reads: &mut HistoryReads, payload: &[u8]) -> Option<Json> {
    let label = panel.label();
    let (&sub, &status) = (payload.first()?, payload.get(1)?);
    TYPES.get(usize::from(sub))?;
    if status != 0x00 {
        reads.remove(&sub);
        tracing::error!(
            "{label} read temperature control history failed status={status} subCmd={sub}"
        );
        return None;
    }
    if payload.len() < VALUE_OFFSET {
        return None;
    }
    let now = Instant::now();
    if reads.get(&sub).is_some_and(|r| now - r.updated > TIMEOUT) {
        reads.remove(&sub);
    }
    let Some(read) = reads.get_mut(&sub) else {
        tracing::error!(
            "{label} missing temperature control history request context for subCmd={sub}; it may have timed out, please try again"
        );
        return None;
    };
    let total = u16::from_le_bytes([payload[2], payload[3]]);
    let current = u16::from_le_bytes([payload[4], payload[5]]);
    if total == 0 || current >= total {
        tracing::error!(
            "{label} invalid temperature control history total={total} current={current} subCmd={sub}"
        );
        return None;
    }
    read.updated = now;
    let values = payload[VALUE_OFFSET..]
        .chunks_exact(2)
        .map(|b| match i16::from_le_bytes([b[0], b[1]]) {
            -1 => f64::NAN,
            raw => f64::from(raw) / 10.0,
        })
        .collect();
    let fresh = |r: &Responses| r.total == total && now - r.updated <= TIMEOUT;
    if !read.responses.as_ref().is_some_and(fresh) {
        read.responses = Some(Responses {
            total,
            packets: BTreeMap::new(),
            updated: now,
        });
    }
    let responses = read.responses.as_mut()?;
    responses.packets.insert(current, (payload[6], values));
    responses.updated = now;
    // every packet number is below `total`, so `total` packets are all of them
    if responses.packets.len() != usize::from(total) {
        return None;
    }
    let out = result(read, read.responses.as_ref()?);
    reads.remove(&sub);
    Some(out)
}

fn from_zigbee(panel: Panel) -> FromZigbee {
    fz(
        panel.cluster(),
        [MessageType::Raw],
        vec![],
        Arc::new(move |msg, meta| {
            let (COMMAND, payload) = parse_raw_command(msg.frame()?)? else {
                return None;
            };
            let result =
                meta.store
                    .with::<HistoryReads, _>(&meta.device.ieee_addr, STORE, |r| {
                        on_response(panel, r, payload)
                    })?;
            Some(state(RESULT_KEY, result))
        }),
    )
}

/// The request's sub command, start / end (UTC) and their texts.
fn parse_request(key: &str, value: &Json) -> Result<(u8, i64, i64, String, String)> {
    let object = assert_object(value, Some(key))?;
    let kind = object
        .get("type")
        .map_or_else(|| "undefined".into(), js::string);
    let Some(sub) = TYPES.iter().position(|t| *t == kind) else {
        bail!("Invalid {key}.type: expected day, month or half_year");
    };
    let range = object.get("time_range").and_then(Json::as_object);
    let text = |k: &str| {
        range
            .and_then(|r| r.get(k)?.as_str())
            .filter(|s| !s.is_empty())
    };
    let (Some(start), Some(end)) = (text("start"), text("end")) else {
        bail!(
            "Invalid {key}: time_range.start and time_range.end are required ISO datetimes with timezone"
        );
    };
    let (Some(start_utc), Some(end_utc)) =
        (parse_iso_with_offset(start), parse_iso_with_offset(end))
    else {
        bail!("Invalid {key}: expected ISO 8601 datetimes with timezone offset");
    };
    let sub = u8::try_from(sub).unwrap_or_default();
    Ok((sub, start_utc, end_utc, start.into(), end.into()))
}

fn set(panel: Panel) -> NativeSet {
    Arc::new(move |key: &str, value: &Json, set: &SetMeta| {
        let (sub, start_utc, end_utc, start, end) = parse_request(key, value)?;
        let offset = local_utc_offset_secs();
        let device = |utc: i64| u32::try_from(utc + offset - UTC_EPOCH).ok();
        let (Some(start_device), Some(end_device)) = (device(start_utc), device(end_utc)) else {
            bail!("Invalid {key}: converted device time is out of range");
        };
        if end_device < start_device {
            bail!("Invalid {key}: time_range.end earlier than time_range.start");
        }
        let mut payload = vec![sub];
        payload.extend(start_device.to_le_bytes());
        payload.extend(end_device.to_le_bytes());
        payload.extend([0xff, 0xff]);
        let kind = TYPES[usize::from(sub)];
        let read = HistoryRead {
            kind,
            start_utc,
            display_offset: iso_offset(&start).unwrap_or(offset),
            start: start.clone(),
            end: end.clone(),
            updated: Instant::now(),
            responses: None,
        };
        set.meta
            .store
            .with::<HistoryReads, _>(&set.meta.device.ieee_addr, STORE, |r| {
                r.insert(sub, read);
            });
        Ok(SetResult {
            actions: vec![command(panel.cluster(), COMMAND, payload)],
            state: state(
                key,
                json!({"type": kind, "time_range": {"start": start, "end": end}}),
            ),
        })
    })
}

/// `sonoffExtend.trvzbtTemperatureControlHistory()` / `tpWgzbaTemperatureControlHistory()`
pub fn temperature_control_history(panel: Panel) -> Extend {
    let label = panel.label();
    let types = TYPES.iter().map(|t| json!(t)).collect();
    Extend {
        exposes: vec![
            Expose::composite(KEY, KEY, access::SET)
                .with_description(&format!("Read {label} temperature control history."))
                .with_feature(Expose::enumeration("type", access::SET, types))
                .with_feature(
                    Expose::composite("time_range", "time_range", access::SET)
                        .with_feature(
                            Expose::text("start", access::SET)
                                .with_description("Start time in ISO format with timezone."),
                        )
                        .with_feature(
                            Expose::text("end", access::SET)
                                .with_description("End time in ISO format with timezone."),
                        ),
                ),
            Expose::text(RESULT_KEY, access::STATE)
                .with_category("diagnostic")
                .with_homeassistant(json!({"enabledByDefault": false}))
                .with_description(&format!(
                    "Last decoded {label} temperature control history response."
                )),
        ],
        from_zigbee: vec![from_zigbee(panel)],
        to_zigbee: vec![ToZigbee::new([KEY]).with_set(set(panel))],
        ..Default::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(kind: &'static str) -> HistoryRead {
        HistoryRead {
            kind,
            // 2026-05-20T00:00:00+02:00
            start_utc: 1_779_228_000,
            display_offset: 7200,
            start: "2026-05-20T00:00:00+02:00".into(),
            end: "2026-05-20T03:00:00+02:00".into(),
            updated: Instant::now(),
            responses: None,
        }
    }

    #[test]
    fn collects_packets_like_herdsman() {
        let mut reads = HistoryReads::new();
        reads.insert(0, read("day"));
        // packet 1 of 2: target temperatures 21.5, missing, 20.0
        let second = [0, 0, 2, 0, 1, 0, 2, 0, 0, 0xd7, 0, 0xff, 0xff, 0xc8, 0];
        assert_eq!(on_response(Panel::TrvZbt, &mut reads, &second), None);
        // packet 0 of 2: temperatures 19.4
        let first = [0, 0, 2, 0, 0, 0, 0, 0, 0, 0xc2, 0];
        let out = on_response(Panel::TrvZbt, &mut reads, &first).unwrap();
        assert_eq!(
            out,
            json!({
                "type": "day",
                "time_range": {"start": "2026-05-20T00:00:00+02:00", "end": "2026-05-20T03:00:00+02:00"},
                "temperature_data": [{"value": 19.4, "start_time": "2026-05-20T00:00:00+02:00", "end_time": "2026-05-20T01:00:00+02:00"}],
                "heat_percentage_data": [],
                "target_temperature_data": [
                    {"value": 21.5, "start_time": "2026-05-20T00:00:00+02:00", "end_time": "2026-05-20T01:00:00+02:00"},
                    {"value": 20, "start_time": "2026-05-20T02:00:00+02:00", "end_time": "2026-05-20T03:00:00+02:00"},
                ],
            })
        );
        assert!(reads.is_empty());
        // without a request nothing is published
        assert_eq!(on_response(Panel::TrvZbt, &mut reads, &first), None);
    }
}
