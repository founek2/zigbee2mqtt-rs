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

/// The remote sensor list written to the ARRAY attribute 0x601E (SNZB-02DR2 remote sources,
/// SNZB-02UL remote sensor data): `01 01 00 03`, the TLV length, the item count, then per item
/// `type, sensor id, state, value length, value`.
pub(super) fn remote_sensor_elements(items: &[(u8, u8, u8, &[u8])]) -> Vec<u8> {
    let byte = |n: usize| u8::try_from(n).unwrap_or(u8::MAX);
    let tlv_length = 1 + items.iter().map(|i| 4 + i.3.len()).sum::<usize>();
    let mut elements = vec![0x01, 0x01, 0x00, 0x03, byte(tlv_length), byte(items.len())];
    for (kind, id, state, value) in items {
        elements.extend([*kind, *id, *state, byte(value.len())]);
        elements.extend_from_slice(value);
    }
    elements
}

pub(super) fn not_object(key: &str, value: &Json) -> anyhow::Error {
    anyhow!("{key} is not a object, got {value}")
}

// fromZigbee converters of the plugs
