//! Expose model — a port of zigbee-herdsman-converters' `lib/exposes`.
//!
//! The serialized JSON (field names, order and omitted `undefined`s) matches what
//! zigbee2mqtt publishes in `bridge/devices`, which is what the frontend renders from.

use serde::Serialize;
use serde_json::Value as Json;

pub mod access {
    pub const STATE: i64 = 0b001;
    pub const SET: i64 = 0b010;
    pub const GET: i64 = 0b100;
    pub const STATE_SET: i64 = STATE | SET;
    pub const STATE_GET: i64 = STATE | GET;
    pub const ALL: i64 = STATE | SET | GET;
}

#[derive(Debug, Clone, Serialize, PartialEq, Default)]
pub struct Expose {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub access: Option<i64>,
    #[serde(rename = "type")]
    pub kind: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub endpoint: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub property: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub features: Option<Vec<Expose>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub category: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub homeassistant: Option<Json>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value_on: Option<Json>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value_off: Option<Json>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value_toggle: Option<Json>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unit: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value_max: Option<Json>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value_min: Option<Json>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value_step: Option<Json>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub presets: Option<Vec<Json>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub values: Option<Vec<Json>>,
    /// The item of a `list` (without a property)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub item_type: Option<Box<Expose>>,
}

/// `getLabelFromName`: snake_case -> "Sentence case".
pub fn label_from_name(name: &str) -> String {
    let label = name.replace('_', " ");
    let mut chars = label.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
        None => label,
    }
}

impl Expose {
    fn base(kind: &str, name: &str, access: i64) -> Self {
        Self {
            name: Some(name.into()),
            label: Some(label_from_name(name)),
            access: Some(access),
            kind: kind.into(),
            property: Some(name.into()),
            ..Default::default()
        }
    }

    pub fn numeric(name: &str, access: i64) -> Self {
        Self::base("numeric", name, access)
    }

    pub fn binary(name: &str, access: i64, value_on: Json, value_off: Json) -> Self {
        Self {
            value_on: Some(value_on),
            value_off: Some(value_off),
            ..Self::base("binary", name, access)
        }
    }

    pub fn enumeration(name: &str, access: i64, values: Vec<Json>) -> Self {
        Self {
            values: Some(values),
            ..Self::base("enum", name, access)
        }
    }

    pub fn text(name: &str, access: i64) -> Self {
        Self::base("text", name, access)
    }

    /// `new List(name, access, itemType)`: the item has no property of its own.
    pub fn list(name: &str, access: i64, item: Expose) -> Self {
        Self {
            item_type: Some(Box::new(Expose {
                property: None,
                ..item
            })),
            ..Self::base("list", name, access)
        }
    }

    /// `new Switch().withState("state", true, description)`
    pub fn switch(description: &str) -> Self {
        let state = Self::binary("state", access::ALL, "ON".into(), "OFF".into())
            .with_description(description)
            .with_value_toggle("TOGGLE".into());
        Self {
            kind: "switch".into(),
            features: Some(vec![state]),
            ..Default::default()
        }
    }

    /// `new Composite(name, property, access)`
    pub fn composite(name: &str, property: &str, access: i64) -> Self {
        Self {
            property: Some(property.into()),
            features: Some(vec![]),
            ..Self::base("composite", name, access)
        }
    }

    /// `new Light()`: a light with its `state` feature.
    pub fn light() -> Self {
        let state = Self::binary("state", access::ALL, "ON".into(), "OFF".into())
            .with_value_toggle("TOGGLE".into())
            .with_description("On/off state of this light");
        Self {
            kind: "light".into(),
            features: Some(vec![state]),
            ..Default::default()
        }
    }

    /// `addFeature` / `withFeature` (the feature inherits the endpoint).
    pub fn with_feature(mut self, feature: Expose) -> Self {
        let feature = match self.endpoint.clone() {
            Some(ep) => feature.with_endpoint(&ep),
            None => feature,
        };
        self.features.get_or_insert_with(Vec::new).push(feature);
        self
    }

    pub fn with_preset(mut self, name: &str, value: Json, description: &str) -> Self {
        self.presets
            .get_or_insert_with(Vec::new)
            .push(serde_json::json!({"name": name, "value": value, "description": description}));
        self
    }

    /// `Light.withBrightness()`
    pub fn with_brightness(self) -> Self {
        self.with_feature(
            Self::numeric("brightness", access::ALL)
                .with_value_min(0.into())
                .with_value_max(254.into())
                .with_description("Brightness of this light"),
        )
    }

    fn color_temp_feature(name: &str, range: [i64; 2], description: &str) -> Self {
        let mut f = Self::numeric(name, access::ALL)
            .with_unit("mired")
            .with_value_min(range[0].into())
            .with_value_max(range[1].into())
            .with_description(description);
        for (n, v, d) in [
            ("coolest", range[0], "Coolest temperature supported"),
            ("cool", 250, "Cool temperature (250 mireds / 4000 Kelvin)"),
            (
                "neutral",
                370,
                "Neutral temperature (370 mireds / 2700 Kelvin)",
            ),
            ("warm", 454, "Warm temperature (454 mireds / 2200 Kelvin)"),
            ("warmest", range[1], "Warmest temperature supported"),
        ] {
            if v >= range[0] && v <= range[1] {
                f = f.with_preset(n, v.into(), d);
            }
        }
        f
    }

    /// `Light.withColorTemp(range)`
    pub fn with_color_temp(self, range: [i64; 2]) -> Self {
        self.with_feature(Self::color_temp_feature(
            "color_temp",
            range,
            "Color temperature of this light",
        ))
    }

