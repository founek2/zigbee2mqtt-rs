//! `reporting::*`: herdsman-converters' `lib/reporting.ts` helpers (`crate::reporting`).
//!
//! `reporting::battery_voltage(#{ endpoint: 1, max: 14400 })` is herdsman's
//! `reporting.batteryVoltage(endpoint, {max: 14400})`: the helper's requests, as an array that
//! a `configure` list takes like one action.

use rhai::{Array, Dynamic, FuncRegistration, Map, Module};

use crate::Action;
use crate::reporting::{self, HELPERS, Helper, Overrides};
use crate::script::RhaiResult;
use crate::script::convert::{opt_int, to_json};

/// Fails on a key not in `keys`, so a misspelled override isn't silently dropped.
fn check_keys(function: &str, opts: &Map, keys: &[&str]) -> RhaiResult<()> {
    match opts.keys().find(|k| !keys.contains(&k.as_str())) {
        Some(k) => Err(format!(
            "reporting::{function}: unknown option '{k}' (expected one of {})",
            keys.join(", ")
        )
        .into()),
        None => Ok(()),
    }
}

fn endpoint(function: &str, opts: &Map) -> RhaiResult<Option<u8>> {
    opt_int(opts, "endpoint", &format!("reporting::{function}"))
}

fn array(actions: Vec<Action>) -> Array {
    actions.into_iter().map(Dynamic::from).collect()
}

/// `helper(endpoint, overrides)`: `min`, `max` and `change` replace the helper's values (a
/// `change` of `()` is herdsman's `null`).
fn run(h: &Helper, opts: &Map) -> RhaiResult<Array> {
    check_keys(h.rhai, opts, &["endpoint", "min", "max", "change"])?;
    let function = format!("reporting::{}", h.rhai);
    let overrides = Overrides {
        min: opt_int(opts, "min", &function)?,
        max: opt_int(opts, "max", &function)?,
        change: opts.get("change").map(to_json),
    };
    Ok(array(h.actions(endpoint(h.rhai, opts)?, overrides)))
}

/// `readEletricalMeasurementMultiplierDivisors(endpoint, frequency)`.
fn electrical_divisors(opts: &Map) -> RhaiResult<Array> {
    const NAME: &str = "read_electrical_measurement_multiplier_divisors";
    check_keys(NAME, opts, &["endpoint", "frequency"])?;
    let frequency = match opts.get("frequency") {
        None => false,
        Some(v) => v
            .as_bool()
            .map_err(|t| format!("reporting::{NAME}: frequency must be true or false, got {t}"))?,
    };
    Ok(array(reporting::read_electrical_divisors(
        endpoint(NAME, opts)?,
        frequency,
    )))
}

/// `readMeteringMultiplierDivisor(endpoint)`.
fn metering_divisor(opts: &Map) -> RhaiResult<Action> {
    const NAME: &str = "read_metering_multiplier_divisor";
    check_keys(NAME, opts, &["endpoint"])?;
    Ok(reporting::read_metering_divisor(endpoint(NAME, opts)?))
}

pub(in crate::script) fn reporting_module() -> Module {
    let mut m = Module::new();
    for h in HELPERS {
        FuncRegistration::new(h.rhai).set_into_module(&mut m, move || run(h, &Map::new()));
        FuncRegistration::new(h.rhai).set_into_module(&mut m, move |opts: Map| run(h, &opts));
    }
    FuncRegistration::new("read_electrical_measurement_multiplier_divisors")
        .set_into_module(&mut m, || electrical_divisors(&Map::new()));
    FuncRegistration::new("read_electrical_measurement_multiplier_divisors")
        .set_into_module(&mut m, |opts: Map| electrical_divisors(&opts));
    FuncRegistration::new("read_metering_multiplier_divisor")
        .set_into_module(&mut m, || metering_divisor(&Map::new()));
    FuncRegistration::new("read_metering_multiplier_divisor")
        .set_into_module(&mut m, |opts: Map| metering_divisor(&opts));
    m
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use crate::{Action, DeviceStore};

    fn eval(script: &str) -> Result<Vec<Action>, String> {
        let (engine, _) = crate::script::engine(Arc::new(DeviceStore::default()));
        let value = engine
            .eval::<rhai::Dynamic>(script)
            .map_err(|e| e.to_string())?;
        crate::script::convert::cast_actions(vec![value]).map_err(|e| e.to_string())
    }

    fn same(helper: &str, requests: &str) {
        assert_eq!(eval(helper), eval(requests), "{helper}");
    }

    /// reporting.ts: `payload(attribute, min, max, change, overrides)`, the overrides
    /// replacing what they give (`null` too); the battery helpers read the attribute after.
    #[test]
    fn helpers_are_their_requests() {
        same(
            "reporting::on_off()",
            r#"zcl::report("genOnOff", "onOff", 0, 3600, 0)"#,
        );
        same(
            "reporting::battery_voltage(#{ endpoint: 2, max: 14400 })",
            r#"[zcl::report("genPowerCfg", "batteryVoltage", 3600, 14400, 0, #{ endpoint: 2 }),
                zcl::read("genPowerCfg", ["batteryVoltage"], #{ endpoint: 2 })]"#,
        );
        same(
            "reporting::thermostat_system_mode()",
            r#"zcl::report("hvacThermostat", "systemMode", 10, 3600, ())"#,
        );
        same(
            "reporting::temperature(#{ min: 60, change: () })",
            r#"zcl::report("msTemperatureMeasurement", "measuredValue", 60, 3600, ())"#,
        );
        same(
            "reporting::read_electrical_measurement_multiplier_divisors(#{ endpoint: 1, frequency: true })",
            r#"[zcl::read("haElectricalMeasurement", ["acVoltageMultiplier", "acVoltageDivisor", "acCurrentMultiplier"], #{ endpoint: 1 }),
                zcl::read("haElectricalMeasurement", ["acCurrentDivisor", "acPowerMultiplier", "acPowerDivisor"], #{ endpoint: 1 }),
                zcl::read("haElectricalMeasurement", ["acFrequencyDivisor", "acFrequencyMultiplier"], #{ endpoint: 1 })]"#,
        );
        same(
            "reporting::read_metering_multiplier_divisor()",
            r#"zcl::read("seMetering", ["multiplier", "divisor"])"#,
        );
    }

    /// `try { await reporting.batteryVoltage(ep) } catch { }`: the read is skipped when the
    /// configure fails.
    #[test]
    fn an_optional_helper_is_one_attempt() {
        same(
            "zcl::optional(reporting::battery_voltage())",
            r#"zcl::attempt([zcl::report("genPowerCfg", "batteryVoltage", 3600, 65000, 0),
                zcl::read("genPowerCfg", ["batteryVoltage"])])"#,
        );
        same(
            "zcl::optional(reporting::on_off())",
            r#"zcl::optional(zcl::report("genOnOff", "onOff", 0, 3600, 0))"#,
        );
    }

    #[test]
    fn a_misspelled_option_fails() {
        let e = eval("reporting::on_off(#{ maximum: 10 })").unwrap_err();
        assert!(
            e.contains("reporting::on_off: unknown option 'maximum'"),
            "{e}"
        );
        let e = eval("reporting::on_off(#{ min: () })").unwrap_err();
        assert!(e.contains("reporting::on_off: invalid min"), "{e}");
    }
}
