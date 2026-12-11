//! Node's `Buffer` reads and writes (`buf.readUInt16BE(offset)`, `buf.writeInt32LE(value,
//! offset)`, `Buffer.from([..])`), with Node's coercion and its `RangeError` messages, which
//! herdsman-converters passes on to the user.

use anyhow::{Result, bail};
use serde_json::Value as Json;

use super::{number, number_to_string, string, to_uint32};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Endian {
    Big,
    Little,
}

/// An integer field of `len` bytes (1 to 6, as Node's `readUIntBE(offset, byteLength)`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct IntFormat {
    len: usize,
    signed: bool,
    endian: Endian,
}

impl IntFormat {
    /// `readUInt*` / `writeUInt*`
    pub const fn unsigned(len: usize, endian: Endian) -> Self {
        Self {
            len,
            signed: false,
            endian,
        }
    }

    /// `readInt*` / `writeInt*`
    pub const fn signed(len: usize, endian: Endian) -> Self {
        Self {
            len,
            signed: true,
            endian,
        }
    }

    /// The `byteLength` of `readUIntBE(offset, byteLength)` and friends: 1 to 6.
    pub fn with_byte_length(len: i64, signed: bool, endian: Endian) -> Result<Self> {
        match usize::try_from(len) {
            Ok(len @ 1..=6) => Ok(Self {
                len,
                signed,
                endian,
            }),
            _ => bail!(
                "The value of \"byteLength\" is out of range. It must be >= 1 and <= 6. Received {len}"
            ),
        }
    }

    /// The bytes of the field.
    #[expect(
        clippy::len_without_is_empty,
        reason = "a byte width, 1 to 6 (checked in `new`), never empty"
    )]
    pub const fn len(self) -> usize {
        self.len
    }

    /// The range Node checks before a write.
    fn range(self) -> (f64, f64) {
        let bits = i32::try_from(self.len * 8).unwrap_or(48);
        if self.signed {
            let half = 2f64.powi(bits - 1);
            (-half, half - 1.0)
        } else {
            (0.0, 2f64.powi(bits) - 1.0)
        }
    }
}

/// Node's check of `offset` for a field of `len` bytes: the index of its first byte.
fn checked_offset(buf_len: usize, offset: i64, len: usize) -> Result<usize> {
    let last = i64::try_from(buf_len).unwrap_or(i64::MAX) - i64::try_from(len).unwrap_or(0);
    if (0..=last).contains(&offset) {
        return Ok(usize::try_from(offset)?);
    }
    if last < 0 {
        bail!("Attempt to access memory outside buffer bounds");
    }
    bail!(
        "The value of \"offset\" is out of range. It must be >= 0 and <= {last}. Received {offset}"
    )
}

/// `buf.readUInt16BE(offset)`, `buf.readIntLE(offset, 3)`, ...
pub fn read_int(buf: &[u8], offset: i64, format: IntFormat) -> Result<i64> {
    let start = checked_offset(buf.len(), offset, format.len)?;
    let bytes = &buf[start..start + format.len];
    let fold = |acc: i64, b: &u8| (acc << 8) | i64::from(*b);
    let value = match format.endian {
        Endian::Big => bytes.iter().fold(0, fold),
        Endian::Little => bytes.iter().rev().fold(0, fold),
    };
    let bits = format.len * 8;
    Ok(if format.signed && value >= 1 << (bits - 1) {
        value - (1 << bits)
    } else {
        value
    })
}

/// `buf.writeUInt16BE(value, offset)`, `buf.writeIntLE(value, offset, 3)`, ...: the value is
/// coerced to a number (NaN writes 0) and must be in the field's range; fractions are dropped.
pub fn write_int(buf: &mut [u8], value: &Json, offset: i64, format: IntFormat) -> Result<()> {
    write_number(buf, number(value), || received(value), offset, format)
}

/// [`write_int`] of a value that is already a number.
fn write_number(
    buf: &mut [u8],
    v: f64,
    received: impl FnOnce() -> String,
    offset: i64,
    format: IntFormat,
) -> Result<()> {
    let (min, max) = format.range();
    if v < min || v > max {
        bail!(
            "The value of \"value\" is out of range. It must be {}. Received {}",
            range_text(format, min, max),
            received()
        );
    }
    let start = checked_offset(buf.len(), offset, format.len)?;
    // the low 32 bits as `value >>> 0`, the upper ones as `Math.floor(value * 2 ** -32)`
    let low = to_uint32(v).to_le_bytes();
    let high = to_uint32((v * 2f64.powi(-32)).floor()).to_le_bytes();
    let mut le: Vec<u8> = low.into_iter().chain(high).take(format.len).collect();
    if format.endian == Endian::Big {
        le.reverse();
    }
    buf[start..start + format.len].copy_from_slice(&le);
    Ok(())
}

