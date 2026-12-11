//! `tuya::dp_enum_lookup`, `dp_binary`, `dp_numeric`, `dp_light`, `combine_actions`: herdsman's
//! datapoint extends (`tuya.modernExtend.dp*`, `vendors::tuya::dp_extends`).
//!
//! The arguments are herdsman's, in snake case: `#{ name, dp, type, lookup, value_on, value_off,
//! scale, description, read_only, endpoint, unit, value_min, value_max, value_step, expose,
//! skip }`, plus `send_command: "sendData"` for `meta.tuyaSendCommand`. A Rhai map is sorted by
//! its keys, so a `dp_enum_lookup` whose names herdsman lists in another order passes its
//! `expose`.

use rhai::{Array, Dynamic, FuncRegistration, Map, Module};
use serde_json::Value as Json;

use crate::Extend;
use crate::exposes::Expose;
use crate::script::RhaiResult;
use crate::script::convert::{flag, to_json};
use crate::vendors::tuya::{
    self, DpConvert, DpHandler, DpLight, LightDp, NumericExpose, SendCommand, Skip,
};

pub(super) fn register(m: &mut Module) {
    FuncRegistration::new("dp_enum_lookup").set_into_module(m, |a: Map| -> RhaiResult<Extend> {
        let lookup = a
            .get("lookup")
            .and_then(|l| l.clone().try_cast::<Map>())
            .ok_or("tuya::dp_enum_lookup: lookup must be a map")?;
        let table = lookup
            .into_iter()
            .map(|(k, v)| (k.to_string(), to_json(&v)))
            .collect();
        let h = handler(&a, "dp_enum_lookup", DpConvert::Lookup(table))?;
        Ok(tuya::dp_enum_lookup(
            h,
            string(&a, "description").as_deref(),
            expose(&a)?,
        ))
    });
    FuncRegistration::new("dp_binary").set_into_module(m, |a: Map| -> RhaiResult<Extend> {
        let convert = DpConvert::Binary {
            on: Box::new(pair(&a, "value_on")?),
            off: Box::new(pair(&a, "value_off")?),
        };
        let h = handler(&a, "dp_binary", convert)?;
        Ok(tuya::dp_binary(
            h,
            string(&a, "description").as_deref(),
            expose(&a)?,
        ))
    });
    FuncRegistration::new("dp_numeric").set_into_module(m, |a: Map| -> RhaiResult<Extend> {
        let h = handler(&a, "dp_numeric", scale(a.get("scale"))?)?;
        let n = NumericExpose {
            description: string(&a, "description"),
            unit: string(&a, "unit"),
            value_min: a.get("value_min").map(to_json),
            value_max: a.get("value_max").map(to_json),
            value_step: a.get("value_step").map(to_json),
        };
        Ok(tuya::dp_numeric(h, &n, expose(&a)?))
    });
    FuncRegistration::new("dp_light").set_into_module(m, |a: Map| dp_light(&a));
    FuncRegistration::new("combine_actions").set_into_module(m, |actions: Array| {
        let actions = actions
            .into_iter()
            .map(|a| {
                a.try_cast::<Extend>()
                    .ok_or("tuya::combine_actions: takes extends")
            })
            .collect::<Result<Vec<_>, _>>()?;
        RhaiResult::Ok(tuya::combine_actions(actions))
    });
}

/// The `getHandlersForDP` arguments of a datapoint extend.
fn handler(a: &Map, f: &str, convert: DpConvert) -> RhaiResult<DpHandler> {
    Ok(DpHandler {
        name: string(a, "name").ok_or_else(|| format!("tuya::{f}: needs a name"))?,
        dp: byte(a, "dp", f)?,
        datatype: byte(a, "type", f)?,
        convert,
        read_only: flag(a, "read_only", false),
        skip: skip(a.get("skip"))?,
        endpoint: string(a, "endpoint"),
        send_command: send_command(a)?,
    })
}

fn string(a: &Map, key: &str) -> Option<String> {
    a.get(key).filter(|v| !v.is_unit()).map(ToString::to_string)
}

fn byte(a: &Map, key: &str, f: &str) -> RhaiResult<u8> {
    a.get(key)
        .and_then(|v| v.as_int().ok())
        .and_then(|v| u8::try_from(v).ok())
        .ok_or_else(|| format!("tuya::{f}: {key} must be 0..255").into())
}

