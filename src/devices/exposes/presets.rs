//! herdsman-converters `exposes.presets` (`e.*`).

use super::{Expose, Json, access};
use serde_json::json;

pub fn switch() -> Expose {
    Expose::switch("On/off state of the switch")
}
pub fn power() -> Expose {
    Expose::numeric("power", access::STATE)
        .with_unit("W")
        .with_description("Instantaneous measured power")
}
pub fn energy() -> Expose {
    Expose::numeric("energy", access::STATE)
        .with_unit("kWh")
        .with_description("Sum of consumed energy")
}
pub fn voltage() -> Expose {
    Expose::numeric("voltage", access::STATE)
        .with_unit("V")
        .with_description("Measured electrical potential value")
}
pub fn current() -> Expose {
    Expose::numeric("current", access::STATE)
        .with_unit("A")
        .with_description("Instantaneous measured electrical current")
}
pub fn ac_frequency() -> Expose {
    Expose::numeric("ac_frequency", access::STATE)
        .with_label("AC frequency")
        .with_unit("Hz")
        .with_description("Measured electrical AC frequency")
}
pub fn produced_energy() -> Expose {
    Expose::numeric("produced_energy", access::STATE)
        .with_unit("kWh")
        .with_description("Sum of produced energy")
}
pub fn device_temperature() -> Expose {
    Expose::numeric("device_temperature", access::STATE)
        .with_unit("°C")
        .with_description("Temperature of the device")
        .with_category("diagnostic")
}
pub fn power_outage_memory() -> Expose {
    Expose::binary(
        "power_outage_memory",
        access::ALL,
        json!(true),
        json!(false),
    )
    .with_description(
        "Enable/disable the power outage memory, this recovers the on/off mode after power failure",
    )
    .with_category("config")
}
pub fn consumer_connected() -> Expose {
    Expose::binary("consumer_connected", access::STATE, json!(true), json!(false))
        .with_description("Indicates whether a plug is physically attached. Device does not have to pull power or even be connected electrically (state of this binary switch can be ON even if main power switch is OFF)")
        .with_category("diagnostic")
}
pub fn led_disabled_night() -> Expose {
    Expose::binary("led_disabled_night", access::ALL, json!(true), json!(false))
        .with_label("LED disabled night")
        .with_description("Enable/disable the LED at night")
        .with_category("config")
}
pub fn overload_protection(min: i64, max: i64) -> Expose {
    Expose::numeric("overload_protection", access::ALL)
        .with_unit("W")
        .with_value_min(json!(min))
        .with_value_max(json!(max))
        .with_description("Maximum allowed load, turns off if exceeded")
        .with_category("config")
}
pub fn auto_off(off_time: i64) -> Expose {
    Expose::binary("auto_off", access::ALL, json!(true), json!(false))
        .with_label("Auto OFF")
        .with_description(&format!(
            "Turn the device automatically off when attached device consumes less than 2W for {off_time} minutes"
        ))
        .with_category("config")
}
pub fn button_lock() -> Expose {
    Expose::binary("button_lock", access::ALL, json!("ON"), json!("OFF"))
        .with_description("Disables the physical switch button")
        .with_category("config")
}
pub fn battery() -> Expose {
    Expose::numeric("battery", access::STATE)
        .with_unit("%")
        .with_description("Remaining battery in %, can take up to 24 hours before reported")
        .with_value_min(json!(0))
        .with_value_max(json!(100))
        .with_category("diagnostic")
}
pub fn battery_low() -> Expose {
    Expose::binary("battery_low", access::STATE, json!(true), json!(false))
        .with_description("Indicates if the battery of this device is almost empty")
        .with_category("diagnostic")
}
pub fn battery_voltage() -> Expose {
    Expose::numeric("voltage", access::STATE)
        .with_unit("mV")
        .with_description("Voltage of the battery in millivolts")
        .with_category("diagnostic")
}
pub fn contact() -> Expose {
    Expose::binary("contact", access::STATE, json!(false), json!(true))
        .with_description("Indicates if the contact is closed (= true) or open (= false)")
        .with_homeassistant(json!({ "name": null }))
}
pub fn tamper() -> Expose {
    Expose::binary("tamper", access::STATE, json!(true), json!(false))
        .with_description("Indicates whether the device is tampered")
}
/// Added by zigbee2mqtt itself to every device.
pub fn linkquality() -> Expose {
    Expose::numeric("linkquality", access::STATE)
        .with_unit("lqi")
        .with_description("Link quality (signal strength)")
        .with_value_min(json!(0))
        .with_value_max(json!(255))
        .with_category("diagnostic")
}

