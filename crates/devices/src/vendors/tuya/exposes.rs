//! `tuya.exposes` of herdsman-converters' `lib/tuya.ts`: the entries its definitions and its
//! modern extends use. Scripts call them as `tuya::exposes::countdown()`
//! (`script/modules/tuya/exposes.rs`, whose tests compare each with herdsman's).

use serde_json::{Value as Json, json};

use super::decoders::CIRCUIT_BREAKER_FAULTS;
use crate::exposes::{Expose, access};

fn strings(values: &[&str]) -> Vec<Json> {
    values.iter().map(|v| json!(v)).collect()
}

fn enumeration(name: &str, a: i64, values: &[&str], description: &str) -> Expose {
    Expose::enumeration(name, a, strings(values)).with_description(description)
}

fn config(name: &str, a: i64, values: &[&str], description: &str) -> Expose {
    enumeration(name, a, values, description).with_category("config")
}

fn flag(name: &str, a: i64, description: &str) -> Expose {
    Expose::binary(name, a, json!(true), json!(false)).with_description(description)
}

fn setting(name: &str, [min, max, step]: [Json; 3], unit: &str, description: &str) -> Expose {
    Expose::numeric(name, access::STATE_SET)
        .with_value_min(min)
        .with_value_max(max)
        .with_value_step(step)
        .with_unit(unit)
        .with_description(description)
}

/// `(phase ${phase.toUpperCase()})`
fn phased(name: &str, phase: &str, unit: &str, what: &str) -> Expose {
    Expose::numeric(&format!("{name}_{phase}"), access::STATE)
        .with_unit(unit)
        .with_description(&format!("{what} (phase {})", phase.to_uppercase()))
}

/// `lightType`
pub fn light_type() -> Expose {
    enumeration(
        "light_type",
        access::STATE_SET,
        &["led", "incandescent", "halogen"],
        "Type of light attached to the device",
    )
}

/// `lightBrightness`
pub fn light_brightness() -> Expose {
    Expose::light()
        .with_brightness()
        .set_access("state", access::STATE_SET)
        .set_access("brightness", access::STATE_SET)
}

/// `lightBrightnessWithMinMax`
pub fn light_brightness_with_min_max() -> Expose {
    Expose::light()
        .with_brightness()
        .with_brightness_limit("min")
        .with_brightness_limit("max")
        .set_access("state", access::STATE_SET)
        .set_access("brightness", access::STATE_SET)
        .set_access("min_brightness", access::STATE_SET)
        .set_access("max_brightness", access::STATE_SET)
}

/// `countdown`
pub fn countdown() -> Expose {
    setting(
        "countdown",
        [json!(0), json!(43200), json!(1)],
        "s",
        "Toggle the device after a set duration (one time action)",
    )
}

/// `switch`
pub fn switch() -> Expose {
    crate::exposes::presets::switch().set_access("state", access::STATE_SET)
}

/// `selfTest`
pub fn self_test() -> Expose {
    flag(
        "self_test",
        access::STATE_SET,
        "Indicates whether the device is being self-tested",
    )
}

/// `selfTestResult`
pub fn self_test_result() -> Expose {
    enumeration(
        "self_test_result",
        access::STATE,
        &["checking", "success", "failure", "others"],
        "Result of the self-test",
    )
}

/// `faultAlarm`
pub fn fault_alarm() -> Expose {
    flag(
        "fault_alarm",
        access::STATE,
        "Indicates whether a fault was detected",
    )
}

/// `silence`
pub fn silence() -> Expose {
    flag("silence", access::STATE_SET, "Silence the alarm")
}

/// `frostProtection(extraNote = "")`
pub fn frost_protection(extra_note: &str) -> Expose {
    Expose::on_off("frost_protection", access::STATE_SET).with_description(&format!(
        "When Anti-Freezing function is activated, the temperature in the house is kept at 8 °C.{extra_note}"
    ))
}

/// `errorStatus`
pub fn error_status() -> Expose {
    Expose::numeric("error_status", access::STATE).with_description("Error status")
}

/// `scheduleAllDays(access, example)`: one text per day.
pub fn schedule_all_days(a: i64, example: &str) -> Vec<Expose> {
    [
        "monday",
        "tuesday",
        "wednesday",
        "thursday",
        "friday",
        "saturday",
        "sunday",
    ]
    .iter()
    .map(|day| {
        Expose::text(&format!("schedule_{day}"), a)
            .with_description(&format!("Schedule for {day}, example: \"{example}\""))
    })
    .collect()
}