/// `Buffer.alloc(len)` with `value` written at 0: the bytes of one field.
pub fn int_bytes(value: &Json, format: IntFormat) -> Result<Vec<u8>> {
    let mut buf = vec![0; format.len];
    write_int(&mut buf, value, 0, format)?;
    Ok(buf)
}

/// [`int_bytes`] of a number computed natively (`Math.round(value * 100)`).
pub fn number_bytes(value: f64, format: IntFormat) -> Result<Vec<u8>> {
    let mut buf = vec![0; format.len];
    write_number(&mut buf, value, || received_number(value), 0, format)?;
    Ok(buf)
}

/// The value a write of `value` stores, as the field reads it back: for a typed command field
/// that Node writes with the range check (`writeInt8(amount)`).
pub fn checked_int(value: &Json, format: IntFormat) -> Result<i64> {
    read_int(&int_bytes(value, format)?, 0, format)
}

/// `buf.readFloatBE(offset)` (`double`: `readDoubleBE`), ...
pub fn read_float(buf: &[u8], offset: i64, double: bool, endian: Endian) -> Result<f64> {
    let len = if double { 8 } else { 4 };
    let start = checked_offset(buf.len(), offset, len)?;
    let mut bytes = [0u8; 8];
    bytes[..len].copy_from_slice(&buf[start..start + len]);
    if endian == Endian::Big {
        bytes[..len].reverse();
    }
    Ok(if double {
        f64::from_le_bytes(bytes)
    } else {
        let [a, b, c, d, ..] = bytes;
        f64::from(f32::from_le_bytes([a, b, c, d]))
    })
}

/// `buf.readBigUInt64BE(offset)` (`signed`: `readBigInt64BE`), ...: the `BigInt` as a JSON
/// integer.
pub fn read_big_int64(buf: &[u8], offset: i64, signed: bool, endian: Endian) -> Result<Json> {
    let start = checked_offset(buf.len(), offset, 8)?;
    let mut bytes = [0u8; 8];
    bytes.copy_from_slice(&buf[start..start + 8]);
    if endian == Endian::Little {
        bytes.reverse();
    }
    Ok(if signed {
        Json::from(i64::from_be_bytes(bytes))
    } else {
        Json::from(u64::from_be_bytes(bytes))
    })
}

/// `buf.writeFloatBE(value, offset)` (`double`: `writeDoubleBE`), ...: no range check.
pub fn write_float(
    buf: &mut [u8],
    value: &Json,
    offset: i64,
    double: bool,
    endian: Endian,
) -> Result<()> {
    let v = number(value);
    let len = if double { 8 } else { 4 };
    let start = checked_offset(buf.len(), offset, len)?;
    #[expect(
        clippy::cast_possible_truncation,
        reason = "Float32Array rounds to the nearest float"
    )]
    let mut bytes = if double {
        v.to_le_bytes().to_vec()
    } else {
        (v as f32).to_le_bytes().to_vec()
    };
    if endian == Endian::Big {
        bytes.reverse();
    }
    buf[start..start + len].copy_from_slice(&bytes);
    Ok(())
}

/// `Buffer.from([..])`: each value coerced to a number, modulo 256.
pub fn from_values(values: &[Json]) -> Vec<u8> {
    values
        .iter()
        .map(|v| to_uint32(number(v)).to_le_bytes()[0])
        .collect()
}

/// `>= 0 and <= 65535`; from 5 bytes on Node writes powers of two.
fn range_text(format: IntFormat, min: f64, max: f64) -> String {
    let bits = format.len * 8;
    match (format.len > 4, format.signed) {
        (false, _) => format!(
            ">= {} and <= {}",
            number_to_string(min),
            number_to_string(max)
        ),
        (true, false) => format!(">= 0 and < 2 ** {bits}"),
        (true, true) => format!(">= -(2 ** {0}) and < 2 ** {0}", bits - 1),
    }
}

