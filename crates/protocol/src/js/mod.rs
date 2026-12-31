//! JavaScript semantics on JSON values.
//!
//! zigbee-herdsman-converters is JavaScript, and its converters rely on JS coercion rules
//! (`Number(v)`, `String(v)`, `parseFloat`, `x & 0xff`, `===`, truthiness). Ports use these
//! functions instead of re-implementing the rules, so every converter coerces the same way
//! zigbee2mqtt does.

pub mod buffer;
mod radix;
mod stringify;
mod text;
mod timer;

pub use radix::{parse_int_radix, to_string_radix};
pub use stringify::{stable_stringify, stable_stringify_str, stringify};
pub use text::pad_start;
pub use timer::{MAX_TIMER_MS, timer_delay};

use serde_json::Value as Json;

/// `typeof value`
pub fn type_of(v: &Json) -> &'static str {
    match v {
        Json::Null | Json::Array(_) | Json::Object(_) => "object",
        Json::Bool(_) => "boolean",
        Json::Number(_) => "number",
        Json::String(_) => "string",
    }
}

/// `!!value`: `null`, `false`, `0` and `""` are false, everything else (including empty arrays
/// and objects) is true.
pub fn truthy(v: &Json) -> bool {
    match v {
        Json::Null => false,
        Json::Bool(b) => *b,
        Json::Number(n) => n.as_f64().is_some_and(|f| f != 0.0),
        Json::String(s) => !s.is_empty(),
        Json::Array(_) | Json::Object(_) => true,
    }
}

/// `a === b`: numbers compare by value (`1 === 1.0`), other values structurally.
pub fn strict_eq(a: &Json, b: &Json) -> bool {
    match (a, b) {
        (Json::Number(x), Json::Number(y)) => x.as_f64() == y.as_f64(),
        _ => a == b,
    }
}

/// `String(value)`, also what a template literal (`${value}`) produces.
pub fn string(v: &Json) -> String {
    match v {
        Json::Null => "null".into(),
        Json::Bool(b) => b.to_string(),
        Json::Number(n) => match (n.as_i64(), n.as_u64()) {
            (Some(i), _) => i.to_string(),
            (_, Some(u)) => u.to_string(),
            _ => number_to_string(n.as_f64().unwrap_or(f64::NAN)),
        },
        Json::String(s) => s.clone(),
        // `[1, null, "a"]` -> "1,,a"
        Json::Array(items) => items
            .iter()
            .map(|i| {
                if i.is_null() {
                    String::new()
                } else {
                    string(i)
                }
            })
            .collect::<Vec<_>>()
            .join(","),
        Json::Object(_) => "[object Object]".into(),
    }
}

/// `Number.prototype.toString()`: no fraction for integral values, exponents below 1e-6 and
/// from 1e21.
pub fn number_to_string(v: f64) -> String {
    if v.is_nan() {
        return "NaN".into();
    }
    if v.is_infinite() {
        return if v > 0.0 { "Infinity" } else { "-Infinity" }.into();
    }
    if v == 0.0 {
        return "0".into(); // also -0
    }
    let abs = v.abs();
    if (1e-6..1e21).contains(&abs) {
        if v.fract() == 0.0 {
            format!("{v:.0}")
        } else {
            v.to_string()
        }
    } else {
        // Rust writes `1e21` / `1.5e-7`, JavaScript `1e+21` / `1.5e-7`
        let s = format!("{v:e}");
        match s.split_once('e') {
            Some((m, e)) if !e.starts_with('-') => format!("{m}e+{e}"),
            _ => s,
        }
    }
}

/// A number as JavaScript writes it in JSON: integers without a fractional part, NaN as `null`
/// (`JSON.stringify(NaN)`).
#[expect(
    clippy::cast_possible_truncation,
    reason = "only integral values below 2^53 are converted"
)]
pub fn number_json(v: f64) -> Json {
    if v.fract() == 0.0 && v.abs() < 9.0e15 {
        Json::from(v as i64)
    } else {
        Json::from(v)
    }
}

