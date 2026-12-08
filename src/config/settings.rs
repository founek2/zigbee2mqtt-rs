//! The typed settings of `configuration.yaml` (zigbee2mqtt's settings schema and defaults).

use std::collections::BTreeMap;
use std::path::PathBuf;

use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value as Json, json};
use zigbee2mqtt_rs_derive::EnvOverride;

#[derive(Debug, Clone, Deserialize, EnvOverride)]
#[serde(default)]
pub struct MqttSettings {
    pub base_topic: String,
    pub server: String,
    pub user: Option<String>,
    pub password: Option<String>,
    pub client_id: Option<String>,
    /// Extension of this PoC: run with the WebSocket API only.
    pub enabled: bool,
}

impl Default for MqttSettings {
    fn default() -> Self {
        Self {
            base_topic: "zigbee2mqtt".into(),
            server: "mqtt://localhost:1883".into(),
            user: None,
            password: None,
            client_id: None,
            enabled: true,
        }
    }
}

#[derive(Debug, Clone, Deserialize, Default, EnvOverride)]
#[serde(default)]
pub struct SerialSettings {
    pub port: Option<String>,
    pub adapter: Option<String>,
    pub baudrate: Option<u32>,
    pub rtscts: Option<bool>,
}

#[derive(Debug, Clone, Deserialize, EnvOverride)]
#[serde(default)]
pub struct FrontendSettings {
    pub enabled: bool,
    pub port: u16,
    pub host: Option<String>,
    pub auth_token: Option<String>,
    pub base_url: String,
    /// public URL of the frontend (Home Assistant `configuration_url`)
    pub url: Option<String>,
    /// Extension of this PoC: directory with the built frontend (e.g. zigbee2mqtt-windfront `dist`).
    pub package_dir: Option<PathBuf>,
}

impl Default for FrontendSettings {
    fn default() -> Self {
        Self {
            enabled: false,
            port: 8080,
            host: None,
            auth_token: None,
            base_url: "/".into(),
            url: None,
            package_dir: None,
        }
    }
}

#[derive(Debug, Clone, Deserialize, EnvOverride)]
#[serde(default)]
pub struct AdvancedSettings {
    pub pan_id: Json,
    pub ext_pan_id: Json,
    pub network_key: Json,
    pub channel: u8,
    pub last_seen: String,
    pub log_level: String,
}

impl Default for AdvancedSettings {
    fn default() -> Self {
        Self {
            // zigbee2mqtt defaults for missing values (`GENERATE` has to be written explicitly)
            pan_id: json!(0x1a62),
            ext_pan_id: json!([0xdd_u8; 8].to_vec()),
            network_key: json!([1, 3, 5, 7, 9, 11, 13, 15, 0, 2, 4, 6, 8, 10, 12, 13]),
            channel: 11,
            last_seen: "disable".into(),
            log_level: "info".into(),
        }
    }
}

#[derive(Debug, Clone, Deserialize, Default)]
#[serde(default)]
pub struct DeviceSettings {
    pub friendly_name: Option<String>,
    pub retain: Option<bool>,
    pub description: Option<String>,
    pub disabled: Option<bool>,
    /// Everything else are device options (calibration, precision, ...).
    #[serde(flatten)]
    pub options: Map<String, Json>,
}

#[derive(Debug, Clone, Deserialize, Default, EnvOverride)]
#[serde(default)]
pub struct Settings {
    pub mqtt: MqttSettings,
    pub serial: SerialSettings,
    #[serde(deserialize_with = "bool_or_object")]
    pub frontend: FrontendSettings,
    pub advanced: AdvancedSettings,
    #[serde(deserialize_with = "bool_or_object")]
    pub availability: AvailabilitySettings,
    pub ota: OtaSettings,
    #[serde(deserialize_with = "bool_or_object")]
    pub homeassistant: HomeAssistantSettings,
    pub health: HealthSettings,
    #[env(skip)]
    pub devices: BTreeMap<String, DeviceSettings>,
    /// group ID (as text) -> settings
    #[env(skip)]
    pub groups: BTreeMap<String, GroupSettings>,
    /// IEEE addresses of devices that may not join (removed from the network at start)
    pub blocklist: Vec<String>,
    /// When not empty, the IEEE addresses of the only devices that may join
    pub passlist: Vec<String>,
    pub map_options: super::MapOptions,
}

