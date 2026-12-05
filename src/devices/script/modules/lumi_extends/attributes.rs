//! The preset arguments of the `lumi::*` attribute extends.

use serde_json::{Value as Json, json};

use crate::devices::PayloadExt;
use crate::devices::vendors::lumi::MANUFACTURER_CODE;

/// A manuSpecificLumi attribute setting with the Lumi manufacturer code.
fn setting(name: &str, id: u16, data_type: u8, description: &str) -> Json {
    json!({
        "name": name,
        "cluster": "manuSpecificLumi",
        "attribute": {"id": id, "type": data_type},
        "description": description,
        "access": 7,
        "entity_category": "config",
        "manufacturer_code": MANUFACTURER_CODE,
    })
}

fn with(mut base: Json, extra: Json) -> Json {
    if let (Some(b), Some(e)) = (base.as_object_mut(), extra.as_object()) {
        b.extend(e.clone());
    }
    base
}

/// `(script name, attribute extend kind, preset arguments)`; lookups are `[name, value]` pairs
/// because Rhai maps are sorted and the order makes the enum values.
pub(super) fn presets() -> Vec<(&'static str, &'static str, Json)> {
    let on_off = |on: Json, off: Json| json!({"value_on": on, "value_off": off});
    vec![
        (
            "power_outage_memory",
            "binary",
            with(
                setting(
                    "power_outage_memory",
                    0x0201,
                    0x10,
                    "Controls the behavior when the device is powered on after power loss",
                ),
                on_off(json!([true, 1]), json!([false, 0])),
            ),
        ),
        (
            "power_on_behavior",
            "enum_lookup",
            with(
                setting(
                    "power_on_behavior",
                    0x0517,
                    0x20,
                    "Controls the behavior when the device is powered on after power loss",
                ),
                json!({"lookup": [["on", 0], ["previous", 1], ["off", 2], ["inverted", 3]]}),
            ),
        ),
        (
            "operation_mode",
            "enum_lookup",
            with(
                setting("operation_mode", 0x0200, 0x20, "Decoupled mode for relay"),
                json!({"lookup": [["decoupled", 0], ["control_relay", 1]]}),
            ),
        ),
        (
            "lock_relay",
            "binary",
            with(
                setting(
                    "lock_relay",
                    0x0285,
                    0x20,
                    "Locks relay and prevents it from operating",
                ),
                on_off(json!([true, 1]), json!([false, 0])),
            ),
        ),
        (
            "flip_indicator_light",
            "binary",
            with(
                setting(
                    "flip_indicator_light",
                    0x00f0,
                    0x20,
                    "After turn on, the indicator light turns on while switch is off, and vice versa",
                ),
                on_off(json!(["ON", 1]), json!(["OFF", 0])),
            ),
        ),
        (
            "led_disabled_night",
            "binary",
            with(
                setting(
                    "led_disabled_night",
                    0x0203,
                    0x10,
                    "Enables/disables LED indicator at night",
                ),
                on_off(json!([true, 1]), json!([false, 0])),
            ),
        ),
        (
            "switch_mode",
            "enum_lookup",
            with(
                setting(
                    "mode_switch",
                    0x0004,
                    0x21,
                    "Anti flicker mode can be used to solve blinking issues of some lights. Quick mode makes the device respond faster.",
                ),
                json!({"lookup": [["quick_mode", 1], ["anti_flicker_mode", 4]]}),
            ),
        ),
        (
            "led_indicator",
            "binary",
            with(
                setting("led_indicator", 0x0203, 0x10, "LED indicator"),
                on_off(json!(["ON", 1]), json!(["OFF", 0])),
            ),
        ),
        (
            "child_lock",
            "binary",
            with(
                setting("child_lock", 0x0285, 0x20, "Disables the physical button"),
                on_off(json!(["LOCK", 1]), json!(["UNLOCK", 0])),
            ),
        ),
        (
            "multi_click",
            "binary",
            with(
                setting(
                    "multi_click",
                    0x0286,
                    0x20,
                    "Enable multi-click mode for the switch, otherwise single click",
                ),
                on_off(json!([true, 2]), json!([false, 1])),
            ),
        ),
        (
            "button_lock",
            "binary",
            with(
                setting(
                    "button_lock",
                    0x0200,
                    0x20,
                    "Disables the physical switch button",
                ),
                on_off(json!(["ON", 0]), json!(["OFF", 1])),
            ),
        ),
        (
            "overload_protection",
            "numeric",
            with(
                setting(
                    "overload_protection",
                    0x020b,
                    0x39,
                    "Maximum allowed load, turns off if exceeded",
                ),
                json!({"value_min": 100, "value_max": 3840, "unit": "W"}),
            ),
        ),
        (
            "switch_type",
            "enum_lookup",
            with(
                setting("switch_type", 0x000a, 0x20, "External switch type"),
                json!({"lookup": [["toggle", 1], ["momentary", 2], ["none", 3]]}),
            ),
        ),
        (
            "click_mode",
            "enum_lookup",
            with(
                setting(
                    "click_mode",
                    0x0125,
                    0x20,
                    "Click mode for wireless button. fast: only supports single click but allows faster response time.multi: supports multiple types of clicks but is slower, because it awaits multiple clicks.",
                ),
                json!({"lookup": [["fast", 1], ["multi", 2]]}),
            ),
        ),
        (
            "power",
            "numeric",
            json!({
                "name": "power",
                "cluster": "genAnalogInput",
                "attribute": "presentValue",
                "reporting": {"min": "10_SECONDS", "max": "1_HOUR", "change": 5},
                "description": "Instantaneous measured power",
                "unit": "W",
                "access": 1,
                "entity_category": "diagnostic",
                "manufacturer_code": MANUFACTURER_CODE,
            }),
        ),
    ]
    .into_iter()
    .chain(light_presets())
    .chain(air_presets())
    .collect()
}

