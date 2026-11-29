//! Helpers shared by the SONOFF extends: eWeLink cluster actions, raw frames, JavaScript numbers.

use anyhow::anyhow;
use serde_json::Value as Json;

use crate::devices::{Action, Payload, ZclAction};

use super::CLUSTER;

pub(super) fn command(id: u8, payload: Vec<u8>, disable_default_response: bool) -> Action {
    Action::Zcl(ZclAction::command(CLUSTER, id, payload).disable_response(disable_default_response))
}

pub(super) fn read(attributes: &[&str]) -> Action {
    Action::Zcl(ZclAction::read(CLUSTER, attributes.iter().copied()))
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

pub(super) fn not_object(key: &str, value: &Json) -> anyhow::Error {
    anyhow!("{key} is not a object, got {value}")
}

// fromZigbee converters of the plugs
