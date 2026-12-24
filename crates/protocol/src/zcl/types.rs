//! ZCL data types: ids, and conversion of values from / to the JSON shapes zigbee-herdsman uses.

use anyhow::{Result, bail};
use serde_json::{Map, Value as Json, json};

use super::Reader;
use crate::types::Ieee;

pub mod dt {
    pub const NO_DATA: u8 = 0x00;
    pub const DATA8: u8 = 0x08;
    pub const DATA16: u8 = 0x09;
    pub const DATA24: u8 = 0x0a;
    pub const BOOL: u8 = 0x10;
    pub const BITMAP8: u8 = 0x18;
    pub const BITMAP16: u8 = 0x19;
    pub const BITMAP32: u8 = 0x1b;
    pub const UINT8: u8 = 0x20;
    pub const UINT16: u8 = 0x21;
    pub const UINT24: u8 = 0x22;
    pub const UINT32: u8 = 0x23;
    pub const UINT64: u8 = 0x27;
    pub const UINT48: u8 = 0x25;
    pub const INT8: u8 = 0x28;
    pub const INT16: u8 = 0x29;
    pub const INT24: u8 = 0x2a;
    pub const INT32: u8 = 0x2b;
    pub const ENUM8: u8 = 0x30;
    pub const ENUM16: u8 = 0x31;
    pub const SINGLE: u8 = 0x39;
    pub const DOUBLE: u8 = 0x3a;
    pub const OCTET_STR: u8 = 0x41;
    pub const CHAR_STR: u8 = 0x42;
    pub const ARRAY: u8 = 0x48;
    pub const STRUCT: u8 = 0x4c;
    pub const UTC: u8 = 0xe2;
    pub const IEEE_ADDR: u8 = 0xf0;
}

/// Unix time of 2000-01-01T00:00:00Z, the start of ZCL `UTCTime` (herdsman
/// `ONE_JANUARY_2000`, SONOFF `YEAR_2000_IN_UTC`).
pub const UTC_EPOCH: i64 = 946_684_800;

/// Parse a data type from its zigbee-herdsman style name (as used in device scripts).
pub fn data_type_from_name(name: &str) -> Option<u8> {
    Some(match name.to_ascii_lowercase().as_str() {
        "bool" | "boolean" => dt::BOOL,
        "data8" => dt::DATA8,
        "data16" => dt::DATA16,
        "data24" => dt::DATA24,
        "bitmap8" => dt::BITMAP8,
        "bitmap16" => dt::BITMAP16,
        "bitmap32" => dt::BITMAP32,
        "uint8" => dt::UINT8,
        "uint16" => dt::UINT16,
        "uint24" => dt::UINT24,
        "uint32" => dt::UINT32,
        "uint48" => dt::UINT48,
        "int8" => dt::INT8,
        "int16" => dt::INT16,
        "int24" => dt::INT24,
        "int32" => dt::INT32,
        "enum8" => dt::ENUM8,
        "enum16" => dt::ENUM16,
        "single" | "float" => dt::SINGLE,
        "double" => dt::DOUBLE,
        "octet_str" | "octetstr" => dt::OCTET_STR,
        "char_str" | "charstr" | "string" => dt::CHAR_STR,
        "ieee_addr" | "ieee" => dt::IEEE_ADDR,
        "array" => dt::ARRAY,
        "struct" => dt::STRUCT,
        "utc" => dt::UTC,
        _ => return None,
    })
}

