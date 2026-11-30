//! Electricity records with energy / reverse energy (`readRecordWithMultiConsumption`).

use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;
use std::time::{Duration, Instant};

use anyhow::{Result, anyhow, bail};
use chrono::DateTime;
use serde_json::{Map, Value as Json, json};

use crate::devices::RespondImpl;
use crate::devices::exposes::{Expose, access};
use crate::devices::{
    Action, Extend, MessageType, Meta, Payload, Responder, SetImpl, SetResult, ToZigbee,
    number_json,
};

use crate::devices::vendors::sonoff::CLUSTER;
use crate::devices::vendors::sonoff::energy::consumption::add_months;
use crate::devices::vendors::sonoff::helpers::{
    command, not_object, parse_raw_command, state, u16_le, u32_le,
};
use crate::util::local_utc_offset_secs;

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
    let exposes = vec![
        read_records_expose(with_cost),
        read_all_expose(with_cost),
        Expose::text("electricity_records", access::STATE)
            .with_description("Last electricity history response as JSON."),
        Expose::text("all_electricity_records", access::STATE)
            .with_description("Last full electricity history page response as JSON."),
    ];
    let to_zigbee = vec![
        ToZigbee {
            keys: vec!["read_electricity_records".into()],
            set: Some(SetImpl::Native(Arc::new(move |key, value, meta| {
                read_records_set(key, value, meta, with_cost)
            }))),
            ..Default::default()
        },
        ToZigbee {
            keys: vec!["read_all_electricity_records".into()],
            set: Some(SetImpl::Native(Arc::new(move |key, value, meta| {
                read_all_set(key, value, meta, with_cost)
            }))),
            ..Default::default()
        },
    ];
    let responders = vec![Responder {
        cluster: CLUSTER.into(),
        types: vec![MessageType::Raw],
        respond: RespondImpl::Native(Arc::new(|msg, meta| {
            let Some(frame) = msg.frame() else {
                return vec![];
            };
            let server_to_client = frame.first().is_some_and(|f| f & 0b1000 != 0);
            match parse_raw_command(frame) {
                Some((0x0d, payload)) if server_to_client => {
                    let payload = payload.to_vec();
                    meta.store
                        .with::<RecordReads, _>(&meta.device.ieee_addr, READS_KEY, |reads| {
                            electricity_records_response(reads, msg.endpoint, &payload)
                        })
                }
                _ => vec![],
            }
        })),
    }];
    Extend {
        exposes,
        to_zigbee,
        responders,
        ..Default::default()
    }
}

fn request_flag(name: &str, description: &str) -> Expose {
    Expose::binary(name, access::SET, json!(true), json!(false)).with_description(description)
}

/// The `read_electricity_records` composite.
fn read_records_expose(with_cost: bool) -> Expose {
    let cost = if with_cost { ", cost" } else { "" };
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
    .with_feature(request_flag(
        "with_energy",
        "Request consumed energy. Used by hour/day/month/year reads.",
    ))
    .with_feature(request_flag(
        "with_reverse_energy",
        "Request reverse energy. Used by hour/day/month/year reads.",
    ));
    if with_cost {
        read_records = read_records.with_feature(request_flag(
            "with_cost",
            "Request electricity cost. Used by hour/day/month/year reads.",
        ));
    }
    read_records
        .with_feature(request_flag(
            "with_timestamp",
            "Request the last timestamp in the response package.",
        ))
        .with_feature(Expose::text("start_time", access::SET).with_description(
            "Record start time in ISO 8601 format with timezone. Example: 2026-05-20T12:00:00+08:00.",
        ))
        .with_feature(Expose::text("end_time", access::SET).with_description(
            "Record end time in ISO 8601 format with timezone. Example: 2026-05-21T12:00:00+08:00.",
        ))
}

