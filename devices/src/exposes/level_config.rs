//! herdsman `Light.withLevelConfig(features)`: the `level_config` composite of a light.

use serde_json::json;

use super::{Expose, access};

/// `withLevelConfig()` without features: all of them.
pub const ALL_LEVEL_CONFIG: [&str; 6] = [
    "on_off_transition_time",
    "on_transition_time",
    "off_transition_time",
    "execute_if_off",
    "on_level",
    "current_level_startup",
];

impl Expose {
    /// `Light.withLevelConfig(features)`: the features in herdsman's fixed order.
    pub fn with_level_config(self, features: &[String]) -> Self {
        let has = |f: &str| features.iter().any(|x| x == f);
        let numeric = |name: &str| Self::numeric(name, access::ALL);
        let mut c = Self::composite("level_config", "level_config", access::ALL);
        if has("on_off_transition_time") {
            c = c.with_feature(
                numeric("on_off_transition_time")
                    .with_label("ON/OFF transition time")
                    .with_description("Seconds taken to move to or from the target level when On or Off commands are received by an On/Off cluster"),
            );
        }
        if has("on_transition_time") {
            c = c.with_feature(
                numeric("on_transition_time")
                    .with_label("ON transition time")
                    .with_preset("disabled", json!("disabled"), "Use on_off_transition_time value")
                    .with_description("Seconds taken to move the current level from the minimum level to the maximum level when an On command is received"),
            );
        }
        if has("off_transition_time") {
            c = c.with_feature(
                numeric("off_transition_time")
                    .with_label("OFF transition time")
                    .with_preset("disabled", json!("disabled"), "Use on_off_transition_time value")
                    .with_description("Seconds taken to move the current level from the maximum level to the minimum level when an Off command is received"),
            );
        }
        if has("execute_if_off") {
            c = c.with_feature(
                Self::binary("execute_if_off", access::ALL, json!(true), json!(false))
                    .with_description("this setting can affect the \"on_level\", \"current_level_startup\" or \"brightness\" setting"),
            );
        }
        if has("on_level") {
            c = c.with_feature(
                numeric("on_level")
                    .with_value_min(json!(1))
                    .with_value_max(json!(254))
                    .with_preset("previous", json!("previous"), "Use previous value")
                    .with_description("Specifies the level that shall be applied, when an on/toggle command causes the light to turn on."),
            );
        }
        if has("current_level_startup") {
            c = c.with_feature(
                numeric("current_level_startup")
                    .with_value_min(json!(1))
                    .with_value_max(json!(254))
                    .with_preset("minimum", json!("minimum"), "Use minimum permitted value")
                    .with_preset("previous", json!("previous"), "Use previous value")
                    .with_description("Defines the desired startup level for a device when it is supplied with power"),
            );
        }
        self.with_feature(c.with_description("Configure genLevelCtrl"))
    }
}
