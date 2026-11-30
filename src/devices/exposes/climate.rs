//! herdsman `Climate` exposes (`e.climate().withSetpoint(..)...`).

use serde_json::{Value as Json, json};

use super::Expose;

fn values(modes: &[String]) -> Vec<Json> {
    modes.iter().map(|m| json!(m)).collect()
}

impl Expose {
    /// `e.climate()`
    pub fn climate() -> Self {
        Self {
            kind: "climate".into(),
            features: Some(vec![]),
            ..Default::default()
        }
    }

    /// `withSetpoint(property, min, max, step, access)`
    pub fn with_setpoint(self, property: &str, min: f64, max: f64, step: f64, a: i64) -> Self {
        self.with_feature(
            Self::numeric(property, a)
                .with_value_min(json_number(min))
                .with_value_max(json_number(max))
                .with_value_step(json_number(step))
                .with_unit("°C")
                .with_description("Temperature setpoint"),
        )
    }

    /// `withLocalTemperature(access, description)`
    pub fn with_local_temperature(self, a: i64, description: &str) -> Self {
        self.with_feature(
            Self::numeric("local_temperature", a)
                .with_unit("°C")
                .with_description(description),
        )
    }

    /// `withLocalTemperatureCalibration(min, max, step, access)`
    pub fn with_local_temperature_calibration(self, min: f64, max: f64, step: f64, a: i64) -> Self {
        self.with_feature(
            Self::numeric("local_temperature_calibration", a)
                .with_value_min(json_number(min))
                .with_value_max(json_number(max))
                .with_value_step(json_number(step))
                .with_unit("°C")
                .with_description("Offset to add/subtract to the local temperature"),
        )
    }

    /// An enum feature of the climate (`withSystemMode`, `withRunningState`, `withPreset`, ...).
    pub fn with_climate_enum(
        self,
        name: &str,
        modes: &[String],
        a: i64,
        description: &str,
    ) -> Self {
        let mut f = Self::enumeration(name, a, values(modes)).with_description(description);
        if name == "ac_louver_position" {
            f = f.with_label("AC louver position");
        }
        self.with_feature(f)
    }

    /// `withPiHeatingDemand(access)` / `withPiCoolingDemand(access)` (`which`: heating / cooling)
    pub fn with_pi_demand(self, which: &str, a: i64) -> Self {
        let (label, demand) = if which == "cooling" {
            ("PI cooling demand", "demanded cooling")
        } else {
            ("PI heating demand", "demanded heat")
        };
        self.with_feature(
            Self::numeric(&format!("pi_{which}_demand"), a)
                .with_label(label)
                .with_value_min(0.into())
                .with_value_max(100.into())
                .with_unit("%")
                .with_description(&format!(
                    "Position of the valve (= {demand}) where 0% is fully closed and 100% is fully open"
                )),
        )
    }

    /// `withSetpointChangeSource(access)`
    pub fn with_setpoint_change_source(self, a: i64) -> Self {
        let sources = ["manual", "schedule", "externally"].map(String::from);
        self.with_climate_enum(
            "setpoint_change_source",
            &sources,
            a,
            "Source of the current setpoint change",
        )
    }
}

/// A number as herdsman publishes it (integral values without a fraction).
fn json_number(v: f64) -> Json {
    crate::devices::number_json(v)
}
