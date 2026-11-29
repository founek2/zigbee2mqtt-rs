//! Helpers shared by the SONOFF extends: eWeLink cluster actions, raw frames, JavaScript numbers.

use anyhow::anyhow;
use serde_json::Value as Json;

use crate::devices::{Action, Payload, ZclAction};

use super::CLUSTER;

pub(super) fn command(id: u8, payload: Vec<u8>, disable_default_response: bool) -> Action {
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

pub(super) fn read(attributes: &[&str]) -> Action {
    Action::Zcl(ZclAction::Read {
        endpoint: None,
        cluster: CLUSTER.into(),
        attributes: attributes.iter().map(ToString::to_string).collect(),
        manufacturer_code: None,
    })
}

pub(super) fn state(key: &str, value: Json) -> Payload {
    Payload::from_iter([(key.to_string(), value)])
}

/// `readUInt32LE(data, index)` of lib/sonoff.ts (missing bytes are 0).
pub(super) fn u32_le(data: &[u8], index: usize) -> u32 {
    (0..4).fold(0, |acc, i| {
        acc | u32::from(data.get(index + i).copied().unwrap_or(0)) << (8 * i)
    })
}

/// `readUInt16LE(data, index)` of lib/sonoff.ts (missing bytes are 0).
pub(super) fn u16_le(data: &[u8], index: usize) -> u16 {
    u16::from(data.get(index).copied().unwrap_or(0))
        | u16::from(data.get(index + 1).copied().unwrap_or(0)) << 8
}

/// `parseSWVZFRawZclCommand`: the command id and payload of a raw ZCL frame.
pub(super) fn parse_raw_command(frame: &[u8]) -> Option<(u8, &[u8])> {
    let header = if frame.first()? & 0b100 != 0 { 5 } else { 3 };
    if frame.len() < header {
        return None;
    }
    Some((frame[header - 1], &frame[header..]))
}

/// JavaScript `Number(v ?? 0)`.
pub(super) fn js_number(v: Option<&Json>) -> f64 {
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
pub(super) fn to_int32(v: f64) -> i32 {
    if !v.is_finite() {
        return 0;
    }
    v.trunc().rem_euclid(4_294_967_296.0) as u32 as i32
}

pub(super) fn not_object(key: &str, value: &Json) -> anyhow::Error {
    anyhow!("{key} is not a object, got {value}")
}

// fromZigbee converters of the plugs
