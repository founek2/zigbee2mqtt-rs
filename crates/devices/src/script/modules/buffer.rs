//! `buffer::*`: Node's `Buffer` on byte arrays (raw Tuya datapoints, octet strings), as methods
//! named after Node's: `data.read_uint16_be(0)` for `data.readUInt16BE(0)`,
//! `buf.write_int32_le(value, 2)` for `buf.writeInt32LE(value, 2)`; `buffer::alloc(n)`,
//! `buffer::from([..])`, and `data.byte(i)` for a `data[i]` that JavaScript reads as
//! `undefined` (0 in bit operations) past the end.

use rhai::{Array, Dynamic, FuncRegistration, Module};

use super::super::RhaiResult;
use super::super::convert::{to_json, wrapped_bytes};
use super::super::limits::{MAX_ENTRIES, checked_size};
use protocol::js::buffer::{self, Endian, IntFormat};

/// The integer fields with a method of their own: Node's name in snake case and the field.
const INT_FIELDS: [(&str, IntFormat); 10] = [
    ("uint8", IntFormat::unsigned(1, Endian::Big)),
    ("int8", IntFormat::signed(1, Endian::Big)),
    ("uint16_be", IntFormat::unsigned(2, Endian::Big)),
    ("uint16_le", IntFormat::unsigned(2, Endian::Little)),
    ("int16_be", IntFormat::signed(2, Endian::Big)),
    ("int16_le", IntFormat::signed(2, Endian::Little)),
    ("uint32_be", IntFormat::unsigned(4, Endian::Big)),
    ("uint32_le", IntFormat::unsigned(4, Endian::Little)),
    ("int32_be", IntFormat::signed(4, Endian::Big)),
    ("int32_le", IntFormat::signed(4, Endian::Little)),
];

/// `readUIntBE(offset, byteLength)` and friends: (name, signed, endian).
const SIZED_FIELDS: [(&str, bool, Endian); 4] = [
    ("uint_be", false, Endian::Big),
    ("uint_le", false, Endian::Little),
    ("int_be", true, Endian::Big),
    ("int_le", true, Endian::Little),
];

/// `readFloatBE` / `readDoubleLE` ...: (name, double, endian).
const FLOAT_FIELDS: [(&str, bool, Endian); 4] = [
    ("float_be", false, Endian::Big),
    ("float_le", false, Endian::Little),
    ("double_be", true, Endian::Big),
    ("double_le", true, Endian::Little),
];

fn to_array(bytes: &[u8]) -> Array {
    bytes.iter().map(|b| Dynamic::from(i64::from(*b))).collect()
}

fn rhai_err(e: &anyhow::Error) -> Box<rhai::EvalAltResult> {
    e.to_string().into()
}

fn read_int(data: &Array, offset: i64, format: IntFormat) -> RhaiResult<i64> {
    buffer::read_int(&wrapped_bytes(data), offset, format).map_err(|e| rhai_err(&e))
}

/// A write returns the offset after the field, as Node's does.
fn write_int(data: &mut Array, value: &Dynamic, offset: i64, format: IntFormat) -> RhaiResult<i64> {
    let mut buf = wrapped_bytes(data);
    buffer::write_int(&mut buf, &to_json(value), offset, format).map_err(|e| rhai_err(&e))?;
    *data = to_array(&buf);
    Ok(offset + i64::try_from(format.len()).unwrap_or(0))
}

fn sized(len: i64, signed: bool, endian: Endian) -> RhaiResult<IntFormat> {
    IntFormat::with_byte_length(len, signed, endian).map_err(|e| rhai_err(&e))
}

fn register_ints(m: &mut Module) {
    for (name, format) in INT_FIELDS {
        FuncRegistration::new(format!("read_{name}"))
            .in_global_namespace()
            .set_into_module(m, move |data: &mut Array, offset: i64| {
                read_int(data, offset, format)
            });
        FuncRegistration::new(format!("read_{name}"))
            .in_global_namespace()
            .set_into_module(m, move |data: &mut Array| read_int(data, 0, format));
        FuncRegistration::new(format!("write_{name}"))
            .in_global_namespace()
            .set_into_module(m, move |data: &mut Array, value: Dynamic, offset: i64| {
                write_int(data, &value, offset, format)
            });
        FuncRegistration::new(format!("write_{name}"))
            .in_global_namespace()
            .set_into_module(m, move |data: &mut Array, value: Dynamic| {
                write_int(data, &value, 0, format)
            });
    }
    for (name, signed, endian) in SIZED_FIELDS {
        FuncRegistration::new(format!("read_{name}"))
            .in_global_namespace()
            .set_into_module(m, move |data: &mut Array, offset: i64, len: i64| {
                read_int(data, offset, sized(len, signed, endian)?)
            });
        FuncRegistration::new(format!("write_{name}"))
            .in_global_namespace()
            .set_into_module(
                m,
                move |data: &mut Array, value: Dynamic, offset: i64, len: i64| {
                    write_int(data, &value, offset, sized(len, signed, endian)?)
                },
            );
    }
}

