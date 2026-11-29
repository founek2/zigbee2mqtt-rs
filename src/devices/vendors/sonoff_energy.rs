//! SONOFF power monitoring plugs (herdsman-converters `devices/sonoff.ts`): overload protection,
//! consumption history records, local fast scenes and the plugs' own `fromZigbee` converters.

use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;
use std::time::{Duration, Instant};

use anyhow::{Result, anyhow, bail};
use chrono::{
    DateTime, Datelike, Days, Local, LocalResult, NaiveDate, NaiveDateTime, SecondsFormat,
    TimeZone, Utc,
};
use serde_json::{Map, Value as Json, json};

use super::sonoff::CLUSTER;
use crate::devices::converters::{cached, fz, fz_on_off};
use crate::devices::exposes::{Expose, access};
use crate::devices::{
    Action, Extend, FromZigbee, FzImpl, GetImpl, MessageType, Meta, Payload, REPORT, Responder,
    SetImpl, SetResult, ToZigbee, ZclAction, ZclMessage, number_json,
};
use crate::protocol::zcl::dt;

/// Attribute 0x7003 (`limitsOfThresholdValue`), unnamed in `addCustomClusterEwelink()`.
const LIMITS_OF_THRESHOLD: &str = "28675";

fn command(id: u8, payload: Vec<u8>, disable_default_response: bool) -> Action {
    Action::Zcl(ZclAction::Command {
        endpoint: None,
        cluster: CLUSTER.into(),
        command: id,
        cluster_specific: true,
        payload,
        manufacturer_code: None,
        disable_response: disable_default_response,
    })
}

fn read(attributes: &[&str]) -> Action {
    Action::Zcl(ZclAction::Read {
        endpoint: None,
        cluster: CLUSTER.into(),
        attributes: attributes.iter().map(ToString::to_string).collect(),
        manufacturer_code: None,
    })
}

fn state(key: &str, value: Json) -> Payload {
    Payload::from_iter([(key.to_string(), value)])
}

/// `readUInt32LE(data, index)` of lib/sonoff.ts (missing bytes are 0).
fn u32_le(data: &[u8], index: usize) -> u32 {
    (0..4).fold(0, |acc, i| {
        acc | u32::from(data.get(index + i).copied().unwrap_or(0)) << (8 * i)
    })
}

/// `readUInt16LE(data, index)` of lib/sonoff.ts (missing bytes are 0).
fn u16_le(data: &[u8], index: usize) -> u16 {
    u16::from(data.get(index).copied().unwrap_or(0))
        | u16::from(data.get(index + 1).copied().unwrap_or(0)) << 8
}

/// The frame of a `raw` message (herdsman's `msg.data` buffer).
fn raw_frame(msg: &ZclMessage) -> Option<Vec<u8>> {
    match msg.data.get("raw").and_then(Json::as_array) {
        Some(bytes) => Some(
            bytes
                .iter()
                .map(|b| b.as_u64().map_or(0, |b| (b & 0xff) as u8))
                .collect(),
        ),
        None => (!msg.raw.is_empty()).then(|| msg.raw.clone()),
    }
}

/// `parseSWVZFRawZclCommand`: the command id and payload of a raw ZCL frame.
fn parse_raw_command(frame: &[u8]) -> Option<(u8, &[u8])> {
    let header = if frame.first()? & 0b100 != 0 { 5 } else { 3 };
    if frame.len() < header {
        return None;
    }
    Some((frame[header - 1], &frame[header..]))
}

/// JavaScript `Number(v ?? 0)`.
fn js_number(v: Option<&Json>) -> f64 {
    match v {
        None | Some(Json::Null) => 0.0,
        Some(Json::Bool(b)) => f64::from(u8::from(*b)),
        Some(Json::Number(n)) => n.as_f64().unwrap_or(f64::NAN),
        Some(Json::String(s)) => match s.trim() {
            "" => 0.0,
            t => t.parse().unwrap_or(f64::NAN),
        },
        Some(Json::Array(a)) => match a.as_slice() {
            [] => 0.0,
            [one] => js_number(Some(one)),
            _ => f64::NAN,
        },
        Some(Json::Object(_)) => f64::NAN,
    }
}

/// JavaScript `ToInt32` (what `x & 0xff` / `x >> 8` apply to a number).
#[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
fn to_int32(v: f64) -> i32 {
    if !v.is_finite() {
        return 0;
    }
    v.trunc().rem_euclid(4_294_967_296.0) as u32 as i32
}

fn not_object(key: &str, value: &Json) -> anyhow::Error {
    anyhow!("{key} is not a object, got {value}")
}

// ---------------------------------------------------------------------------------------------
// fromZigbee converters of the plugs

/// `fzLocal.on_off_clear_electricity`: `fz.on_off`, plus `power` / `current` 0 when turned off
/// (the device keeps reporting them after turning off).
pub fn fz_on_off_clear_electricity() -> FromZigbee {
    let on_off = fz_on_off();
    let FzImpl::Native(inner) = on_off.convert.clone() else {
        return on_off;
    };
    FromZigbee {
        convert: FzImpl::Native(Arc::new(move |msg, meta| {
            let mut result = inner(msg, meta);
            if msg.data.get("onOff").and_then(Json::as_f64) == Some(0.0) {
                let p = result.get_or_insert_with(Payload::new);
                p.insert("power".into(), json!(0));
                p.insert("current".into(), json!(0));
            }
            result
        })),
        ..on_off
    }
}

