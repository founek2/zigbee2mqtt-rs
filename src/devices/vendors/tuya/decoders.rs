//! Decoders of the structured Tuya datapoint values (`phaseVariant*`, `cycleSchedule`,
//! `inchingSwitch2`, circuit breaker faults) and `onOffWithZeros`.

use anyhow::{Result, bail};
use serde_json::{Map, Value as Json, json};

use super::value_converters::{Converted, js_number};
use crate::devices::Meta;
use crate::devices::number::number_json;
use crate::util::js_truthy;

/// `phaseVariant2WithPhase(phase)`: voltage (2), current (3), power (3), big endian.
pub(super) fn phase_variant2(b: &[u8], phase: &str) -> Json {
    // negative power: 0x800000..=0x99999a offset encoding, above it two's complement
    const NEGATIVE_POWER_OFFSET: i64 = 0x99_999a;
    const NEGATIVE_POWER_THRESHOLD: i64 = 0x80_0000;
    let at = |i: usize| i64::from(b.get(i).copied().unwrap_or(0));
    let mut power = at(7) | at(6) << 8 | at(5) << 16;
    if power > NEGATIVE_POWER_OFFSET {
        power -= 0x100_0000;
    } else if power >= NEGATIVE_POWER_THRESHOLD {
        power -= NEGATIVE_POWER_OFFSET;
    }
    #[expect(clippy::cast_precision_loss, reason = "24 bit values")]
    let (voltage, current) = (
        (at(1) | at(0) << 8) as f64 / 10.0,
        (at(4) | at(3) << 8 | at(2) << 16) as f64 / 1000.0,
    );
    json!({
        format!("voltage_{phase}"): number_json(voltage),
        format!("current_{phase}"): number_json(current),
        format!("power_{phase}"): power,
    })
}

/// `phaseVariant4`: voltage (uint16), current (3 bytes), power (3 bytes), big endian.
pub(super) fn phase_variant4(b: &[u8]) -> Result<Json> {
    if b.len() < 8 {
        bail!("phaseVariant4: {} bytes, expected 8", b.len());
    }
    let n = |r: std::ops::Range<usize>| b[r].iter().fold(0u32, |acc, x| acc << 8 | u32::from(*x));
    Ok(json!({
        "voltage": number_json(f64::from(n(0..2)) / 10.0),
        "current": number_json(f64::from(n(2..5)) / 1000.0),
        "power": n(5..8),
    }))
}

/// `circuitBreakerFaultList`: one fault per bit.
const CIRCUIT_BREAKER_FAULTS: [&str; 17] = [
    "short_circuit",
    "surge",
    "overload",
    "leakage_current",
    "temperature",
    "fire",
    "high_power",
    "self_test",
    "over_current",
    "unbalance",
    "over_voltage",
    "under_voltage",
    "miss_phase",
    "outage",
    "magnetism", // or negative_power
    "credit",
    "no_balance",
];

pub(super) fn circuit_breaker_faults(v: &Json, negative_power: bool) -> Json {
    #[expect(
        clippy::cast_possible_truncation,
        reason = "JavaScript bitwise operators work on 32 bit integers"
    )]
    let bits = js_number(v) as i64 as u32;
    let faults: Vec<&str> = CIRCUIT_BREAKER_FAULTS
        .iter()
        .enumerate()
        .filter(|(i, _)| bits & (1 << i) != 0)
        .map(|(_, f)| {
            if negative_power && *f == "magnetism" {
                "negative_power"
            } else {
                f
            }
        })
        .collect();
    json!(faults)
}

/// `onOffWithZeros.from`: zero power / current while off, the countdown restarts on a change.
pub(super) fn on_off_with_zeros(v: &Json, meta: &Meta) -> Converted {
    let mut extra = Map::new();
    let result = if js_truthy(v) {
        "ON"
    } else {
        // the device is slow to report, zero values can be assumed when off
        extra.extend([
            ("status".to_string(), json!("off")),
            ("current".to_string(), json!(0)),
            ("power".to_string(), json!(0)),
        ]);
        "OFF"
    };
    if meta.state.get("state").and_then(Json::as_str) != Some(result) {
        extra.insert("countdown".into(), json!(0));
    }
    Converted {
        value: json!(result),
        extra,
    }
}