fn register_floats(m: &mut Module) {
    for (name, double, endian) in FLOAT_FIELDS {
        FuncRegistration::new(format!("read_{name}"))
            .in_global_namespace()
            .set_into_module(m, move |data: &mut Array, offset: i64| -> RhaiResult<f64> {
                buffer::read_float(&wrapped_bytes(data), offset, double, endian)
                    .map_err(|e| rhai_err(&e))
            });
        FuncRegistration::new(format!("write_{name}"))
            .in_global_namespace()
            .set_into_module(
                m,
                move |data: &mut Array, value: Dynamic, offset: i64| -> RhaiResult<i64> {
                    let mut buf = wrapped_bytes(data);
                    buffer::write_float(&mut buf, &to_json(&value), offset, double, endian)
                        .map_err(|e| rhai_err(&e))?;
                    *data = to_array(&buf);
                    Ok(offset + if double { 8 } else { 4 })
                },
            );
    }
}

/// `iconv.encode(s, "GB2312")`: iconv-lite encodes GB2312 with its GBK (cp936) table, one
/// `?` for each character the table lacks.
fn gb2312(s: &str) -> Vec<u8> {
    let mut out = Vec::with_capacity(s.len());
    let mut buf = [0_u8; 4];
    for c in s.chars() {
        let (bytes, _, unmappable) = encoding_rs::GBK.encode(c.encode_utf8(&mut buf));
        if unmappable {
            out.push(b'?');
        } else {
            out.extend_from_slice(&bytes);
        }
    }
    out
}