/// `temperatureUnit`
pub fn temperature_unit() -> Expose {
    enumeration(
        "temperature_unit",
        access::STATE_SET,
        &["celsius", "fahrenheit"],
        "Temperature unit",
    )
}

/// `temperatureCalibration`
pub fn temperature_calibration() -> Expose {
    setting(
        "temperature_calibration",
        [json!(-2), json!(2), json!(0.1)],
        "°C",
        "Temperature calibration",
    )
}

/// `humidityCalibration`
pub fn humidity_calibration() -> Expose {
    setting(
        "humidity_calibration",
        [json!(-30), json!(30), json!(1)],
        "%",
        "Humidity calibration",
    )
}

/// `soilCalibration`
pub fn soil_calibration() -> Expose {
    setting(
        "soil_calibration",
        [json!(-30), json!(30), json!(1)],
        "%",
        "Offset for measured soil moisture",
    )
    .with_label("Soil moisture calibration")
}

/// `temperatureSampling`
pub fn temperature_sampling() -> Expose {
    setting(
        "temperature_sampling",
        [json!(5), json!(3600), json!(1)],
        "s",
        "Air temperature and humidity sampling",
    )
}

/// `soilSampling`
pub fn soil_sampling() -> Expose {
    setting(
        "soil_sampling",
        [json!(5), json!(3600), json!(1)],
        "s",
        "Time interval between soil samplings",
    )
    .with_label("Soil sampling interval")
}

/// `soilWarning`
pub fn soil_warning() -> Expose {
    setting(
        "soil_warning",
        [json!(0), json!(100), json!(1)],
        "%",
        "Soil water shortage humidity value",
    )
}

/// `gasValue`
pub fn gas_value() -> Expose {
    Expose::numeric("gas_value", access::STATE).with_description("Measured gas concentration")
}

/// `energyWithPhase(phase)`
pub fn energy_with_phase(phase: &str) -> Expose {
    phased("energy", phase, "kWh", "Sum of consumed energy")
}

/// `energyProducedWithPhase(phase)`
pub fn energy_produced_with_phase(phase: &str) -> Expose {
    phased("energy_produced", phase, "kWh", "Sum of produced energy")
}

/// `energyFlowWithPhase(phase, more)`: `consuming`, `producing` and the `more` values.
pub fn energy_flow_with_phase(phase: &str, more: &[Json]) -> Expose {
    let mut values = strings(&["consuming", "producing"]);
    values.extend_from_slice(more);
    Expose::enumeration(&format!("energy_flow_{phase}"), access::STATE, values).with_description(
        &format!("Direction of energy (phase {})", phase.to_uppercase()),
    )
}

/// `voltageWithPhase(phase)`
pub fn voltage_with_phase(phase: &str) -> Expose {
    phased("voltage", phase, "V", "Measured electrical potential value")
}

/// `powerWithPhase(phase)`
pub fn power_with_phase(phase: &str) -> Expose {
    phased("power", phase, "W", "Instantaneous measured power")
}

/// `currentWithPhase(phase)`
pub fn current_with_phase(phase: &str) -> Expose {
    phased(
        "current",
        phase,
        "A",
        "Instantaneous measured electrical current",
    )
}

/// `powerFactorWithPhase(phase)`
pub fn power_factor_with_phase(phase: &str) -> Expose {
    phased(
        "power_factor",
        phase,
        "%",
        "Instantaneous measured power factor",
    )
}

/// `switchType`
pub fn switch_type() -> Expose {
    config(
        "switch_type",
        access::ALL,
        &["toggle", "state", "momentary"],
        "Type of the switch",
    )
}

/// `switchTypeCurtain`
pub fn switch_type_curtain() -> Expose {
    config(
        "switch_type_curtain",
        access::ALL,
        &[
            "flip-switch",
            "sync-switch",
            "button-switch",
            "button2-switch",
        ],
        "External switch type",
    )
}

/// `switchTypeButton`
pub fn switch_type_button() -> Expose {
    config(
        "switch_type_button",
        access::ALL,
        &["release", "press"],
        "Determines when the button actuates",
    )
}

/// `backlightModeLowMediumHigh`
pub fn backlight_mode_low_medium_high() -> Expose {
    config(
        "backlight_mode",
        access::ALL,
        &["low", "medium", "high"],
        "Intensity of the backlight",
    )
}

/// `backlightModeOffNormalInverted`
pub fn backlight_mode_off_normal_inverted() -> Expose {
    config(
        "backlight_mode",
        access::ALL,
        &["off", "normal", "inverted"],
        "Mode of the backlight",
    )
}

