//! `thermostat(#{..})`: herdsman's `m.thermostat(args)` with snake case keys.
//!
//! ```rhai
//! thermostat(#{
//!     local_temperature: #{ configure: #{ reporting: #{ min: 0, max: "1_HOUR", change: 50 } } },
//!     local_temperature_calibration: #{ values: #{ min: -10, max: 10, step: 0.2 } },
//!     setpoints: #{ values: #{ occupiedHeatingSetpoint: #{ min: 5, max: 30, step: 0.5 } } },
//!     system_mode: #{ values: ["off", "auto", "heat"] },
//!     running_state: #{ values: ["idle", "heat"], configure: #{ reporting: false } },
//! })
//! ```
//!
//! Each part also takes `to_zigbee` / `from_zigbee` / `configure: #{ skip: true }` and
//! `configure.access`. `fan_mode` is a list of modes, as herdsman's `fanMode`. Options not
//! ported yet (setpoint change source) fail the script.

use rhai::{Dynamic, Engine, Map};

use crate::extends::{self, Range, ThermostatArgs, ThermostatPart};
use crate::script::RhaiResult;
use crate::script::convert::{err, strings};

use super::args::{access_value, optional_reporting};

const SUPPORTED: [&str; 16] = [
    "local_temperature",
    "local_temperature_calibration",
    "setpoints",
    "system_mode",
    "running_state",
    "running_mode",
    "fan_mode",
    "ac_louver_position",
    "pi_heating_demand",
    "ctrl_seqe_of_oper",
    "temperature_setpoint_hold",
    "temperature_setpoint_hold_duration",
    "setpoints_limit",
    "programming_operation_mode",
    "weekly_schedule",
    "endpoint",
];

fn map(d: Option<&Dynamic>) -> Option<Map> {
    d.and_then(|d| d.clone().try_cast::<Map>())
}

fn skip(m: &Map, key: &str) -> bool {
    map(m.get(key))
        .and_then(|s| s.get("skip")?.as_bool().ok())
        .unwrap_or(false)
}

fn part(m: &Map) -> RhaiResult<ThermostatPart> {
    let configure = map(m.get("configure")).unwrap_or_default();
    Ok(ThermostatPart {
        from_zigbee_skip: skip(m, "from_zigbee"),
        to_zigbee_skip: skip(m, "to_zigbee"),
        configure_skip: skip(m, "configure"),
        reporting: match configure.get("reporting") {
            None => None,
            // a map is a full config here, there is no default to fill in
            r => Some(optional_reporting(r, None)?),
        },
        access: match configure.get("access") {
            None => None,
            a => Some(access_value(a, 0)?),
        },
    })
}

fn number(m: &Map, key: &str) -> RhaiResult<f64> {
    let v = m
        .get(key)
        .ok_or_else(|| format!("thermostat: missing '{key}'"))?;
    crate::script::convert::number(v)
        .ok_or_else(|| format!("thermostat: '{key}' must be a number").into())
}

fn range(d: &Dynamic) -> RhaiResult<Range> {
    let m = map(Some(d)).ok_or("thermostat: a range is #{ min, max, step }")?;
    Ok(Range {
        min: number(&m, "min")?,
        max: number(&m, "max")?,
        step: number(&m, "step")?,
    })
}

/// The ranges of `setpoints.values` or `setpoints_limit` by attribute: a list
/// `[["minHeatSetpointLimit", #{ min, max, step }], ..]`, as herdsman's key order is the order of
/// the exposes, or a map when its sorted keys have that order.
fn ranges(option: &str, d: Option<&Dynamic>) -> RhaiResult<Vec<(String, Range)>> {
    let Some(d) = d else { return Ok(vec![]) };
    if let Some(m) = map(Some(d)) {
        return m
            .iter()
            .map(|(k, v)| Ok((k.to_string(), range(v)?)))
            .collect();
    }
    let expected =
        || format!("thermostat: {option} is a list of [attribute, #{{ min, max, step }}]");
    let list = d.clone().try_cast::<rhai::Array>().ok_or_else(expected)?;
    list.into_iter()
        .map(|pair| {
            let pair = pair.try_cast::<rhai::Array>().unwrap_or_default();
            match pair.as_slice() {
                [name, r] => Ok((name.to_string(), range(r)?)),
                _ => err(expected()),
            }
        })
        .collect()
}

/// A part whose `values` is a list of names.
fn named(m: Option<Map>) -> RhaiResult<Option<(ThermostatPart, Vec<String>)>> {
    m.map(|m| Ok((part(&m)?, m.get("values").map(strings).unwrap_or_default())))
        .transpose()
}

