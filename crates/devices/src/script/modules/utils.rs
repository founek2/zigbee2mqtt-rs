//! herdsman's `utils.*` helpers as global functions: `to_number`, `assert_string`,
//! `assert_number`, `assert_array`, `on_off`, `precision_round`, `add_action_group`,
//! `postfix_with_endpoint_name`; `logger.warning(text)` as `log_warning(text)`; `semver.valid` /
//! `semver.compare` as `semver_valid`, `semver_compare`; `Date.now()` /
//! `new Date().getTimezoneOffset()` as `date_now`, `timezone_offset`; `new Date(ms).toISOString()`
//! as `date_iso(ms)` (`date_iso()` for now), `utils.toLocalISOString` as `date_local_iso` (also in
//! a named time zone, `date_local_iso(ms, "Europe/Paris")`); a color
//! as HSV as `color_to_hsv`. The lookups (`get_from_lookup`, `get_key`, ..) are in [`lookup`],
//! JavaScript's semantics (`js_number`, `js_text`, `js_int`, `math_max`, ..) in [`js_values`],
//! regular expressions in [`regex`].

use rhai::{Array, Dynamic, Engine, FuncRegistration, Map};

mod js_values;
mod lookup;
mod regex;

use js_values::js_number;

use super::super::RhaiResult;
use super::super::convert::{strings, to_dyn, to_json};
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
    } else if value.as_float().is_ok_and(f64::is_nan) {
        // `Number("abc")`, which JSON has no value for
        Err(utils::not_a_number("number", "NaN", property))
    } else {
        check(&to_json(value), property)
    };
    result.map_err(|e| e.to_string().into())
}

/// These are deterministic, so the optimizer may evaluate calls with constant arguments at compile
/// time; a function reading state, time or a counter needs `.with_volatility(true)` (see `device`
/// in `script/mod.rs`).
pub(in crate::script) fn register_utils(engine: &mut Engine) {
    lookup::register(engine);
    js_values::register(engine);
    regex::register(engine);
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
            let now = i64::try_from(utils::date_now() / 1000).unwrap_or(i64::MAX);
            -model::util::local_utc_offset_at(now) / 60
        });
    // `new Date(ms).toISOString()`, `new Date().toISOString()`
    engine.register_fn("date_iso", |ms: Dynamic| -> RhaiResult<String> {
        utils::date_iso(js_number(&ms)).map_err(|e| e.to_string().into())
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
        utils::date_local_iso(js_number(&ms)).map_err(|e| e.to_string().into())
    });
    // the same in an IANA time zone: `date_local_iso(ms, "Europe/Paris")`
    engine.register_fn(
        "date_local_iso",
        |ms: Dynamic, zone: &str| -> RhaiResult<String> {
            utils::date_zone_iso(js_number(&ms), zone).map_err(|e| e.to_string().into())
        },
    );
    FuncRegistration::new("date_local_iso")
        .with_volatility(true)
        .register_into_engine(engine, || {
            #[expect(clippy::cast_precision_loss, reason = "milliseconds fit in 2^53")]
            let now = utils::date_now() as f64;
            utils::date_local_iso(now).unwrap_or_default()
        });
    // `value ? "ON" : "OFF"` (JavaScript truthiness)
    engine.register_fn("on_off", |value: Dynamic| -> String {
        OnOff::from(js::truthy(&to_json(&value)))
            .as_str()
            .to_string()
    });
    // utils.toSnakeCase(text)
    engine.register_fn("to_snake_case", utils::to_snake_case);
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
        Ok(hsv_map(match color_arg(&value)? {
            Color::Hsv(hsv) => hsv,
            Color::Rgb(rgb) => rgb.gamma_corrected().to_xy().to_hsv(),
            // herdsman's `color.hsv` is null for a color given as x and y
            Color::Xy(_) => return Err("Cannot read properties of null (reading 'hue')".into()),
        }))
    });
    // `c.isRGB() ? c.rgb.toHSV() : c.isXY() ? c.xy.toHSV() : c.hsv` of
    // `libColor.Color.fromConverterArg(value)`: RGB without gamma correction
    engine.register_fn("color_hsv", |value: Dynamic| -> RhaiResult<Map> {
        use crate::light::Color;
        Ok(hsv_map(match color_arg(&value)? {
            Color::Hsv(hsv) => hsv,
            Color::Rgb(rgb) => rgb.to_hsv(),
            Color::Xy(xy) => xy.to_hsv(),
        }))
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
    // utils.calibrateAndPrecisionRoundOptions(number, options, type) inside a converter (the
    // calibration after the converter applies once more, as in herdsman)
    engine.register_fn(
        "calibrate_and_precision_round_options",
        |v: Dynamic, options: Map, kind: &str| -> RhaiResult<f64> {
            let options = match to_json(&Dynamic::from_map(options)) {
                serde_json::Value::Object(m) => m,
                _ => serde_json::Map::new(),
            };
            utils::calibrate_and_precision_round(js_number(&v), &options, kind)
                .map_err(|e| e.to_string().into())
        },
    );
    // utils.mapNumberRange(value, fromLow, fromHigh, toLow, toHigh), without decimal places
    engine.register_fn(
        "map_number_range",
        |v: Dynamic, from_low: i64, from_high: i64, to_low: i64, to_high: i64| {
            let [a, b, c, d] = [from_low, from_high, to_low, to_high].map(|n| n as f64);
            crate::light::map_number_range(js_number(&v), a, b, c, d, 0)
        },
    );
}

#[cfg(test)]
mod tests;

fn color_arg(value: &Dynamic) -> RhaiResult<crate::light::Color> {
    crate::light::Color::from_converter_arg(&to_json(value)).map_err(|e| e.to_string().into())
}

/// An HSV color as a script map; a missing part is `()`, herdsman's `null`.
fn hsv_map(hsv: crate::light::Hsv) -> Map {
    let part = |v: Option<f64>| v.map_or(Dynamic::UNIT, Dynamic::from_float);
    Map::from_iter([
        ("hue".into(), part(hsv.hue)),
        ("saturation".into(), part(hsv.saturation)),
        ("value".into(), part(hsv.value)),
    ])
}
