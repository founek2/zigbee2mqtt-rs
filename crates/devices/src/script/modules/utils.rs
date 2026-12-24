//! herdsman's `utils.*` helpers as global functions: `to_number`, `assert_string`,
//! `assert_number`, `assert_array`, `get_from_lookup`, `on_off`, `precision_round`, `add_action_group`,
//! `postfix_with_endpoint_name`; JavaScript's `Number(v)` / `String(v)` / `!!v` / `Math.round(v)`
//! / `JSON.parse(s)` / `JSON.stringify(v)` / `v.toFixed(n)` / `parseInt(v, radix)` / `v.toString(radix)` as `js_number`, `js_string`,
//! `js_truthy`, `math_round`, `parse_json`, `json_stringify`, `to_fixed`; `logger.warning(text)` as
//! `log_warning(text)`; `semver.valid` / `semver.compare` as `semver_valid`, `semver_compare`;
//! `Date.now()` / `new Date().getTimezoneOffset()` as `date_now`,
//! `timezone_offset`; `new Date(ms).toISOString()` as `date_iso(ms)` (`date_iso()` for now), `utils.toLocalISOString` as `date_local_iso`;
//! a color as HSV as `color_to_hsv`.

use rhai::{Array, Dynamic, Engine, FuncRegistration, Map};

use super::super::RhaiResult;
use super::super::convert::{strings, to_dyn, to_json};
use crate::utils;
use protocol::js;
use protocol::types::OnOff;
use serde_json::Value as Json;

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

/// `Number(value)` of a script value; a float is read as it is (JSON has no NaN)
fn js_number(value: &Dynamic) -> f64 {
    value
        .as_float()
        .unwrap_or_else(|_| js::number(&to_json(value)))
}