/// `Number(value)`: `null`, `""` and `[]` are 0, booleans 1 / 0, strings must be a whole
/// number literal (decimal, `0x` / `0o` / `0b`, `Infinity`), anything else is NaN.
pub fn number(v: &Json) -> f64 {
    match v {
        Json::Null => 0.0,
        Json::Bool(b) => f64::from(u8::from(*b)),
        Json::Number(n) => n.as_f64().unwrap_or(f64::NAN),
        Json::String(s) => string_to_number(s),
        // `Number([5])` is `Number("5")`
        Json::Array(_) => string_to_number(&string(v)),
        Json::Object(_) => f64::NAN,
    }
}

/// `Number(value)` of an attribute value as zigbee-herdsman decodes it: `null` there stands
/// for the `NaN` herdsman gives a type's non-value (`processAttributePostRead`), which JSON
/// can't hold, so it is `NaN` here rather than JavaScript's `Number(null)`, 0.
pub fn attribute_number(v: &Json) -> f64 {
    if v.is_null() { f64::NAN } else { number(v) }
}

/// JavaScript `StringToNumber`.
fn string_to_number(s: &str) -> f64 {
    let t = s.trim();
    if t.is_empty() {
        return 0.0;
    }
    for (prefix, radix) in [
        ("0x", 16),
        ("0X", 16),
        ("0o", 8),
        ("0O", 8),
        ("0b", 2),
        ("0B", 2),
    ] {
        if let Some(digits) = t.strip_prefix(prefix) {
            return parse_radix(digits, radix).unwrap_or(f64::NAN);
        }
    }
    match decimal_prefix(t) {
        Some((value, len)) if len == t.len() => value,
        _ => f64::NAN,
    }
}

fn parse_radix(digits: &str, radix: u32) -> Option<f64> {
    if digits.is_empty() {
        return None;
    }
    digits.chars().try_fold(0.0_f64, |acc, c| {
        Some(acc * f64::from(radix) + f64::from(c.to_digit(radix)?))
    })
}

/// `Number.parseFloat(value)`: the longest decimal literal at the start of `String(value)`
/// (after whitespace), NaN when there is none (`"12.5abc"` is 12.5, `"abc"` NaN).
pub fn parse_float(v: &Json) -> f64 {
    let s = string(v);
    decimal_prefix(s.trim_start()).map_or(f64::NAN, |(value, _)| value)
}

/// `Number.parseInt(value, 10)`: the decimal integer at the start of `String(value)` (after
/// whitespace, with an optional sign), NaN when there is none (`"12abc"` is 12).
pub fn parse_int(v: &Json) -> f64 {
    let s = string(v);
    let s = s.trim_start();
    let sign = usize::from(matches!(s.as_bytes().first(), Some(b'+' | b'-')));
    let digits = s[sign..].bytes().take_while(u8::is_ascii_digit).count();
    if digits == 0 {
        return f64::NAN;
    }
    s[..sign + digits].parse().unwrap_or(f64::NAN)
}

/// The value and length of the longest JavaScript `StrDecimalLiteral` at the start of `s`
/// (`[+-]` `Infinity` | digits `[.digits]` | `.digits`, then an optional exponent).
fn decimal_prefix(s: &str) -> Option<(f64, usize)> {
    let b = s.as_bytes();
    let mut i = 0;
    if matches!(b.first(), Some(b'+' | b'-')) {
        i += 1;
    }
    if s[i..].starts_with("Infinity") {
        let len = i + "Infinity".len();
        let value = if b.first() == Some(&b'-') {
            f64::NEG_INFINITY
        } else {
            f64::INFINITY
        };
        return Some((value, len));
    }
    let digits = |from: usize| b[from..].iter().take_while(|c| c.is_ascii_digit()).count();
    let int = digits(i);
    i += int;
    let mut frac = 0;
    if b.get(i) == Some(&b'.') {
        frac = digits(i + 1);
        if int > 0 || frac > 0 {
            i += 1 + frac;
        }
    }
    if int == 0 && frac == 0 {
        return None;
    }
    if matches!(b.get(i), Some(b'e' | b'E')) {
        let mut j = i + 1;
        if matches!(b.get(j), Some(b'+' | b'-')) {
            j += 1;
        }
        let exp = digits(j);
        if exp > 0 {
            i = j + exp;
        }
    }
    s[..i].parse().ok().map(|value| (value, i))
}