/// S61SZBTPB `total_energy_consumption` (the `fzConvert` of its `m.numeric`): seMetering
/// `currentSummDelivered` scaled by the endpoint's cached `multiplier` / `divisor`.
pub fn fz_total_energy_consumption() -> FromZigbee {
    fz(
        "seMetering",
        REPORT,
        vec![],
        Arc::new(|msg, meta| {
            let value = msg.data.get("currentSummDelivered")?.as_f64()?;
            if value.is_nan() || value == 281_474_976_710_655.0 {
                return None;
            }
            let multiplier = cached(meta, msg, "seMetering", "multiplier")
                .filter(|v| *v != 0.0)
                .unwrap_or(1.0);
            let divisor = cached(meta, msg, "seMetering", "divisor")
                .filter(|v| *v != 0.0)
                .unwrap_or(1000.0);
            Some(state(
                "total_energy_consumption",
                number_json(value * multiplier / divisor),
            ))
        }),
    )
}

// ---------------------------------------------------------------------------------------------
// overload protection (S60ZBTPF / S60ZBTPG)

/// `sonoffExtend.overloadProtection(powerMaxLimit, currentMaxLimit)`
pub fn overload_protection(power_max: f64, current_max: f64) -> Extend {
    let limit = |name: &str, description: &str, unit: &str, min: Json, max: Json, step: Json| {
        Expose::numeric(name, access::SET)
            .with_description(description)
            .with_unit(unit)
            .with_value_min(min)
            .with_value_max(max)
            .with_value_step(step)
    };
    let switch = |name: &str, description: &str| {
        Expose::binary(name, access::SET, json!("ENABLE"), json!("DISABLE"))
            .with_description(description)
    };
    let (power, current) = (number_json(power_max), number_json(current_max));
    let expose = Expose::composite("overload_protection", "overload_protection", access::ALL)
        .with_description(
            "Over load protection, max power and max current are required,other is optional",
        )
        .with_feature(limit(
            "max_power",
            "max power",
            "W",
            json!(0.1),
            power.clone(),
            json!(0.1),
        ))
        .with_feature(switch(
            "enable_min_power",
            "Enable/disable lower limit of power overload protection.",
        ))
        .with_feature(limit(
            "min_power",
            "Lower limit of power overload protection",
            "W",
            json!(0.1),
            power,
            json!(0.1),
        ))
        .with_feature(switch(
            "enable_max_voltage",
            "Enable/disable upper limit of voltage overload protection..",
        ))
        .with_feature(limit(
            "max_voltage",
            "Upper limit of voltage overload protection.",
            "V",
            json!(165),
            json!(277),
            json!(1),
        ))
        .with_feature(switch(
            "enable_min_voltage",
            "Enable/disable lower limit of voltage overload protection.",
        ))
        .with_feature(limit(
            "min_voltage",
            "Lower limit of voltage overload protection.",
            "V",
            json!(165),
            json!(277),
            json!(1),
        ))
        .with_feature(limit(
            "max_current",
            "Upper limit of current overload protection.",
            "A",
            json!(0.1),
            current.clone(),
            json!(0.1),
        ))
        .with_feature(switch(
            "enable_min_current",
            "Enable/disable lower limit of current overload protection.",
        ))
        .with_feature(limit(
            "min_current",
            "Lower limit of current overload protection.",
            "A",
            json!(0.1),
            current,
            json!(0.1),
        ));
    let from_zigbee = vec![fz(
        CLUSTER,
        REPORT,
        vec![],
        Arc::new(|msg, _| {
            if !msg.data.contains_key(LIMITS_OF_THRESHOLD) {
                return None;
            }
            parse_overload_protection(&msg.raw)
        }),
    )];
    let to_zigbee = vec![ToZigbee {
        keys: vec!["overload_protection".into()],
        set: Some(SetImpl::Native(Arc::new(move |key, value, _| {
            let payload = build_overload_protection_payload(value, power_max, current_max)?;
            Ok(SetResult {
                // the private payload makes the device store concrete thresholds; read back
                actions: vec![
                    Action::Zcl(ZclAction::Write {
                        endpoint: None,
                        cluster: CLUSTER.into(),
                        attributes: vec![(
                            LIMITS_OF_THRESHOLD.into(),
                            Some(dt::CHAR_STR),
                            json!(payload),
                        )],
                        manufacturer_code: None,
                        disable_response: false,
                    }),
                    read(&[LIMITS_OF_THRESHOLD]),
                ],
                state: state(key, value.clone()),
            })
        }))),
        get: Some(GetImpl::Native(Arc::new(|_, _| {
            Ok(vec![read(&[LIMITS_OF_THRESHOLD])])
        }))),
        ..Default::default()
    }];
    Extend {
        exposes: vec![expose],
        from_zigbee,
        to_zigbee,
        ..Default::default()
    }
}

/// The `overloadProtection` converter: decodes attribute 0x7003 from the raw frame (`rawData`)
/// at herdsman's fixed offsets (right for read responses; reports are one byte shorter).
fn parse_overload_protection(raw: &[u8]) -> Option<Payload> {
    const START: usize = 7;
    let byte = |i: usize| raw.get(i + START).copied();
    let word = |i: usize| {
        raw.get(i + START..i + START + 4)
            .map(|b| f64::from(u32::from_le_bytes([b[0], b[1], b[2], b[3]])) / 1000.0)
    };
    let (mut current, mut voltage, mut power) = (0, 0, 0);
    let mut index = 3;
    match byte(1)? {
        1 => {
            current = byte(index)?;
            index += 1;
        }
        2 => {
            voltage = byte(index)?;
            index += 1;
        }
        3 => {
            power = byte(index)?;
            index += 1;
        }
        4 => {
            current = byte(index)?;
            voltage = byte(index + 1)?;
            power = byte(index + 2)?;
            index += 3;
        }
        _ => {}
    }
    // flag 1: upper limit, 2: lower limit, 3: both
    let limits = |flag: u8| (flag == 1 || flag == 3, flag == 2 || flag == 3);
    let (max_current_on, min_current_on) = limits(current);
    let (max_voltage_on, min_voltage_on) = limits(voltage);
    let (max_power_on, min_power_on) = limits(power);
    let mut value = |enabled: bool| -> Option<f64> {
        if !enabled {
            return Some(0.0);
        }
        let v = word(index)?;
        index += 4;
        Some(v)
    };
    let max_current = value(max_current_on)?;
    let min_current = value(min_current_on)?;
    let max_voltage = value(max_voltage_on)?;
    let min_voltage = value(min_voltage_on)?;
    let max_power = value(max_power_on)?;
    let min_power = value(min_power_on)?;
    let enable = |on: bool| json!(if on { "ENABLE" } else { "DISABLE" });
    Some(state(
        "overload_protection",
        json!({
            "enable_max_voltage": enable(max_voltage_on),
            "enable_min_current": enable(min_current_on),
            "enable_min_power": enable(min_power_on),
            "enable_min_voltage": enable(min_voltage_on),
            "max_current": number_json(max_current),
            "max_power": number_json(max_power),
            "max_voltage": number_json(max_voltage),
            "min_current": number_json(min_current),
            "min_power": number_json(min_power),
            "min_voltage": number_json(min_voltage),
        }),
    ))
}

