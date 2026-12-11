//! herdsman's `utils.*` helpers as global functions: `to_number`, `assert_string`,
//! `assert_number`, `get_from_lookup`, `on_off`, `precision_round`, `add_action_group`,
//! `postfix_with_endpoint_name`; JavaScript's `Number(v)` / `String(v)` / `!!v` / `Math.round(v)`
//! / `JSON.parse(s)` / `JSON.stringify(v)` / `v.toFixed(n)` as `js_number`, `js_string`,
//! `js_truthy`, `math_round`, `parse_json`, `json_stringify`, `to_fixed`; `logger.warning(text)` as
//! `log_warning(text)`.

use rhai::{Array, Dynamic, Engine, Map};

use super::super::RhaiResult;
use super::super::convert::{strings, to_json};
use crate::utils;
use protocol::js;
use protocol::types::OnOff;

/// `utils.toNumber` / `utils.assertNumber` on a script value: `()` is a missing value, which
/// herdsman reports as `got undefined (undefined)` (JSON null would be `object`).
fn number(
    value: &Dynamic,
    property: Option<&str>,
    check: fn(&serde_json::Value, Option<&str>) -> anyhow::Result<f64>,
) -> RhaiResult<f64> {
    let result = if value.is_unit() {
        Err(utils::not_a_number("undefined", "undefined", property))
    } else {
        check(&to_json(value), property)
    };
    result.map_err(|e| e.to_string().into())
}

/// A lookup of a script: `#{ off: 0, on: 1 }` (keys sorted) or `[["on", 1], ["off", 0]]`
/// (herdsman's order, for the keys listed in the error).
fn lookup_pairs(lookup: &Dynamic) -> RhaiResult<Vec<(String, Dynamic)>> {
    if let Some(map) = lookup.clone().try_cast::<Map>() {
        return Ok(map.into_iter().map(|(k, v)| (k.to_string(), v)).collect());
    }
    lookup
        .clone()
        .into_array()
        .map_err(|_| "get_from_lookup: the lookup must be a map or an array of [key, value]")?
        .into_iter()
        .map(|pair| match pair.into_array() {
            Ok(mut a) if a.len() == 2 => {
                let value = a.pop().unwrap_or_default();
                Ok((a[0].to_string(), value))
            }
            _ => Err("get_from_lookup: lookup entries must be [key, value]".into()),
        })
        .collect()
}