/// `ToUint32`: what `value >>> 0` does (modulo 2^32, NaN / Infinity are 0).
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "the value is reduced modulo 2^32 first"
)]
pub fn to_uint32(v: f64) -> u32 {
    if !v.is_finite() {
        return 0;
    }
    v.trunc().rem_euclid(4_294_967_296.0) as u32
}

/// `ToUint8`: what a `Uint8Array` / `Buffer.from([value])` element stores (modulo 256, NaN /
/// Infinity are 0).
pub fn to_uint8(v: f64) -> u8 {
    to_uint32(v).to_le_bytes()[0]
}

/// `ToInt32`: what bit operations (`value & 0xff`, `value >> 8`, `value | 0`) apply.
#[expect(
    clippy::cast_possible_wrap,
    reason = "ToInt32 reinterprets the 32 bits as signed"
)]
pub fn to_int32(v: f64) -> i32 {
    to_uint32(v) as i32
}

/// The entries of an object in the order JavaScript iterates them (`for .. in`,
/// `Object.entries`): the keys that are array indices (`"0"` to `"4294967294"`, no leading
/// zeros) ascending, then the other keys in insertion order.
pub fn entries(map: &serde_json::Map<String, Json>) -> Vec<(&String, &Json)> {
    in_key_order(map.iter().collect(), |(k, _)| k.as_str())
}

/// `entries` (each with the property key `key` gives) in the order JavaScript iterates an
/// object's keys: the array indices ascending, then the others in the order given.
pub fn in_key_order<T>(mut entries: Vec<T>, key: impl Fn(&T) -> &str) -> Vec<T> {
    // a stable sort: the keys that aren't indices keep their order
    entries.sort_by_key(|e| array_index(key(e)).unwrap_or(u32::MAX));
    entries
}

/// The array index a property key is (`"0"` to `"4294967294"`, no leading zeros).
fn array_index(key: &str) -> Option<u32> {
    key.parse::<u32>()
        .ok()
        .filter(|i| *i != u32::MAX && i.to_string() == key)
}

/// `Math.round(v)`: the nearest integer, halves towards +infinity (`-2.5` -> `-2`). Unlike
/// `(v + 0.5).floor()`, exact for values just below a half (`0.49999999999999994` -> `0`).
pub fn math_round(v: f64) -> f64 {
    let floor = v.floor();
    if v - floor >= 0.5 { floor + 1.0 } else { floor }
}

/// `v.toFixed(digits)`: `digits` decimals of the exact binary value, an exact half rounded up in
/// magnitude (`(1.25).toFixed(1)` is "1.3", `(1.005).toFixed(2)` "1.00"); from 1e21 on
/// `String(v)`. `digits` above 100 (a `RangeError` in JavaScript) count as 100.
pub fn to_fixed(v: f64, digits: usize) -> String {
    if v.is_nan() || v.abs() >= 1e21 {
        return number_to_string(v);
    }
    let digits = digits.min(100);
    // the exact decimal expansion: a double has at most 1074 fractional digits
    let exact = format!("{:.1074}", v.abs());
    let (int, frac) = exact.split_once('.').expect("formatted with a fraction");
    let mut kept: Vec<u8> = int.bytes().chain(frac.bytes().take(digits)).collect();
    if frac.as_bytes()[digits] >= b'5' {
        let mut i = kept.len();
        loop {
            if i == 0 {
                kept.insert(0, b'1');
                break;
            }
            i -= 1;
            if kept[i] == b'9' {
                kept[i] = b'0';
            } else {
                kept[i] += 1;
                break;
            }
        }
    }
    let split = kept.len() - digits;
    let (int, frac) = kept.split_at(split);
    let sign = if v < 0.0 { "-" } else { "" };
    let int = String::from_utf8_lossy(int);
    if digits == 0 {
        format!("{sign}{int}")
    } else {
        format!("{sign}{int}.{}", String::from_utf8_lossy(frac))
    }
}