fn args(m: &Map) -> RhaiResult<ThermostatArgs> {
    if let Some(k) = m.keys().find(|k| !SUPPORTED.contains(&k.as_str())) {
        return err(format!("thermostat: option '{k}' is not supported yet"));
    }
    let lt = map(m.get("local_temperature")).unwrap_or_default();
    let description = map(lt.get("values")).and_then(|v| Some(v.get("description")?.to_string()));
    let calibration = map(m.get("local_temperature_calibration"))
        .map(|c| -> RhaiResult<_> {
            let r = match c.get("values") {
                Some(v) if v.as_bool() == Ok(true) => Range {
                    min: -2.5,
                    max: 2.5,
                    step: 0.1,
                },
                Some(v) => range(v)?,
                None => return err("thermostat: local_temperature_calibration needs values"),
            };
            Ok((part(&c)?, r))
        })
        .transpose()?;
    let sp = map(m.get("setpoints")).ok_or("thermostat: setpoints are required")?;
    let setpoints = ranges("setpoints.values", sp.get("values"))?;
    let pi = map(m.get("pi_heating_demand"))
        .map(|p| -> RhaiResult<_> {
            let expose_access = match p.get("values") {
                None => None,
                Some(v) if v.as_bool() == Ok(true) => None,
                v => Some(access_value(v, 0)?),
            };
            let dont_map = p
                .get("dont_map_pi_heating_demand")
                .and_then(|v| v.as_bool().ok());
            Ok((part(&p)?, expose_access, dont_map == Some(true)))
        })
        .transpose()?;
    Ok(ThermostatArgs {
        local_temperature: (part(&lt)?, description),
        local_temperature_calibration: calibration,
        setpoints: (part(&sp)?, setpoints),
        system_mode: named(map(m.get("system_mode")))?,
        running_state: named(map(m.get("running_state")))?,
        running_mode: named(map(m.get("running_mode")))?,
        fan_mode: m.get("fan_mode").map(strings),
        ac_louver_position: named(map(m.get("ac_louver_position")))?,
        pi_heating_demand: pi,
        ctrl_seqe_of_oper: named(map(m.get("ctrl_seqe_of_oper")))?,
        setpoint_hold: match m.get("temperature_setpoint_hold") {
            None => None,
            Some(v) => match map(Some(v)) {
                Some(hold) => Some(!skip(&hold, "configure")),
                None => v.as_bool()?.then_some(true),
            },
        },
        setpoint_hold_duration: match m.get("temperature_setpoint_hold_duration") {
            None => false,
            Some(v) => v.as_bool()?,
        },
        setpoints_limit: ranges("setpoints_limit", m.get("setpoints_limit"))?,
        programming_operation_mode: named(map(m.get("programming_operation_mode")))?,
        weekly_schedule: named(map(m.get("weekly_schedule")))?,
        endpoint: m.get("endpoint").map(ToString::to_string),
    })
}

pub(super) fn register_thermostat(engine: &mut Engine) {
    engine.register_fn("thermostat", |m: Map| -> RhaiResult<_> {
        extends::thermostat(&args(&m)?).map_err(|e| e.to_string().into())
    });
    // m.thermostatUi({endpointNames, reporting: false}): its other arguments keep their defaults
    // m.customLocalTemperatureCalibrationRange({min, max})
    engine.register_fn(
        "custom_local_temperature_calibration_range",
        |m: Map| -> RhaiResult<_> {
            let (min, max) = (number(&m, "min")?, number(&m, "max")?);
            Ok(extends::custom_local_temperature_calibration_range(
                min, max,
            ))
        },
    );
    engine.register_fn("thermostat_ui", || extends::thermostat_ui(None, true));
    engine.register_fn("thermostat_ui", |m: Map| -> RhaiResult<_> {
        let (names, reporting) = names_and_reporting("thermostat_ui", &m)?;
        Ok(extends::thermostat_ui(names, reporting))
    });
    // m.fanControl({endpointNames, reporting: false})
    engine.register_fn("fan_control", || extends::fan_control(None, true));
    engine.register_fn("fan_control", |m: Map| -> RhaiResult<_> {
        let (names, reporting) = names_and_reporting("fan_control", &m)?;
        Ok(extends::fan_control(names, reporting))
    });
}

/// `#{ endpoint_names, reporting: false }` of `thermostat_ui` / `fan_control`: their other
/// arguments keep their defaults.
fn names_and_reporting(f: &str, m: &Map) -> RhaiResult<(Option<Vec<String>>, bool)> {
    if let Some(k) = (m.keys()).find(|k| !matches!(k.as_str(), "endpoint_names" | "reporting")) {
        return err(format!("{f}: unsupported argument '{k}'"));
    }
    let reporting = match m.get("reporting") {
        None => true,
        Some(r) if r.as_bool() == Ok(false) => false,
        Some(_) => return err(format!("{f}: reporting other than false is unsupported")),
    };
    Ok((crate::script::convert::endpoint_names(m), reporting))
}
