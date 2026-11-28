//! `configuration.yaml` — the subset of zigbee2mqtt settings this PoC understands.
//!
//! The raw YAML document is the source of truth (so unknown settings survive a write-back,
//! e.g. after a device rename); typed settings are derived from it.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value as Json, json};

#[derive(Debug, Clone, Deserialize)]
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

#[derive(Debug, Clone, Deserialize, Default)]
#[serde(default)]
pub struct SerialSettings {
    pub port: Option<String>,
    pub adapter: Option<String>,
    pub baudrate: Option<u32>,
    pub rtscts: Option<bool>,
}

#[derive(Debug, Clone, Deserialize)]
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

#[derive(Debug, Clone, Deserialize)]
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
            pan_id: json!("GENERATE"),
            ext_pan_id: json!("GENERATE"),
            network_key: json!("GENERATE"),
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

#[derive(Debug, Clone, Deserialize, Default)]
#[serde(default)]
pub struct Settings {
    pub mqtt: MqttSettings,
    pub serial: SerialSettings,
    #[serde(deserialize_with = "frontend_bool_or_object")]
    pub frontend: FrontendSettings,
    pub advanced: AdvancedSettings,
    #[serde(deserialize_with = "availability_bool_or_object")]
    pub availability: AvailabilitySettings,
    pub ota: OtaSettings,
    #[serde(deserialize_with = "homeassistant_bool_or_object")]
    pub homeassistant: HomeAssistantSettings,
    pub devices: BTreeMap<String, DeviceSettings>,
}

/// `homeassistant` (zigbee2mqtt settings): MQTT discovery for Home Assistant.
#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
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
#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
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
#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Default)]
#[serde(default)]
pub struct AvailabilitySettings {
    pub enabled: bool,
    pub active: ActiveAvailability,
    pub passive: PassiveAvailability,
}

/// Routers / mains powered devices: pinged after `timeout` minutes without a message.
#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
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
#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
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

fn availability_bool_or_object<'de, D: serde::Deserializer<'de>>(
    d: D,
) -> Result<AvailabilitySettings, D::Error> {
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum A {
        Bool(bool),
        Obj(AvailabilitySettings),
    }
    Ok(match A::deserialize(d)? {
        A::Bool(enabled) => AvailabilitySettings {
            enabled,
            ..Default::default()
        },
        A::Obj(a) => a,
    })
}

/// `homeassistant: true` or an object; an object without `enabled` means enabled (zigbee2mqtt
/// settings migration `changeToObject`).
fn homeassistant_bool_or_object<'de, D: serde::Deserializer<'de>>(
    d: D,
) -> Result<HomeAssistantSettings, D::Error> {
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum H {
        Bool(bool),
        Obj(serde_yaml::Mapping),
    }
    Ok(match H::deserialize(d)? {
        H::Bool(enabled) => HomeAssistantSettings {
            enabled,
            ..Default::default()
        },
        H::Obj(mut m) => {
            let enabled = m
                .remove("enabled")
                .and_then(|v| v.as_bool())
                .unwrap_or(true);
            let mut h: HomeAssistantSettings =
                serde_yaml::from_value(serde_yaml::Value::Mapping(m))
                    .map_err(serde::de::Error::custom)?;
            h.enabled = enabled;
            h
        }
    })
}

fn frontend_bool_or_object<'de, D: serde::Deserializer<'de>>(
    d: D,
) -> Result<FrontendSettings, D::Error> {
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum F {
        Bool(bool),
        Obj(serde_yaml::Mapping),
    }
    Ok(match F::deserialize(d)? {
        F::Bool(enabled) => FrontendSettings {
            enabled,
            ..Default::default()
        },
        F::Obj(mut m) => {
            // zigbee2mqtt 2.x: an object without `enabled` means enabled, `enabled: false` stays
            let enabled = m
                .remove("enabled")
                .and_then(|v| v.as_bool())
                .unwrap_or(true);
            let mut f: FrontendSettings = serde_yaml::from_value(serde_yaml::Value::Mapping(m))
                .map_err(serde::de::Error::custom)?;
            f.enabled = enabled;
            f
        }
    })
}

/// Network parameters taken from `advanced`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NetworkSettings {
    pub pan_id: u16,
    pub ext_pan_id: [u8; 8],
    pub network_key: [u8; 16],
    pub channel: u8,
}

pub struct Config {
    path: PathBuf,
    raw: serde_yaml::Value,
    pub settings: Settings,
}

