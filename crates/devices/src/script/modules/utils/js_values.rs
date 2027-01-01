//! JavaScript's semantics for scripts: `Number(v)`, `String(v)`, `` `${v}` ``, `!!v`, bit
//! operands, `parseInt`, `Math.*`, `JSON.*`, `v.toFixed(n)`, `list.join(..)`, `typeof`.

use rhai::{Array, Dynamic, Engine};

use crate::script::RhaiResult;
use crate::script::convert::{to_dyn, to_json};
use crate::script::limits::{MAX_STRING, checked_size};
use protocol::js;

/// `Number(value)` of a script value; a float is read as it is (JSON has no NaN)
pub(super) fn js_number(value: &Dynamic) -> f64 {
    value
        .as_float()
        .unwrap_or_else(|_| js::number(&to_json(value)))
}

/// `String(value)` of a script value; a float is formatted as it is (`NaN`, `Infinity`)
pub(super) fn js_string(value: &Dynamic) -> String {
    value
        .as_float()
        .map_or_else(|_| js::string(&to_json(value)), js::number_to_string)
}

/// A radix of `toString(radix)` / `parseInt(v, radix)`: JavaScript's `RangeError` outside 2..=36
/// (`parseInt` would give NaN, which no port relies on).
fn radix_of(radix: i64) -> RhaiResult<u32> {
    u32::try_from(radix)
        .ok()
        .filter(|r| (2..=36).contains(r))
        .ok_or_else(|| "RangeError: toString() radix must be between 2 and 36".into())
}

/// A JavaScript number as a script value: an integer when it is one (`Math.max(1, 2)` is `2`, not
/// `2.0`), else a float (NaN, Infinity included).
pub(super) fn number_dyn(v: f64) -> Dynamic {
    if v.fract() == 0.0 && v.abs() < 9.0e15 {
        #[expect(clippy::cast_possible_truncation, reason = "an integer below 2^53")]
        Dynamic::from_int(v as i64)
    } else {
        Dynamic::from_float(v)
    }
}

/// `` `${value}` `` / `String(value)`: [`js_string`], with `()` (a missing value, JavaScript's
/// `undefined`) as "undefined".
pub(super) fn js_text(value: &Dynamic) -> String {
    if value.is_unit() {
        "undefined".into()
    } else {
        js_string(value)
    }
}

/// `Math.max(...values)`: NaN when one is no number, -Infinity for none.
fn math_max(values: &Array) -> Dynamic {
    let max = values
        .iter()
        .map(js_number)
        .fold(f64::NEG_INFINITY, |max, v| {
            if max.is_nan() || v.is_nan() {
                f64::NAN
            } else {
                max.max(v)
            }
        });
    number_dyn(max)
}

/// `Math.min(...values)`: NaN when one is no number, Infinity for none.
fn math_min(values: &Array) -> Dynamic {
    let min = values.iter().map(js_number).fold(f64::INFINITY, |min, v| {
        if min.is_nan() || v.is_nan() {
            f64::NAN
        } else {
            min.min(v)
        }
    });
    number_dyn(min)
}