/// `String(value)` of a script value; a float is formatted as it is (`NaN`, `Infinity`)
fn js_string(value: &Dynamic) -> String {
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

fn lookup_json_pairs(lookup: &Dynamic) -> RhaiResult<Vec<(String, Json)>> {
    let pairs = lookup_pairs(lookup)?.into_iter();
    Ok(pairs.map(|(k, v)| (k, to_json(&v))).collect())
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
    // .. with a default for a string or number that isn't in the lookup
    engine.register_fn(
        "get_from_lookup",
        |value: Dynamic, lookup: Dynamic, default: Dynamic| -> RhaiResult<Dynamic> {
            let pairs = lookup_pairs(&lookup)?;
            let value = to_json(&value);
            match utils::get_from_lookup(&value, &pairs) {
                Ok(found) => Ok(found.clone()),
                Err(_) if value.is_string() || value.is_number() => Ok(default),
                Err(e) => Err(e.to_string().into()),
            }
        },
    );
    // utils.getFromLookupByValue(value, lookup, defaultValue): the key of the value
    engine.register_fn(
        "get_from_lookup_by_value",
        |value: Dynamic, lookup: Dynamic| -> RhaiResult<Dynamic> {
            let pairs = lookup_json_pairs(&lookup)?;
            let value = to_json(&value);
            match utils::get_from_lookup_by_value(&value, &pairs) {
                Some(key) => Ok(key.into()),
                None => Err(utils::value_lookup_error(&value, &pairs).to_string().into()),
            }
        },
    );
    engine.register_fn(
        "get_from_lookup_by_value",
        |value: Dynamic, lookup: Dynamic, default: Dynamic| -> RhaiResult<Dynamic> {
            let pairs = lookup_json_pairs(&lookup)?;
            let key = utils::get_from_lookup_by_value(&to_json(&value), &pairs);
            Ok(key.map_or(default, Into::into))
        },
    );
    // utils.validateValue(value, allowed)
    engine.register_fn(
        "validate_value",
        |value: Dynamic, allowed: Array| -> RhaiResult<()> {
            let allowed: Vec<String> = allowed.iter().map(ToString::to_string).collect();
            let allowed: Vec<&str> = allowed.iter().map(String::as_str).collect();
            utils::validate_value(&to_json(&value), &allowed).map_err(|e| e.to_string().into())
        },
    );
    // `Date.now()` (milliseconds since 1970) and `new Date().getTimezoneOffset()` (minutes,
    // UTC minus local time): volatile, the optimizer would evaluate them once
    FuncRegistration::new("date_now")
        .with_volatility(true)
        .register_into_engine(engine, || {
            i64::try_from(utils::date_now()).unwrap_or(i64::MAX)
        });
    FuncRegistration::new("timezone_offset")
        .with_volatility(true)
        .register_into_engine(engine, || {
            -i64::from(chrono::Local::now().offset().local_minus_utc()) / 60
        });
    // `new Date(ms).toISOString()`, `new Date().toISOString()`
    engine.register_fn("date_iso", |ms: Dynamic| -> RhaiResult<String> {
        utils::date_iso(js::number(&to_json(&ms))).map_err(|e| e.to_string().into())
    });
    FuncRegistration::new("date_iso")
        .with_volatility(true)
        .register_into_engine(engine, || {
            #[expect(clippy::cast_precision_loss, reason = "milliseconds fit in 2^53")]
            let now = utils::date_now() as f64;
            utils::date_iso(now).unwrap_or_default()
        });
    // `utils.toLocalISOString(new Date(ms))`, `utils.toLocalISOString(new Date())`
    engine.register_fn("date_local_iso", |ms: Dynamic| -> RhaiResult<String> {
        utils::date_local_iso(js::number(&to_json(&ms))).map_err(|e| e.to_string().into())
    });
    FuncRegistration::new("date_local_iso")
        .with_volatility(true)
        .register_into_engine(engine, || utils::local_iso_string(chrono::Local::now()));
    // `value ? "ON" : "OFF"` (JavaScript truthiness)
    engine.register_fn("on_off", |value: Dynamic| -> String {
        OnOff::from(js::truthy(&to_json(&value)))
            .as_str()
            .to_string()
    });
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
    // utils.toSnakeCase(text)
    engine.register_fn("to_snake_case", utils::to_snake_case);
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
    // herdsman's `getTimeClusterAttributes()`: the genTime attributes of the local time now
    FuncRegistration::new("time_cluster_attributes")
        .with_volatility(true)
        .register_into_engine(engine, || -> Dynamic {
            let t = model::time_service::time_attributes();
            to_dyn(&serde_json::json!({
                "time": t.time,
                "timeStatus": t.time_status,
                "timeZone": t.time_zone,
                "dstStart": t.dst_start,
                "dstEnd": t.dst_end,
                "dstShift": t.dst_shift,
                "standardTime": t.standard_time,
                "lastSetTime": t.last_set_time,
                "localTime": t.local_time,
                "validUntilTime": t.valid_until_time,
            }))
        });
    // `!!v`
    engine.register_fn("js_truthy", |value: Dynamic| js::truthy(&to_json(&value)));
    // `JSON.stringify(v)`
    engine.register_fn("json_stringify", |value: Dynamic| {
        to_json(&value).to_string()
    });
    // herdsman's `logger.debug(text, NS)` (shown with `advanced.log_level: debug`), `info`,
    // `warning` and `error`: volatile, the optimizer would log a constant text once, at compile
    // time, and drop the call
    type Log = fn(&str);
    let log_functions: [(&str, Log); 4] = [
        ("log_debug", |text| tracing::debug!("{text}")),
        ("log_info", |text| tracing::info!("{text}")),
        ("log_warning", |text| tracing::warn!("{text}")),
        ("log_error", |text| tracing::error!("{text}")),
    ];
    for (name, log) in log_functions {
        FuncRegistration::new(name)
            .with_volatility(true)
            .register_into_engine(engine, move |text: &str| log(text));
    }
    // `semver.valid(v)` / `semver.valid(v, true)` (loose), as a boolean
    engine.register_fn("semver_valid", |version: &str, loose: bool| {
        crate::semver::valid(version, loose)
    });
    // `semver.compare(a, b, loose)`: -1, 0 or 1 (`semver.gte(a, b, true)` is
    // `semver_compare(a, b, true) >= 0`), node-semver's TypeError for an invalid version
    engine.register_fn(
        "semver_compare",
        |a: &str, b: &str, loose: bool| -> RhaiResult<i64> {
            if let Some(invalid) = [a, b].into_iter().find(|v| !crate::semver::valid(v, loose)) {
                return Err(format!("TypeError: Invalid Version: {invalid}").into());
            }
            Ok(crate::semver::compare_versions(a, b, loose).map_or(0, |o| o as i64))
        },
    );
    // `JSON.parse(text)`, throwing on invalid JSON
    engine.register_fn("parse_json", |text: &str| -> RhaiResult<Dynamic> {
        serde_json::from_str::<serde_json::Value>(text)
            .map(|v| to_dyn(&v))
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
    // JavaScript's `typeof v === "number"`: an integer or a float (NaN included)
    engine.register_fn("is_number", |v: Dynamic| v.is_int() || v.is_float());
    // JavaScript's `Number.isInteger(v)`: an integer, or a finite float without a fraction
    engine.register_fn("is_integer", |v: Dynamic| {
        v.is_int()
            || v.as_float()
                .is_ok_and(|f| f.is_finite() && f.fract() == 0.0)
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
    // utils.assertArray(value, property)
    engine.register_fn(
        "assert_array",
        |value: Dynamic, property: &str| -> RhaiResult<()> {
            utils::assert_array(&to_json(&value), Some(property))
                .map(|_| ())
                .map_err(|e| e.to_string().into())
        },
    );
    // utils.assertObject(value, property), utils.assertObject(value)
    fn object(value: &Dynamic, property: Option<&str>) -> RhaiResult<()> {
        utils::assert_object(&to_json(value), property)
            .map(|_| ())
            .map_err(|e| e.to_string().into())
    }
    engine.register_fn(
        "assert_object",
        |value: Dynamic, property: &str| -> RhaiResult<()> { object(&value, Some(property)) },
    );
    engine.register_fn("assert_object", |value: Dynamic| -> RhaiResult<()> {
        object(&value, None)
    });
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
    // `libColor.Color.fromConverterArg(value)` as HSV, an RGB color through
    // `rgb.gammaCorrected().toXY().toHSV()`; a missing part is herdsman's `null`
    engine.register_fn("color_to_hsv", |value: Dynamic| -> RhaiResult<Map> {
        use crate::light::Color;
        let hsv = match Color::from_converter_arg(&to_json(&value)).map_err(|e| e.to_string())? {
            Color::Hsv(hsv) => hsv,
            Color::Rgb(rgb) => rgb.gamma_corrected().to_xy().to_hsv(),
            // herdsman's `color.hsv` is null for a color given as x and y
            Color::Xy(_) => return Err("Cannot read properties of null (reading 'hue')".into()),
        };
        let part = |v: Option<f64>| v.map_or(Dynamic::UNIT, Dynamic::from_float);
        Ok(Map::from_iter([
            ("hue".into(), part(hsv.hue)),
            ("saturation".into(), part(hsv.saturation)),
            ("value".into(), part(hsv.value)),
        ]))
    });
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
    // utils.mapNumberRange(value, fromLow, fromHigh, toLow, toHigh), without decimal places
    engine.register_fn(
        "map_number_range",
        |v: Dynamic, from_low: i64, from_high: i64, to_low: i64, to_high: i64| {
            let [a, b, c, d] = [from_low, from_high, to_low, to_high].map(|n| n as f64);
            crate::light::map_number_range(js_number(&v), a, b, c, d, 0)
        },
    );
    // `v.toFixed(n)`, a string
    engine.register_fn("to_fixed", |v: f64, n: i64| {
        js::to_fixed(v, usize::try_from(n).unwrap_or(0))
    });
    engine.register_fn("to_fixed", |v: i64, n: i64| {
        js::to_fixed(v as f64, usize::try_from(n).unwrap_or(0))
    });
}

#[cfg(test)]
mod tests;