impl Config {
    pub fn load(path: &Path) -> Result<Self> {
        let text =
            std::fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))?;
        let raw: serde_yaml::Value =
            serde_yaml::from_str(&text).with_context(|| format!("parsing {}", path.display()))?;
        let raw = if raw.is_null() {
            serde_yaml::Value::Mapping(Default::default())
        } else {
            raw
        };
        let settings = serde_yaml::from_value(raw.clone())
            .with_context(|| format!("invalid settings in {}", path.display()))?;
        Ok(Self {
            path: path.to_path_buf(),
            raw,
            settings,
        })
    }

    fn save(&mut self) -> Result<()> {
        self.settings = serde_yaml::from_value(self.raw.clone())?;
        std::fs::write(&self.path, serde_yaml::to_string(&self.raw)?)?;
        Ok(())
    }

    fn section(&mut self, key: &str) -> &mut serde_yaml::Mapping {
        let root = self.raw.as_mapping_mut().expect("root is a mapping");
        let entry = root
            .entry(key.into())
            .or_insert_with(|| serde_yaml::Value::Mapping(Default::default()));
        if !entry.is_mapping() {
            *entry = serde_yaml::Value::Mapping(Default::default());
        }
        entry.as_mapping_mut().expect("just ensured")
    }

    pub fn friendly_name(&self, ieee: &str) -> String {
        self.settings
            .devices
            .get(ieee)
            .and_then(|d| d.friendly_name.clone())
            .unwrap_or_else(|| ieee.to_string())
    }

    pub fn device(&self, ieee: &str) -> DeviceSettings {
        self.settings.devices.get(ieee).cloned().unwrap_or_default()
    }

    /// Resolves a friendly name or IEEE address to an IEEE address of a configured device.
    pub fn resolve(&self, id: &str) -> Option<String> {
        if self.settings.devices.contains_key(id) {
            return Some(id.to_string());
        }
        self.settings
            .devices
            .iter()
            .find(|(_, d)| d.friendly_name.as_deref() == Some(id))
            .map(|(ieee, _)| ieee.clone())
    }

    pub fn ensure_device(&mut self, ieee: &str) -> Result<()> {
        if self.settings.devices.contains_key(ieee) {
            return Ok(());
        }
        let devices = self.section("devices");
        let mut entry = serde_yaml::Mapping::new();
        entry.insert("friendly_name".into(), ieee.into());
        devices.insert(ieee.into(), serde_yaml::Value::Mapping(entry));
        self.save()
    }

    pub fn rename_device(&mut self, ieee: &str, to: &str) -> Result<()> {
        if self
            .settings
            .devices
            .iter()
            .any(|(i, d)| i != ieee && d.friendly_name.as_deref() == Some(to))
        {
            bail!("friendly_name '{to}' is already in use");
        }
        let devices = self.section("devices");
        let entry = devices
            .entry(ieee.into())
            .or_insert_with(|| serde_yaml::Value::Mapping(Default::default()));
        if let Some(m) = entry.as_mapping_mut() {
            m.insert("friendly_name".into(), to.into());
        }
        self.save()
    }

    pub fn set_device_options(&mut self, ieee: &str, options: &Map<String, Json>) -> Result<()> {
        let devices = self.section("devices");
        let entry = devices
            .entry(ieee.into())
            .or_insert_with(|| serde_yaml::Value::Mapping(Default::default()));
        if let Some(m) = entry.as_mapping_mut() {
            for (k, v) in options {
                if v.is_null() {
                    m.remove(k.as_str());
                } else {
                    m.insert(k.as_str().into(), serde_yaml::to_value(v)?);
                }
            }
        }
        self.save()
    }

    pub fn remove_device(&mut self, ieee: &str) -> Result<()> {
        self.section("devices").remove(ieee);
        self.save()
    }

    /// Network parameters; `GENERATE` values are generated and written back (like zigbee2mqtt).
    pub fn network(&mut self) -> Result<NetworkSettings> {
        let a = self.settings.advanced.clone();
        let mut changed = false;
        let pan_id = match a.pan_id.as_u64() {
            Some(v) => u16::try_from(v)?,
            None => {
                changed = true;
                rand::random_range(0x0001..0xfff7)
            }
        };
        let ext_pan_id: [u8; 8] = match serde_json::from_value(a.ext_pan_id.clone()) {
            Ok(v) => v,
            Err(_) => {
                changed = true;
                rand::random()
            }
        };
        let network_key: [u8; 16] = match serde_json::from_value(a.network_key.clone()) {
            Ok(v) => v,
            Err(_) => {
                changed = true;
                rand::random()
            }
        };
        if changed {
            let adv = self.section("advanced");
            adv.insert("pan_id".into(), serde_yaml::to_value(pan_id)?);
            adv.insert("ext_pan_id".into(), serde_yaml::to_value(ext_pan_id)?);
            adv.insert("network_key".into(), serde_yaml::to_value(network_key)?);
            self.save()?;
            tracing::info!("Generated new network parameters and saved them to configuration.yaml");
        }
        Ok(NetworkSettings {
            pan_id,
            ext_pan_id,
            network_key,
            channel: a.channel,
        })
    }

    /// `config` of `bridge/info`: the settings merged over zigbee2mqtt defaults, secrets removed.
    pub fn info_json(&self) -> Json {
        let mut config = defaults(&self.settings);
        let raw: Json = serde_json::to_value(&self.raw).unwrap_or_default();
        merge(&mut config, &raw);
        if let Some(m) = config.get_mut("advanced").and_then(Json::as_object_mut) {
            m.remove("network_key");
        }
        if let Some(m) = config.get_mut("mqtt").and_then(Json::as_object_mut) {
            m.remove("password");
        }
        config["ota"] = serde_json::to_value(&self.settings.ota).unwrap_or_default();
        // `availability: true` is shown with its defaults
        config["availability"] =
            serde_json::to_value(&self.settings.availability).unwrap_or_default();
        match config.get_mut("frontend") {
            Some(Json::Object(m)) => {
                m.remove("auth_token");
                m.remove("package_dir");
            }
            Some(f @ Json::Bool(_)) => *f = json!({ "enabled": self.settings.frontend.enabled }),
            _ => {}
        }
        config
    }
}