/// `backlightModeOffOn`
pub fn backlight_mode_off_on() -> Expose {
    Expose::on_off("backlight_mode", access::ALL)
        .with_description("Mode of the backlight")
        .with_category("config")
}

/// `indicatorMode`
pub fn indicator_mode() -> Expose {
    config(
        "indicator_mode",
        access::ALL,
        &["off", "off/on", "on/off", "on"],
        "LED indicator mode",
    )
}

/// `indicatorModeNoneRelayPos`
pub fn indicator_mode_none_relay_pos() -> Expose {
    config(
        "indicator_mode",
        access::ALL,
        &["none", "relay", "pos"],
        "Mode of the indicator light",
    )
}

/// `powerOutageMemory`
pub fn power_outage_memory() -> Expose {
    config(
        "power_outage_memory",
        access::ALL,
        &["on", "off", "restore"],
        "Recover state after power outage",
    )
}

/// `batteryState`
pub fn battery_state() -> Expose {
    enumeration(
        "battery_state",
        access::STATE,
        &["low", "medium", "high"],
        "State of the battery",
    )
    .with_category("diagnostic")
}

/// `doNotDisturb`
pub fn do_not_disturb() -> Expose {
    flag(
        "do_not_disturb",
        access::STATE_SET,
        "Controls state after power outage: false = on, true = restore previous state. Power-cycle twice to ignore this setting and force on",
    )
    .with_category("config")
}

/// `colorPowerOnBehavior`
pub fn color_power_on_behavior() -> Expose {
    config(
        "color_power_on_behavior",
        access::STATE_SET,
        &["initial", "previous", "customized"],
        "Power on behavior state",
    )
}

/// `powerOnBehavior`
pub fn power_on_behavior() -> Expose {
    config(
        "power_on_behavior",
        access::ALL,
        &["off", "on", "previous"],
        "Power on behavior state",
    )
}

/// `switchMode`
pub fn switch_mode() -> Expose {
    config(
        "switch_mode",
        access::STATE_SET,
        &["switch", "scene"],
        "Sets the mode of the switch to act as a switch or as a scene",
    )
}

/// `switchMode2`
pub fn switch_mode2() -> Expose {
    config(
        "switch_mode",
        access::STATE_SET,
        &["switch", "curtain"],
        "Sets the mode of the switch to act as a switch or as a curtain controller",
    )
}

/// `lightMode`, its description as herdsman writes it (quotes and indentation included).
pub fn light_mode() -> Expose {
    enumeration(
        "light_mode",
        access::STATE_SET,
        &["normal", "on", "off", "flash"],
        "'Sets the indicator mode of l1.
        Normal: Orange while off and white while on.
        On: Always white. Off: Always orange.
        Flash: Flashes white when triggered.
        Note: Orange light will turn off after light off delay, white light always stays on. Light mode updates on next state change.'",
    )
}

/// `inchingSwitch2`
pub fn inching_switch2() -> Expose {
    Expose::composite("inching", "inching", access::STATE_SET)
        .with_description("Inching configuration")
        .with_feature(
            Expose::on_off("state", access::STATE_SET).with_description(
                "Whenever the device is switched ON, switch it OFF automatically after the configured delay",
            ),
        )
        .with_feature(
            Expose::numeric("minutes", access::STATE_SET)
                .with_unit("m")
                .with_value_min(json!(0))
                .with_value_max(json!(1440))
                .with_description("Minutes component of the delay duration"),
        )
        .with_feature(
            Expose::numeric("seconds", access::STATE_SET)
                .with_unit("s")
                .with_value_min(json!(0))
                .with_value_max(json!(59))
                .with_description("Seconds component of the delay duration"),
        )
        .with_category("config")
}

/// `circuitBreakerFaults`
pub fn circuit_breaker_faults() -> Expose {
    let fault = Expose::enumeration("fault", access::STATE, strings(&CIRCUIT_BREAKER_FAULTS));
    Expose::list("faults", access::STATE, fault)
        .with_description("List of current faults")
        .with_category("diagnostic")
}

/// `energyReset`
pub fn energy_reset() -> Expose {
    config(
        "energy_reset",
        access::STATE_SET,
        &["RESET"],
        "Set the energy measurements to zero",
    )
}

/// `motorState`
pub fn motor_state() -> Expose {
    enumeration(
        "motor_state",
        access::STATE,
        &["opening", "closing", "stopped"],
        "Current motor movement status",
    )
    .with_category("diagnostic")
}
