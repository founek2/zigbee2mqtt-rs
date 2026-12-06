//! Parsing of the argument maps shared by the script extends.

use rhai::{Dynamic, Map};

use crate::devices::exposes::access;
use crate::devices::extends::{self, BatteryArgs, ReportingConfig};
use crate::devices::script::RhaiResult;
use crate::devices::script::convert::{err, flag};

pub(super) fn access_value(d: Option<&Dynamic>, default: i64) -> RhaiResult<i64> {
    let Some(d) = d else { return Ok(default) };
    if let Ok(i) = d.as_int() {
        return Ok(i);
    }
    Ok(match d.to_string().as_str() {
        "STATE" => access::STATE,
        "SET" => access::SET,
        "GET" => access::GET,
        "STATE_SET" => access::STATE_SET,
        "STATE_GET" => access::STATE_GET,
        "ALL" => access::ALL,
        other => return err(format!("unknown access '{other}'")),
    })
}

pub(super) fn reporting_config(
    d: Option<&Dynamic>,
    default: ReportingConfig,
) -> RhaiResult<ReportingConfig> {
    let Some(map) = d.and_then(|d| d.clone().try_cast::<Map>()) else {
        return Ok(default);
    };
    let get = |k: &str, def: i64| {
        map.get(k)
            .and_then(|v| {
                v.as_int()
                    .ok()
                    .or_else(|| extends::reporting_time(&v.to_string()).map(i64::from))
            })
            .unwrap_or(def)
    };
    Ok(ReportingConfig {
        min: u16::try_from(get("min", default.min.into())).map_err(|_| "min out of range")?,
        max: u16::try_from(get("max", default.max.into())).map_err(|_| "max out of range")?,
        change: match map.get("change") {
            Some(v) => v
                .as_float()
                .ok()
                .or_else(|| v.as_int().ok().map(|i| i as f64))
                .ok_or("change must be a number")?,
            None => default.change,
        },
    })
}

/// A reporting config that may be `false` (no reporting).
pub(super) fn optional_reporting(
    d: Option<&Dynamic>,
    default: Option<ReportingConfig>,
) -> RhaiResult<Option<ReportingConfig>> {
    match d {
        Some(v) if v.as_bool() == Ok(false) => Ok(None),
        Some(v) if v.is_map() => Ok(Some(reporting_config(
            Some(v),
            default.unwrap_or(extends::MEASUREMENT_REPORTING),
        )?)),
        _ => Ok(default),
    }
}

pub(crate) fn battery_args(m: &Map) -> RhaiResult<BatteryArgs> {
    let d = BatteryArgs::default();
    let flag = |k: &str, def: bool| flag(m, k, def);
    Ok(BatteryArgs {
        percentage: flag("percentage", d.percentage),
        voltage: flag("voltage", d.voltage),
        low_status: flag("low_status", d.low_status),
        percentage_reporting: flag("percentage_reporting", d.percentage_reporting),
        voltage_reporting: flag("voltage_reporting", d.voltage_reporting),
        dont_divide_percentage: flag("dont_divide_percentage", d.dont_divide_percentage),
        percentage_reporting_config: optional_reporting(
            m.get("percentage_reporting_config"),
            d.percentage_reporting_config,
        )?,
        voltage_reporting_config: optional_reporting(
            m.get("voltage_reporting_config"),
            d.voltage_reporting_config,
        )?,
        low_status_reporting_config: optional_reporting(
            m.get("low_status_reporting_config"),
            None,
        )?,
        voltage_to_percentage: crate::devices::script::modules::voltage_to_percentage(m)?,
    })
}