// --- options -----------------------------------------------------------------------

pub fn calibration(name: &str, kind: &str) -> Expose {
    Expose::numeric(&format!("{name}_calibration"), access::SET).with_description(&format!(
        "Calibrates the {name} value ({kind} offset), takes into effect on next report of device."
    ))
}
pub fn precision(name: &str) -> Expose {
    Expose::numeric(&format!("{name}_precision"), access::SET)
        .with_value_min(json!(0))
        .with_value_max(json!(3))
        .with_description(&format!("Number of digits after decimal point for {name}, takes into effect on next report of device. This option can only decrease the precision, not increase it."))
}
pub fn measurement_poll_interval() -> Expose {
    Expose::numeric("measurement_poll_interval", access::SET)
        .with_value_min(json!(-1))
        .with_description("This device does not support reporting electric measurements so it is polled instead. The default poll interval is 60 seconds, set to -1 to disable.")
}
pub fn temperature() -> Expose {
    Expose::numeric("temperature", access::STATE)
        .with_unit("°C")
        .with_description("Measured temperature value")
}
pub fn humidity() -> Expose {
    Expose::numeric("humidity", access::STATE)
        .with_unit("%")
        .with_description("Measured relative humidity")
}
pub fn effect() -> Expose {
    Expose::enumeration(
        "effect",
        access::SET,
        [
            "blink",
            "breathe",
            "okay",
            "channel_change",
            "finish_effect",
            "stop_effect",
        ]
        .map(|v| json!(v))
        .to_vec(),
    )
    .with_description("Triggers an effect on the light (e.g. make light blink for a few seconds)")
}
pub fn power_on_behavior(values: &[&str]) -> Expose {
    Expose::enumeration(
        "power_on_behavior",
        access::ALL,
        values.iter().map(|v| json!(v)).collect(),
    )
    .with_label("Power-on behavior")
    .with_description("Controls the behavior when the device is powered on after power loss")
    .with_category("config")
}
pub fn power_outage_count(resets_when_pairing: bool) -> Expose {
    let suffix = if resets_when_pairing {
        " (since last pairing)"
    } else {
        ""
    };
    Expose::numeric("power_outage_count", access::STATE)
        .with_description(&format!("Number of power outages{suffix}"))
        .with_category("diagnostic")
}
pub fn trigger_count(since_scheduled_report: bool) -> Expose {
    let suffix = if since_scheduled_report {
        " (since last scheduled report)"
    } else {
        ""
    };
    Expose::numeric("trigger_count", access::STATE)
        .with_description(&format!(
            "Indicates how many times the sensor was triggered{suffix}"
        ))
        .with_category("diagnostic")
}
/// option `transition`
pub fn transition() -> Expose {
    Expose::numeric("transition", access::SET)
        .with_value_min(json!(0))
        .with_value_step(json!(0.1))
        .with_description("Controls the transition time (in seconds) of on/off, brightness, color temperature (if applicable) and color (if applicable) changes. Defaults to `0` (no transition).")
}
/// option `color_sync`
pub fn color_sync() -> Expose {
    Expose::binary("color_sync", access::SET, json!(true), json!(false)).with_description("When enabled colors will be synced, e.g. if the light supports both color x/y and color temperature a conversion from color x/y to color temperature will be done when setting the x/y color (default true).")
}
/// `e.action(values)`
pub fn action(values: Vec<Json>) -> Expose {
    Expose::enumeration("action", access::STATE, values)
        .with_description("Triggered action (e.g. a button click)")
        .with_category("diagnostic")
}

/// `exposes.options.simulated_brightness()`
pub fn simulated_brightness() -> Expose {
    Expose::composite("simulated_brightness", "simulated_brightness", access::SET)
        .with_description("Simulate a brightness value. If this device provides a brightness_move_up or brightness_move_down action it is possible to specify the update interval and delta. The action_brightness_delta indicates the delta for each interval.")
        .with_feature(
            Expose::numeric("delta", access::SET)
                .with_value_min(json!(0))
                .with_description("Delta per interval, 20 by default"),
        )
        .with_feature(
            Expose::numeric("interval", access::SET)
                .with_value_min(json!(0))
                .with_unit("ms")
                .with_description("Interval duration"),
        )
}