pub(super) fn register(engine: &mut Engine) {
    // JavaScript's `Number(value)` (NaN when it isn't a number) and `Math.round(value)`
    engine.register_fn("js_number", |value: Dynamic| -> f64 { js_number(&value) });
    // `Number.parseFloat(value)` (NaN when it doesn't start with a number)
    engine.register_fn("js_parse_float", |value: Dynamic| -> f64 {
        js::parse_float(&to_json(&value))
    });
    // `Number.parseInt(value, 10)` (NaN when it doesn't start with an integer)
    engine.register_fn("js_parse_int", |value: Dynamic| -> f64 {
        js::parse_int(&to_json(&value))
    });
    // `Number.parseInt(value, radix)`
    engine.register_fn(
        "js_parse_int",
        |value: Dynamic, radix: i64| -> RhaiResult<f64> {
            Ok(js::parse_int_radix(&js_string(&value), radix_of(radix)?))
        },
    );
    // `String(value)` (`${value}` in a template literal): `50` for 50.0, "NaN", ...
    engine.register_fn("js_string", |value: Dynamic| -> String {
        js_string(&value)
    });
    // `text.padStart(width, fill)` (" " without `fill`), lengths in UTF-16 code units:
    // `js_string(n).pad_start(2, "0")` is `String(n).padStart(2, "0")`
    engine.register_fn("pad_start", |text: &str, width: i64, fill: &str| {
        pad_start(text, width, fill)
    });
    engine.register_fn("pad_start", |text: &str, width: i64| {
        pad_start(text, width, " ")
    });
    // `list.join(separator)`
    engine.register_fn("join", |list: Array, separator: &str| -> String {
        let text = |v: &Dynamic| {
            if v.is_unit() {
                String::new()
            } else {
                js_string(v)
            }
        };
        (list.iter().map(text).collect::<Vec<_>>()).join(separator)
    });
    // `Number(value).toString(radix)`
    engine.register_fn(
        "js_string",
        |value: Dynamic, radix: i64| -> RhaiResult<String> {
            Ok(js::to_string_radix(js_number(&value), radix_of(radix)?))
        },
    );
    engine.register_fn("math_round", |value: Dynamic| -> f64 {
        js::math_round(js_number(&value))
    });
    // `Math.fround(value)`: 0.7 is 0.699999988079071
    engine.register_fn("math_fround", |value: Dynamic| -> f64 {
        #[expect(
            clippy::cast_possible_truncation,
            reason = "rounding to single precision is what Math.fround does"
        )]
        let single = js_number(&value) as f32;
        f64::from(single)
    });
    // `!!v`
    engine.register_fn("js_truthy", |value: Dynamic| js::truthy(&to_json(&value)));
    // `JSON.stringify(v)`
    engine.register_fn("json_stringify", |value: Dynamic| {
        to_json(&value).to_string()
    });
    // JavaScript's `typeof v === "number"`: an integer or a float (NaN included)
    engine.register_fn("is_number", |v: Dynamic| v.is_int() || v.is_float());
    // JavaScript's `Number.isInteger(v)`: an integer, or a finite float without a fraction
    engine.register_fn("is_integer", |v: Dynamic| {
        v.is_int()
            || v.as_float()
                .is_ok_and(|f| f.is_finite() && f.fract() == 0.0)
    });
    // `JSON.parse(text)`, throwing on invalid JSON
    engine.register_fn("parse_json", |text: &str| -> RhaiResult<Dynamic> {
        serde_json::from_str::<serde_json::Value>(text)
            .map(|v| to_dyn(&v))
            .map_err(|e| e.to_string().into())
    });
    // `v.toFixed(n)`, a string
    engine.register_fn("to_fixed", |v: f64, n: i64| {
        js::to_fixed(v, usize::try_from(n).unwrap_or(0))
    });
    engine.register_fn("to_fixed", |v: i64, n: i64| {
        js::to_fixed(v as f64, usize::try_from(n).unwrap_or(0))
    });
    // `` `${value}` ``: "undefined" for `()` (`js_string` writes "null", a Rhai template "")
    engine.register_fn("js_text", |value: Dynamic| js_text(&value));
    // the operand of a bit operation (`v & 0xff`, `v >> 8`, `v | 0`): JavaScript's ToInt32 of
    // `Number(v)`, so NaN and `()` are 0 and the value wraps at 32 bits
    engine.register_fn("js_int", |value: Dynamic| {
        i64::from(js::to_int32(js_number(&value)))
    });
    // `Math.max(...values)`
    engine.register_fn("math_max", |values: Array| math_max(&values));
    engine.register_fn("math_min", |values: Array| math_min(&values));
}

/// `text.padStart(width, fill)` (a negative width is 0), refused for a width beyond the longest
/// string a script may build, before it is allocated.
fn pad_start(text: &str, width: i64, fill: &str) -> RhaiResult<String> {
    let width = checked_size(width.max(0), MAX_STRING, "padStart width")?;
    Ok(js::pad_start(text, width, fill))
}