/// These are deterministic, so the optimizer may evaluate calls with constant arguments at compile
/// time; a function reading state, time or a counter needs `.with_volatility(true)` (see `device`
/// in `script/mod.rs`).
pub(in crate::script) fn register_utils(engine: &mut Engine) {
    // utils.getFromLookup(value, lookup): the value of the key (as given, lower or upper case)
    engine.register_fn(
        "get_from_lookup",
        |value: Dynamic, lookup: Dynamic| -> RhaiResult<Dynamic> {
            let pairs = lookup_pairs(&lookup)?;
            utils::get_from_lookup(&to_json(&value), &pairs)
                .cloned()
                .map_err(|e| e.to_string().into())
        },
    );
    // `value ? "ON" : "OFF"` (JavaScript truthiness)
    engine.register_fn("on_off", |value: Dynamic| -> String {
        OnOff::from(js::truthy(&to_json(&value)))
            .as_str()
            .to_string()
    });
    // JavaScript's `Number(value)` (NaN when it isn't a number) and `Math.round(value)`
    engine.register_fn("js_number", |value: Dynamic| -> f64 {
        js::number(&to_json(&value))
    });
    // `Number.parseFloat(value)` (NaN when it doesn't start with a number)
    engine.register_fn("js_parse_float", |value: Dynamic| -> f64 {
        js::parse_float(&to_json(&value))
    });
    // `Number.parseInt(value, 10)` (NaN when it doesn't start with an integer)
    engine.register_fn("js_parse_int", |value: Dynamic| -> f64 {
        js::parse_int(&to_json(&value))
    });
    // `String(value)` (`${value}` in a template literal): `50` for 50.0, "NaN", ...
    engine.register_fn("js_string", |value: Dynamic| -> String {
        js::string(&to_json(&value))
    });
    engine.register_fn("math_round", |value: Dynamic| -> f64 {
        js::math_round(js::number(&to_json(&value)))
    });
    // `JSON.parse(text)`, throwing on invalid JSON
    // `!!v`
    engine.register_fn("js_truthy", |value: Dynamic| js::truthy(&to_json(&value)));
    // `JSON.stringify(v)`
    engine.register_fn("json_stringify", |value: Dynamic| {
        to_json(&value).to_string()
    });
    // herdsman's `logger.warning(text, NS)`
    engine.register_fn("log_warning", |text: &str| tracing::warn!("{text}"));
    // herdsman's `logger.error(text, NS)`
    engine.register_fn("log_error", |text: &str| tracing::error!("{text}"));
    engine.register_fn("parse_json", |text: &str| -> RhaiResult<Dynamic> {
        serde_json::from_str::<serde_json::Value>(text)
            .map(|v| super::super::convert::to_dyn(&v))
            .map_err(|e| e.to_string().into())
    });
    // utils.toNumber(value, property): parseFloat, herdsman's error when it isn't a number
    engine.register_fn(
        "to_number",
        |value: Dynamic, property: &str| -> RhaiResult<f64> {
            number(&value, Some(property), utils::to_number)
        },
    );
    // utils.toNumber(value): the error says "Value is not a number"
    engine.register_fn("to_number", |value: Dynamic| -> RhaiResult<f64> {
        number(&value, None, utils::to_number)
    });
    // utils.isDummyDevice(device): the device of an exposes function is herdsman's dummy device
    engine.register_fn("is_dummy_device", |device: Map| {
        device.contains_key("is_dummy_device")
    });
    // device.getEndpoint(id): the endpoint of `device.endpoints` with this ID, else ()
    engine.register_fn("get_endpoint", |device: Map, id: i64| {
        let endpoints = device
            .get("endpoints")
            .and_then(Dynamic::read_lock::<Array>);
        endpoints
            .and_then(|eps| {
                eps.iter()
                    .find(|ep| {
                        ep.read_lock::<Map>()
                            .and_then(|m| m.get("id").and_then(|i| i.as_int().ok()))
                            == Some(id)
                    })
                    .cloned()
            })
            .unwrap_or(Dynamic::UNIT)
    });
    // utils.assertString(value, property) / utils.assertNumber(value, property)
    engine.register_fn(
        "assert_string",
        |value: Dynamic, property: &str| -> RhaiResult<()> {
            utils::assert_string(&to_json(&value), Some(property))
                .map(|_| ())
                .map_err(|e| e.to_string().into())
        },
    );
    engine.register_fn("assert_string", |value: Dynamic| -> RhaiResult<()> {
        utils::assert_string(&to_json(&value), None)
            .map(|_| ())
            .map_err(|e| e.to_string().into())
    });
    // utils.assertObject(value, property)
    engine.register_fn(
        "assert_object",
        |value: Dynamic, property: &str| -> RhaiResult<()> {
            utils::assert_object(&to_json(&value), Some(property))
                .map(|_| ())
                .map_err(|e| e.to_string().into())
        },
    );
    engine.register_fn(
        "assert_number",
        |value: Dynamic, property: &str| -> RhaiResult<()> {
            number(&value, Some(property), utils::assert_number).map(|_| ())
        },
    );
    // utils.assertNumber(value): the error says "Value"
    engine.register_fn("assert_number", |value: Dynamic| -> RhaiResult<()> {
        number(&value, None, utils::assert_number).map(|_| ())
    });
    // utils.addActionGroup(payload, msg, model)
    engine.register_fn("add_action_group", |payload: &mut Map, msg: Map| {
        if let Some(g) = msg
            .get("group_id")
            .and_then(|g| g.as_int().ok())
            .filter(|g| *g != 0)
        {
            payload.insert("action_group".into(), Dynamic::from(g));
        }
    });
    // utils.postfixWithEndpointName(value, msg, model, meta)
    engine.register_fn(
        "postfix_with_endpoint_name",
        |value: &str, msg: Map, meta: Map| -> String {
            let get = |k: &str| meta.get(k).cloned().unwrap_or(Dynamic::UNIT);
            let skip = strings(&get("multi_endpoint_skip"));
            if get("multi_endpoint").as_bool() != Ok(true) || skip.iter().any(|s| s == value) {
                return value.to_string();
            }
            let name = if get("endpoints_defined").as_bool() == Ok(true) {
                msg.get("endpoint_name")
                    .filter(|n| !n.is_unit())
                    .map(ToString::to_string)
            } else {
                msg.get("endpoint").map(ToString::to_string)
            };
            match name {
                Some(n) => format!("{value}_{n}"),
                None => value.to_string(),
            }
        },
    );
    engine.register_fn("precision_round", |v: f64, n: i64| {
        crate::precision_round(v, n.clamp(0, 10) as u32)
    });
    engine.register_fn("precision_round", |v: i64, n: i64| {
        crate::precision_round(v as f64, n.clamp(0, 10) as u32)
    });
    // `v.toFixed(n)`, a string
    engine.register_fn("to_fixed", |v: f64, n: i64| {
        js::to_fixed(v, usize::try_from(n).unwrap_or(0))
    });
    engine.register_fn("to_fixed", |v: i64, n: i64| {
        js::to_fixed(v as f64, usize::try_from(n).unwrap_or(0))
    });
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

    /// `utils.getFromLookup`: the key as given, lower or upper case; herdsman's error lists the
    /// keys (integers ascending, then the others in order).
    /// `utils.toNumber(value)` without a property: herdsman's message says "Value".
    #[test]
    fn to_number_without_property() {
        assert_eq!(eval(r#"to_number("21.5")"#), Ok(json!(21.5)));
        let err = eval(r#"to_number("x")"#).unwrap_err();
        assert!(
            err.contains("Value is not a number, got string (x)"),
            "{err}"
        );
    }

    #[test]
    fn get_from_lookup() {
        assert_eq!(
            eval(r#"get_from_lookup("ON", #{ off: 0, on: 1 })"#),
            Ok(json!(1))
        );
        assert_eq!(
            eval(r#"get_from_lookup(2, #{ "2": "b", "10": "a" })"#),
            Ok(json!("b"))
        );
        let err = eval(r#"get_from_lookup("x", #{ "10": 1, "2": 2, b: 3 })"#).unwrap_err();
        assert!(err.contains("Key 'x' not found in: [2, 10, b]"), "{err}");
        let err = eval(r#"get_from_lookup("x", [["on", 1], ["off", 0]])"#).unwrap_err();
        assert!(err.contains("Key 'x' not found in: [on, off]"), "{err}");
    }

    #[test]
    fn on_off() {
        assert_eq!(
            eval("[on_off(1), on_off(0), on_off(()), on_off(\"x\"), on_off(false)]"),
            Ok(json!(["ON", "OFF", "OFF", "ON", "OFF"]))
        );
    }

    /// `v.toFixed(n)` is a string; `JSON.stringify` writes a Rhai map's keys sorted (its order);
    /// `!!v`.
    #[test]
    fn to_fixed_stringify_truthy() {
        assert_eq!(
            eval("[to_fixed((75 - 70) * 1.7, 1), to_fixed(51, 1), to_fixed(1.25, 1)]"),
            Ok(json!(["8.5", "51.0", "1.3"]))
        );
        assert_eq!(
            eval(r#"json_stringify(#{ b: [1, 2.5], a: "x" })"#),
            Ok(json!(r#"{"a":"x","b":[1,2.5]}"#))
        );
        assert_eq!(
            eval(
                r#"[js_truthy(()), js_truthy(0), js_truthy(""), js_truthy(1), js_truthy("0"), js_truthy(false)]"#
            ),
            Ok(json!([false, false, false, true, true, false]))
        );
    }

    /// herdsman's `utils.assertString` / `assertNumber` wording.
    #[test]
    fn asserts() {
        assert_eq!(
            eval(r#"assert_string("celsius", "temperature_unit")"#),
            Ok(json!(null))
        );
        let err = eval(r#"assert_string(1, "temperature_unit")"#).unwrap_err();
        assert!(
            err.contains("'temperature_unit' is not a string, got number (1)"),
            "{err}"
        );
        let err = eval(r#"assert_number("1", "x")"#).unwrap_err();
        assert!(err.contains("'x' is not a number, got string (1)"), "{err}");
        // a missing value (herdsman's undefined), with and without the property
        let err = eval(r#"assert_number(#{}.missing)"#).unwrap_err();
        assert!(
            err.contains("Value is not a number, got undefined (undefined)"),
            "{err}"
        );
        let err = eval(r#"assert_object("1", "x must be an object")"#).unwrap_err();
        assert!(
            err.contains(r#"x must be an object is not a object, got string ("1")"#),
            "{err}"
        );
        let err = eval(r#"to_number((), "power_breaker")"#).unwrap_err();
        assert!(
            err.contains("'power_breaker' is not a number, got undefined (undefined)"),
            "{err}"
        );
    }
}