/// `lumiAirQuality`, `lumiVoc` and `lumiDisplayUnit` of the TVOC monitor (named attributes of
/// `lumi::manu_specific_cluster()`).
fn air_presets() -> Vec<(&'static str, &'static str, Json)> {
    vec![
        (
            "air_quality",
            "enum_lookup",
            json!({
                "name": "air_quality",
                "lookup": [["excellent", 1], ["good", 2], ["moderate", 3], ["poor", 4], ["unhealthy", 5], ["unknown", 0]],
                "cluster": "manuSpecificLumi",
                "attribute": "airQuality",
                "disable_default_response": true,
                "description": "Measured air quality",
                "access": 5,
            }),
        ),
        (
            "voc",
            "numeric",
            json!({
                "name": "voc",
                "cluster": "genAnalogInput",
                "attribute": "presentValue",
                "reporting": {"min": "10_SECONDS", "max": "1_HOUR", "change": 5},
                "description": "Measured VOC value",
                "unit": "ppb",
                "access": 5,
            }),
        ),
        (
            "display_unit",
            "enum_lookup",
            json!({
                "name": "display_unit",
                "lookup": [["mgm3_celsius", 0x00], ["ppb_celsius", 0x01], ["mgm3_fahrenheit", 0x10], ["ppb_fahrenheit", 0x11]],
                "cluster": "manuSpecificLumi",
                "attribute": "displayUnit",
                "disable_default_response": true,
                "description": "Units to show on the display",
                "entity_category": "config",
            }),
        ),
    ]
}

/// A genLevelCtrl transition time in 1/10 s (`lumiOffOnDuration` / `lumiOnOffDuration`).
fn duration(name: &str, id: u16, description: &str) -> Json {
    json!({
        "name": name,
        "cluster": "genLevelCtrl",
        "attribute": {"id": id, "type": 0x21},
        "description": description,
        "unit": "s",
        "value_min": 0,
        "value_max": 10,
        "value_step": 0.5,
        "scale": 10,
        "access": 7,
        "entity_category": "config",
    })
}

/// The light tuning numerics of `lumiModernExtend` (`lumiDimmingRangeMin`, ...).
fn light_presets() -> Vec<(&'static str, &'static str, Json)> {
    let range = |min: i64, max: i64, step: f64| json!({"value_min": min, "value_max": max, "value_step": step});
    let percent = |min: i64, max: i64| with(range(min, max, 1.0), json!({"unit": "%"}));
    vec![
        (
            "dimming_range_min",
            "numeric",
            with(
                setting(
                    "dimming_range_minimum",
                    0x0515,
                    0x20,
                    "Minimum allowed dimming value",
                ),
                percent(1, 99),
            ),
        ),
        (
            "dimming_range_max",
            "numeric",
            with(
                setting(
                    "dimming_range_maximum",
                    0x0516,
                    0x20,
                    "Maximum allowed dimming value",
                ),
                percent(2, 100),
            ),
        ),
        (
            "off_on_duration",
            "numeric",
            duration(
                "off_on_duration",
                0x0012,
                "Duration for light to gradually brighten when turning on",
            ),
        ),
        (
            "on_off_duration",
            "numeric",
            duration(
                "on_off_duration",
                0x0013,
                "Duration for light to gradually dim when turning off",
            ),
        ),
        (
            "transition_curve_curvature",
            "numeric",
            with(
                setting(
                    "transition_curve_curvature",
                    0x0528,
                    0x39,
                    "Transition curve shape: 0.2-1 (fast to slow), 1 (uniform), 1-6 (slow to fast)",
                ),
                json!({"value_min": 0.2, "value_max": 6, "value_step": 0.01}),
            ),
        ),
        (
            "transition_initial_brightness",
            "numeric",
            with(
                setting(
                    "transition_initial_brightness",
                    0x052c,
                    0x20,
                    "Starting brightness level when light turns on before transition",
                ),
                percent(0, 50),
            ),
        ),
        // `lumiRGBEffect(lookup)`: the script gives the lookup
        (
            "rgb_effect",
            "enum_lookup",
            rgb_effect_setting("effect", 0x051f, 0x23, "RGB dynamic effect type"),
        ),
        (
            "rgb_effect_speed",
            "numeric",
            with(
                rgb_effect_setting(
                    "effect_speed",
                    0x0520,
                    0x20,
                    "RGB dynamic effect speed (0-100%, 0 when no effect is active)",
                ),
                percent(0, 100),
            ),
        ),
    ]
}

/// An RGB effect setting: no entity category, writes without a default response.
fn rgb_effect_setting(name: &str, id: u16, data_type: u8, description: &str) -> Json {
    let mut s = setting(name, id, data_type, description);
    if let Some(o) = s.as_object_mut() {
        o.remove("entity_category");
        o.set("disable_default_response", true);
    }
    s
}