/// `expose`: the expose herdsman's extend takes instead of building one.
fn expose(a: &Map) -> RhaiResult<Option<Expose>> {
    a.get("expose")
        .map(|e| {
            e.clone()
                .try_cast::<Expose>()
                .ok_or_else(|| "expose must be an expose (e::*)".into())
        })
        .transpose()
}

/// `valueOn` / `valueOff`: `[state value, datapoint value]`.
fn pair(a: &Map, key: &str) -> RhaiResult<[Json; 2]> {
    let list = a
        .get(key)
        .and_then(|v| v.clone().into_array().ok())
        .ok_or_else(|| format!("tuya::dp_binary: {key} must be [state value, datapoint value]"))?;
    match &list[..] {
        [state, dp] => Ok([to_json(state), to_json(dp)]),
        _ => Err(format!("tuya::dp_binary: {key} must be [state value, datapoint value]").into()),
    }
}

/// `scale` of `dpNumeric`: none (`raw`), a divisor (`divideBy`) or `[min1, max1, min2, max2]`
/// (`scale`).
fn scale(v: Option<&Dynamic>) -> RhaiResult<DpConvert> {
    let Some(v) = v.filter(|v| !v.is_unit()) else {
        return Ok(DpConvert::Raw);
    };
    match to_json(v) {
        Json::Array(n) => {
            let n: Vec<f64> = n.iter().filter_map(Json::as_f64).collect();
            let [a, b, c, d] = n[..] else {
                return Err("scale must be a number or [min1, max1, min2, max2]".into());
            };
            Ok(DpConvert::Scale([a, b, c, d]))
        }
        j => j
            .as_f64()
            .map(DpConvert::DivideBy)
            .ok_or_else(|| "scale must be a number or [min1, max1, min2, max2]".into()),
    }
}

fn skip(v: Option<&Dynamic>) -> RhaiResult<Option<Skip>> {
    match v.filter(|v| !v.is_unit()).map(ToString::to_string) {
        None => Ok(None),
        Some(s) if s == "state_on_and_brightness_present" => {
            Ok(Some(Skip::StateOnAndBrightnessPresent))
        }
        Some(s) => Err(format!("unknown skip '{s}'").into()),
    }
}

fn send_command(a: &Map) -> RhaiResult<SendCommand> {
    match a.get("send_command") {
        None => Ok(SendCommand::DataRequest),
        Some(c) => c.to_string().parse().map_err(|e| format!("{e}").into()),
    }
}

/// `tuya::dp_light(#{ state: #{ dp, type, value_on, value_off, skip }, brightness: #{ dp, type,
/// scale }, min, max, color_temp: #{ range, dp, type, scale }, endpoint })`
fn dp_light(a: &Map) -> RhaiResult<Extend> {
    let part = |key: &str| a.get(key).and_then(|v| v.clone().try_cast::<Map>());
    let light_dp = |m: &Map| -> RhaiResult<LightDp> {
        Ok(LightDp {
            dp: byte(m, "dp", "dp_light")?,
            datatype: byte(m, "type", "dp_light")?,
            scale: scale(m.get("scale"))?,
        })
    };
    let state = part("state").ok_or("tuya::dp_light: needs state")?;
    let convert = DpConvert::Binary {
        on: Box::new(pair(&state, "value_on")?),
        off: Box::new(pair(&state, "value_off")?),
    };
    let mut with_name = state.clone();
    with_name.insert("name".into(), "state".into());
    let color_temp = part("color_temp")
        .map(|m| -> RhaiResult<_> {
            let range: Vec<i64> = m
                .get("range")
                .and_then(|r| r.clone().into_array().ok())
                .unwrap_or_default()
                .iter()
                .filter_map(|v| v.as_int().ok())
                .collect();
            let [low, high] = range[..] else {
                return Err("tuya::dp_light: color_temp needs range: [min, max]".into());
            };
            Ok(([low, high], light_dp(&m)?))
        })
        .transpose()?;
    Ok(tuya::dp_light(DpLight {
        state: handler(&with_name, "dp_light", convert)?,
        brightness: light_dp(&part("brightness").ok_or("tuya::dp_light: needs brightness")?)?,
        min: part("min").map(|m| light_dp(&m)).transpose()?,
        max: part("max").map(|m| light_dp(&m)).transpose()?,
        color_temp,
        endpoint: string(a, "endpoint"),
        send_command: send_command(a)?,
    }))
}