/// `Math.round(v).toString(16)` (NaN as "NaN")
#[expect(clippy::cast_possible_truncation, reason = "a rounded coordinate")]
pub fn round_hex(v: f64) -> String {
    let r = math_round(v);
    if r.is_nan() {
        "NaN".into()
    } else if r < 0.0 {
        format!("-{:x}", (-r) as u64)
    } else {
        format!("{:x}", r as u64)
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    /// `Object.keys({b: 1, 10: 1, 2: 1, "02": 1, a: 1, 4294967295: 1})` is
    /// `["2", "10", "b", "02", "a", "4294967295"]`.
    #[test]
    fn entries_in_javascript_order() {
        let v = json!({"b": 1, "10": 1, "2": 1, "02": 1, "a": 1, "4294967295": 1});
        let keys: Vec<_> = entries(v.as_object().unwrap())
            .into_iter()
            .map(|e| e.0.as_str())
            .collect();
        assert_eq!(keys, ["2", "10", "b", "02", "a", "4294967295"]);
    }

    #[test]
    fn integers_have_no_fraction() {
        assert_eq!(number_json(21.0).to_string(), "21");
        assert_eq!(number_json(21.5).to_string(), "21.5");
        // a missing value computed as NaN is published as null (`JSON.stringify(NaN)`)
        assert_eq!(number_json(f64::NAN), Json::Null);
    }

    /// Node: `Number.parseInt(x, 10)`
    #[test]
    fn parse_int_like_node() {
        assert_eq!(parse_int(&json!(" 12abc")), 12.0);
        assert_eq!(parse_int(&json!("-3")), -3.0);
        assert_eq!(parse_int(&json!("2.9")), 2.0);
        assert_eq!(parse_int(&json!(7)), 7.0);
        assert!(parse_int(&json!("abc")).is_nan());
        assert!(parse_int(&json!("-")).is_nan());
    }

    /// Node: `v.toFixed(d)`
    #[test]
    fn to_fixed_like_javascript() {
        for (v, d, expected) in [
            (1.005, 2, "1.00"),
            (1.25, 1, "1.3"),
            (-1.25, 1, "-1.3"),
            (2.5, 0, "3"),
            (0.5, 0, "1"),
            (1.45, 1, "1.4"),
            (-0.04, 1, "-0.0"),
            (-0.0, 1, "0.0"),
            (51.0, 1, "51.0"),
            (99.95, 1, "100.0"),
            (9.95, 1, "9.9"),
            (1e21, 2, "1e+21"),
            (f64::NAN, 1, "NaN"),
            (123.456, 0, "123"),
            (0.000_001, 7, "0.0000010"),
        ] {
            assert_eq!(to_fixed(v, d), expected, "({v}).toFixed({d})");
        }
    }

    #[test]
    fn math_round_like_javascript() {
        assert_eq!(math_round(2.5), 3.0);
        assert_eq!(math_round(-2.5), -2.0);
        assert_eq!(math_round(-2.6), -3.0);
        assert_eq!(math_round(0.499_999_999_999_999_94), 0.0);
        assert!(math_round(f64::NAN).is_nan());
        assert_eq!(math_round(f64::INFINITY), f64::INFINITY);
    }

    #[test]
    fn type_of_and_truthiness() {
        assert_eq!(type_of(&json!(null)), "object");
        assert_eq!(type_of(&json!([1])), "object");
        assert_eq!(type_of(&json!(1.5)), "number");
        for v in [json!(null), json!(false), json!(0), json!(0.0), json!("")] {
            assert!(!truthy(&v), "{v}");
        }
        for v in [
            json!(true),
            json!(1),
            json!(-0.5),
            json!("0"),
            json!([]),
            json!({}),
        ] {
            assert!(truthy(&v), "{v}");
        }
    }

    #[test]
    fn strict_equality_ignores_the_number_representation() {
        assert!(strict_eq(&json!(1), &json!(1.0)));
        assert!(!strict_eq(&json!(1), &json!("1")));
        assert!(strict_eq(&json!("on"), &json!("on")));
    }

    #[test]
    fn string_like_javascript() {
        assert_eq!(string(&json!(21.0)), "21");
        assert_eq!(string(&json!(21.5)), "21.5");
        assert_eq!(string(&json!(-3)), "-3");
        assert_eq!(string(&json!(0.000_000_15)), "1.5e-7");
        assert_eq!(string(&json!(1e21)), "1e+21");
        assert_eq!(string(&json!(true)), "true");
        assert_eq!(string(&json!(null)), "null");
        assert_eq!(string(&json!("a")), "a");
        assert_eq!(string(&json!([1, null, "a", [2, 3]])), "1,,a,2,3");
        assert_eq!(string(&json!({"a": 1})), "[object Object]");
    }

    #[test]
    fn number_like_javascript() {
        assert_eq!(number(&json!(null)), 0.0);
        assert!(attribute_number(&json!(null)).is_nan());
        assert_eq!(attribute_number(&json!(-5)), -5.0);
        assert_eq!(number(&json!(true)), 1.0);
        assert_eq!(number(&json!(" 12.5 ")), 12.5);
        assert_eq!(number(&json!("")), 0.0);
        assert_eq!(number(&json!("0x1F")), 31.0);
        assert_eq!(number(&json!("-Infinity")), f64::NEG_INFINITY);
        assert_eq!(number(&json!("1e3")), 1000.0);
        assert_eq!(number(&json!(".5")), 0.5);
        assert_eq!(number(&json!([])), 0.0);
        assert_eq!(number(&json!([7])), 7.0);
        for v in [
            json!("12abc"),
            json!("inf"),
            json!("NaN"),
            json!("-0x10"),
            json!([1, 2]),
            json!({}),
        ] {
            assert!(number(&v).is_nan(), "{v}");
        }
    }

    #[test]
    fn parse_float_takes_the_longest_prefix() {
        assert_eq!(parse_float(&json!("12.5abc")), 12.5);
        assert_eq!(parse_float(&json!("  -3e2x")), -300.0);
        assert_eq!(parse_float(&json!("1e")), 1.0);
        assert_eq!(parse_float(&json!("5.")), 5.0);
        assert_eq!(parse_float(&json!(42)), 42.0);
        assert_eq!(parse_float(&json!("Infinityx")), f64::INFINITY);
        assert!(parse_float(&json!("abc")).is_nan());
        assert!(
            parse_float(&json!("0x10")) == 0.0,
            "parseFloat stops at the x"
        );
        assert!(parse_float(&json!(null)).is_nan());
    }

    #[test]
    fn int32_conversions() {
        assert_eq!(to_uint32(-1.0), 0xffff_ffff);
        assert_eq!(to_int32(4_294_967_295.0), -1);
        assert_eq!(to_int32(2_147_483_648.0), -2_147_483_648);
        assert_eq!(to_uint32(1.9), 1);
        assert_eq!(to_int32(f64::NAN), 0);
        assert_eq!(to_uint32(f64::INFINITY), 0);
    }
}
