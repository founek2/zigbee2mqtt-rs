//! herdsman's `BuffaloZcl.write(type, value)`: a value of a ZCL data type, written with Node's
//! `Buffer` methods. A number type takes `+value` (`"2"` is 2, NaN is written as 0), drops a
//! fraction and throws Node's `RangeError` outside its range; a string's length is written the
//! same way, and a missing string is the type's non-value.

use anyhow::{Result, anyhow, bail};
use serde_json::Value as Json;

use super::dt;
use crate::js::buffer::{self, Endian, IntFormat};
use crate::js::{self, string};
use crate::types::Ieee;

/// Encode a JSON value as the given ZCL data type (herdsman `BuffaloZcl.write`).
pub fn write_value(out: &mut Vec<u8>, data_type: u8, value: &Json) -> Result<()> {
    match data_type {
        // no data / unknown: nothing to write
        dt::NO_DATA | 0xff => {}
        // `writeUInt8`: a boolean is `+value` too (2 stays 2)
        dt::BOOL | dt::ENUM8 => uint(out, value, 1)?,
        // enum16, cluster ID, attribute ID
        dt::ENUM16 | 0xe8 | 0xe9 => uint(out, value, 2)?,
        // UTC, BACnet OID; time of day and date: herdsman writes `{hours, minutes, ..}` objects
        // as four uint8, here the four bytes are one number, as they are read
        0xe0..=0xe2 | 0xea => uint(out, value, 4)?,
        // data8..data48, bitmap8..bitmap48, uint8..uint48
        0x08..=0x0d | 0x18..=0x1d | 0x20..=0x25 => uint(out, value, width(data_type))?,
        // int8..int48
        0x28..=0x2d => int(out, value, width(data_type))?,
        // 56 and 64 bits: herdsman takes a BigInt, which JSON doesn't have
        0x0e | 0x0f | 0x1e | 0x1f | 0x26 | 0x27 => wide(out, value, width(data_type), false)?,
        0x2e | 0x2f => wide(out, value, width(data_type), true)?,
        dt::SINGLE => float(out, value, false)?,
        dt::DOUBLE => float(out, value, true)?,
        dt::ARRAY => array(out, value)?,
        dt::STRUCT => structure(out, value)?,
        dt::OCTET_STR => octets(out, value, 1)?,
        dt::CHAR_STR => chars(out, value)?,
        0x43 => octets(out, value, 2)?,
        0x44 => long_chars(out, value)?,
        // security key: `writeBuffer(value, 16)`
        0xf1 => {
            let bytes = buffer_from(value)?;
            if bytes.len() != 16 {
                bail!(
                    "Length of values: '{}' is not consitent with expected length '16'",
                    string(value)
                );
            }
            out.extend_from_slice(&bytes);
        }
        dt::IEEE_ADDR => {
            let ieee = value
                .as_str()
                .and_then(|s| s.parse::<Ieee>().ok())
                .ok_or_else(|| anyhow!("not an IEEE address: {value}"))?;
            out.extend_from_slice(&ieee.0.to_le_bytes());
        }
        // herdsman's default case, for types it doesn't define (Livolo's 1, 2, 4 and 136)
        _ => as_is(out, &data_type.to_string(), value)?,
    }
    Ok(())
}

/// The data type and the value of an attribute record (herdsman `writeUInt8(dataType)` then
/// `write(dataType, value)`). `None` is herdsman's `undefined` (an attribute given by number
/// without a type): written as type 0, the value as it is.
pub fn write_typed(out: &mut Vec<u8>, data_type: Option<u8>, value: &Json) -> Result<()> {
    match data_type {
        Some(t) => {
            out.push(t);
            write_value(out, t, value)
        }
        None => {
            // `writeUInt8(undefined)` writes NaN, which is 0
            out.push(0);
            as_is(out, "undefined", value)
        }
    }
}

/// herdsman's `default` of `BuffaloZcl.write` ("to easily allow for custom types"): a list of
/// numbers is written as it is, each modulo 256, anything else throws.
fn as_is(out: &mut Vec<u8>, data_type: &str, value: &Json) -> Result<()> {
    match value {
        Json::Array(values) if values.iter().all(Json::is_number) => {
            out.extend(buffer::from_values(values));
            Ok(())
        }
        _ => bail!("Write for '{data_type}' not available"),
    }
}

/// The bytes of a data, bitmap or integer type.
fn width(data_type: u8) -> usize {
    usize::from(data_type & 0x07) + 1
}