/// Read one ZCL value of the given type and convert it to the JSON shape herdsman produces.
pub fn read_value(r: &mut Reader, data_type: u8) -> Option<Json> {
    Some(match data_type {
        dt::NO_DATA => Json::Null,
        // herdsman decodes booleans as plain numbers (fz.on_off checks `onOff === 1`)
        dt::BOOL => json!(r.u8()?),
        // dataN / bitmapN / uintN / enumN are all plain unsigned numbers
        0x08..=0x0f | 0x18..=0x1f | 0x20..=0x27 | 0x30 | 0x31 => {
            let n = match data_type {
                0x30 => 1,
                0x31 => 2,
                t => usize::from(t & 0x07) + 1,
            };
            json!(r.uint_n(n)?)
        }
        0x28..=0x2f => json!(r.int_n(usize::from(data_type & 0x07) + 1)?),
        0x38 => {
            // semi precision float
            let raw = r.u16()?;
            json!(half_to_f32(raw))
        }
        dt::SINGLE => json!(f32::from_le_bytes(r.take(4)?.try_into().ok()?)),
        dt::DOUBLE => json!(f64::from_le_bytes(r.take(8)?.try_into().ok()?)),
        dt::OCTET_STR => {
            let len = r.u8()?;
            if len == 0xff {
                json!([])
            } else {
                json!(r.take(len.into())?.to_vec())
            }
        }
        dt::CHAR_STR => {
            let len = r.u8()?;
            if len == 0xff {
                json!("")
            } else {
                // trailing NULs included: some modelIDs and lock reports have them
                json!(String::from_utf8_lossy(r.take(len.into())?))
            }
        }
        0x43 => {
            let len = r.u16()?;
            json!(r.take(len.into())?.to_vec())
        }
        0x44 => {
            let len = r.u16()?;
            json!(String::from_utf8_lossy(r.take(len.into())?))
        }
        // array / set / bag: element type, count, elements (herdsman returns the elements)
        dt::ARRAY | 0x50 | 0x51 => {
            let element_type = r.u8()?;
            let count = r.u16()?;
            if count == 0xffff {
                return Some(json!([]));
            }
            let mut items = Vec::with_capacity(count.into());
            for _ in 0..count {
                items.push(read_value(r, element_type)?);
            }
            Json::Array(items)
        }
        // structure: count, then type and value of each element (herdsman `{elmType, elmVal}`)
        dt::STRUCT => {
            let count = r.u16()?;
            if count == 0xffff {
                return Some(json!([]));
            }
            let mut items = Vec::with_capacity(count.into());
            for _ in 0..count {
                let elm_type = r.u8()?;
                items.push(json!({"elmType": elm_type, "elmVal": read_value(r, elm_type)?}));
            }
            Json::Array(items)
        }
        0xe0..=0xe2 => json!(r.uint_n(4)?), // time of day / date / UTC
        0xe8 | 0xe9 => json!(r.u16()?),     // cluster id / attribute id
        0xea => json!(r.uint_n(4)?),        // BACnet OID
        dt::IEEE_ADDR => json!(Ieee(r.ieee()?).to_string()),
        0xf1 => json!(r.take(16)?.to_vec()),
        _ => return None,
    })
}

fn half_to_f32(h: u16) -> f32 {
    let sign = if h & 0x8000 != 0 { -1.0 } else { 1.0 };
    let exp = i32::from((h >> 10) & 0x1f);
    let frac = f32::from(h & 0x3ff);
    match exp {
        0 => sign * frac * 2f32.powi(-24),
        31 => f32::NAN,
        _ => sign * (1.0 + frac / 1024.0) * 2f32.powi(exp - 15),
    }
}

/// Parse a Xiaomi/Lumi "struct" (attribute 0xFF01 of genBasic, or the octet string in
/// attribute 0x00F7 of manuSpecificLumi): repeated `[index][type][value]` records.
/// Mirrors `buffer2DataObject` / `readMiStruct` from zigbee-herdsman(-converters).
pub fn parse_lumi_struct(data: &[u8]) -> Map<String, Json> {
    let mut out = Map::new();
    let mut r = Reader::new(data);
    while r.remaining() >= 2 {
        let index = r.u8().unwrap_or_default();
        let data_type = r.u8().unwrap_or_default();
        match read_value(&mut r, data_type) {
            Some(v) => {
                out.insert(index.to_string(), v);
            }
            None => break, // unknown type, we cannot know its length
        }
    }
    out
}

