//! ZCL data types: ids, and conversion of values from / to the JSON shapes zigbee-herdsman uses.

use serde_json::{Map, Value as Json, json};

use super::Reader;
use crate::types::Ieee;

mod write;
pub use write::{write_typed, write_value};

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

/// How deep arrays and structures may nest in one value.
const MAX_DEPTH: u8 = 16;

/// Read one ZCL value of the given type and convert it to the JSON shape herdsman produces.
///
/// The counts of arrays and structures come from the wire, and an element of type NO_DATA takes
/// no bytes: a value holds at most as many elements as bytes are left in the frame, and nests at
/// most [`MAX_DEPTH`] deep. A value over either limit is malformed (`None`).
pub fn read_value(r: &mut Reader, data_type: u8) -> Option<Json> {
    let mut limits = Limits {
        elements: r.remaining(),
        depth: 0,
    };
    read_limited(r, data_type, &mut limits)
}

/// What one value may still decode ([`read_value`]).
struct Limits {
    elements: usize,
    depth: u8,
}

impl Limits {
    /// One more element, if the value may have it.
    fn element(&mut self) -> Option<()> {
        self.elements = self.elements.checked_sub(1)?;
        Some(())
    }
}

fn read_limited(r: &mut Reader, data_type: u8, limits: &mut Limits) -> Option<Json> {
    if matches!(data_type, dt::ARRAY | 0x50 | 0x51 | dt::STRUCT) {
        if limits.depth >= MAX_DEPTH {
            return None;
        }
        limits.depth += 1;
        let value = read_elements(r, data_type, limits);
        limits.depth -= 1;
        return value;
    }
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
        0xe0..=0xe2 => json!(r.uint_n(4)?), // time of day / date / UTC
        0xe8 | 0xe9 => json!(r.u16()?),     // cluster id / attribute id
        0xea => json!(r.uint_n(4)?),        // BACnet OID
        dt::IEEE_ADDR => json!(Ieee(r.ieee()?).to_string()),
        0xf1 => json!(r.take(16)?.to_vec()),
        _ => return None,
    })
}

/// An array, set, bag or structure; no capacity is taken from the count on the wire.
fn read_elements(r: &mut Reader, data_type: u8, limits: &mut Limits) -> Option<Json> {
    if data_type == dt::STRUCT {
        // structure: count, then type and value of each element (herdsman `{elmType, elmVal}`)
        let count = r.u16()?;
        if count == 0xffff {
            return Some(json!([]));
        }
        let mut items = Vec::new();
        for _ in 0..count {
            limits.element()?;
            let elm_type = r.u8()?;
            let value = read_limited(r, elm_type, limits)?;
            items.push(json!({"elmType": elm_type, "elmVal": value}));
        }
        return Some(Json::Array(items));
    }
    // array / set / bag: element type, count, elements (herdsman returns the elements)
    let element_type = r.u8()?;
    let count = r.u16()?;
    if count == 0xffff {
        return Some(json!([]));
    }
    let mut items = Vec::new();
    for _ in 0..count {
        limits.element()?;
        items.push(read_limited(r, element_type, limits)?);
    }
    Some(Json::Array(items))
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

    /// An array of 65,534 NO_DATA elements in 3 bytes is malformed, a normal one still decodes.
    #[test]
    fn counts_from_the_wire_are_bounded_by_the_frame() {
        let read = |data: &[u8], t| read_value(&mut Reader::new(data), t);
        assert_eq!(read(&[0x00, 0xfe, 0xff], dt::ARRAY), None);
        assert_eq!(
            read(&[0x00, 0x02, 0x00], dt::ARRAY),
            Some(json!([null, null]))
        );
        assert_eq!(
            read(&[0x20, 0x02, 0x00, 7, 9], dt::ARRAY),
            Some(json!([7, 9]))
        );
        // a structure of structures, each nested in the next
        let nested = |depth: usize| {
            let mut data = Vec::new();
            for _ in 0..depth {
                data.extend_from_slice(&[0x01, 0x00, dt::STRUCT]);
            }
            data.extend_from_slice(&[0x00, 0x00]);
            read_value(&mut Reader::new(&data), dt::STRUCT)
        };
        assert!(nested(15).is_some(), "16 levels");
        assert_eq!(nested(16), None, "17 levels");
    }
}