impl Settings {
    /// zigbee2mqtt `acceptJoiningDeviceHandler`: whether the device may join. A passlist
    /// admits only its devices, else the blocklist keeps its devices out.
    pub fn accepts_joining(&self, ieee: &str) -> bool {
        if !self.passlist.is_empty() {
            let on = self.passlist.iter().any(|i| i == ieee);
            if on {
                tracing::info!("Accepting joining device which is on passlist '{ieee}'");
            } else {
                tracing::info!("Rejecting joining not in passlist device '{ieee}'");
            }
            return on;
        }
        if !self.blocklist.is_empty() {
            if self.blocklist.iter().any(|i| i == ieee) {
                tracing::info!("Rejecting joining device which is on blocklist '{ieee}'");
                return false;
            }
            tracing::info!("Accepting joining not in blocklist device '{ieee}'");
        }
        true
    }
}

/// `groups.<id>` (zigbee2mqtt settings).
#[derive(Debug, Clone, Deserialize, Default)]
#[serde(default)]
pub struct GroupSettings {
    pub friendly_name: Option<String>,
    pub retain: Option<bool>,
    pub description: Option<String>,
    /// Everything else (`optimistic`, `off_state`, ...).
    #[serde(flatten)]
    pub options: Map<String, Json>,
}

impl GroupSettings {
    /// `optimistic` (default true): the group state follows its members and the other way round.
    pub fn optimistic(&self) -> bool {
        self.options
            .get("optimistic")
            .and_then(Json::as_bool)
            .unwrap_or(true)
    }

    /// `off_state` (default `all_members_off`): the group is off only when all members are.
    pub fn off_when_all_members_off(&self) -> bool {
        self.options.get("off_state").and_then(Json::as_str) != Some("last_member_state")
    }
}

/// `health` (zigbee2mqtt settings): how often `bridge/health` is published.
#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, EnvOverride)]
#[serde(default)]
pub struct HealthSettings {
    /// minutes
    pub interval: f64,
}

impl Default for HealthSettings {
    fn default() -> Self {
        Self { interval: 10.0 }
    }
}

/// `homeassistant` (zigbee2mqtt settings): MQTT discovery for Home Assistant.
#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, EnvOverride)]
#[serde(default)]
pub struct HomeAssistantSettings {
    pub enabled: bool,
    pub discovery_topic: String,
    pub status_topic: String,
    pub legacy_action_sensor: bool,
    pub experimental_event_entities: bool,
}

impl Default for HomeAssistantSettings {
    fn default() -> Self {
        Self {
            enabled: false,
            discovery_topic: "homeassistant".into(),
            status_topic: "homeassistant/status".into(),
            legacy_action_sensor: false,
            experimental_event_entities: false,
        }
    }
}

/// `ota` (zigbee2mqtt settings). Updates only run on request; the automatic update *check* when
/// a device asks for an image is off by default here (zigbee2mqtt: on).
#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, EnvOverride)]
#[serde(default)]
pub struct OtaSettings {
    /// minutes between automatic checks of one device
    pub update_check_interval: f64,
    pub disable_automatic_update_check: bool,
    /// own index (URL, absolute path or path relative to the data directory), its entries take
    /// precedence over the zigbee-OTA index
    #[serde(skip_serializing_if = "Option::is_none")]
    pub zigbee_ota_override_index_location: Option<String>,
    /// ms
    pub image_block_request_timeout: u64,
    /// ms
    pub image_block_response_delay: u64,
    pub default_maximum_data_size: u8,
}

