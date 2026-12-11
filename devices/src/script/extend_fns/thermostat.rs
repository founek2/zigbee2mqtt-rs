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
//! `configure.access`. Options not ported yet (fan mode, louver, setpoint hold and limits,
//! programming mode, setpoint change source, weekly schedule, endpoint) fail the script.

use rhai::{Dynamic, Engine, Map};

use crate::extends::{self, Range, ThermostatArgs, ThermostatPart};
use crate::script::RhaiResult;
use crate::script::convert::{err, strings};

use super::args::{access_value, optional_reporting};

const SUPPORTED: [&str; 9] = [
    "local_temperature",
    "local_temperature_calibration",
    "setpoints",
    "system_mode",
    "running_state",
    "running_mode",
    "pi_heating_demand",
    "ctrl_seqe_of_oper",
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
    let setpoints = map(sp.get("values"))
        .unwrap_or_default()
        .iter()
        .map(|(k, v)| Ok((k.to_string(), range(v)?)))
        .collect::<RhaiResult<Vec<_>>>()?;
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
        pi_heating_demand: pi,
        ctrl_seqe_of_oper: named(map(m.get("ctrl_seqe_of_oper")))?,
        endpoint: m.get("endpoint").map(ToString::to_string),
    })
}

pub(super) fn register_thermostat(engine: &mut Engine) {
    engine.register_fn("thermostat", |m: Map| -> RhaiResult<_> {
        extends::thermostat(&args(&m)?).map_err(|e| e.to_string().into())
    });
    // m.thermostatUi({endpointNames, reporting: false}): its other arguments keep their defaults
    engine.register_fn("thermostat_ui", || extends::thermostat_ui(None, true));
    engine.register_fn("thermostat_ui", |m: Map| -> RhaiResult<_> {
        if let Some(k) = (m.keys()).find(|k| !matches!(k.as_str(), "endpoint_names" | "reporting"))
        {
            return Err(format!("thermostat_ui: unsupported argument '{k}'").into());
        }
        let reporting = match m.get("reporting") {
            None => true,
            Some(r) if r.as_bool() == Ok(false) => false,
            Some(_) => {
                return Err("thermostat_ui: reporting other than false is unsupported".into());
            }
        };
        Ok(extends::thermostat_ui(
            crate::script::convert::endpoint_names(&m),
            reporting,
        ))
    });
}
