//! Tuya (herdsman-converters `lib/tuya.ts`): datapoints, time sync, base extends.

use std::collections::HashMap;
use std::sync::atomic::{AtomicU16, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use anyhow::{Result, bail};
use serde_json::{Value as Json, json};

use crate::devices::command_types;
use crate::devices::converters::read;
use crate::devices::exposes::{Expose, access, presets};
use crate::devices::{
    Action, CustomAttribute, CustomCluster, Extend, Meta, Poll, Responder, ZclAction, ZclMessage,
};
use crate::protocol::zcl::dt;

pub const CLUSTER: &str = "manuSpecificTuya";
const DATA_REQUEST: u8 = 0x00;
const MCU_SYNC_TIME: u8 = 0x24;
const MCU_GATEWAY_CONNECTION_STATUS: u8 = 0x25;
/// `constants.OneJanuary2000` in seconds.
const ONE_JANUARY_2000: i64 = 946_684_800;

/// Datapoint types (`dataTypes` of lib/legacy.ts)
pub mod dp_type {
    pub const RAW: u8 = 0;
    pub const BOOL: u8 = 1;
    pub const VALUE: u8 = 2;
    pub const STRING: u8 = 3;
    pub const ENUM: u8 = 4;
    pub const BITMAP: u8 = 5;
}

fn command(id: u8, payload: Vec<u8>, disable_response: bool) -> Action {
    Action::Zcl(ZclAction::Command {
        endpoint: None,
        cluster: CLUSTER.into(),
        command: id,
        cluster_specific: true,
        payload,
        manufacturer_code: None,
        disable_response,
    })
}

/// Payload of `mcuSyncTime`: `payloadSize` (uint16) + UTC and local time (big endian u32),
/// counted from 1970 or 2000.
#[expect(
    clippy::cast_possible_truncation,
    reason = "Tuya time sync carries the seconds as a wrapping u32"
)]
pub fn sync_time_payload(time_start: &str, utc_now: i64, local_offset_secs: i64) -> Vec<u8> {
    let utc = if time_start == "2000" {
        utc_now - ONE_JANUARY_2000
    } else {
        utc_now
    };
    let local = utc + local_offset_secs;
    let mut p = 8u16.to_le_bytes().to_vec();
    p.extend_from_slice(&(utc as u32).to_be_bytes());
    p.extend_from_slice(&(local as u32).to_be_bytes());
    p
}

fn sync_time(time_start: &str) -> Action {
    let now = chrono::Local::now();
    command(
        MCU_SYNC_TIME,
        sync_time_payload(
            time_start,
            now.timestamp(),
            now.offset().local_minus_utc().into(),
        ),
        false,
    )
}

/// `tuyaBase`'s converter: answers `mcuSyncTime` (unless `time_start` is `off`), with
/// `force_time_updates` also sends the time on any Tuya message once an hour, and answers
/// `mcuGatewayConnectionStatus`.
fn respond(
    default_time_start: &str,
    next_update: Option<&Mutex<HashMap<String, Instant>>>,
    msg: &ZclMessage,
    meta: &Meta,
) -> Vec<Action> {
    let ieee = &meta.device.ieee_addr;
    let force = next_update.is_some_and(|m| {
        m.lock()
            .expect("poisoned")
            .get(ieee)
            .is_none_or(|t| *t < Instant::now())
    });
    let time_start = match meta.options.get("time_start").and_then(Json::as_str) {
        Some(t @ ("1970" | "2000" | "off")) => t,
        Some(other) => {
            tracing::warn!("Invalid option \"{other}\" for {ieee}.time_start, using default");
            default_time_start
        }
        None => default_time_start,
    };
    if time_start != "off" && (msg.msg_type.command_name() == Some("mcuSyncTime") || force) {
        if let Some(m) = next_update {
            m.lock()
                .expect("poisoned")
                .insert(ieee.clone(), Instant::now() + Duration::from_secs(3600));
        }
        return vec![sync_time(time_start)];
    }
    if msg.msg_type.command_name() == Some("mcuGatewayConnectionStatus") {
        // 0x01: the gateway is connected to the internet
        return vec![command(
            MCU_GATEWAY_CONNECTION_STATUS,
            vec![0x01, 0x00, 0x01],
            true,
        )];
    }
    vec![]
}