impl Default for OtaSettings {
    fn default() -> Self {
        Self {
            update_check_interval: 1440.0,
            disable_automatic_update_check: true,
            zigbee_ota_override_index_location: None,
            image_block_request_timeout: 150_000,
            image_block_response_delay: 250,
            default_maximum_data_size: 50,
        }
    }
}

/// `availability` (zigbee2mqtt defaults; `availability: true` enables it with the defaults).
#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Default, EnvOverride)]
#[serde(default)]
pub struct AvailabilitySettings {
    pub enabled: bool,
    pub active: ActiveAvailability,
    pub passive: PassiveAvailability,
}

/// Routers / mains powered devices: pinged after `timeout` minutes without a message.
#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, EnvOverride)]
#[serde(default)]
pub struct ActiveAvailability {
    /// minutes
    pub timeout: f64,
    /// milliseconds
    pub max_jitter: f64,
    pub backoff: bool,
    pub pause_on_backoff_gt: f64,
}

impl Default for ActiveAvailability {
    fn default() -> Self {
        Self {
            timeout: 10.0,
            max_jitter: 30000.0,
            backoff: true,
            pause_on_backoff_gt: 0.0,
        }
    }
}

/// End devices: offline after `timeout` minutes without a message.
#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, EnvOverride)]
#[serde(default)]
pub struct PassiveAvailability {
    /// minutes
    pub timeout: f64,
}

impl Default for PassiveAvailability {
    fn default() -> Self {
        Self { timeout: 1500.0 }
    }
}

/// A section that can be enabled with `true`: `<section>: true` / `false`, or an object.
trait Toggle: Default + DeserializeOwned {
    fn set_enabled(&mut self, enabled: bool);
}

impl Toggle for FrontendSettings {
    fn set_enabled(&mut self, enabled: bool) {
        self.enabled = enabled;
    }
}

impl Toggle for HomeAssistantSettings {
    fn set_enabled(&mut self, enabled: bool) {
        self.enabled = enabled;
    }
}

impl Toggle for AvailabilitySettings {
    fn set_enabled(&mut self, enabled: bool) {
        self.enabled = enabled;
    }
}

/// `<section>: true`, or an object; an object without `enabled` means enabled (zigbee2mqtt's
/// settings migration `changeToObject`), `enabled: false` stays.
fn bool_or_object<'de, D: serde::Deserializer<'de>, T: Toggle>(d: D) -> Result<T, D::Error> {
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum Section {
        Bool(bool),
        Object(serde_yaml::Mapping),
    }
    Ok(match Section::deserialize(d)? {
        Section::Bool(enabled) => {
            let mut t = T::default();
            t.set_enabled(enabled);
            t
        }
        Section::Object(mut m) => {
            let enabled = m
                .remove("enabled")
                .and_then(|v| v.as_bool())
                .unwrap_or(true);
            let mut t: T = serde_yaml::from_value(serde_yaml::Value::Mapping(m))
                .map_err(serde::de::Error::custom)?;
            t.set_enabled(enabled);
            t
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn settings(yaml: &str) -> Settings {
        serde_yaml::from_str(yaml).unwrap()
    }

    #[test]
    fn sections_enabled_by_true_or_an_object() {
        let s = settings("availability: true\nhomeassistant: false\nfrontend: {port: 8081}\n");
        assert!(s.availability.enabled);
        assert_eq!(s.availability.passive.timeout, 1500.0, "defaults");
        assert!(!s.homeassistant.enabled);
        assert!(s.frontend.enabled, "an object without `enabled`");
        assert_eq!(s.frontend.port, 8081);
        let s = settings("availability: {enabled: false, passive: {timeout: 60}}\n");
        assert!(!s.availability.enabled);
        assert_eq!(s.availability.passive.timeout, 60.0);
        let s = settings("availability: {active: {timeout: 5}}\n");
        assert!(
            s.availability.enabled,
            "an object without `enabled`, like the other sections"
        );
    }
}
