//! `tuya::exposes::*`: herdsman's `tuya.exposes.*` (`vendors::tuya::exposes`), named in snake
//! case (`tuya.exposes.powerWithPhase("a")` is `tuya::exposes::power_with_phase("a")`;
//! `switch`, a Rhai keyword, is `switch_`).

use rhai::{Array, Dynamic, FuncRegistration, Module};

use crate::exposes::Expose;
use crate::script::convert::to_json;
use crate::vendors::tuya::exposes as x;

/// An entry without arguments, one taking a phase.
type Entry = fn() -> Expose;
type Phased = fn(&str) -> Expose;

pub(super) fn module() -> Module {
    let mut m = Module::new();
    let plain: [(&str, Entry); 38] = [
        ("light_type", x::light_type),
        ("light_brightness", x::light_brightness),
        (
            "light_brightness_with_min_max",
            x::light_brightness_with_min_max,
        ),
        ("countdown", x::countdown),
        ("switch_", x::switch),
        ("self_test", x::self_test),
        ("self_test_result", x::self_test_result),
        ("fault_alarm", x::fault_alarm),
        ("silence", x::silence),
        ("error_status", x::error_status),
        ("temperature_unit", x::temperature_unit),
        ("temperature_calibration", x::temperature_calibration),
        ("humidity_calibration", x::humidity_calibration),
        ("soil_calibration", x::soil_calibration),
        ("temperature_sampling", x::temperature_sampling),
        ("soil_sampling", x::soil_sampling),
        ("soil_warning", x::soil_warning),
        ("gas_value", x::gas_value),
        ("switch_type", x::switch_type),
        ("switch_type_curtain", x::switch_type_curtain),
        ("switch_type_button", x::switch_type_button),
        (
            "backlight_mode_low_medium_high",
            x::backlight_mode_low_medium_high,
        ),
        (
            "backlight_mode_off_normal_inverted",
            x::backlight_mode_off_normal_inverted,
        ),
        ("backlight_mode_off_on", x::backlight_mode_off_on),
        ("indicator_mode", x::indicator_mode),
        (
            "indicator_mode_none_relay_pos",
            x::indicator_mode_none_relay_pos,
        ),
        ("power_outage_memory", x::power_outage_memory),
        ("battery_state", x::battery_state),
        ("do_not_disturb", x::do_not_disturb),
        ("color_power_on_behavior", x::color_power_on_behavior),
        ("power_on_behavior", x::power_on_behavior),
        ("switch_mode", x::switch_mode),
        ("switch_mode2", x::switch_mode2),
        ("light_mode", x::light_mode),
        ("inching_switch2", x::inching_switch2),
        ("circuit_breaker_faults", x::circuit_breaker_faults),
        ("energy_reset", x::energy_reset),
        ("motor_state", x::motor_state),
    ];
    for (name, f) in plain {
        FuncRegistration::new(name).set_into_module(&mut m, f);
    }
    // `frostProtection(extraNote = "")`
    FuncRegistration::new("frost_protection").set_into_module(&mut m, || x::frost_protection(""));
    FuncRegistration::new("frost_protection")
        .set_into_module(&mut m, |note: &str| x::frost_protection(note));
    let phased: [(&str, Phased); 6] = [
        ("energy_with_phase", x::energy_with_phase),
        ("energy_produced_with_phase", x::energy_produced_with_phase),
        ("voltage_with_phase", x::voltage_with_phase),
        ("power_with_phase", x::power_with_phase),
        ("current_with_phase", x::current_with_phase),
        ("power_factor_with_phase", x::power_factor_with_phase),
    ];
    for (name, f) in phased {
        FuncRegistration::new(name).set_into_module(&mut m, move |phase: &str| f(phase));
    }
    FuncRegistration::new("energy_flow_with_phase").set_into_module(
        &mut m,
        |phase: &str, more: Array| {
            x::energy_flow_with_phase(phase, &more.iter().map(to_json).collect::<Vec<_>>())
        },
    );
    // `...tuya.exposes.scheduleAllDays(access, example)`: a list, which an exposes list takes in
    // its place
    FuncRegistration::new("schedule_all_days").set_into_module(
        &mut m,
        |access: i64, example: &str| -> Array {
            x::schedule_all_days(access, example)
                .into_iter()
                .map(Dynamic::from)
                .collect()
        },
    );
    m
}

/// Against herdsman's `tuya.exposes.*`: `tests/fixtures/tuya_exposes.json`, written by the
/// skill's `js/tuya-exposes.js`.
#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use serde_json::Value as Json;

    use crate::DeviceStore;
    use crate::exposes::Expose;
    use crate::script::convert::cast_all;

    #[test]
    fn tuya_exposes_are_herdsman_s() {
        let fixture: Vec<Json> =
            serde_json::from_str(include_str!("../../../tests/fixtures/tuya_exposes.json"))
                .expect("the fixture");
        let (engine, _) = crate::script::engine(Arc::new(DeviceStore::default()));
        for case in &fixture {
            let call = case["rhai"].as_str().expect("a Rhai call");
            let value = engine
                .eval::<rhai::Dynamic>(call)
                .unwrap_or_else(|e| panic!("{call}: {e}"));
            let exposes: Vec<Expose> = cast_all(vec![value], "Expose").expect("exposes");
            let got = serde_json::to_value(&exposes).expect("JSON");
            assert_eq!(
                got, case["exposes"],
                "{call} (herdsman {})",
                case["herdsman"]
            );
        }
    }

    /// `...tuya.exposes.scheduleAllDays(..)` in a definition's exposes list.
    #[test]
    fn a_list_of_exposes_goes_into_an_exposes_list() {
        let (engine, _) = crate::script::engine(Arc::new(DeviceStore::default()));
        let value = engine
            .eval::<rhai::Dynamic>(
                r#"[tuya::exposes::switch_(), tuya::exposes::schedule_all_days(access::STATE, "HH:MM/C")]"#,
            )
            .expect("evaluates");
        let list = value.into_array().expect("a list");
        let exposes: Vec<Expose> = cast_all(list, "Expose").expect("exposes");
        let names: Vec<_> = exposes
            .iter()
            .map(|e| e.name.clone().unwrap_or_default())
            .collect();
        assert_eq!(names[..3], ["", "schedule_monday", "schedule_tuesday"]);
        assert_eq!(exposes.len(), 8);
    }
}