pub fn occupancy() -> Expose {
    Expose::binary("occupancy", access::STATE, json!(true), json!(false))
        .with_description("Indicates whether the device detected occupancy")
}

/// `e.switch_type()`
pub fn switch_type() -> Expose {
    Expose::enumeration(
        "switch_type",
        access::ALL,
        vec![json!("toggle"), json!("momentary")],
    )
    .with_description("Wall switch type")
}

/// `e.angle(name)`
pub fn angle(name: &str) -> Expose {
    Expose::numeric(name, access::STATE)
        .with_value_min(json!(-360))
        .with_value_max(json!(360))
        .with_unit("°")
}

/// `e.cube_side(name)`
pub fn cube_side(name: &str) -> Expose {
    Expose::numeric(name, access::STATE)
        .with_description("Side of the cube")
        .with_value_min(json!(0))
        .with_value_max(json!(6))
        .with_value_step(json!(1))
}

/// `e.illuminance()`
pub fn illuminance() -> Expose {
    Expose::numeric("illuminance", access::STATE)
        .with_description("Measured illuminance")
        .with_unit("lx")
}

/// `e.pressure()`
pub fn pressure() -> Expose {
    Expose::numeric("pressure", access::STATE)
        .with_unit("hPa")
        .with_description("The measured atmospheric pressure")
}

/// `e.detection_interval()`
pub fn detection_interval() -> Expose {
    Expose::numeric("detection_interval", access::ALL)
        .with_value_min(json!(2))
        .with_value_max(json!(65535))
        .with_unit("s")
        .with_description("Time interval between action detection.")
        .with_category("config")
}

/// `e.trigger_indicator()`
pub fn trigger_indicator() -> Expose {
    Expose::binary("trigger_indicator", access::ALL, json!(true), json!(false))
        .with_description("Enables trigger indication")
        .with_category("config")
}

/// `e.motion_sensitivity_select(names)`
pub fn motion_sensitivity_select(names: Vec<Json>) -> Expose {
    Expose::enumeration("motion_sensitivity", access::ALL, names)
        .with_description("Select motion sensitivity to use")
        .with_category("config")
}

/// `options.no_occupancy_since_false()`
pub fn no_occupancy_since_false() -> Expose {
    Expose::list(
        "no_occupancy_since",
        access::SET,
        Expose::numeric("time", access::STATE_SET),
    )
    .with_description("Sends a message after the last time no occupancy (occupancy: false) was detected. When setting this for example to [10, 60] a `{\"no_occupancy_since\": 10}` will be sent after 10 seconds and a `{\"no_occupancy_since\": 60}` after 60 seconds.")
}

/// `options.no_occupancy_since_true()`
pub fn no_occupancy_since_true() -> Expose {
    Expose::list(
        "no_occupancy_since",
        access::SET,
        Expose::numeric("time", access::STATE_SET),
    )
    .with_description("Sends a message the last time occupancy (occupancy: true) was detected. When setting this for example to [10, 60] a `{\"no_occupancy_since\": 10}` will be sent after 10 seconds and a `{\"no_occupancy_since\": 60}` after 60 seconds.")
}

/// `options.occupancy_timeout()`
pub fn occupancy_timeout() -> Expose {
    Expose::numeric("occupancy_timeout", access::SET)
        .with_value_min(json!(0))
        .with_description(
            "Time in seconds after which occupancy is cleared after detecting it (default 90 seconds).",
        )
}

/// `presets.light_color_options()`
pub fn light_color_options() -> Expose {
    Expose::composite("color_options", "color_options", access::ALL)
        .with_description("Advanced color behavior")
        .with_feature(
            Expose::binary("execute_if_off", access::SET, json!(true), json!(false))
                .with_description(
                    "Controls whether color and color temperature can be set while light is off",
                ),
        )
        .with_category("config")
}

/// `options.vibration_timeout()`
pub fn vibration_timeout() -> Expose {
    Expose::numeric("vibration_timeout", access::SET)
        .with_value_min(json!(0))
        .with_description(
            "Time in seconds after which vibration is cleared after detecting it (default 90 seconds).",
        )
}