/// `sonoffExtend.buildOverloadProtectionPayload`: the string written to attribute 0x7003 (its
/// first byte is the length).
fn build_overload_protection_payload(
    value: &Json,
    power_max: f64,
    current_max: f64,
) -> Result<Vec<u8>> {
    let number = |k: &str| 1000.0 * js_number(value.get(k));
    let enabled = |k: &str| value.get(k).and_then(Json::as_str) == Some("ENABLE");
    let mut max_current = number("max_current");
    let min_current = number("min_current");
    let max_voltage = number("max_voltage");
    let min_voltage = number("min_voltage");
    let mut max_power = number("max_power");
    let min_power = number("min_power");
    let mut p = vec![0u8, 0x04, 27, 1, 0, 1];
    let push = |p: &mut Vec<u8>, v: f64| p.extend_from_slice(&to_int32(v).to_le_bytes());
    if max_current == 0.0 {
        max_current = current_max * 1000.0;
    }
    push(&mut p, max_current);
    if enabled("enable_min_current") {
        p[3] |= 2;
        push(&mut p, min_current);
    }
    if enabled("enable_max_voltage") {
        p[4] |= 1;
        push(&mut p, max_voltage);
    }
    if enabled("enable_min_voltage") {
        p[4] |= 2;
        push(&mut p, min_voltage);
    }
    if max_power == 0.0 {
        max_power = power_max * 1000.0;
    }
    push(&mut p, max_power);
    if enabled("enable_min_power") {
        p[5] |= 2;
        push(&mut p, min_power);
    }
    p[0] = u8::try_from(p.len() - 1)?;
    p[2] = p[0].wrapping_sub(2);
    if p[3] == 3 && min_current >= max_current {
        bail!("Invalid input: maximum current must be greater than the minimum current ");
    }
    if p[4] == 3 && min_voltage >= max_voltage {
        bail!("Invalid input: maximum voltage must be greater than the minimum voltage ");
    }
    if p[5] == 3 && min_power >= max_power {
        bail!("Invalid input: maximum power must be greater than the minimum power ");
    }
    Ok(p)
}

