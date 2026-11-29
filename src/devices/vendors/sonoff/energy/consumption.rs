//! Consumption history: `readConsumptionRecord` / `clearConsumptionHistory`.

use std::sync::Arc;

use anyhow::{Result, bail};
use chrono::{
    DateTime, Datelike, Days, Local, LocalResult, NaiveDate, NaiveDateTime, SecondsFormat,
    TimeZone, Utc,
};
use serde_json::{Value as Json, json};

use crate::devices::converters::fz;
use crate::devices::exposes::{Expose, access};
use crate::devices::{Extend, MessageType, Meta, Payload, SetImpl, SetResult, ToZigbee};

use crate::devices::vendors::sonoff::CLUSTER;
use crate::devices::vendors::sonoff::helpers::{
    command, js_number, not_object, parse_raw_command, state, u32_le,
};

/// `sonoffExtend.clearConsumptionHistory()`
pub fn clear_consumption_history() -> Extend {
    let to_zigbee = vec![ToZigbee {
        keys: vec!["clear_history".into()],
        set: Some(SetImpl::Native(Arc::new(|key, value, _| {
            let Some(v) = value.as_str() else {
                bail!("{key} is not a string, got {value}");
            };
            let normalized = v.to_lowercase();
            if normalized != "clear" {
                bail!("Unsupported {key} value: '{v}', expected 'clear'");
            }
            Ok(SetResult {
                // clearHistory {deviceType: 2, deviceLength: 1, eventType: 0}
                actions: vec![command(0x0c, vec![0x02, 0x01, 0x00], false)],
                // the cached records are stale after clearing
                state: Payload::from_iter([
                    ("clear_history".to_string(), json!(normalized)),
                    ("consumption_records".to_string(), Json::Null),
                    ("consumption_records_dst".to_string(), Json::Null),
                ]),
            })
        }))),
        ..Default::default()
    }];
    Extend {
        exposes: vec![
            Expose::enumeration("clear_history", access::SET, vec![json!("clear")])
                .with_description("Clear historical electricity data."),
        ],
        to_zigbee,
        ..Default::default()
    }
}

/// JavaScript's resolution of a local wall-clock time (`new Date(y, m, d, ...)`, `setDate` &
/// co): a time in a DST gap moves forward, an ambiguous one takes the earlier instant.
fn local_to_utc(naive: NaiveDateTime) -> DateTime<Utc> {
    match Local.from_local_datetime(&naive) {
        LocalResult::Single(t) | LocalResult::Ambiguous(t, _) => t.with_timezone(&Utc),
        LocalResult::None => Local
            .from_local_datetime(&(naive + chrono::Duration::hours(1)))
            .earliest()
            .map_or_else(|| Utc.from_utc_datetime(&naive), |t| t.with_timezone(&Utc)),
    }
}

/// `Date.toISOString()`
fn iso(t: DateTime<Utc>) -> String {
    t.to_rfc3339_opts(SecondsFormat::Millis, true)
}

/// The first day of the month `months` months after `date`'s month.
pub(super) fn add_months(date: NaiveDate, months: i64) -> NaiveDate {
    let total = i64::from(date.year()) * 12 + i64::from(date.month0()) + months;
    let year = i32::try_from(total.div_euclid(12)).unwrap_or(date.year());
    let month = u32::try_from(total.rem_euclid(12)).unwrap_or(0) + 1;
    NaiveDate::from_ymd_opt(year, month, 1).unwrap_or(date)
}

/// Local midnight of `date`.
fn local_midnight(date: NaiveDate) -> DateTime<Utc> {
    local_to_utc(date.and_hms_opt(0, 0, 0).unwrap_or_default())
}

/// The local offset (seconds east of UTC) now: `-new Date().getTimezoneOffset() * 60`.
pub(super) fn local_offset_now() -> i64 {
    i64::from(Local::now().offset().local_minus_utc())
}

