//! herdsman `lumi.buffer2DataObject`: the Lumi TLV struct of `0x00F7` reports and raw `genBasic`
//! frames (`[index, ZCL type, value]...`).
//!
//! Kept separate from the protocol's `parse_lumi_struct` (the `0xFF01` workaround of the ZCL
//! decoder) because herdsman reads these with its own quirks: an unknown type skips one byte and
//! goes on, types `0x42` / `0x5F` have guessed lengths, a double advances like a single, and the
//! 64 bit integers are read big endian.

use anyhow::Result;
use serde_json::{Map, Value as Json, json};

use protocol::js::buffer::{Endian, IntFormat, read_big_int64, read_float, read_int};

/// The `[index] -> value` object. A value past the end fails the whole conversion with Node's
/// `RangeError`, as herdsman's buffer reads throw.
pub(super) fn buffer_to_data_object(buffer: &[u8]) -> Result<Map<String, Json>> {
    let mut out = Map::new();
    let mut i = 0usize;
    while i + 1 < buffer.len() {
        let index = buffer[i];
        let at = i64::try_from(i + 2)?;
        let int = |len: i64, signed: bool| -> Result<Json> {
            let format = IntFormat::with_byte_length(len, signed, Endian::Little)?;
            Ok(json!(read_int(buffer, at, format)?))
        };
        let float = |double: bool| -> Result<Json> {
            let v = read_float(buffer, at, double, Endian::Little)?;
            Ok(serde_json::Number::from_f64(v).map_or(Json::Null, Json::Number))
        };
        let (value, advance): (Option<Json>, usize) = match buffer[i + 1] {
            0x10 | 0x20 => (Some(int(1, false)?), 2),
            // up to 0x26: Node's readUIntLE refuses 7 bytes (`byteLength` RangeError)
            t @ 0x21..=0x26 => (
                Some(int(i64::from(t - 0x1f), false)?),
                usize::from(t - 0x1e),
            ),
            0x27 => (Some(read_big_int64(buffer, at, false, Endian::Big)?), 9),
            t @ 0x28..=0x2e => (Some(int(i64::from(t - 0x27), true)?), usize::from(t - 0x26)),
            0x2f => (Some(read_big_int64(buffer, at, true, Endian::Big)?), 9),
            0x39 => (Some(float(false)?), 5),
            // herdsman reads 8 bytes but only advances by 5
            0x3a => (Some(float(true)?), 5),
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
    Ok(out)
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
        // int16 -1, int24 -32768
        assert_eq!(
            Json::Object(
                buffer_to_data_object(&[0x01, 0x29, 0xff, 0xff, 0x02, 0x2a, 0x00, 0x80, 0xff])
                    .unwrap()
            ),
            json!({"1": -1, "2": -32768})
        );
        // a value past the end throws Node's RangeError
        assert_eq!(
            buffer_to_data_object(&[0x01, 0x21, 0x00])
                .unwrap_err()
                .to_string(),
            "The value of \"offset\" is out of range. It must be >= 0 and <= 1. Received 2"
        );
        assert_eq!(
            buffer_to_data_object(&[0x01, 0x21, 0x00, 0x00, 0x00, 0x23, 0x00])
                .unwrap_err()
                .to_string(),
            "The value of \"offset\" is out of range. It must be >= 0 and <= 3. Received 6"
        );
        assert_eq!(
            buffer_to_data_object(&[0x01, 0x26, 0x00])
                .unwrap_err()
                .to_string(),
            "The value of \"byteLength\" is out of range. It must be >= 1 and <= 6. Received 7"
        );
        // an unknown type re-reads its own type byte as the next index
        assert_eq!(
            Json::Object(buffer_to_data_object(&[0x01, 0x99, 0x20, 0x07]).unwrap()),
            json!({"153": 7})
        );
    }
}