pub(in crate::script) fn buffer_module() -> Module {
    let mut m = Module::new();
    register_ints(&mut m);
    register_floats(&mut m);
    // Buffer.alloc(size)
    FuncRegistration::new("alloc").set_into_module(&mut m, |size: i64| -> RhaiResult<Array> {
        let size = checked_size(size, MAX_ENTRIES, "Buffer size")?;
        Ok(vec![Dynamic::from(0_i64); size])
    });
    // Buffer.from([..]): each value as a number, modulo 256
    FuncRegistration::new("from").set_into_module(&mut m, |values: Array| -> Array {
        let values: Vec<_> = values.iter().map(to_json).collect();
        to_array(&buffer::from_values(&values))
    });
    // Buffer.from(s, "base64") / buf.toString("base64")
    FuncRegistration::new("from_base64").set_into_module(&mut m, |s: &str| -> Array {
        to_array(&buffer::base64_decode(s))
    });
    FuncRegistration::new("to_base64")
        .in_global_namespace()
        .set_into_module(&mut m, |data: &mut Array| -> String {
            buffer::base64(&wrapped_bytes(data))
        });
    // Buffer.from(s, "hex") / buf.toString("hex") / Buffer.from(s, "utf-8")
    FuncRegistration::new("from_hex").set_into_module(&mut m, |s: &str| -> Array {
        to_array(&buffer::hex_decode(s))
    });
    FuncRegistration::new("to_hex")
        .in_global_namespace()
        .set_into_module(&mut m, |data: &mut Array| -> String {
            buffer::hex(&wrapped_bytes(data))
        });
    FuncRegistration::new("from_utf8")
        .set_into_module(&mut m, |s: &str| -> Array { to_array(s.as_bytes()) });
    // `Buffer.from(s, "latin1")`: the low byte of each UTF-16 code unit
    FuncRegistration::new("from_latin1").set_into_module(&mut m, |s: &str| -> Array {
        let bytes: Vec<u8> = s.encode_utf16().map(|u| u.to_le_bytes()[0]).collect();
        to_array(&bytes)
    });
    // iconv-lite's `iconv.encode(s, "GB2312")` (its GBK table): `?` for a character it lacks
    FuncRegistration::new("from_gb2312")
        .set_into_module(&mut m, |s: &str| -> Array { to_array(&gb2312(s)) });
    // `buf.toString("utf8")`: an invalid sequence becomes U+FFFD, as in Node
    FuncRegistration::new("to_utf8")
        .in_global_namespace()
        .set_into_module(&mut m, |data: &mut Array| -> String {
            String::from_utf8_lossy(&wrapped_bytes(data)).into_owned()
        });
    // `buf.toString("latin1")`: a character per byte
    FuncRegistration::new("to_latin1")
        .in_global_namespace()
        .set_into_module(&mut m, |data: &mut Array| -> String {
            wrapped_bytes(data).into_iter().map(char::from).collect()
        });
    // `data[i]` in a bit operation: 0 past the end, or when the data isn't an array
    FuncRegistration::new("byte")
        .in_global_namespace()
        .set_into_module(&mut m, |data: &mut Dynamic, i: i64| -> i64 {
            let Some(data) = data.read_lock::<Array>() else {
                return 0;
            };
            usize::try_from(i)
                .ok()
                .and_then(|i| data.get(i))
                .and_then(|b| b.as_int().ok())
                .unwrap_or(0)
        });
    m
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use serde_json::{Value as Json, json};

    use crate::DeviceStore;
    use crate::script::convert::to_json;

    fn eval(script: &str) -> Result<Json, String> {
        let (engine, _) = crate::script::engine(Arc::new(DeviceStore::default()));
        engine
            .eval::<rhai::Dynamic>(script)
            .map(|d| to_json(&d))
            .map_err(|e| e.to_string())
    }

    /// The bytes iconv-lite 0.6 gives (`iconv.encode(text, "GB2312").toString("hex")`).
    #[test]
    fn gb2312_is_iconv_lites() {
        for (text, hex) in [
            ("你好,世界", "c4e3bac32ccac0bde7"),
            ("€ abc", "8020616263"),
            ("😀ü中", "3fa8b9d6d0"),
            ("ÿ·—", "3fa1a4a1aa"),
        ] {
            assert_eq!(
                protocol::js::buffer::hex(&super::gb2312(text)),
                hex,
                "{text}"
            );
        }
    }

    #[test]
    fn reads_as_methods() {
        let script = "let v = [1, 2, 0xff, 0xfe]; \
            [v.read_uint16_be(0), v.read_uint16_le(), v.read_int16_be(2), v.read_uint_be(0, 3)]";
        assert_eq!(eval(script), Ok(json!([258, 513, -2, 66303])));
        let err = eval("[1, 2, 3].read_uint16_be(2)").unwrap_err();
        assert!(
            err.contains(
                "The value of \"offset\" is out of range. It must be >= 0 and <= 1. Received 2"
            ),
            "{err}"
        );
    }

    /// Writes change the variable, as Node's do the buffer, and return the next offset.
    #[test]
    fn writes_as_methods() {
        let script = "let b = buffer::alloc(5); let next = b.write_uint16_be(2300.7, 0); \
            b.write_uint_be(0x0102, 2, 3); [next, b]";
        assert_eq!(eval(script), Ok(json!([2, [0x08, 0xfc, 0, 1, 2]])));
        assert_eq!(
            eval("buffer::from([-129, 256, 1.7])"),
            Ok(json!([127, 0, 1]))
        );
        let err = eval("let b = buffer::alloc(2); b.write_uint16_be(70000, 0)").unwrap_err();
        assert!(
            err.contains(
                "The value of \"value\" is out of range. It must be >= 0 and <= 65535. Received 70000"
            ),
            "{err}"
        );
    }

    /// `v[i]` that JavaScript reads as `undefined`: 0 in a bit operation.
    #[test]
    fn byte_past_the_end() {
        assert_eq!(
            eval("let v = [1, 2]; [v.byte(1), v.byte(5), (()).byte(0), 7.byte(0)]"),
            Ok(json!([2, 0, 0, 0]))
        );
    }

    /// `buf.toString("utf8")`: Node's `Buffer.from([0x68, 0xc3, 0xa9, 0xff]).toString("utf8")`
    /// is "hé\ufffd".
    #[test]
    fn utf8_text() {
        assert_eq!(
            eval("[0x68, 0xc3, 0xa9, 0xff].to_utf8()"),
            Ok(json!("h\u{e9}\u{fffd}"))
        );
    }
}