/// `tuyaOptions.timeStart(default)`
pub fn time_start_option(default: &str) -> Expose {
    Expose::enumeration("time_start", access::SET, vec![json!("1970"), json!("2000"), json!("off")]).with_description(&format!(
        "Reply to Tuya-specific time synchronization requests: \"1970\" - Reply with seconds since 1970/01/01 (recommended, should stop the device from asking), \"2000\" - Reply with seconds since 2000/01/01 (use if the weekday is wrong with 1970), \"off\" - Don't reply (use if replying causes too much traffic). Default for this device: \"{default}\""
    ))
}

/// `addTuyaGenOnOffCluster`
fn gen_on_off_cluster() -> CustomCluster {
    let attr = |id: u16, name: &str| CustomAttribute {
        id,
        name: name.into(),
        data_type: dt::ENUM8,
        manufacturer_code: None,
    };
    CustomCluster {
        id: 0x0006,
        name: "genOnOff".into(),
        attributes: vec![
            attr(0x5000, "tuyaBacklightSwitch"),
            attr(0x8001, "tuyaBacklightMode"),
            attr(0x8002, "moesStartUpOnOff"),
            attr(0x8004, "tuyaOperationMode"),
        ],
    }
}

/// `tuya.modernExtend.tuyaBase()` (non-datapoint devices): time sync / gateway status replies,
/// `time_start` option, Tuya cluster attributes and the "magic packet" read on configure.
pub fn base(time_start: &str, force_time_updates: bool) -> Extend {
    let default = time_start.to_string();
    let next_update = force_time_updates.then(|| Arc::new(Mutex::new(HashMap::new())));
    let types = command_types([
        "mcuSyncTime",
        "mcuGatewayConnectionStatus",
        "dataResponse",
        "dataReport",
        "dataReportAlt",
        "activeStatusReport",
        "activeStatusReportAlt",
    ]);
    Extend {
        options: vec![time_start_option(time_start)],
        responders: vec![Responder {
            cluster: CLUSTER.into(),
            types: types.to_vec(),
            respond: Arc::new(move |msg, meta| {
                respond(&default, next_update.as_deref(), msg, meta)
            }),
        }],
        // configureMagicPacket (unsupported attributes are ignored)
        configure: vec![Action::Optional(Box::new(read(
            "genBasic",
            &[
                "manufacturerName",
                "zclVersion",
                "appVersion",
                "modelId",
                "powerSource",
                "65534",
            ],
        )))],
        custom_clusters: vec![gen_on_off_cluster()],
        ..Default::default()
    }
}

/// `tuya.modernExtend.electricityMeasurementPoll()`
pub fn electricity_measurement_poll(electrical_measurement: bool, metering: bool) -> Extend {
    let mut actions = vec![];
    if electrical_measurement {
        actions.push(read(
            "haElectricalMeasurement",
            &["rmsVoltage", "rmsCurrent", "activePower"],
        ));
    }
    if metering {
        actions.push(read("seMetering", &["currentSummDelivered"]));
    }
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

// --- datapoints (lib/legacy.ts) ----------------------------------------------------------

/// Parses the payload of `dataResponse` / `dataReport`: `seq` (uint16) + datapoints
/// (`dp`, `datatype`, uint16 big endian length, data), like herdsman's
/// `LIST_TUYA_DATAPOINT_VALUES`.
pub fn parse_datapoints(payload: &[u8]) -> serde_json::Map<String, Json> {
    let mut data = serde_json::Map::new();
    let seq = payload
        .get(..2)
        .map_or(0, |b| u16::from_le_bytes([b[0], b[1]]));
    let mut values = vec![];
    let mut rest = payload.get(2..).unwrap_or_default();
    while rest.len() >= 4 {
        let len = usize::from(u16::from_be_bytes([rest[2], rest[3]]));
        let Some(bytes) = rest.get(4..4 + len) else {
            break;
        };
        values.push(json!({"dp": rest[0], "datatype": rest[1], "data": bytes}));
        rest = &rest[4 + len..];
    }
    data.insert("seq".into(), json!(seq));
    data.insert("dpValues".into(), Json::Array(values));
    data
}

/// `getDataValue`
#[expect(
    clippy::cast_possible_truncation,
    reason = "herdsman decodes VALUE / BITMAP datapoints as 32 bit signed integers"
)]
pub fn data_value(dp_value: &Json) -> Json {
    let bytes: Vec<u8> = dp_value["data"]
        .as_array()
        .map(|a| {
            a.iter()
                .filter_map(|b| b.as_u64().and_then(|b| u8::try_from(b).ok()))
                .collect()
        })
        .unwrap_or_default();
    let number = || bytes.iter().fold(0u64, |acc, b| (acc << 8) | u64::from(*b));
    match dp_value["datatype"]
        .as_u64()
        .and_then(|t| u8::try_from(t).ok())
    {
        Some(dp_type::RAW) => json!(bytes),
        Some(dp_type::BOOL) => json!(bytes.first() == Some(&1)),
        Some(dp_type::VALUE | dp_type::BITMAP) => {
            // JavaScript `value << 8` works on 32 bit signed integers
            json!(number() as u32 as i32)
        }
        Some(dp_type::STRING) => {
            json!(bytes.iter().map(|b| char::from(*b)).collect::<String>())
        }
        Some(dp_type::ENUM) => json!(bytes.first().copied().unwrap_or_default()),
        _ => Json::Null,
    }
}