/// `cycleSchedule.from`: 10 byte schedules after a 10 byte header.
pub(super) fn cycle_schedule(b: &[u8]) -> Json {
    let u16_at = |i: usize| u16::from_be_bytes([b[i], b[i + 1]]);
    let mut schedules = vec![];
    let mut offset = 10;
    while offset + 9 < b.len() {
        schedules.push(json!({
            "enabled": b[offset] == 1,
            "daysMask": b[offset + 1],
            "startTime": u16_at(offset + 2),
            "endTime": u16_at(offset + 4),
            "onDuration": u16_at(offset + 6),
            "offDuration": u16_at(offset + 8),
        }));
        offset += 10;
    }
    json!(schedules)
}

/// `inchingSwitch2.from`: state (uint8) + seconds (uint16 big endian).
pub(super) fn inching_from(b: &[u8]) -> Result<Json> {
    if b.len() < 3 {
        bail!("inchingSwitch2: {} bytes, expected 3", b.len());
    }
    let total = u16::from_be_bytes([b[1], b[2]]);
    Ok(json!({
        "state": if b[0] == 1 { "ON" } else { "OFF" },
        "minutes": total / 60,
        "seconds": total % 60,
    }))
}

/// `inchingSwitch2.to`: missing fields from the current state, sent as a base64 string.
pub(super) fn inching_to(v: &Json, meta: &Meta) -> String {
    let current = meta.state.get("inching");
    let field = |k: &str, default: Json| {
        v.get(k)
            .or_else(|| current.and_then(|c| c.get(k)))
            .cloned()
            .unwrap_or(default)
    };
    let state = field("state", json!("OFF"));
    let total =
        js_number(&field("minutes", json!(1))) * 60.0 + js_number(&field("seconds", json!(0)));
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "clamped to 1..=65535 like herdsman"
    )]
    let total = total.clamp(1.0, 65535.0) as u16;
    let mut b = vec![u8::from(state == json!("ON"))];
    b.extend_from_slice(&total.to_be_bytes());
    base64(&b)
}

/// Standard base64 (`Buffer.toString("base64")`).
pub(super) fn base64(data: &[u8]) -> String {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::new();
    for chunk in data.chunks(3) {
        let n = chunk
            .iter()
            .enumerate()
            .fold(0u32, |acc, (i, b)| acc | u32::from(*b) << (16 - 8 * i));
        for i in 0..4 {
            if i <= chunk.len() {
                out.push(char::from(ALPHABET[(n >> (18 - 6 * i) & 0x3f) as usize]));
            } else {
                out.push('=');
            }
        }
    }
    out
}

/// `Buffer.from(s, "base64")` (invalid characters are skipped, like Node).
pub(super) fn base64_decode(s: &str) -> Vec<u8> {
    let value = |c: u8| match c {
        b'A'..=b'Z' => Some(c - b'A'),
        b'a'..=b'z' => Some(c - b'a' + 26),
        b'0'..=b'9' => Some(c - b'0' + 52),
        b'+' | b'-' => Some(62),
        b'/' | b'_' => Some(63),
        _ => None,
    };
    let sextets: Vec<u8> = s
        .bytes()
        .take_while(|c| *c != b'=')
        .filter_map(value)
        .collect();
    let mut out = vec![];
    for chunk in sextets.chunks(4) {
        let n = chunk
            .iter()
            .enumerate()
            .fold(0u32, |acc, (i, v)| acc | u32::from(*v) << (18 - 6 * i));
        let bytes = n.to_be_bytes();
        out.extend_from_slice(&bytes[1..chunk.len()]);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn base64_matches_buffer_to_string() {
        assert_eq!(base64(&[1, 0, 90]), "AQBa");
        assert_eq!(base64(&[0, 0]), "AAA=");
        assert_eq!(base64(&[255]), "/w==");
        assert_eq!(base64_decode("AQBa"), [1, 0, 90]);
        assert_eq!(base64_decode("/w=="), [255]);
    }

    #[test]
    fn phase_variant2_negative_power_encodings() {
        // herdsman's captures: offset encoding and two's complement
        let v = phase_variant2(&[9, 38, 0, 0, 146, 153, 153, 134], "a");
        assert_eq!(
            v,
            json!({"voltage_a": 234.2, "current_a": 0.146, "power_a": -20})
        );
        let v = phase_variant2(&[9, 38, 0, 0, 29, 255, 255, 247], "b");
        assert_eq!(v["power_b"], json!(-9));
    }

    #[test]
    fn faults_by_bit() {
        let bits = 1 | 1 << 14;
        assert_eq!(
            circuit_breaker_faults(&json!(bits), true),
            json!(["short_circuit", "negative_power"])
        );
        assert_eq!(
            circuit_breaker_faults(&json!(bits), false),
            json!(["short_circuit", "magnetism"])
        );
    }
}
