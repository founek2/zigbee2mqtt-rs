//! `tuya::*`: Tuya extends and datapoints.

use rhai::{Dynamic, FuncRegistration, Map, Module};

use crate::devices::script::RhaiResult;
use crate::devices::script::convert::{err, flag, to_dyn, to_json};
use crate::devices::script::extend_fns::light_args;
use crate::devices::{Action, Extend};
use crate::devices::{light, vendors};

pub(in crate::devices::script) fn tuya_module() -> Module {
    let mut m = Module::new();
    FuncRegistration::new("base").set_into_module(&mut m, || {
        vendors::tuya::base(&vendors::tuya::BaseOptions {
            time_start: "off".into(),
            ..Default::default()
        })
    });
    FuncRegistration::new("base").set_into_module(&mut m, |args: Map| -> RhaiResult<Extend> {
        let time_start = args
            .get("time_start")
            .map_or_else(|| "off".to_string(), ToString::to_string);
        if !["1970", "2000", "off"].contains(&time_start.as_str()) {
            return err(format!("tuya::base: invalid time_start '{time_start}'"));
        }
        Ok(vendors::tuya::base(&vendors::tuya::BaseOptions {
            time_start,
            force_time_updates: flag(&args, "force_time_updates", false),
            query_on_configure: flag(&args, "query_on_configure", false),
            bind_basic_on_configure: flag(&args, "bind_basic_on_configure", false),
        }))
    });
    register_datapoints(&mut m);
    FuncRegistration::new("fz_on_off_action")
        .set_into_module(&mut m, vendors::tuya::fz_on_off_action);
    FuncRegistration::new("electricity_measurement_poll").set_into_module(&mut m, || {
        vendors::tuya::electricity_measurement_poll(true, false)
    });
    FuncRegistration::new("electricity_measurement_poll").set_into_module(&mut m, |args: Map| {
        vendors::tuya::electricity_measurement_poll(
            flag(&args, "electrical_measurement", true),
            flag(&args, "metering", false),
        )
    });
    FuncRegistration::new("light").set_into_module(&mut m, |args: Map| -> RhaiResult<Extend> {
        // tuyaLight defaults: no power on behavior, color temperature without startup, red fix
        let mut a = light_args(&args, false, true)?;
        a.power_on_behavior = false;
        Ok(light::tuya_light(
            &a,
            flag(&args, "do_not_disturb", true),
            flag(&args, "color_power_on_behavior", true),
        ))
    });
    // datapoints
    for (name, v) in [
        ("DP_RAW", vendors::tuya::dp_type::RAW),
        ("DP_BOOL", vendors::tuya::dp_type::BOOL),
        ("DP_VALUE", vendors::tuya::dp_type::VALUE),
        ("DP_STRING", vendors::tuya::dp_type::STRING),
        ("DP_ENUM", vendors::tuya::dp_type::ENUM),
        ("DP_BITMAP", vendors::tuya::dp_type::BITMAP),
    ] {
        m.set_var(name, i64::from(v));
    }
    FuncRegistration::new("dp_value").set_into_module(&mut m, |dp: Dynamic| {
        to_dyn(&vendors::tuya::data_value(&to_json(&dp)))
    });
    FuncRegistration::new("send_dp").set_into_module(
        &mut m,
        |dp: i64, datatype: i64, value: Dynamic| -> RhaiResult<Action> {
            let (dp, datatype) = (
                u8::try_from(dp).map_err(|_| "dp out of range")?,
                u8::try_from(datatype).map_err(|_| "datatype out of range")?,
            );
            vendors::tuya::send_datapoint(dp, datatype, &to_json(&value))
                .map_err(|e| e.to_string().into())
        },
    );
    m
}

/// `tuya::datapoints([[dp, key, converter, #{ optimistic }], ...])` (herdsman
/// `meta.tuyaDatapoints` with `tuyaBase({dp: true})`) and `tuya::enum_(n)` (`tuya.enum(n)`).
fn register_datapoints(m: &mut Module) {
    FuncRegistration::new("enum_").set_into_module(m, |n: i64| {
        let mut map = Map::new();
        map.insert("tuya_enum".into(), Dynamic::from(n));
        map
    });
    FuncRegistration::new("datapoints").set_into_module(
        m,
        |table: rhai::Array| -> RhaiResult<Extend> {
            let entries = table
                .into_iter()
                .map(|e| {
                    datapoint(
                        e.into_array()
                            .map_err(|t| format!("tuya::datapoints: entry is {t}"))?,
                    )
                })
                .collect::<RhaiResult<Vec<_>>>()?;
            Ok(vendors::tuya::datapoints(entries))
        },
    );
}

fn datapoint(e: rhai::Array) -> RhaiResult<vendors::tuya::Datapoint> {
    let dp = e
        .first()
        .and_then(|d| d.as_int().ok())
        .and_then(|d| u8::try_from(d).ok())
        .ok_or("tuya::datapoints: dp must be 0..255")?;
    let key = e.get(1).filter(|k| !k.is_unit()).map(ToString::to_string);
    let converter = match e.get(2) {
        None => None,
        Some(c) if c.is_unit() => None,
        Some(c) => Some(value_converter(c)?),
    };
    let optimistic = e
        .get(3)
        .and_then(|o| o.clone().try_cast::<Map>())
        .and_then(|o| o.get("optimistic").and_then(|v| v.as_bool().ok()))
        .unwrap_or(true);
    Ok(vendors::tuya::Datapoint {
        dp,
        key,
        converter,
        optimistic,
    })
}

/// A converter: herdsman's name (`"divideBy10"`), or `#{ lookup: #{..} }`,
/// `#{ divide_by: n }`, `#{ phase_variant2_with_phase: "a" }`.
fn value_converter(c: &Dynamic) -> RhaiResult<vendors::tuya::ValueConverter> {
    use vendors::tuya::{LookupValue, ValueConverter};
    if c.is_string() {
        let name = c.to_string();
        return ValueConverter::named(&name)
            .ok_or_else(|| format!("tuya::datapoints: unknown value converter '{name}'").into());
    }
    let map = c
        .clone()
        .try_cast::<Map>()
        .ok_or("tuya::datapoints: converter must be a name or a map")?;
    if let Some(table) = map.get("lookup").and_then(|t| t.clone().try_cast::<Map>()) {
        let entries = table
            .into_iter()
            .map(|(k, v)| {
                let value = if let Ok(b) = v.as_bool() {
                    LookupValue::Bool(b)
                } else if let Some(e) = v
                    .clone()
                    .try_cast::<Map>()
                    .and_then(|m| m.get("tuya_enum").and_then(|n| n.as_int().ok()))
                {
                    LookupValue::Enum(u8::try_from(e).map_err(|_| "tuya::enum_ out of range")?)
                } else {
                    LookupValue::Number(to_json(&v).as_f64().ok_or(
                        "tuya::datapoints: lookup value must be a bool, number or tuya::enum_",
                    )?)
                };
                Ok((k.to_string(), value))
            })
            .collect::<RhaiResult<Vec<_>>>()?;
        return Ok(ValueConverter::Lookup(entries));
    }
    if let Some(n) = map.get("divide_by") {
        return Ok(ValueConverter::DivideBy(
            to_json(n).as_f64().ok_or("divide_by must be a number")?,
        ));
    }
    if let Some(p) = map.get("phase_variant2_with_phase") {
        return Ok(ValueConverter::PhaseVariant2WithPhase(p.to_string()));
    }
    err("tuya::datapoints: unknown value converter map".to_string())
}