/// `sonoffExtend.readConsumptionRecord("customClusterEwelink", "readRecord")`
pub fn read_consumption_record() -> Extend {
    let exposes = vec![
        Expose::text("consumption_records", access::STATE),
        Expose::text("consumption_records_dst", access::STATE),
        Expose::composite("read_consumption_records", "read_consumption_records", access::SET)
            .with_description(
                "Read power-consumption history records (24h / monthly days / halfyear months).",
            )
            .with_feature(
                Expose::enumeration(
                    "type",
                    access::SET,
                    vec![json!("get24Hours"), json!("get30Days"), json!("get180Days")],
                )
                .with_description("Record type: get24Hours, get30Days or get180Days."),
            )
            .with_feature(
                Expose::numeric("index", access::SET)
                    .with_value_min(json!(0))
                    .with_value_max(json!(240))
                    .with_value_step(json!(1))
                    .with_description("Block index: 24h => 0/1/240(DST), 30d => 0/1, 180d => 0. For 24h/30d, index=0 auto-fetches block 0+1."),
            )
            .with_feature(
                Expose::numeric("offset", access::SET)
                    .with_value_min(json!(0))
                    .with_value_max(json!(6))
                    .with_description(
                        "Offset: 24h => 0..6(days), 30d => 0..5(months), 180d => 0.",
                    ),
            ),
    ];
    let from_zigbee = vec![fz(
        CLUSTER,
        [MessageType::Raw],
        vec![],
        Arc::new(|msg, meta| {
            let (command, body) = parse_raw_command(msg.frame()?)?;
            if command != 0x02 || body.len() < 4 {
                return None;
            }
            consumption_records(body, meta)
        }),
    )];
    let to_zigbee = vec![ToZigbee {
        keys: vec!["read_consumption_records".into()],
        set: Some(SetImpl::Native(Arc::new(|key, value, _| {
            read_consumption_records_set(key, value)
        }))),
        ..Default::default()
    }];
    Extend {
        exposes,
        from_zigbee,
        to_zigbee,
        ..Default::default()
    }
}

/// A `readRecord` response (command 0x02): status, sub command, offset, record index, records.
fn consumption_records(body: &[u8], meta: &Meta) -> Option<Payload> {
    let (status, sub, offset, index) = (body[0], body[1], body[2], body[3]);
    let data = &body[4..];
    if sub > 2 {
        return None;
    }
    if status != 0 {
        tracing::warn!(
            "readConsumptionRecord failed with status={status}, subCmd={sub}, offset={offset}, recordIndex={index}"
        );
        return None;
    }
    let usage_at = |i: usize| u32_le(data, i);
    if sub == 0 && index == 240 {
        // the hours repeated by a DST change: day offset, hour, usage
        let count = data.first().copied().unwrap_or(0);
        let mut records = vec![];
        let mut i = 1;
        while i + 5 < data.len() {
            let usage = usage_at(i + 2);
            if usage != u32::MAX {
                records.push(json!({"day_offset": data[i], "hour": data[i + 1], "usage": usage}));
            }
            i += 6;
        }
        let v = json!({"type": "dst_repeat", "offset": offset, "count": count, "records": records});
        return Some(state("consumption_records_dst", json!(v.to_string())));
    }
    let today = Local::now().date_naive();
    let chunks = data.len().saturating_sub(3).div_ceil(4);
    let mut value = match sub {
        0 => {
            if index > 1 {
                tracing::warn!("readConsumptionRecord invalid 24h recordIndex={index}");
                return None;
            }
            // hours of the day `offset` days ago, the second block from 18:00
            let day = today - Days::new(u64::from(offset));
            let hour = if index == 1 { 18 } else { 0 };
            let mut start = local_to_utc(day.and_hms_opt(hour, 0, 0).unwrap_or_default());
            let mut records = vec![];
            for c in 0..chunks {
                let usage = usage_at(c * 4);
                let end = start + chrono::Duration::hours(1);
                if usage != u32::MAX {
                    records.push(json!({"usage": usage, "start": iso(start), "end": iso(end)}));
                }
                start = end;
            }
            json!({"type": "day_of_hour", "offset": offset, "index": index, "records": records})
        }
        1 => {
            if index > 1 {
                tracing::warn!("readConsumptionRecord invalid 30d recordIndex={index}");
                return None;
            }
            // days of the month `offset` months ago, the second block from the 19th
            let month = add_months(today, -i64::from(offset));
            let first = if index == 1 {
                month + Days::new(18)
            } else {
                month
            };
            let mut start = local_midnight(first);
            let mut records = vec![];
            for c in 0..chunks {
                let usage = usage_at(c * 4);
                let next_day = start.with_timezone(&Local).naive_local() + Days::new(1);
                let end = local_to_utc(next_day);
                if usage != u32::MAX {
                    records.push(json!({"usage": usage, "start": iso(start), "end": iso(end)}));
                }
                start = end;
            }
            json!({"type": "day_of_month", "offset": offset, "index": index, "records": records})
        }
        _ => {
            if index != 0 {
                tracing::warn!("readConsumptionRecord invalid 180d recordIndex={index}");
                return None;
            }
            // the last months, the current one last
            let total = data.len() / 4;
            let this_month = add_months(today, 0);
            let records: Vec<Json> = (0..total)
                .map(|i| {
                    let raw = usage_at(i * 4);
                    let back = i64::try_from(total - 1 - i).unwrap_or(0);
                    let start = add_months(this_month, -back);
                    json!({
                        "usage": if raw == u32::MAX { Json::Null } else { json!(raw) },
                        "start": iso(local_midnight(start)),
                        "end": iso(local_midnight(add_months(start, 1))),
                    })
                })
                .collect();
            json!({"type": "month_of_halfyear", "records": records})
        }
    };
    // a block of the same day / month merges with the records already published
    if let Some(existing) = meta
        .state
        .get("consumption_records")
        .and_then(Json::as_str)
        .and_then(|s| serde_json::from_str::<Json>(s).ok())
        && existing.get("type") == value.get("type")
        && existing.get("offset") == value.get("offset")
        && let Some(old) = existing.get("records").and_then(Json::as_array)
    {
        let range = |r: &Json| {
            let part = |k: &str| match r.get(k) {
                None => "undefined".to_string(),
                Some(Json::String(s)) => s.clone(),
                Some(other) => other.to_string(),
            };
            format!("{}|{}", part("start"), part("end"))
        };
        let mut merged: indexmap::IndexMap<String, Json> = indexmap::IndexMap::new();
        let new = value["records"].as_array().cloned().unwrap_or_default();
        for r in old.iter().chain(&new) {
            merged.insert(range(r), r.clone());
        }
        let time = |r: &Json| {
            r.get("start")
                .and_then(Json::as_str)
                .and_then(|s| DateTime::parse_from_rfc3339(s).ok())
                .map(|t| t.timestamp_millis())
        };
        let mut records: Vec<Json> = merged.into_values().collect();
        // `Date.parse(a.start) - Date.parse(b.start)`: unparsable starts compare equal
        records.sort_by(|a, b| match (time(a), time(b)) {
            (Some(a), Some(b)) => a.cmp(&b),
            _ => std::cmp::Ordering::Equal,
        });
        value["records"] = json!(records);
    }
    Some(state("consumption_records", json!(value.to_string())))
}