    /// `Light.withColorTempStartup(range)`
    pub fn with_color_temp_startup(self, range: [i64; 2]) -> Self {
        let f = Self::color_temp_feature(
            "color_temp_startup",
            range,
            "Color temperature after cold power on of this light",
        )
        .with_preset(
            "previous",
            65535.into(),
            "Restore previous color_temp on cold power on",
        );
        self.with_feature(f)
    }

    /// `Light.withColor(["xy" | "hs"])`
    pub fn with_color(mut self, modes: &[&str]) -> Self {
        for m in modes {
            self = match *m {
                "xy" => self.with_feature(
                    Self::composite("color_xy", "color", access::ALL)
                        .with_label("Color (X/Y)")
                        .with_feature(Self::numeric("x", access::ALL))
                        .with_feature(Self::numeric("y", access::ALL))
                        .with_description("Color of this light in the CIE 1931 color space (x/y)"),
                ),
                _ => self.with_feature(
                    Self::composite("color_hs", "color", access::ALL)
                        .with_label("Color (HS)")
                        .with_feature(Self::numeric("hue", access::ALL))
                        .with_feature(Self::numeric("saturation", access::ALL))
                        .with_description("Color of this light expressed as hue/saturation"),
                ),
            };
        }
        self
    }

    pub fn with_label(mut self, v: &str) -> Self {
        self.label = Some(v.into());
        self
    }
    pub fn with_description(mut self, v: &str) -> Self {
        self.description = Some(v.into());
        self
    }
    pub fn with_unit(mut self, v: &str) -> Self {
        self.unit = Some(v.into());
        self
    }
    pub fn with_value_min(mut self, v: Json) -> Self {
        self.value_min = Some(v);
        self
    }
    pub fn with_value_max(mut self, v: Json) -> Self {
        self.value_max = Some(v);
        self
    }
    pub fn with_value_step(mut self, v: Json) -> Self {
        self.value_step = Some(v);
        self
    }
    pub fn with_value_toggle(mut self, v: Json) -> Self {
        self.value_toggle = Some(v);
        self
    }
    pub fn with_category(mut self, v: &str) -> Self {
        self.category = Some(v.into());
        self
    }
    pub fn with_access(mut self, v: i64) -> Self {
        self.access = Some(v);
        self
    }
    pub fn with_property(mut self, v: &str) -> Self {
        self.property = Some(v.into());
        self
    }
    pub fn with_homeassistant(mut self, v: Json) -> Self {
        self.homeassistant = Some(v);
        self
    }
    pub fn with_endpoint(mut self, endpoint: &str) -> Self {
        self.endpoint = Some(endpoint.into());
        if let Some(p) = &self.property {
            self.property = Some(format!("{p}_{endpoint}"));
        }
        if let Some(features) = &mut self.features {
            for f in features.iter_mut() {
                if let Some(p) = &f.property {
                    f.property = Some(format!("{p}_{endpoint}"));
                    f.endpoint = Some(endpoint.into());
                }
            }
        }
        self
    }
}

/// Ports of the `presets` used by the supported devices (plus a few common ones).
pub mod presets {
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
        Expose::binary("power_outage_memory", access::ALL, json!(true), json!(false))
            .with_description("Enable/disable the power outage memory, this recovers the on/off mode after power failure")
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
        .with_description(
            "Triggers an effect on the light (e.g. make light blink for a few seconds)",
        )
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

    /// `options.no_occupancy_since_false()`
    pub fn no_occupancy_since_false() -> Expose {
        Expose::list(
            "no_occupancy_since",
            access::SET,
            Expose::numeric("time", access::STATE_SET),
        )
        .with_description("Sends a message after the last time no occupancy (occupancy: false) was detected. When setting this for example to [10, 60] a `{\"no_occupancy_since\": 10}` will be sent after 10 seconds and a `{\"no_occupancy_since\": 60}` after 60 seconds.")
    }

    pub fn state_action() -> Expose {
        Expose::binary("state_action", access::SET, json!(true), json!(false)).with_description(
            "State actions will also be published as 'action' when true (default false).",
        )
    }
}

/// `calibrateAndPrecisionRoundOptionsDefaultPrecision`
pub fn default_precision(name: &str) -> Option<u32> {
    Some(match name {
        "ac_frequency" | "temperature" | "humidity" | "power" | "current" | "current_phase_b"
        | "current_phase_c" | "current_neutral" | "voltage" | "voltage_phase_b"
        | "voltage_phase_c" | "power_phase_b" | "power_phase_c" | "energy" | "soil_moisture" => 2,
        "pressure" => 1,
        "pm25" | "device_temperature" | "co2" | "illuminance" | "voc" | "formaldehyd" | "co" => 0,
        _ => return None,
    })
}

/// `calibrateAndPrecisionRoundOptionsIsPercentual`
pub fn is_percentual(name: &str) -> bool {
    ["current", "energy", "voltage", "power", "illuminance"]
        .iter()
        .any(|p| name.starts_with(p))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn switch_serializes_like_herdsman() {
        assert_eq!(
            serde_json::to_value(presets::switch()).unwrap(),
            json!({
                "type": "switch",
                "features": [{
                    "name": "state", "label": "State", "access": 7, "type": "binary", "property": "state",
                    "description": "On/off state of the switch", "value_on": "ON", "value_off": "OFF", "value_toggle": "TOGGLE"
                }]
            })
        );
    }

    #[test]
    fn label() {
        assert_eq!(label_from_name("battery_low"), "Battery low");
    }
}