/// The `read_all_electricity_records` composite.
fn read_all_expose(with_cost: bool) -> Expose {
    let cost = if with_cost { ", cost" } else { "" };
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
    .with_feature(request_flag("with_energy", "Request consumed energy."))
    .with_feature(request_flag(
        "with_reverse_energy",
        "Request reverse energy.",
    ));
    if with_cost {
        read_all = read_all.with_feature(request_flag("with_cost", "Request electricity cost."));
    }
    read_all.with_feature(request_flag(
        "with_timestamp",
        "Request the last timestamp in the response package.",
    ))
}

/// `read_electricity_records`: records of a type between two times.
fn read_records_set(key: &str, value: &Json, meta: &Meta, with_cost: bool) -> Result<SetResult> {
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
        bail!("Invalid {key}, start_time and end_time must use the same timezone offset");
    }
    let start = parse_record_time(payload.get("start_time"), "start_time", start_offset)?;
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
}

/// `read_all_electricity_records`: one page of the full hour / day history.
fn read_all_set(key: &str, value: &Json, meta: &Meta, with_cost: bool) -> Result<SetResult> {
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
        .ok_or_else(|| anyhow!("Invalid {key}.page, expected integer between 0 and 65535"))?;
    #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let page = page as u16;
    let read = RecordRead {
        kind: kind.to_string(),
        sub,
        offset: local_utc_offset_secs(),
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
}

/// One packet of a `readRecordResp` after the sub command and status.
struct RecordPacket {
    flag: u8,
    total: u16,
    current: u16,
    records: Vec<Map<String, Json>>,
    last_package_time: Option<i64>,
}

/// Parses the electrical flag, total packets, packet number, records and the last timestamp.
fn parse_record_packet(kind: &str, sub: u8, data: &[u8]) -> Option<RecordPacket> {
    if data.len() < 5 {
        tracing::error!(
            "readRecordResp {kind} payload too short, expected at least 5 bytes but got {}",
            data.len()
        );
        return None;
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
    Some(RecordPacket {
        flag,
        total,
        current,
        records,
        last_package_time,
    })
}

/// Whether the packet belongs to the active read: stale and out-of-order packets of earlier
/// reads are ignored.
fn packet_expected(read: &RecordRead, kind: &str, packet: &RecordPacket) -> bool {
    let RecordPacket {
        flag,
        total,
        current,
        ..
    } = *packet;
    if total == 0 || current >= total {
        tracing::warn!("Ignoring readRecordResp {kind} packet={current}, total packets={total}");
        return false;
    }
    if current != read.requested {
        tracing::warn!(
            "Ignoring readRecordResp {kind} packet={current}, expected packet={}",
            read.requested
        );
        return false;
    }
    if flag != read.flag {
        tracing::warn!(
            "Ignoring readRecordResp {kind} packet={current} with unexpected electrical flag {flag}"
        );
        return false;
    }
    if let Some(t) = packet.last_package_time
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
    true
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
    let Some(packet) = parse_record_packet(kind, sub, &bytes[2..]) else {
        return vec![];
    };
    if !packet_expected(read, kind, &packet) {
        return vec![];
    }
    let RecordPacket {
        total,
        current,
        last_package_time,
        ..
    } = packet;
    let mut actions = vec![cancel];
    read.total = Some(total);
    let packet_records = attach_time_range(&packet.records, read, last_package_time);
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
    actions.push(Action::PublishState(state(
        "electricity_records",
        json!(final_records(kind, sub, &read, last_package_time).to_string()),
    )));
    actions
}

/// The records of a completed read; year records get their time range and at most 12 months.
fn final_records(kind: &str, sub: u8, read: &RecordRead, last_package_time: Option<i64>) -> Json {
    let all = read.records();
    let mut published = if sub == YEAR {
        attach_time_range(&all, read, last_package_time)
    } else {
        all
    };
    if sub == YEAR {
        published.truncate(12);
    }
    json!({
        "type": kind,
        "records": published,
        "start": format_record_time(read.start, read.offset),
        "end": format_record_time(read.end, read.offset),
    })
}
