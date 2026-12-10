//! Expose model — a port of zigbee-herdsman-converters' `lib/exposes`.
//!
//! The serialized JSON (field names, order and omitted `undefined`s) matches what
//! zigbee2mqtt publishes in `bridge/devices`, which is what the frontend renders from.

use protocol::types::OnOff;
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
    #[serde(skip_serializing_if = "Option::is_none")]
    pub length_min: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub length_max: Option<i64>,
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

    /// A binary with the values `"ON"` / `"OFF"`.
    pub fn on_off(name: &str, access: i64) -> Self {
        Self::binary(name, access, OnOff::On.into(), OnOff::Off.into())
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

    /// `List.withLengthMin(n)` / `withLengthMax(n)`
    pub fn with_length(mut self, min: i64, max: i64) -> Self {
        self.length_min = Some(min);
        self.length_max = Some(max);
        self
    }

    /// `new Switch().withState("state", true, description)`
    pub fn switch(description: &str) -> Self {
        Self {
            kind: "switch".into(),
            features: Some(vec![]),
            ..Default::default()
        }
        .with_state("state", true, description, access::ALL)
    }

    /// `Switch.withState(property, toggle, description, access)`: a `state` feature (ON / OFF)
    /// published as `property`.
    #[must_use]
    pub fn with_state(self, property: &str, toggle: bool, description: &str, access: i64) -> Self {
        let mut state = Self::binary("state", access, "ON".into(), "OFF".into())
            .with_property(property)
            .with_description(description);
        if toggle {
            state = state.with_value_toggle("TOGGLE".into());
        }
        self.with_feature(state)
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

    /// herdsman `Cover`: a state (OPEN / CLOSE / STOP) feature.
    pub fn cover() -> Self {
        let state = Self::enumeration(
            "state",
            access::STATE_SET,
            vec!["OPEN".into(), "CLOSE".into(), "STOP".into()],
        );
        Self {
            kind: "cover".into(),
            features: Some(vec![state]),
            ..Default::default()
        }
    }

    /// herdsman `Fan`: no features until `with_fan_state` / `with_fan_modes` / `with_fan_speed`.
    pub fn fan() -> Self {
        Self {
            kind: "fan".into(),
            features: Some(vec![]),
            ..Default::default()
        }
    }

    /// `Fan.withState(name, access)`: the ON / OFF `state` feature, published as `property`
    /// (`fan_state` for the older fans).
    #[must_use]
    pub fn with_fan_state(self, property: &str, access: i64) -> Self {
        self.with_feature(
            Self::on_off("state", access)
                .with_description("On/off state of this fan")
                .with_property(property),
        )
    }

    fn has_feature(&self, name: &str) -> bool {
        self.features
            .iter()
            .flatten()
            .any(|f| f.name.as_deref() == Some(name))
    }

    /// `Fan.withModes(modes, access)`: the `mode` feature (`fan_mode`); a fan has either modes or
    /// a speed (herdsman's assertion).
    pub fn with_fan_modes(self, modes: Vec<Json>, access: i64) -> Result<Self, String> {
        if self.has_feature("speed") {
            return Err("Fan can only be either mode or speed-controlled, not both".into());
        }
        Ok(self.with_feature(
            Self::enumeration("mode", access, modes)
                .with_property("fan_mode")
                .with_description("Mode of this fan"),
        ))
    }

    /// `Fan.withSpeed(min, max, access)`: the `speed` feature (herdsman's defaults 1..254).
    pub fn with_fan_speed(self, min: Json, max: Json, access: i64) -> Result<Self, String> {
        if self.has_feature("mode") {
            return Err("Fan can only be either mode or speed-controlled, not both".into());
        }
        Ok(self.with_feature(
            Self::numeric("speed", access)
                .with_value_min(min)
                .with_value_max(max)
                .with_description("Speed of this fan"),
        ))
    }

    /// `Cover.withPosition()` / `withTilt()` (`which`: "position" / "tilt")
    pub fn with_cover_feature(self, which: &str) -> Self {
        let description = if which == "tilt" {
            "Tilt of this cover"
        } else {
            "Position of this cover"
        };
        self.with_feature(
            Self::numeric(which, access::ALL)
                .with_value_min(0.into())
                .with_value_max(100.into())
                .with_description(description)
                .with_unit("%"),
        )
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

    /// `removeFeature(name)`: drops the feature with that name (an error when there is none).
    pub fn remove_feature(mut self, name: &str) -> Result<Self, String> {
        let features = self.features.as_mut().ok_or("Does not have any features")?;
        let index = features
            .iter()
            .position(|f| f.name.as_deref() == Some(name))
            .ok_or_else(|| format!("Does not have feature '{name}'"))?;
        features.remove(index);
        Ok(self)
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

    /// `Light.withMinBrightness()` / `withMaxBrightness()` (`which`: "min" / "max")
    pub fn with_brightness_limit(self, which: &str) -> Self {
        let (name, description) = if which == "max" {
            ("max_brightness", "Maximum light brightness")
        } else {
            ("min_brightness", "Minimum light brightness")
        };
        self.with_feature(
            Self::numeric(name, access::ALL)
                .with_value_min(1.into())
                .with_value_max(255.into())
                .with_description(description),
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
    /// herdsman `setAccess(feature, access)`: the access of a feature of a composite / switch.
    pub fn set_access(mut self, feature: &str, access: i64) -> Self {
        for f in self.features.iter_mut().flatten() {
            if f.name.as_deref() == Some(feature) {
                f.access = Some(access);
            }
        }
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
pub mod climate;
pub(crate) mod level_config;
pub use level_config::ALL_LEVEL_CONFIG;
pub mod presets;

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