static SEQ: AtomicU16 = AtomicU16::new(0);

/// `sendDataPoints`: a `dataRequest` with one datapoint (`disableDefaultResponse`).
#[expect(
    clippy::cast_possible_truncation,
    reason = "a datapoint fits in a Zigbee frame (far below 64 KiB)"
)]
pub fn data_request(dp: u8, datatype: u8, data: &[u8]) -> Action {
    let seq = SEQ
        .fetch_update(Ordering::Relaxed, Ordering::Relaxed, |s| {
            Some((s + 1) % 0xffff)
        })
        .unwrap_or_default();
    let mut payload = seq.to_le_bytes().to_vec();
    payload.extend_from_slice(&[dp, datatype]);
    payload.extend_from_slice(&(data.len() as u16).to_be_bytes());
    payload.extend_from_slice(data);
    command(DATA_REQUEST, payload, true)
}

/// `sendDataPointBool` / `sendDataPointValue` / `sendDataPointEnum` / string
#[expect(
    clippy::cast_possible_truncation,
    reason = "Tuya VALUE datapoints are 32 bit two's complement"
)]
pub fn send_datapoint(dp: u8, datatype: u8, value: &Json) -> Result<Action> {
    let data = match datatype {
        dp_type::BOOL => vec![u8::from(
            value
                .as_bool()
                .unwrap_or_else(|| value.as_f64().is_some_and(|v| v != 0.0)),
        )],
        dp_type::VALUE => {
            let Some(v) = value.as_f64() else {
                bail!("datapoint {dp}: value must be a number, got {value}")
            };
            (v as i64 as u32).to_be_bytes().to_vec()
        }
        dp_type::ENUM => vec![
            value
                .as_u64()
                .and_then(|v| u8::try_from(v).ok())
                .ok_or_else(|| anyhow::anyhow!("datapoint {dp}: enum must be a number 0..255"))?,
        ],
        dp_type::STRING => value.as_str().unwrap_or_default().bytes().collect(),
        dp_type::RAW | dp_type::BITMAP => value
            .as_array()
            .and_then(|a| {
                a.iter()
                    .map(|b| b.as_u64().and_then(|b| u8::try_from(b).ok()))
                    .collect::<Option<Vec<u8>>>()
            })
            .ok_or_else(|| anyhow::anyhow!("datapoint {dp}: raw data must be an array of bytes"))?,
        other => bail!("datapoint {dp}: unknown datatype {other}"),
    };
    Ok(data_request(dp, datatype, &data))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn datapoints_roundtrip() {
        // seq 0x0102, dp 104 value 600, dp 102 string "12:00:00"
        let mut p = vec![0x02, 0x01, 104, 2, 0, 4, 0, 0, 0x02, 0x58, 102, 3, 0, 8];
        p.extend_from_slice(b"12:00:00");
        let d = parse_datapoints(&p);
        assert_eq!(d["seq"], 0x0102);
        let dps = d["dpValues"].as_array().unwrap();
        assert_eq!(data_value(&dps[0]), json!(600));
        assert_eq!(data_value(&dps[1]), json!("12:00:00"));
        let Action::Zcl(ZclAction::Command {
            command,
            payload,
            disable_response,
            ..
        }) = send_datapoint(104, dp_type::VALUE, &json!(600)).unwrap()
        else {
            panic!()
        };
        assert_eq!((command, disable_response), (0, true));
        assert_eq!(payload[2..], [104, 2, 0, 4, 0, 0, 0x02, 0x58]);
    }
}