/// `options.occupancy_timeout_2()`
pub fn occupancy_timeout_2() -> Expose {
    Expose::numeric("occupancy_timeout", access::SET)
        .with_value_min(json!(0))
        .with_value_step(json!(0.1))
        .with_unit("s")
        .with_description("Time in seconds after which occupancy is cleared after detecting it (default is \"detection_interval\" + 2 seconds). The value must be equal to or greater than \"detection_interval\", and it can also be a fraction.")
}

pub fn state_action() -> Expose {
    Expose::binary("state_action", access::SET, json!(true), json!(false)).with_description(
        "State actions will also be published as 'action' when true (default false).",
    )
}

fn alarm(name: &str, description: &str) -> Expose {
    Expose::binary(name, access::STATE, json!(true), json!(false)).with_description(description)
}
pub fn carbon_monoxide() -> Expose {
    alarm(
        "carbon_monoxide",
        "Indicates if CO (carbon monoxide) is detected",
    )
}
pub fn water() -> Expose {
    alarm("water", "Indicates whether the device detects water")
}
pub fn water_leak() -> Expose {
    alarm(
        "water_leak",
        "Indicates whether the device detected a water leak",
    )
}
pub fn gas() -> Expose {
    alarm("gas", "Indicates whether the device detected gas")
}
pub fn smoke() -> Expose {
    alarm("smoke", "Indicates whether the device detected smoke")
}
pub fn child_lock() -> Expose {
    Expose::binary(
        "child_lock",
        access::STATE_SET,
        json!("LOCK"),
        json!("UNLOCK"),
    )
    .with_description("Enables/disables physical input on the device")
}
pub fn co2() -> Expose {
    Expose::numeric("co2", access::STATE)
        .with_label("CO2")
        .with_unit("ppm")
        .with_description("The measured CO2 (carbon dioxide) value")
}
pub fn power_factor() -> Expose {
    Expose::numeric("power_factor", access::STATE)
        .with_description("Instantaneous measured power factor")
}
pub fn energy_produced() -> Expose {
    Expose::numeric("energy_produced", access::STATE)
        .with_unit("kWh")
        .with_description("Sum of produced energy")
}

/// `options.invert_cover()`
pub fn invert_cover() -> Expose {
    Expose::binary("invert_cover", access::SET, json!(true), json!(false)).with_description(
        "Inverts the reported cover position and the state derived from it, false: open=100,close=0, true: open=0,close=100 (default false).",
    )
}

/// `options.cover_position_tilt_disable_report()`
pub fn cover_position_tilt_disable_report() -> Expose {
    Expose::binary(
        "cover_position_tilt_disable_report",
        access::SET,
        json!(true),
        json!(false),
    )
    .with_description(
        "Do not publish set cover target position as a normal 'position' value (default false).",
    )
}

/// `presets.cover_mode()`
pub fn cover_mode() -> Expose {
    let flag = |name: &str, description: &str| {
        Expose::binary(name, access::ALL, json!(true), json!(false)).with_description(description)
    };
    Expose::composite("cover_mode", "cover_mode", access::ALL)
        .with_feature(flag("reversed", "Reversal of the motor rotating direction"))
        .with_feature(flag("calibration", "Set the cover calibration mode"))
        .with_feature(flag(
            "maintenance",
            "Set the cover maintenance mode, enabling will disable the cover motor",
        ))
        .with_feature(flag("led", "Set the LED"))
}

/// A `Switch` with `withState(property, toggle, description, STATE_SET)` and a label.
fn switch_with_state(label: &str, property: &str, toggle: bool, description: &str) -> Expose {
    let mut state = Expose::binary("state", access::STATE_SET, json!("ON"), json!("OFF"))
        .with_property(property)
        .with_description(description);
    if toggle {
        state = state.with_value_toggle(json!("TOGGLE"));
    }
    Expose {
        kind: "switch".into(),
        features: Some(vec![state]),
        ..Default::default()
    }
    .with_label(label)
}

/// `presets.away_mode()`
pub fn away_mode() -> Expose {
    switch_with_state("Away mode", "away_mode", false, "Enable/disable away mode")
}

/// `presets.window_detection()`
pub fn window_detection() -> Expose {
    switch_with_state(
        "Window detection",
        "window_detection",
        true,
        "Enables/disables window detection on the device",
    )
}