/// `writeUInt8(value)`, `writeUInt16LE(value)`, `writeUIntLE(value, offset, len)`.
fn uint(out: &mut Vec<u8>, value: &Json, len: usize) -> Result<()> {
    out.extend(buffer::int_bytes(
        value,
        IntFormat::unsigned(len, Endian::Little),
    )?);
    Ok(())
}

/// `writeInt8(value)`, `writeInt16LE(value)`, `writeIntLE(value, offset, len)`.
fn int(out: &mut Vec<u8>, value: &Json, len: usize) -> Result<()> {
    out.extend(buffer::int_bytes(
        value,
        IntFormat::signed(len, Endian::Little),
    )?);
    Ok(())
}

/// A length written as `writeUInt8(length)` / `writeUInt16(length)`.
fn length(out: &mut Vec<u8>, len: usize, bytes: usize) -> Result<()> {
    uint(out, &Json::from(len), bytes)
}

/// A 56 or 64 bit integer: the number's low bytes (a fraction dropped).
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "the low bytes of an integer that a JSON number can't carry exactly anyway"
)]
fn wide(out: &mut Vec<u8>, value: &Json, len: usize, signed: bool) -> Result<()> {
    let bytes = match value.as_u64() {
        Some(n) => n.to_le_bytes(),
        None if signed => (value.as_i64().unwrap_or(js::number(value) as i64)).to_le_bytes(),
        None => (js::number(value) as u64).to_le_bytes(),
    };
    out.extend_from_slice(&bytes[..len]);
    Ok(())
}

/// `writeFloatLE(value)` / `writeDoubleLE(value)`: `+value`, no range check.
fn float(out: &mut Vec<u8>, value: &Json, double: bool) -> Result<()> {
    let mut buf = [0; 8];
    let len = if double { 8 } else { 4 };
    buffer::write_float(&mut buf[..len], value, 0, double, Endian::Little)?;
    out.extend_from_slice(&buf[..len]);
    Ok(())
}

/// JavaScript's `if (value)` of herdsman's octet strings.
fn truthy(value: &Json) -> bool {
    match value {
        Json::Null => false,
        Json::Bool(b) => *b,
        Json::Number(_) => js::number(value) != 0.0 && !js::number(value).is_nan(),
        Json::String(s) => !s.is_empty(),
        Json::Array(_) | Json::Object(_) => true,
    }
}

/// `Buffer.from(value)`: a list of numbers (each modulo 256) or a string (its UTF-8 bytes).
fn buffer_from(value: &Json) -> Result<Vec<u8>> {
    match value {
        Json::Array(values) => Ok(buffer::from_values(values)),
        Json::String(s) => Ok(s.as_bytes().to_vec()),
        other => bail!(
            "The first argument must be of type string or an instance of Buffer, ArrayBuffer, or \
             Array or an Array-like Object. Received {}",
            received(other)
        ),
    }
}

/// How Node's `ERR_INVALID_ARG_TYPE` shows the value it got.
fn received(value: &Json) -> String {
    match value {
        Json::Null => "null".into(),
        Json::Bool(b) => format!("type boolean ({b})"),
        Json::Number(_) => format!("type number ({})", string(value)),
        Json::String(s) => format!("type string ('{s}')"),
        Json::Array(_) => "an instance of Array".into(),
        Json::Object(_) => "an instance of Object".into(),
    }
}

/// `writeOctetStr` / `writeLongOctetStr`: the length (`value.length`, UTF-16 units of a
/// string), then the bytes; a falsy value is the non-value length.
fn octets(out: &mut Vec<u8>, value: &Json, len_bytes: usize) -> Result<()> {
    if !truthy(value) {
        return length(out, if len_bytes == 1 { 0xff } else { 0xffff }, len_bytes);
    }
    let len = match value {
        Json::Array(values) => values.len(),
        Json::String(s) => s.encode_utf16().count(),
        // `(5).length` is undefined: a length of 0, then `Buffer.from(5)` throws
        _ => 0,
    };
    length(out, len, len_bytes)?;
    out.extend(buffer_from(value)?);
    Ok(())
}

/// `writeCharStr`: a string as its UTF-8 length and bytes, a list of bytes as it is (they carry
/// their own length: SONOFF 0x7003, ..), `null` as the non-value 0xff.
fn chars(out: &mut Vec<u8>, value: &Json) -> Result<()> {
    match value {
        Json::Null => length(out, 0xff, 1),
        Json::String(s) => {
            length(out, s.len(), 1)?;
            out.extend_from_slice(s.as_bytes());
            Ok(())
        }
        other => {
            out.extend(buffer_from(other)?);
            Ok(())
        }
    }
}

