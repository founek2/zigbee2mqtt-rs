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
    pub values: Option<Vec<Json>>,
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
        Self { value_on: Some(value_on), value_off: Some(value_off), ..Self::base("binary", name, access) }
    }

    pub fn enumeration(name: &str, access: i64, values: Vec<Json>) -> Self {
        Self { values: Some(values), ..Self::base("enum", name, access) }
    }

    pub fn text(name: &str, access: i64) -> Self {
        Self::base("text", name, access)
    }

    /// `new Switch().withState("state", true, description)`
    pub fn switch(description: &str) -> Self {
        let state = Self::binary("state", access::ALL, "ON".into(), "OFF".into())
            .with_description(description)
            .with_value_toggle("TOGGLE".into());
        Self { kind: "switch".into(), features: Some(vec![state]), ..Default::default() }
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
    use super::{Expose, access};
    use serde_json::json;

    pub fn switch() -> Expose {
        Expose::switch("On/off state of the switch")
    }
    pub fn power() -> Expose {
        Expose::numeric("power", access::STATE).with_unit("W").with_description("Instantaneous measured power")
    }
    pub fn energy() -> Expose {
        Expose::numeric("energy", access::STATE).with_unit("kWh").with_description("Sum of consumed energy")
    }
    pub fn voltage() -> Expose {
        Expose::numeric("voltage", access::STATE).with_unit("V").with_description("Measured electrical potential value")
    }
    pub fn current() -> Expose {
        Expose::numeric("current", access::STATE)
            .with_unit("A")
            .with_description("Instantaneous measured electrical current")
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
    pub fn state_action() -> Expose {
        Expose::binary("state_action", access::SET, json!(true), json!(false))
            .with_description("State actions will also be published as 'action' when true (default false).")
    }
}

/// `calibrateAndPrecisionRoundOptionsDefaultPrecision`
pub fn default_precision(name: &str) -> Option<u32> {
    Some(match name {
        "ac_frequency" | "temperature" | "humidity" | "power" | "current" | "current_phase_b" | "current_phase_c"
        | "current_neutral" | "voltage" | "voltage_phase_b" | "voltage_phase_c" | "power_phase_b"
        | "power_phase_c" | "energy" | "soil_moisture" => 2,
        "pressure" => 1,
        "pm25" | "device_temperature" | "co2" | "illuminance" | "voc" | "formaldehyd" | "co" => 0,
        _ => return None,
    })
}

/// `calibrateAndPrecisionRoundOptionsIsPercentual`
pub fn is_percentual(name: &str) -> bool {
    ["current", "energy", "voltage", "power", "illuminance"].iter().any(|p| name.starts_with(p))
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