// ---------------------------------------------------------------------------------------------
// consumption history (readConsumptionRecord / clearConsumptionHistory)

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
fn add_months(date: NaiveDate, months: i64) -> NaiveDate {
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
fn local_offset_now() -> i64 {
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
            let frame = raw_frame(msg)?;
            let (command, body) = parse_raw_command(&frame)?;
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

// ---------------------------------------------------------------------------------------------
// electricity records with energy / reverse energy (readRecordWithMultiConsumption)

const RECORD_TYPES: [&str; 4] = ["hour", "day", "month", "year"];
const YEAR: u8 = 3;
/// `readAllRecordTime`: start and end time of a full history page read
const READ_ALL: i64 = 0xffff_ffff;
const RECORD_TIMEOUT: Duration = Duration::from_secs(10);
/// Unix time of 2000-01-01T00:00:00Z: the device counts local time from it.
const YEAR_2000: i64 = 946_684_800;
const READS_KEY: &str = "sonoff_electricity_record_reads";

/// An electricity record read in progress (herdsman's `readRecordCaches` entry).
#[derive(Clone, Debug)]
struct RecordRead {
    kind: String,
    sub: u8,
    offset: i64,
    flag: u8,
    start: i64,
    end: i64,
    paged_all: bool,
    requested: u16,
    total: Option<u16>,
    packets: BTreeMap<u16, Vec<Map<String, Json>>>,
    /// Herdsman deletes the read when its timeout fires; it counts as gone after this.
    deadline: Instant,
}

/// Reads per (endpoint, sub command).
type RecordReads = HashMap<(u8, u8), RecordRead>;

fn timer_key(endpoint: u8, sub: u8) -> String {
    format!("sonoff_electricity_records_{endpoint}_{sub}")
}

/// `formatUtcSecondsToIsoWithOffset(deviceLocal2000ToUTCSeconds(seconds, offset), offset)`
fn format_record_time(device_seconds: i64, offset: i64) -> String {
    let utc = device_seconds - offset + YEAR_2000;
    #[expect(clippy::cast_possible_truncation)]
    let minutes = (offset as f64 / 60.0).floor().abs() as i64;
    let local = DateTime::from_timestamp(utc + offset, 0).unwrap_or_default();
    format!(
        "{}{}{:02}:{:02}",
        local.format("%Y-%m-%dT%H:%M:%S"),
        if offset >= 0 { '+' } else { '-' },
        minutes / 60,
        minutes % 60
    )
}

/// `getMonthStartUtcSeconds(utcSeconds, monthOffset, offsetSeconds)`
fn month_start_utc(utc: i64, months: i64, offset: i64) -> i64 {
    let local = DateTime::from_timestamp(utc + offset, 0).unwrap_or_default();
    let first = add_months(local.date_naive(), months);
    first
        .and_hms_opt(0, 0, 0)
        .unwrap_or_default()
        .and_utc()
        .timestamp()
        - offset
}

/// `attachReadRecordTimeRange`: `start` / `end` of the records of a packet.
fn attach_time_range(
    records: &[Map<String, Json>],
    read: &RecordRead,
    last_package_time: Option<i64>,
) -> Vec<Map<String, Json>> {
    // year responses have no timestamp: the requested end month is the anchor
    let anchor = if read.sub == YEAR {
        Some(last_package_time.unwrap_or(read.end))
    } else {
        last_package_time
    };
    let Some(anchor) = anchor.filter(|_| !records.is_empty()) else {
        return records.to_vec();
    };
    let n = i64::try_from(records.len()).unwrap_or(0);
    let fmt = |s: i64| json!(format_record_time(s, read.offset));
    records
        .iter()
        .zip(0..)
        .map(|(record, i)| {
            let (start, end) = if read.sub == YEAR {
                let last = anchor - read.offset + YEAR_2000;
                let month =
                    |k: i64| month_start_utc(last, k, read.offset) - YEAR_2000 + read.offset;
                (month(-(n - 1 - i)), month(-(n - 2 - i)))
            } else if read.sub == 1 || read.sub == 2 {
                // day / month timestamps are record end times
                let end = anchor - (n - 1 - i) * 86_400;
                (end - 86_400, end)
            } else {
                let start = anchor - (n - 1 - i) * 3_600;
                (start, start + 3_600)
            };
            let mut r = record.clone();
            r.insert("start".into(), fmt(start));
            r.insert("end".into(), fmt(end));
            r
        })
        .collect()
}

impl RecordRead {
    fn records(&self) -> Vec<Map<String, Json>> {
        self.packets.values().flatten().cloned().collect()
    }

    /// The `readElectricityRecords` request (command 0x0d) of a packet.
    fn request(&self, packet: u16) -> Action {
        let mut data = vec![self.sub, self.flag];
        #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        for t in [self.start, self.end] {
            data.extend_from_slice(&(t as u32).to_le_bytes());
        }
        data.extend_from_slice(&packet.to_le_bytes());
        command(0x0d, data, true)
    }

    /// What the timeout publishes: the records received so far.
    fn partial(&self) -> Payload {
        let all = self.records();
        let records = if self.sub == YEAR {
            attach_time_range(&all, self, None)
        } else {
            all
        };
        if self.paged_all {
            let v = json!({"type": self.kind, "page": self.requested, "total": self.total.unwrap_or(0), "status": "partial", "records": records});
            return state("all_electricity_records", json!(v.to_string()));
        }
        let v = json!({"type": self.kind, "status": "partial", "records": records});
        state("electricity_records", json!(v.to_string()))
    }

    /// Requests `packet` and (re)starts the timeout.
    fn send(&mut self, endpoint: u8, packet: u16) -> Vec<Action> {
        self.requested = packet;
        self.deadline = Instant::now() + RECORD_TIMEOUT;
        vec![
            self.request(packet),
            Action::Timer {
                key: timer_key(endpoint, self.sub),
                ms: u64::try_from(RECORD_TIMEOUT.as_millis()).unwrap_or(10_000),
                action: Box::new(Action::PublishState(self.partial())),
            },
        ]
    }
}

/// The endpoint a `/set` goes to (herdsman `entity.ID`): the named one, else the first having
/// the eWeLink cluster.
fn entity_endpoint(meta: &Meta) -> u8 {
    if let Some(id) = meta
        .endpoint_name
        .and_then(|n| meta.endpoints.id_of(Some(meta.device), n))
    {
        return id;
    }
    let dev = meta.device;
    dev.ep_list
        .iter()
        .copied()
        .find(|ep| {
            dev.endpoint(*ep)
                .is_some_and(|e| e.in_cluster_list.contains(&0xfc11))
        })
        .or_else(|| dev.ep_list.first().copied())
        .unwrap_or(1)
}

/// `parseIsoWithOffsetToUtcSeconds`: an ISO 8601 time ending in `Z` or `±HH:MM`.
fn parse_iso_with_offset(value: &str) -> Option<i64> {
    let t = DateTime::parse_from_rfc3339(value)
        .or_else(|_| DateTime::parse_from_str(value, "%Y-%m-%dT%H:%M%:z"))
        .or_else(|_| DateTime::parse_from_str(&value.replace('Z', "+00:00"), "%Y-%m-%dT%H:%M%:z"))
        .ok()?;
    let seconds = t.timestamp_millis().div_euclid(1000);
    (seconds >= 0).then_some(seconds)
}

/// `getRecordTimeOffsetSeconds`
fn record_time_offset(value: Option<&Json>, field: &str) -> Result<i64> {
    let invalid = || {
        anyhow!(
            "Invalid read_electricity_records.{field}, expected ISO 8601 datetime with timezone"
        )
    };
    let value = value.and_then(Json::as_str).ok_or_else(invalid)?;
    if value.ends_with('Z') {
        return Ok(0);
    }
    let b = value.as_bytes();
    let tail = b.get(b.len().saturating_sub(6)..).filter(|t| t.len() == 6);
    let Some(&[sign, h1, h2, b':', m1, m2]) = tail else {
        return Err(invalid());
    };
    if !(sign == b'+' || sign == b'-') || ![h1, h2, m1, m2].iter().all(u8::is_ascii_digit) {
        return Err(invalid());
    }
    let digits = |a: u8, b: u8| i64::from(a - b'0') * 10 + i64::from(b - b'0');
    let (hours, minutes) = (digits(h1, h2), digits(m1, m2));
    if hours > 23 || minutes > 59 {
        bail!("Invalid read_electricity_records.{field}, expected a valid timezone offset");
    }
    let sign = if sign == b'+' { 1 } else { -1 };
    Ok(sign * (hours * 60 + minutes) * 60)
}

/// `parseRecordTime`: device local seconds since 2000 of an ISO time.
fn parse_record_time(value: Option<&Json>, field: &str, offset: i64) -> Result<i64> {
    let value = value.and_then(Json::as_str).ok_or_else(|| {
        anyhow!(
            "Invalid read_electricity_records.{field}, expected ISO 8601 datetime with timezone"
        )
    })?;
    match parse_iso_with_offset(value) {
        Some(utc) if utc >= YEAR_2000 => Ok(utc + offset - YEAR_2000),
        _ => bail!(
            "Invalid read_electricity_records.{field}, expected ISO 8601 datetime with timezone at or after 2000-01-01T00:00:00Z"
        ),
    }
}

/// The electrical flag of a request: bit 0 energy, 1 reverse energy, 2 cost, 3 timestamp.
fn electrical_flag(key: &str, payload: &Map<String, Json>, with_cost: bool) -> Result<u8> {
    let boolean = |field: &str| match payload.get(field) {
        Some(Json::Bool(b)) => Ok(*b),
        _ => Err(anyhow!("Invalid {key}.{field}, expected boolean")),
    };
    let energy = boolean("with_energy")?;
    let reverse = boolean("with_reverse_energy")?;
    let cost = if with_cost {
        boolean("with_cost")?
    } else {
        false
    };
    let timestamp = boolean("with_timestamp")?;
    if !energy && !reverse && !cost {
        let fields = if with_cost {
            "with_energy, with_reverse_energy or with_cost"
        } else {
            "with_energy or with_reverse_energy"
        };
        bail!("Invalid {key}, at least one of {fields} must be true");
    }
    Ok(u8::from(energy) | u8::from(reverse) << 1 | u8::from(cost) << 2 | u8::from(timestamp) << 3)
}

/// Starts a read: replaces an unfinished read of the same type and requests the first packet.
fn start_read(meta: &Meta, mut read: RecordRead, first: u16) -> Vec<Action> {
    let endpoint = entity_endpoint(meta);
    let key = timer_key(endpoint, read.sub);
    let mut actions = vec![Action::CancelTimers { key }];
    actions.extend(read.send(endpoint, first));
    meta.store
        .with::<RecordReads, _>(&meta.device.ieee_addr, READS_KEY, |reads| {
            reads.insert((endpoint, read.sub), read);
        });
    actions
}

/// `sonoffExtend.readRecordWithMultiConsumption({withCost})`
pub fn read_record_with_multi_consumption(with_cost: bool) -> Extend {
    let cost = if with_cost { ", cost" } else { "" };
    let flag = |name: &str, description: &str| {
        Expose::binary(name, access::SET, json!(true), json!(false)).with_description(description)
    };
    let mut read_records = Expose::composite(
        "read_electricity_records",
        "read_electricity_records",
        access::SET,
    )
    .with_description(&format!(
        "Read electricity{cost} or power history records from the plug."
    ))
    .with_feature(
        Expose::enumeration(
            "type",
            access::SET,
            RECORD_TYPES.iter().map(|t| json!(t)).collect(),
        )
        .with_description("History record type to read."),
    )
    .with_feature(
        Expose::numeric("page", access::SET)
            .with_value_min(json!(0))
            .with_value_max(json!(0xffff))
            .with_description("History page index. Used only by energy_record_24h reads."),
    )
    .with_feature(flag(
        "with_energy",
        "Request consumed energy. Used by hour/day/month/year reads.",
    ))
    .with_feature(flag(
        "with_reverse_energy",
        "Request reverse energy. Used by hour/day/month/year reads.",
    ));
    if with_cost {
        read_records = read_records.with_feature(flag(
            "with_cost",
            "Request electricity cost. Used by hour/day/month/year reads.",
        ));
    }
    read_records = read_records
        .with_feature(flag(
            "with_timestamp",
            "Request the last timestamp in the response package.",
        ))
        .with_feature(Expose::text("start_time", access::SET).with_description(
            "Record start time in ISO 8601 format with timezone. Example: 2026-05-20T12:00:00+08:00.",
        ))
        .with_feature(Expose::text("end_time", access::SET).with_description(
            "Record end time in ISO 8601 format with timezone. Example: 2026-05-21T12:00:00+08:00.",
        ));
    let mut read_all = Expose::composite(
        "read_all_electricity_records",
        "read_all_electricity_records",
        access::SET,
    )
    .with_description(&format!(
        "Read one page of full electricity{cost} or reverse energy history records from the plug."
    ))
    .with_feature(
        Expose::enumeration("type", access::SET, vec![json!("hour"), json!("day")])
            .with_description("Full history record type to read."),
    )
    .with_feature(
        Expose::numeric("page", access::SET)
            .with_value_min(json!(0))
            .with_value_max(json!(0xffff))
            .with_description("History page index to read."),
    )
    .with_feature(flag("with_energy", "Request consumed energy."))
    .with_feature(flag("with_reverse_energy", "Request reverse energy."));
    if with_cost {
        read_all = read_all.with_feature(flag("with_cost", "Request electricity cost."));
    }
    read_all = read_all.with_feature(flag(
        "with_timestamp",
        "Request the last timestamp in the response package.",
    ));
    let exposes = vec![
        read_records,
        read_all,
        Expose::text("electricity_records", access::STATE)
            .with_description("Last electricity history response as JSON."),
        Expose::text("all_electricity_records", access::STATE)
            .with_description("Last full electricity history page response as JSON."),
    ];
    let to_zigbee = vec![
        ToZigbee {
            keys: vec!["read_electricity_records".into()],
            set: Some(SetImpl::Native(Arc::new(move |key, value, meta| {
                let payload = value.as_object().ok_or_else(|| not_object(key, value))?;
                let kind = payload
                    .get("type")
                    .and_then(Json::as_str)
                    .unwrap_or_default();
                let Some(sub) = RECORD_TYPES.iter().position(|t| *t == kind) else {
                    bail!(
                        "Invalid {key}.type, expected one of: {}",
                        RECORD_TYPES.join(", ")
                    );
                };
                let flag = electrical_flag(key, payload, with_cost)?;
                let start_offset = record_time_offset(payload.get("start_time"), "start_time")?;
                let end_offset = record_time_offset(payload.get("end_time"), "end_time")?;
                if start_offset != end_offset {
                    bail!(
                        "Invalid {key}, start_time and end_time must use the same timezone offset"
                    );
                }
                let start =
                    parse_record_time(payload.get("start_time"), "start_time", start_offset)?;
                let end = parse_record_time(payload.get("end_time"), "end_time", start_offset)?;
                if end < start {
                    bail!(
                        "Invalid {key}.end_time, expected end_time to be greater than or equal to start_time"
                    );
                }
                let read = RecordRead {
                    kind: kind.to_string(),
                    sub: u8::try_from(sub)?,
                    offset: start_offset,
                    flag,
                    start,
                    end,
                    paged_all: false,
                    requested: 0,
                    total: None,
                    packets: BTreeMap::new(),
                    deadline: Instant::now(),
                };
                Ok(SetResult {
                    actions: start_read(meta, read, 0),
                    state: state(key, value.clone()),
                })
            }))),
            ..Default::default()
        },
        ToZigbee {
            keys: vec!["read_all_electricity_records".into()],
            set: Some(SetImpl::Native(Arc::new(move |key, value, meta| {
                let payload = value.as_object().ok_or_else(|| not_object(key, value))?;
                let kind = payload
                    .get("type")
                    .and_then(Json::as_str)
                    .unwrap_or_default();
                let sub: u8 = match kind {
                    "hour" => 0,
                    "day" => 1,
                    _ => bail!("Invalid {key}.type, expected one of: hour, day"),
                };
                let flag = electrical_flag(key, payload, with_cost)?;
                let page = payload
                    .get("page")
                    .and_then(Json::as_f64)
                    .filter(|p| p.fract() == 0.0 && (0.0..=65535.0).contains(p))
                    .ok_or_else(|| {
                        anyhow!("Invalid {key}.page, expected integer between 0 and 65535")
                    })?;
                #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
                let page = page as u16;
                let read = RecordRead {
                    kind: kind.to_string(),
                    sub,
                    offset: local_offset_now(),
                    flag,
                    // full history pages need both times 0xffffffff
                    start: READ_ALL,
                    end: READ_ALL,
                    paged_all: true,
                    requested: page,
                    total: None,
                    packets: BTreeMap::new(),
                    deadline: Instant::now(),
                };
                Ok(SetResult {
                    actions: start_read(meta, read, page),
                    state: state(key, value.clone()),
                })
            }))),
            ..Default::default()
        },
    ];
    let responders = vec![Responder {
        cluster: CLUSTER.into(),
        types: vec![MessageType::Raw],
        respond: Arc::new(|msg, meta| {
            let Some(frame) = raw_frame(msg) else {
                return vec![];
            };
            let server_to_client = frame.first().is_some_and(|f| f & 0b1000 != 0);
            match parse_raw_command(&frame) {
                Some((0x0d, payload)) if server_to_client => {
                    let payload = payload.to_vec();
                    meta.store
                        .with::<RecordReads, _>(&meta.device.ieee_addr, READS_KEY, |reads| {
                            electricity_records_response(reads, msg.endpoint, &payload)
                        })
                }
                _ => vec![],
            }
        }),
    }];
    Extend {
        exposes,
        to_zigbee,
        responders,
        ..Default::default()
    }
}

/// A `readRecordResp` (command 0x0d): sub command, status, electrical flag, total packets,
/// packet, records (and the last timestamp). Publishes the records once all packets arrived,
/// requesting the next packet meanwhile.
fn electricity_records_response(
    reads: &mut RecordReads,
    endpoint: u8,
    bytes: &[u8],
) -> Vec<Action> {
    if bytes.is_empty() {
        tracing::error!("readRecordResp payload is empty");
        return vec![];
    }
    tracing::info!(
        "Received readRecordResp with payload: {}",
        bytes
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect::<Vec<_>>()
            .join(" ")
    );
    if bytes.len() < 2 {
        tracing::error!(
            "readRecordResp payload too short, expected at least 2 bytes but got {}",
            bytes.len()
        );
        return vec![];
    }
    let (sub, status) = (bytes[0], bytes[1]);
    let Some(kind) = RECORD_TYPES.get(usize::from(sub)) else {
        tracing::error!("readRecordResp unknown sub command: {sub}");
        return vec![];
    };
    let key = (endpoint, sub);
    let cancel = Action::CancelTimers {
        key: timer_key(endpoint, sub),
    };
    if reads
        .get(&key)
        .is_some_and(|r| r.deadline <= Instant::now())
    {
        reads.remove(&key);
    }
    let Some(read) = reads.get_mut(&key) else {
        tracing::warn!("Ignoring readRecordResp {kind} because no active read is waiting for it");
        return vec![];
    };
    if status != 0 {
        tracing::error!("readRecordResp failed with status={status}, type={kind}");
        let property = if read.paged_all {
            "all_electricity_records"
        } else {
            "electricity_records"
        };
        reads.remove(&key);
        let v = json!({"type": kind, "status": "failed", "status_code": status});
        return vec![
            cancel,
            Action::PublishState(state(property, json!(v.to_string()))),
        ];
    }
    let data = &bytes[2..];
    if data.len() < 5 {
        tracing::error!(
            "readRecordResp {kind} payload too short, expected at least 5 bytes but got {}",
            data.len()
        );
        return vec![];
    }
    let flag = data[0];
    let (energy, reverse, cost, timestamp) =
        (flag & 1 != 0, flag & 2 != 0, flag & 4 != 0, flag & 8 != 0);
    let record_len = 4 * (usize::from(energy) + usize::from(reverse) + usize::from(cost));
    let total = u16_le(data, 1);
    let current = u16_le(data, 3);
    let mut records = vec![];
    let mut last_package_time = None;
    if record_len == 0 {
        tracing::error!("readRecordResp {kind} has no requested value fields");
    } else {
        let mut end = data.len();
        // year responses have no timestamp; otherwise the last four bytes hold it
        if timestamp && sub != YEAR && end >= 9 {
            end -= 4;
            let t = u32_le(data, end);
            if t != 0 {
                last_package_time = Some(i64::from(t));
            }
        }
        let mut index = 5;
        while index + record_len <= end {
            let mut record = Map::new();
            if energy {
                record.insert("energy".into(), json!(u32_le(data, index)));
                index += 4;
            }
            if reverse {
                record.insert("reverse_energy".into(), json!(u32_le(data, index)));
                index += 4;
            }
            if cost {
                let v = f64::from(u32_le(data, index)) / 100.0;
                record.insert("cost".into(), number_json(v));
                index += 4;
            }
            records.push(record);
        }
        if index < end {
            tracing::warn!(
                "readRecordResp {kind} packet={current} has {} leftover bytes, expected {record_len} bytes per record",
                end - index
            );
        }
    }
    // stale and out-of-order packets of earlier reads are ignored
    if total == 0 || current >= total {
        tracing::warn!("Ignoring readRecordResp {kind} packet={current}, total packets={total}");
        return vec![];
    }
    if current != read.requested {
        tracing::warn!(
            "Ignoring readRecordResp {kind} packet={current}, expected packet={}",
            read.requested
        );
        return vec![];
    }
    if flag != read.flag {
        tracing::warn!(
            "Ignoring readRecordResp {kind} packet={current} with unexpected electrical flag {flag}"
        );
        return vec![];
    }
    if let Some(t) = last_package_time
        && !(read.start == READ_ALL && read.end == READ_ALL)
        && (t < read.start || t > read.end)
    {
        // the timestamp marks the packet boundary, not always the final record's start
        tracing::warn!(
            "readRecordResp unexpected last timestamp {kind} packet={current} has {}, expected between {} and {}",
            format_record_time(t, read.offset),
            format_record_time(read.start, read.offset),
            format_record_time(read.end, read.offset)
        );
    }
    let mut actions = vec![cancel];
    read.total = Some(total);
    let packet_records = attach_time_range(&records, read, last_package_time);
    read.packets.insert(current, packet_records.clone());
    if read.paged_all {
        reads.remove(&key);
        let v = json!({"type": kind, "page": current, "total": total, "records": packet_records});
        actions.push(Action::PublishState(state(
            "all_electricity_records",
            json!(v.to_string()),
        )));
        return actions;
    }
    if current + 1 < total {
        let next = current + 1;
        tracing::info!(
            "readRecordResp {kind} packet {current}/{} requesting packet {next}",
            total - 1
        );
        let failed = json!({"type": kind, "status": "failed", "error": "{error}"});
        actions.push(Action::Try {
            actions: read.send(endpoint, next),
            fallback: vec![Action::PublishState(state(
                "electricity_records",
                json!(failed.to_string()),
            ))],
        });
        return actions;
    }
    let Some(read) = reads.remove(&key) else {
        return actions;
    };
    let all = read.records();
    let mut published = if sub == YEAR {
        attach_time_range(&all, &read, last_package_time)
    } else {
        all
    };
    if sub == YEAR {
        published.truncate(12);
    }
    let v = json!({
        "type": kind,
        "records": published,
        "start": format_record_time(read.start, read.offset),
        "end": format_record_time(read.end, read.offset),
    });
    actions.push(Action::PublishState(state(
        "electricity_records",
        json!(v.to_string()),
    )));
    actions
}

// ---------------------------------------------------------------------------------------------
// local fast scene (MINI-ZB1GSP / MINI-ZB1GP)

/// `sonoffExtend.localFastSceneConfiguration({hasSwitch})`: the `power_protector` scene of
/// attribute `localFastSceneConfiguration` (a ZCL array of bytes).
pub fn local_fast_scene_configuration(has_switch: bool) -> Extend {
    const CURRENT: (f64, f64) = (0.1, 16.0);
    const POWER: (f64, f64) = (2.0, 3840.0);
    const VOLTAGE: (f64, f64) = (85.0, 277.0);
    let numeric = |name: &str, unit: &str, (min, max): (f64, f64), label: Option<&str>| {
        let e = Expose::numeric(name, access::STATE_SET)
            .with_unit(unit)
            .with_value_min(number_json(min))
            .with_value_max(number_json(max));
        match label {
            Some(l) if !has_switch => e.with_label(l),
            _ => e,
        }
    };
    let flag = |name: &str, label: Option<&str>| {
        let e = Expose::binary(name, access::STATE_SET, json!(true), json!(false));
        match label {
            Some(l) if !has_switch => e.with_label(l),
            _ => e,
        }
    };
    let mut expose = Expose::composite("power_protector", "power_protector", access::STATE_SET);
    if !has_switch {
        expose = expose.with_label("Electrical Monitoring");
    }
    expose = expose
        .with_feature(numeric(
            "max_current_protect",
            "A",
            CURRENT,
            Some("Overcurrent Monitoring"),
        ))
        .with_feature(numeric(
            "max_power_protect",
            "W",
            POWER,
            Some("Overpower Monitoring"),
        ))
        .with_feature(flag(
            "max_voltage_protect_enabled",
            Some("Overvoltage Monitoring"),
        ))
        .with_feature(numeric(
            "max_voltage_protect",
            "V",
            VOLTAGE,
            Some("Overvoltage Monitoring"),
        ))
        .with_feature(flag(
            "min_voltage_protect_enabled",
            Some("Undervoltage Monitoring"),
        ))
        .with_feature(numeric(
            "min_voltage_protect",
            "V",
            VOLTAGE,
            Some("Undervoltage Monitoring"),
        ));
    if has_switch {
        expose = expose
            .with_feature(flag("external_switch_only_recovery", None))
            .with_feature(flag("auto_recovery", None));
    }
    let from_zigbee = vec![fz(
        CLUSTER,
        REPORT,
        vec![],
        Arc::new(move |msg, _| {
            let bytes: Vec<u8> = msg
                .data
                .get("localFastSceneConfiguration")?
                .as_array()?
                .iter()
                .map(|b| to_int32(js_number(Some(b))).to_le_bytes()[0])
                .collect();
            if bytes.len() < 3 {
                return None;
            }
            let mut result = Payload::new();
            let mut index = 3;
            while index + 1 < bytes.len() {
                let (scene_type, length) = (bytes[index], usize::from(bytes[index + 1]));
                index += 2;
                let value = &bytes[index.min(bytes.len())..(index + length).min(bytes.len())];
                index += length;
                if scene_type != 0x02 {
                    continue;
                }
                if value.first() != Some(&1) {
                    tracing::error!(
                        "Local fast scene power_protector is reported as disabled. Ignoring disabled state and reporting scene data."
                    );
                }
                let max_voltage = u32_le(value, 10);
                let min_voltage = u32_le(value, 14);
                let milli = |v: u32| number_json(f64::from(v) / 1000.0);
                let mut scene = json!({
                    "max_current_protect": milli(u32_le(value, 1)),
                    "max_power_protect": milli(u32_le(value, 5)),
                    "max_voltage_protect_enabled": max_voltage & 0x8000_0000 != 0,
                    "max_voltage_protect": milli(max_voltage & 0x7fff_ffff),
                    "min_voltage_protect_enabled": min_voltage & 0x8000_0000 != 0,
                    "min_voltage_protect": milli(min_voltage & 0x7fff_ffff),
                });
                if has_switch {
                    scene["external_switch_only_recovery"] = json!(value.get(9) == Some(&1));
                    scene["auto_recovery"] = json!(value.get(18) == Some(&1));
                }
                result.insert("power_protector".into(), scene);
            }
            (!result.is_empty()).then_some(result)
        }),
    )];
    let to_zigbee = vec![ToZigbee {
        keys: vec!["power_protector".into()],
        set: Some(SetImpl::Native(Arc::new(move |key, value, meta| {
            let scene = value.as_object().ok_or_else(|| not_object(key, value))?;
            let boolean = |p: &str| {
                scene
                    .get(p)
                    .and_then(Json::as_bool)
                    .ok_or_else(|| anyhow!("Invalid {key}.{p}, expected boolean"))
            };
            // without the switch, the recovery flags keep their cached value
            let configured = |p: &str| {
                if has_switch {
                    boolean(p)
                } else {
                    Ok(meta
                        .state
                        .get("power_protector")
                        .and_then(|s| s.get(p))
                        .and_then(Json::as_bool)
                        .unwrap_or(false))
                }
            };
            let number = |p: &str| {
                scene
                    .get(p)
                    .and_then(Json::as_f64)
                    .filter(|v| v.is_finite())
                    .ok_or_else(|| anyhow!("Invalid {key}.{p}, expected number"))
            };
            let check = |p: &str, v: f64, (min, max): (f64, f64)| {
                if v < min || v > max {
                    bail!("Invalid {key}.{p}, expected value between {min} and {max}");
                }
                Ok(())
            };
            let max_current = number("max_current_protect")?;
            let max_power = number("max_power_protect")?;
            let max_voltage = number("max_voltage_protect")?;
            let min_voltage = number("min_voltage_protect")?;
            check("max_current_protect", max_current, CURRENT)?;
            check("max_power_protect", max_power, POWER)?;
            check("max_voltage_protect", max_voltage, VOLTAGE)?;
            check("min_voltage_protect", min_voltage, VOLTAGE)?;
            #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
            let milli = |v: f64| ((v * 1000.0).round() as i64 as u32).to_le_bytes();
            let mut scene_value = vec![1u8];
            scene_value.extend(milli(max_current));
            scene_value.extend(milli(max_power));
            scene_value.push(u8::from(configured("external_switch_only_recovery")?));
            let voltage = |enabled: bool, v: f64| {
                let bits = u32::from_le_bytes(milli(v)) & 0x7fff_ffff;
                (if enabled { 0x8000_0000 } else { 0 } | bits).to_le_bytes()
            };
            scene_value.extend(voltage(
                boolean("max_voltage_protect_enabled")?,
                max_voltage,
            ));
            scene_value.extend(voltage(
                boolean("min_voltage_protect_enabled")?,
                min_voltage,
            ));
            scene_value.push(u8::from(configured("auto_recovery")?));
            scene_value.push(1);
            let mut bytes = vec![0x00, 0x01, 0x01, 0x02, u8::try_from(scene_value.len())?];
            bytes.extend(scene_value);
            let mut state_value = scene.clone();
            state_value.remove("enabled");
            Ok(SetResult {
                actions: vec![Action::Zcl(ZclAction::Write {
                    endpoint: None,
                    cluster: CLUSTER.into(),
                    // by id like herdsman (MINI-ZB1GP's cluster doesn't name it)
                    attributes: vec![(
                        "28694".into(),
                        Some(dt::ARRAY),
                        json!({"elementType": 0x20, "elements": bytes}),
                    )],
                    manufacturer_code: None,
                    disable_response: false,
                })],
                state: state(key, Json::Object(state_value)),
            })
        }))),
        get: Some(GetImpl::Native(Arc::new(|_, _| {
            Ok(vec![read(&["localFastSceneConfiguration"])])
        }))),
        ..Default::default()
    }];
    Extend {
        exposes: vec![expose],
        from_zigbee,
        to_zigbee,
        ..Default::default()
    }
}