/// `writeLongCharStr`: the UTF-8 length as a uint16, then the bytes; `null` is 0xffff.
fn long_chars(out: &mut Vec<u8>, value: &Json) -> Result<()> {
    match value {
        Json::Null => length(out, 0xffff, 2),
        Json::String(s) => {
            length(out, s.len(), 2)?;
            out.extend_from_slice(s.as_bytes());
            Ok(())
        }
        // `Buffer.byteLength(value, "utf8")`
        other => bail!(
            "The \"string\" argument must be of type string or an instance of Buffer or \
             ArrayBuffer. Received {}",
            received(other)
        ),
    }
}

/// `writeArray`: herdsman's `{elementType, elements}`; `null` is no data with the non-value
/// count.
fn array(out: &mut Vec<u8>, value: &Json) -> Result<()> {
    if value.is_null() {
        out.push(dt::NO_DATA);
        return length(out, 0xffff, 2);
    }
    let element_type = value
        .get("elementType")
        .and_then(Json::as_u64)
        .and_then(|t| u8::try_from(t).ok())
        .ok_or_else(|| anyhow!("array without elementType: {value}"))?;
    let elements = value
        .get("elements")
        .and_then(Json::as_array)
        .ok_or_else(|| anyhow!("array without elements: {value}"))?;
    out.push(element_type);
    length(out, elements.len(), 2)?;
    elements
        .iter()
        .try_for_each(|e| write_value(out, element_type, e))
}

