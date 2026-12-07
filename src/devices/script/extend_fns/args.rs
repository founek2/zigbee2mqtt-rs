//! Parsing of the argument maps shared by the script extends.

use rhai::{Dynamic, Map};

use crate::devices::exposes::access;
use crate::devices::extends::{self, BatteryArgs, ReportingConfig};
use crate::devices::script::RhaiResult;
use crate::devices::script::convert::{err, flag};

pub(in crate::devices::script) fn access_value(
    d: Option<&Dynamic>,
    default: i64,
) -> RhaiResult<i64> {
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

pub(in crate::devices::script) fn reporting_config(
    d: Option<&Dynamic>,
    default: ReportingConfig,
) -> RhaiResult<ReportingConfig> {
    let Some(map) = d.and_then(|d| d.clone().try_cast::<Map>()) else {
        return Ok(default);
    };
    // herdsman `convertReportingConfigTime`: a number, or a `TIME_LOOKUP` name
    let get = |k: &str, def: u16| -> RhaiResult<u16> {
        let Some(v) = map.get(k).filter(|v| !v.is_unit()) else {
            return Ok(def);
        };
        if v.is_string() {
            let name = v.to_string();
            return extends::reporting_time(&name)
                .ok_or_else(|| format!("Reporting time '{name}' is unknown").into());
        }
        let n = v
            .as_int()
            .map_err(|_| format!("{k} must be a number or a reporting time"))?;
        u16::try_from(n).map_err(|_| format!("{k} out of range").into())
    };
    Ok(ReportingConfig {
        min: get("min", default.min)?,
        max: get("max", default.max)?,
        change: match map.get("change") {
            Some(v) => {
                crate::devices::script::convert::number(v).ok_or("change must be a number")?
            }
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

#[cfg(test)]
mod tests {
    use rhai::{Dynamic, Map};

    use super::reporting_config;
    use crate::devices::extends::{self, ReportingConfig};

    fn config(pairs: &[(&str, Dynamic)]) -> Result<ReportingConfig, String> {
        let map: Map = pairs
            .iter()
            .map(|(k, v)| ((*k).into(), v.clone()))
            .collect();
        reporting_config(Some(&Dynamic::from(map)), extends::MEASUREMENT_REPORTING)
            .map_err(|e| e.to_string())
    }

    /// herdsman `convertReportingConfigTime`: numbers and `TIME_LOOKUP` names; an unknown name
    /// throws `Reporting time '..' is unknown`.
    #[test]
    fn reporting_times() {
        let c = config(&[("min", "1_MINUTE".into()), ("max", 3600.into())]).unwrap();
        assert_eq!((c.min, c.max), (60, 3600));
        let err = config(&[("min", "1_MINUTES".into())]).unwrap_err();
        assert!(
            err.contains("Reporting time '1_MINUTES' is unknown"),
            "{err}"
        );
        let err = config(&[("max", 70000.into())]).unwrap_err();
        assert!(err.contains("max out of range"), "{err}");
    }
}