fn merge(base: &mut Json, over: &Json) {
    match (base, over) {
        (Json::Object(b), Json::Object(o)) => {
            for (k, v) in o {
                merge(b.entry(k.clone()).or_insert(Json::Null), v);
            }
        }
        (b, o) => *b = o.clone(),
    }
}

fn defaults(s: &Settings) -> Json {
    json!({
        "homeassistant": s.homeassistant,
        "availability": s.availability,
        "mqtt": { "base_topic": s.mqtt.base_topic, "include_device_information": false, "force_disable_retain": false },
        "serial": { "adapter": s.serial.adapter.as_deref().unwrap_or("ember"), "disable_led": false },
        "frontend": { "enabled": s.frontend.enabled, "port": s.frontend.port, "base_url": s.frontend.base_url },
        "advanced": {
            "log_level": s.advanced.log_level, "log_output": ["console"], "last_seen": s.advanced.last_seen,
            "elapsed": false, "channel": s.advanced.channel, "cache_state": true, "cache_state_persistent": true,
            "cache_state_send_on_startup": true, "output": "json", "timestamp_format": "YYYY-MM-DD HH:mm:ss",
            "log_debug_to_mqtt_frontend": false,
        },
        "ota": s.ota,
        "health": { "interval": 10 },
        "device_options": {},
        "devices": {},
        "groups": {},
        "blocklist": [],
        "passlist": [],
        "map_options": { "graphviz": { "colors": {} } },
        "version": 4,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn settings(yaml: &str) -> Settings {
        serde_yaml::from_str(yaml).unwrap()
    }

    #[test]
    fn homeassistant_bool_or_object() {
        assert!(!settings("{}").homeassistant.enabled);
        let s = settings("homeassistant: true").homeassistant;
        assert!(s.enabled);
        assert_eq!(s.discovery_topic, "homeassistant");
        assert_eq!(s.status_topic, "homeassistant/status");
        let s = settings("homeassistant:\n  discovery_topic: ha\n  legacy_action_sensor: true")
            .homeassistant;
        assert!(s.enabled, "an object without `enabled` is enabled");
        assert_eq!(
            (s.discovery_topic.as_str(), s.legacy_action_sensor),
            ("ha", true)
        );
        assert!(
            !settings("homeassistant:\n  enabled: false")
                .homeassistant
                .enabled
        );
    }

    #[test]
    fn frontend_settings_bool_or_object() {
        assert!(!settings("{}").frontend.enabled);
        assert!(settings("frontend: true").frontend.enabled);
        let f = settings("frontend:\n  port: 8081").frontend;
        assert!(
            f.enabled && f.port == 8081,
            "an object without `enabled` is enabled"
        );
        assert!(
            !settings("frontend:\n  enabled: false\n  port: 8081")
                .frontend
                .enabled
        );
    }
}