/// How `ERR_OUT_OF_RANGE` shows the received value: integers above 2^32 with `_` separators,
/// strings quoted (`util.inspect`).
fn received(value: &Json) -> String {
    match value {
        Json::String(s) => format!("'{s}'"),
        Json::Number(_) => received_number(number(value)),
        other => string(other),
    }
}

fn received_number(v: f64) -> String {
    let text = number_to_string(v);
    if v.fract() == 0.0 && v.abs() > 2f64.powi(32) {
        with_separators(&text)
    } else if v == 0.0 && v.is_sign_negative() {
        "-0".into()
    } else {
        text
    }
}

/// Node's `addNumericalSeparator`: `_` between groups of three digits.
fn with_separators(text: &str) -> String {
    let (sign, digits) = text.split_at(usize::from(text.starts_with('-')));
    let mut groups = vec![];
    let mut end = digits.len();
    while end > 3 {
        groups.push(&digits[end - 3..end]);
        end -= 3;
    }
    groups.push(&digits[..end]);
    groups.reverse();
    format!("{sign}{}", groups.join("_"))
}

/// Standard base64 (`Buffer.toString("base64")`).
pub fn base64(data: &[u8]) -> String {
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
pub fn base64_decode(s: &str) -> Vec<u8> {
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

/// `Buffer.from(s, "hex")`: byte pairs up to the first that isn't hex (an odd last digit is
/// dropped).
pub fn hex_decode(s: &str) -> Vec<u8> {
    let digit = |c: u8| char::from(c).to_digit(16);
    s.as_bytes()
        .chunks_exact(2)
        .map_while(|pair| Some(digit(pair[0])? << 4 | digit(pair[1])?))
        .map(|b| u8::try_from(b).expect("two hex digits"))
        .collect()
}

/// `buf.toString("hex")`
pub fn hex(data: &[u8]) -> String {
    data.iter().map(|b| format!("{b:02x}")).collect()
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    /// Node: `Buffer.from("0aFFz1", "hex")` is `<0a ff>`, `Buffer.from("abc", "hex")` `<ab>`.
    #[test]
    fn hex_like_node() {
        assert_eq!(hex_decode("0aFFz1"), [0x0a, 0xff]);
        assert_eq!(hex_decode("abc"), [0xab]);
        assert_eq!(hex_decode("+1"), [0u8; 0]);
        assert_eq!(hex(&[0x0a, 0xff, 0]), "0aff00");
    }

    use super::*;

    const U16_BE: IntFormat = IntFormat::unsigned(2, Endian::Big);

    fn err<T: std::fmt::Debug>(r: Result<T>) -> String {
        r.unwrap_err().to_string()
    }

    /// Values and messages of Node 22 (`Buffer.from([1, 2, 3]).readUInt16BE(2)`, ...).
    #[test]
    fn reads() {
        let buf = [1, 2, 3];
        assert_eq!(read_int(&buf, 1, U16_BE).unwrap(), 515);
        let i16_be = IntFormat::signed(2, Endian::Big);
        assert_eq!(read_int(&[0xff, 0xfe], 0, i16_be).unwrap(), -2);
        let u24 = IntFormat::with_byte_length(3, false, Endian::Big).unwrap();
        assert_eq!(read_int(&buf, 0, u24).unwrap(), 66051);
        let u32_le = IntFormat::unsigned(4, Endian::Little);
        assert_eq!(read_int(&[1, 0, 0, 0x80], 0, u32_le).unwrap(), 0x8000_0001);
        let f32_le = read_float(&[0, 0, 0x80, 0x3f], 0, false, Endian::Little);
        assert_eq!(f32_le.unwrap(), 1.0);
        // readBigUInt64BE / readBigInt64LE
        let max = [0xff; 8];
        assert_eq!(
            read_big_int64(&max, 0, false, Endian::Big).unwrap(),
            json!(u64::MAX)
        );
        assert_eq!(
            read_big_int64(&max, 0, true, Endian::Little).unwrap(),
            json!(-1)
        );
        let one_le = [1, 0, 0, 0, 0, 0, 0, 0];
        assert_eq!(
            read_big_int64(&one_le, 0, true, Endian::Little).unwrap(),
            json!(1)
        );
        assert_eq!(
            err(read_big_int64(&[0; 9], 2, false, Endian::Big)),
            "The value of \"offset\" is out of range. It must be >= 0 and <= 1. Received 2"
        );

        assert_eq!(
            err(read_int(&buf, 2, U16_BE)),
            "The value of \"offset\" is out of range. It must be >= 0 and <= 1. Received 2"
        );
        assert_eq!(
            err(read_int(&buf, -1, U16_BE)),
            "The value of \"offset\" is out of range. It must be >= 0 and <= 1. Received -1"
        );
        assert_eq!(
            err(read_int(&[1], 0, u32_le)),
            "Attempt to access memory outside buffer bounds"
        );
        assert_eq!(
            err(IntFormat::with_byte_length(7, false, Endian::Big)),
            "The value of \"byteLength\" is out of range. It must be >= 1 and <= 6. Received 7"
        );
    }

    #[test]
    fn writes() {
        let mut buf = [0u8; 4];
        // fractions dropped, strings coerced, NaN written as 0
        write_int(&mut buf, &json!(1.7), 0, U16_BE).unwrap();
        assert_eq!(buf, [0, 1, 0, 0]);
        write_int(&mut buf, &json!("12"), 2, U16_BE).unwrap();
        assert_eq!(buf, [0, 1, 0, 12]);
        let u16_le = IntFormat::unsigned(2, Endian::Little);
        write_int(&mut buf, &json!(258), 0, u16_le).unwrap();
        assert_eq!(buf[..2], [2, 1]);
        write_int(&mut buf, &json!(f64::NAN), 0, U16_BE).unwrap();
        assert_eq!(buf[..2], [0, 0]);
        let i8 = IntFormat::signed(1, Endian::Big);
        assert_eq!(int_bytes(&json!(-128), i8).unwrap(), [0x80]);
        // a native number reports like the JSON one
        assert_eq!(number_bytes(-128.0, i8).unwrap(), [0x80]);
        assert_eq!(
            err(number_bytes(5e9, i8)),
            "The value of \"value\" is out of range. It must be >= -128 and <= 127. Received 5_000_000_000"
        );
        let u48 = IntFormat::unsigned(6, Endian::Big);
        assert_eq!(
            int_bytes(&json!(0x0102_0304_0506_u64), u48).unwrap(),
            [1, 2, 3, 4, 5, 6]
        );
        let mut f = [0u8; 4];
        write_float(&mut f, &json!(1.5), 0, false, Endian::Big).unwrap();
        assert_eq!(f, [63, 192, 0, 0]);
        assert_eq!(
            from_values(&[
                json!(-129),
                json!(1e10),
                json!(null),
                json!("x"),
                json!(true)
            ]),
            [127, 0, 0, 0, 1]
        );
    }

    #[test]
    fn write_errors() {
        let case = |value: Json, len, signed| {
            let format = IntFormat::with_byte_length(len, signed, Endian::Big).unwrap();
            err(int_bytes(&value, format))
        };
        let prefix = "The value of \"value\" is out of range. It must be ";
        assert_eq!(
            case(json!(70000), 2, false),
            format!("{prefix}>= 0 and <= 65535. Received 70000")
        );
        assert_eq!(
            case(json!(-0.5), 1, false),
            format!("{prefix}>= 0 and <= 255. Received -0.5")
        );
        assert_eq!(
            case(json!(-2_147_483_649_i64), 4, true),
            format!("{prefix}>= -2147483648 and <= 2147483647. Received -2147483649")
        );
        assert_eq!(
            case(json!(1_u64 << 40), 5, false),
            format!("{prefix}>= 0 and < 2 ** 40. Received 1_099_511_627_776")
        );
        assert_eq!(
            case(json!(-140_737_488_355_329_i64), 6, true),
            format!("{prefix}>= -(2 ** 47) and < 2 ** 47. Received -140_737_488_355_329")
        );
        assert_eq!(
            case(json!("70000"), 2, false),
            format!("{prefix}>= 0 and <= 65535. Received '70000'")
        );
        let mut buf = [0u8; 4];
        assert_eq!(
            err(write_int(&mut buf, &json!(1), 3, U16_BE)),
            "The value of \"offset\" is out of range. It must be >= 0 and <= 2. Received 3"
        );
    }

    #[test]
    fn base64_matches_buffer_to_string() {
        assert_eq!(base64(&[1, 0, 90]), "AQBa");
        assert_eq!(base64(&[0, 0]), "AAA=");
        assert_eq!(base64(&[255]), "/w==");
        assert_eq!(base64(b""), "");
        assert_eq!(base64(b"foobar"), "Zm9vYmFy");
        assert_eq!(base64_decode("AQBa"), [1, 0, 90]);
        assert_eq!(base64_decode("/w=="), [255]);
    }
}