/// `writeStruct`: herdsman's `[{elmType, elmVal}]`; `null` is the non-value count.
fn structure(out: &mut Vec<u8>, value: &Json) -> Result<()> {
    if value.is_null() {
        return length(out, 0xffff, 2);
    }
    let elements = value
        .as_array()
        .ok_or_else(|| anyhow!("struct is not a list: {value}"))?;
    length(out, elements.len(), 2)?;
    for e in elements {
        let elm_type = e
            .get("elmType")
            .and_then(Json::as_u64)
            .and_then(|t| u8::try_from(t).ok())
            .ok_or_else(|| anyhow!("struct element without elmType: {e}"))?;
        out.push(elm_type);
        write_value(out, elm_type, e.get("elmVal").unwrap_or(&Json::Null))?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    /// A data type, a value and what writing it gives: the bytes or the error.
    type Case = (u8, Json, Result<Vec<u8>, &'static str>);

    /// What herdsman's `new BuffaloZcl(Buffer.alloc(600)).write(type, value, {})` writes, or
    /// the message it throws (zigbee-herdsman 11.3.0 on Node 26).
    #[test]
    fn values_are_written_and_refused_as_herdsman_does() {
        let cases: Vec<Case> = vec![
            (
                0x20,
                json!(300),
                Err(
                    "The value of \"value\" is out of range. It must be >= 0 and <= 255. Received 300",
                ),
            ),
            (0x20, json!("2"), Ok(vec![2])),
            (0x20, json!("x"), Ok(vec![0])),
            (0x20, json!(null), Ok(vec![0])),
            (0x20, json!(true), Ok(vec![1])),
            (
                0x20,
                json!(-1),
                Err(
                    "The value of \"value\" is out of range. It must be >= 0 and <= 255. Received -1",
                ),
            ),
            (
                0x20,
                json!(255.9),
                Err(
                    "The value of \"value\" is out of range. It must be >= 0 and <= 255. Received 255.9",
                ),
            ),
            (0x10, json!(2), Ok(vec![2])),
            (0x10, json!(true), Ok(vec![1])),
            (0x30, json!("2"), Ok(vec![2])),
            (
                0x31,
                json!(70000),
                Err(
                    "The value of \"value\" is out of range. It must be >= 0 and <= 65535. Received 70000",
                ),
            ),
            (
                0x21,
                json!(65536),
                Err(
                    "The value of \"value\" is out of range. It must be >= 0 and <= 65535. Received 65536",
                ),
            ),
            (
                0x22,
                json!(16777216),
                Err(
                    "The value of \"value\" is out of range. It must be >= 0 and <= 16777215. Received 16777216",
                ),
            ),
            (
                0x23,
                json!(-1),
                Err(
                    "The value of \"value\" is out of range. It must be >= 0 and <= 4294967295. Received -1",
                ),
            ),
            (
                0x25,
                json!(281474976710656_i64),
                Err(
                    "The value of \"value\" is out of range. It must be >= 0 and < 2 ** 48. Received 281_474_976_710_656",
                ),
            ),
            (
                0x28,
                json!(-129),
                Err(
                    "The value of \"value\" is out of range. It must be >= -128 and <= 127. Received -129",
                ),
            ),
            (
                0x28,
                json!(127.5),
                Err(
                    "The value of \"value\" is out of range. It must be >= -128 and <= 127. Received 127.5",
                ),
            ),
            (0x29, json!(-2.5), Ok(vec![254, 255])),
            (
                0x2b,
                json!(2147483648_i64),
                Err(
                    "The value of \"value\" is out of range. It must be >= -2147483648 and <= 2147483647. Received 2147483648",
                ),
            ),
            (
                0x2d,
                json!(-140737488355329_i64),
                Err(
                    "The value of \"value\" is out of range. It must be >= -(2 ** 47) and < 2 ** 47. Received -140_737_488_355_329",
                ),
            ),
            (
                0x18,
                json!(256),
                Err(
                    "The value of \"value\" is out of range. It must be >= 0 and <= 255. Received 256",
                ),
            ),
            (0x19, json!("0x10"), Ok(vec![16, 0])),
            (
                0xe2,
                json!(4294967296_i64),
                Err(
                    "The value of \"value\" is out of range. It must be >= 0 and <= 4294967295. Received 4294967296",
                ),
            ),
            (
                0xe8,
                json!(65536),
                Err(
                    "The value of \"value\" is out of range. It must be >= 0 and <= 65535. Received 65536",
                ),
            ),
            (0x39, json!("1.5"), Ok(vec![0, 0, 192, 63])),
            (0x39, json!({}), Ok(vec![0, 0, 192, 127])),
            (0x3a, json!(null), Ok(vec![0, 0, 0, 0, 0, 0, 0, 0])),
            (0x42, json!(null), Ok(vec![255])),
            (0x42, json!("ab"), Ok(vec![2, 97, 98])),
            (0x42, json!("é"), Ok(vec![2, 195, 169])),
            (
                0x42,
                json!("a".repeat(256)),
                Err(
                    "The value of \"value\" is out of range. It must be >= 0 and <= 255. Received 256",
                ),
            ),
            (0x42, json!([3, 300, 1]), Ok(vec![3, 44, 1])),
            (
                0x42,
                json!(5),
                Err(
                    "The first argument must be of type string or an instance of Buffer, ArrayBuffer, or Array or an Array-like Object. Received type number (5)",
                ),
            ),
            (
                0x42,
                json!(true),
                Err(
                    "The first argument must be of type string or an instance of Buffer, ArrayBuffer, or Array or an Array-like Object. Received type boolean (true)",
                ),
            ),
            (0x41, json!(null), Ok(vec![255])),
            (0x41, json!(""), Ok(vec![255])),
            (0x41, json!([1, 2]), Ok(vec![2, 1, 2])),
            (
                0x41,
                json!(vec![1; 256]),
                Err(
                    "The value of \"value\" is out of range. It must be >= 0 and <= 255. Received 256",
                ),
            ),
            (
                0x41,
                json!(5),
                Err(
                    "The first argument must be of type string or an instance of Buffer, ArrayBuffer, or Array or an Array-like Object. Received type number (5)",
                ),
            ),
            (0x43, json!(null), Ok(vec![255, 255])),
            (0x44, json!(null), Ok(vec![255, 255])),
            (0x44, json!("ab"), Ok(vec![2, 0, 97, 98])),
            (
                0x44,
                json!(5),
                Err(
                    "The \"string\" argument must be of type string or an instance of Buffer or ArrayBuffer. Received type number (5)",
                ),
            ),
            (
                0x48,
                json!({"elementType": 32, "elements": [1, 300]}),
                Err(
                    "The value of \"value\" is out of range. It must be >= 0 and <= 255. Received 300",
                ),
            ),
            (
                0x4c,
                json!([{"elmType": 32, "elmVal": 256}]),
                Err(
                    "The value of \"value\" is out of range. It must be >= 0 and <= 255. Received 256",
                ),
            ),
            (
                0xf1,
                json!([1, 2, 3]),
                Err("Length of values: '1,2,3' is not consitent with expected length '16'"),
            ),
        ];
        for (data_type, value, expected) in cases {
            let mut out = vec![];
            let got = write_value(&mut out, data_type, &value).map(|()| out);
            let got = got.map_err(|e| e.to_string());
            let expected = expected.map_err(str::to_string);
            assert_eq!(got, expected, "{data_type:#04x} {value}");
        }
    }

    /// herdsman `writeCharStr(buffer)`: the bytes carry their own length (SONOFF 0x7003, ...).
    #[test]
    fn char_str_from_bytes_is_written_as_is() {
        let mut out = vec![];
        write_value(&mut out, dt::CHAR_STR, &json!([3, 1, 1, 1])).unwrap();
        assert_eq!(out, [3, 1, 1, 1]);
    }
}