/// `convertSet` of `read_consumption_records`.
fn read_consumption_records_set(key: &str, value: &Json) -> Result<SetResult> {
    let payload = value.as_object().ok_or_else(|| not_object(key, value))?;
    let kind = match payload.get("type") {
        Some(Json::String(s)) => s.clone(),
        None => "undefined".into(),
        Some(other) => other.to_string(),
    };
    let index_input = match payload.get("index") {
        Some(Json::Array(a)) => a.first(),
        other => other,
    };
    let index = js_number(index_input).trunc();
    let offset = js_number(payload.get("offset")).trunc();
    if index.is_nan() || offset.is_nan() {
        bail!("read_consumption_records invalid params: {value}");
    }
    let sub: u8 = match kind.as_str() {
        "get24Hours" => {
            if !(0.0..=6.0).contains(&offset) {
                bail!(
                    "read_consumption_records offset out of range for get24Hours: {offset} (expected 0..6)"
                );
            }
            if ![0.0, 1.0, 240.0].contains(&index) {
                bail!(
                    "read_consumption_records index out of range for get24Hours: {index} (expected 0, 1, 240)"
                );
            }
            0
        }
        "get30Days" => {
            if !(0.0..=5.0).contains(&offset) {
                bail!(
                    "read_consumption_records offset out of range for get30Days: {offset} (expected 0..5)"
                );
            }
            if ![0.0, 1.0].contains(&index) {
                bail!(
                    "read_consumption_records index out of range for get30Days: {index} (expected 0, 1)"
                );
            }
            1
        }
        "get180Days" => {
            if offset != 0.0 {
                bail!("read_consumption_records offset for get180Days must be 0, got {offset}");
            }
            if index != 0.0 {
                bail!("read_consumption_records index for get180Days must be 0, got {index}");
            }
            2
        }
        _ => bail!("read_consumption_records unsupported type: {kind}"),
    };
    let local_time = Utc::now().timestamp() + local_offset_now();
    #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let (offset, index) = (offset as u8, index as u8);
    let timestamp = u32::try_from(local_time.max(0)).unwrap_or(u32::MAX);
    let packet = |record_index: u8| {
        let mut data = vec![sub, offset, record_index];
        data.extend_from_slice(&timestamp.to_le_bytes());
        // readRecord {data}, without a default response
        command(0x02, data, true)
    };
    let both_blocks = index == 0 && sub != 2;
    let actions = if both_blocks {
        vec![packet(0), packet(1)]
    } else {
        vec![packet(index)]
    };
    Ok(SetResult {
        actions,
        state: state(
            key,
            json!({"type": kind, "index": index, "offset": offset, "local_time": local_time}),
        ),
    })
}

// electricity records with energy / reverse energy (readRecordWithMultiConsumption)
