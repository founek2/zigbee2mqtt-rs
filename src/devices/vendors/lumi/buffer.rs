//! herdsman `lumi.buffer2DataObject`: the Lumi TLV struct of `0x00F7` reports and raw `genBasic`
//! frames (`[index, ZCL type, value]...`).
//!
//! Kept separate from the protocol's `parse_lumi_struct` (the `0xFF01` workaround of the ZCL
//! decoder) because herdsman reads these with its own quirks: an unknown type skips one byte and
//! goes on, types `0x42` / `0x5F` have guessed lengths, a double advances like a single, and the
//! 64 bit integers are read big endian.

use serde_json::{Map, Value as Json, json};

/// The `[index] -> value` object, `None` where herdsman's buffer read would throw (a value past
/// the end), which fails the whole conversion.
pub(super) fn buffer_to_data_object(buffer: &[u8]) -> Option<Map<String, Json>> {
    let mut out = Map::new();
    let mut i = 0usize;
    while i + 1 < buffer.len() {
        let index = buffer[i];
        let at = i + 2;
        let (value, advance): (Option<Json>, usize) = match buffer[i + 1] {
            0x10 | 0x20 => (Some(json!(*buffer.get(at)?)), 2),
            t @ 0x21..=0x25 => {
                let n = usize::from(t - 0x1f);
                (Some(json!(uint_le(buffer.get(at..at + n)?))), n + 1)
            }
            // Node's readUIntLE / readIntLE refuse 7 bytes (RangeError)
            0x26 | 0x2e => return None,
            0x27 => {
                let v = u64::from_be_bytes(buffer.get(at..at + 8)?.try_into().ok()?);
                (Some(json!(v)), 9)
            }
            0x28 => (Some(json!(i8::from_le_bytes([*buffer.get(at)?]))), 2),
            t @ 0x29..=0x2d => {
                let n = usize::from(t - 0x27);
                (Some(json!(int_le(buffer.get(at..at + n)?))), n + 1)
            }
            0x2f => {
                let v = i64::from_be_bytes(buffer.get(at..at + 8)?.try_into().ok()?);
                (Some(json!(v)), 9)
            }
            0x39 => {
                let v = f32::from_le_bytes(buffer.get(at..at + 4)?.try_into().ok()?);
                (Some(float_json(f64::from(v))), 5)
            }
            // herdsman reads 8 bytes but only advances by 5
            0x3a => {
                let v = f64::from_le_bytes(buffer.get(at..at + 8)?.try_into().ok()?);
                (Some(float_json(v)), 5)
            }
            0x42 => (None, 2),
            0x5f => (None, 5),
            _ => (None, 0),
        };
        if let Some(v) = value {
            out.insert(index.to_string(), v);
        }
        // the loop's own `i++` on top of the skipped value
        i += advance + 1;
    }
    Some(out)
}

fn uint_le(bytes: &[u8]) -> u64 {
    bytes
        .iter()
        .rev()
        .fold(0u64, |acc, b| (acc << 8) | u64::from(*b))
}

/// Sign extended little endian integer of up to 6 bytes.
fn int_le(bytes: &[u8]) -> i64 {
    let bits = 64 - 8 * u32::try_from(bytes.len()).unwrap_or(8).min(8);
    #[expect(
        clippy::cast_possible_wrap,
        reason = "reinterpreted as signed, then sign extended by the arithmetic shift"
    )]
    let v = (uint_le(bytes) << bits) as i64;
    v >> bits
}

fn float_json(v: f64) -> Json {
    serde_json::Number::from_f64(v).map_or(Json::Null, Json::Number)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_like_herdsman() {
        // 0x03 int8 = 26, 0x05 uint16 = 26, 0x64 bool = 1, 0x95 single = 1.5, unknown type 0x99
        let b = [
            0x03, 0x28, 0x1a, 0x05, 0x21, 0x1a, 0x00, 0x64, 0x10, 0x01, 0x95, 0x39, 0x00, 0x00,
            0xc0, 0x3f,
        ];
        assert_eq!(
            Json::Object(buffer_to_data_object(&b).unwrap()),
            json!({"3": 26, "5": 26, "100": 1, "149": 1.5})
        );
        assert_eq!(int_le(&[0xff, 0xff]), -1);
        assert_eq!(int_le(&[0x00, 0x80, 0xff]), -32768);
        // a value past the end throws in Node
        assert_eq!(buffer_to_data_object(&[0x01, 0x21, 0x00]), None);
        // an unknown type re-reads its own type byte as the next index
        assert_eq!(
            Json::Object(buffer_to_data_object(&[0x01, 0x99, 0x20, 0x07]).unwrap()),
            json!({"153": 7})
        );
    }
}