/// Encode a JSON value as the given ZCL data type.
#[expect(
    clippy::cast_possible_truncation,
    reason = "values are encoded into the ZCL data type the attribute declares"
)]
pub fn write_value(out: &mut Vec<u8>, data_type: u8, value: &Json) -> Result<()> {
    let as_u64 = || -> Result<u64> {
        match value {
            Json::Bool(b) => Ok(u64::from(*b)),
            Json::Number(n) => n
                .as_u64()
                .or_else(|| n.as_f64().map(|f| f as u64))
                .ok_or_else(|| anyhow::anyhow!("not an unsigned number: {value}")),
            // Node's `writeUInt8("2")` takes `+value` (NaN is written as 0)
            Json::String(_) => Ok(crate::js::number(value) as u64),
            _ => bail!("not a number: {value}"),
        }
    };
    match data_type {
        // no data / unknown: nothing to write
        dt::NO_DATA | 0xff => {}
        dt::BOOL => out.push(u8::from(as_u64()? != 0)),
        // cluster ID, attribute ID / BACnet OID
        0xe8 | 0xe9 => out.extend_from_slice(&u16::try_from(as_u64()?)?.to_le_bytes()),
        0xea => out.extend_from_slice(&u32::try_from(as_u64()?)?.to_le_bytes()),
        0x08..=0x0f | 0x18..=0x1f | 0x20..=0x27 | 0x30 | 0x31 => {
            let n = match data_type {
                0x30 => 1,
                0x31 => 2,
                t => usize::from(t & 0x07) + 1,
            };
            out.extend_from_slice(&as_u64()?.to_le_bytes()[..n]);
        }
        0x28..=0x2f => {
            // a fraction is dropped, as Node's `writeInt8` does
            let v = value
                .as_i64()
                .or_else(|| value.as_f64().map(|f| f as i64))
                .ok_or_else(|| anyhow::anyhow!("not a number: {value}"))?;
            let n = usize::from(data_type & 0x07) + 1;
            out.extend_from_slice(&v.to_le_bytes()[..n]);
        }
        // time of day / date / UTC time: 4 bytes
        0xe0..=0xe2 => out.extend_from_slice(&as_u64()?.to_le_bytes()[..4]),
        dt::SINGLE => {
            let v = value
                .as_f64()
                .ok_or_else(|| anyhow::anyhow!("not a number: {value}"))?;
            out.extend_from_slice(&(v as f32).to_le_bytes());
        }
        dt::DOUBLE => {
            let v = value
                .as_f64()
                .ok_or_else(|| anyhow::anyhow!("not a number: {value}"))?;
            out.extend_from_slice(&v.to_le_bytes());
        }
        // herdsman `{elementType, elements}`
        dt::ARRAY => {
            let element_type = value
                .get("elementType")
                .and_then(Json::as_u64)
                .and_then(|t| u8::try_from(t).ok())
                .ok_or_else(|| anyhow::anyhow!("array without elementType: {value}"))?;
            let elements = value
                .get("elements")
                .and_then(Json::as_array)
                .ok_or_else(|| anyhow::anyhow!("array without elements: {value}"))?;
            out.push(element_type);
            out.extend_from_slice(&u16::try_from(elements.len())?.to_le_bytes());
            for e in elements {
                write_value(out, element_type, e)?;
            }
        }
        // herdsman `[{elmType, elmVal}]`
        dt::STRUCT => {
            let elements = value
                .as_array()
                .ok_or_else(|| anyhow::anyhow!("struct is not a list: {value}"))?;
            out.extend_from_slice(&u16::try_from(elements.len())?.to_le_bytes());
            for e in elements {
                let elm_type = e
                    .get("elmType")
                    .and_then(Json::as_u64)
                    .and_then(|t| u8::try_from(t).ok())
                    .ok_or_else(|| anyhow::anyhow!("struct element without elmType: {e}"))?;
                out.push(elm_type);
                write_value(out, elm_type, e.get("elmVal").unwrap_or(&Json::Null))?;
            }
        }
        dt::OCTET_STR => {
            let bytes: Vec<u8> = serde_json::from_value(value.clone())?;
            out.push(u8::try_from(bytes.len())?);
            out.extend_from_slice(&bytes);
        }
        // herdsman writes a byte array as it is, without a length (the bytes carry their own)
        dt::CHAR_STR if value.is_array() => {
            let bytes: Vec<u8> = serde_json::from_value(value.clone())?;
            out.extend_from_slice(&bytes);
        }
        dt::CHAR_STR => {
            let s = value.as_str().unwrap_or_default();
            out.push(u8::try_from(s.len())?);
            out.extend_from_slice(s.as_bytes());
        }
        // long octet / character string: 16 bit length
        0x43 => {
            let bytes: Vec<u8> = serde_json::from_value(value.clone())?;
            out.extend_from_slice(&u16::try_from(bytes.len())?.to_le_bytes());
            out.extend_from_slice(&bytes);
        }
        0x44 => {
            let s = value.as_str().unwrap_or_default();
            out.extend_from_slice(&u16::try_from(s.len())?.to_le_bytes());
            out.extend_from_slice(s.as_bytes());
        }
        // security key: 16 bytes
        0xf1 => {
            let bytes: Vec<u8> = serde_json::from_value(value.clone())?;
            if bytes.len() != 16 {
                bail!("not a 16 byte key: {value}");
            }
            out.extend_from_slice(&bytes);
        }
        dt::IEEE_ADDR => {
            let ieee = value
                .as_str()
                .and_then(|s| s.parse::<Ieee>().ok())
                .ok_or_else(|| anyhow::anyhow!("not an IEEE address: {value}"))?;
            out.extend_from_slice(&ieee.0.to_le_bytes());
        }
        _ => bail!("writing data type {data_type:#04x} is not supported"),
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn parses_lumi_struct() {
        // 0x03 int8 = 30 (temperature), 0x64 bool = 1 (state), 0x98 float = 12.5 (power)
        let mut data = vec![0x03, 0x28, 30, 0x64, 0x10, 0x01, 0x98, 0x39];
        data.extend_from_slice(&12.5f32.to_le_bytes());
        let m = parse_lumi_struct(&data);
        assert_eq!(m["3"], json!(30));
        assert_eq!(m["100"], json!(1));
        assert_eq!(m["152"], json!(12.5));
    }

    /// herdsman `readCharStr`: `buffer.toString("utf8")`, NUL bytes included.
    #[test]
    fn char_str_keeps_its_trailing_nuls() {
        let read = |data: &[u8]| read_value(&mut Reader::new(data), dt::CHAR_STR);
        assert_eq!(read(&[3, b'a', 0, 0]), Some(json!("a\0\0")));
        assert_eq!(read(&[0]), Some(json!("")));
        assert_eq!(read(&[0xff]), Some(json!("")));
    }

    /// Node's `writeUInt8(value)` takes `+value`: DIYRuZ's `{61444: {value: "2", type: 0x30}}`
    /// is written as 2, a text that isn't a number as 0 (NaN).
    #[test]
    fn a_numeric_string_is_written_as_its_number() {
        let write = |value| {
            let mut out = vec![];
            write_value(&mut out, 0x30, &value).map(|()| out)
        };
        assert_eq!(write(json!("2")).unwrap(), [2]);
        assert_eq!(write(json!("x")).unwrap(), [0]);
    }

    #[test]
    fn char_str_from_bytes_is_written_as_is() {
        // herdsman `writeCharStr(buffer)`: the bytes carry their own length (SONOFF 0x7003, ...)
        let mut out = vec![];
        write_value(&mut out, dt::CHAR_STR, &json!([3, 1, 1, 1])).unwrap();
        assert_eq!(out, [3, 1, 1, 1]);
        let mut out = vec![];
        write_value(&mut out, dt::CHAR_STR, &json!("ab")).unwrap();
        assert_eq!(out, [2, b'a', b'b']);
    }

    #[test]
    fn fractions_of_integers_are_dropped() {
        // Node's `writeInt8(6.99)` writes 6, `writeInt16LE(-2.5)` writes -2
        for (data_type, value, bytes) in [
            (0x28, 6.99, &[6][..]),
            (0x29, -2.5, &[0xfe, 0xff]),
            (0x20, 6.99, &[6]),
        ] {
            let mut out = vec![];
            write_value(&mut out, data_type, &json!(value)).unwrap();
            assert_eq!(out, bytes, "{value}");
        }
    }

    #[test]
    fn data24_is_three_bytes() {
        let data24 = data_type_from_name("data24").unwrap();
        let mut out = vec![];
        write_value(&mut out, data24, &json!(0x01_0203)).unwrap();
        assert_eq!(out, [3, 2, 1]);
        assert_eq!(
            read_value(&mut Reader::new(&out), data24),
            Some(json!(0x01_0203))
        );
    }

    #[test]
    fn struct_round_trips_like_herdsman() {
        // TP-WGZBA temperatureControlThreshold: two INT16 elements, -2.0 and 2.0 °C
        let value = json!([{"elmType": 0x29, "elmVal": -200}, {"elmType": 0x29, "elmVal": 200}]);
        let mut out = vec![];
        write_value(&mut out, dt::STRUCT, &value).unwrap();
        assert_eq!(out, [2, 0, 0x29, 0x38, 0xff, 0x29, 0xc8, 0x00]);
        assert_eq!(read_value(&mut Reader::new(&out), dt::STRUCT), Some(value));
    }
}
