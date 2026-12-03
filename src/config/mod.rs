//! `configuration.yaml` — the subset of zigbee2mqtt settings this PoC understands.
//!
//! The raw YAML document is the source of truth (so unknown settings survive a write-back,
//! e.g. after a device rename); typed settings are derived from it.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value as Json, json};

mod network;

pub use network::NetworkSettings;
use network::settings_of;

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
    pub health: HealthSettings,
    pub devices: BTreeMap<String, DeviceSettings>,
    /// group ID (as text) -> settings
    pub groups: BTreeMap<String, GroupSettings>,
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

/// zigbee2mqtt `validateFriendlyName`.
pub fn validate_friendly_name(name: &str) -> Result<()> {
    if name.is_empty() {
        bail!("friendly_name must be at least 1 char long");
    }
    if name.starts_with('/') || name.ends_with('/') {
        bail!("friendly_name is not allowed to end or start with /");
    }
    if name.chars().any(char::is_control) {
        bail!("friendly_name is not allowed to contain control char");
    }
    if name
        .rsplit_once('/')
        .is_some_and(|(_, last)| last.chars().all(|c| c.is_ascii_digit()))
    {
        bail!("Friendly name cannot end with a \"/DIGIT\" ('{name}')");
    }
    if name.contains(['#', '+']) {
        bail!("MQTT wildcard (+ and #) not allowed in friendly_name ('{name}')");
    }
    Ok(())
}

/// `health` (zigbee2mqtt settings): how often `bridge/health` is published.
#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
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
        let settings = settings_of(&raw, path)
            .with_context(|| format!("invalid settings in {}", path.display()))?;
        Ok(Self {
            path: path.to_path_buf(),
            raw,
            settings,
        })
    }

    fn save(&mut self) -> Result<()> {
        self.settings = settings_of(&self.raw, &self.path)?;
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

    /// Whether a device (other than `except`) or group already uses `name`.
    fn name_in_use(&self, name: &str, except: &str) -> bool {
        self.settings
            .devices
            .iter()
            .any(|(i, d)| i != except && d.friendly_name.as_deref() == Some(name))
            || self
                .settings
                .groups
                .iter()
                .any(|(id, g)| id != except && g.friendly_name.as_deref() == Some(name))
    }

    pub fn rename_device(&mut self, ieee: &str, to: &str) -> Result<()> {
        if self.name_in_use(to, ieee) {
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

    pub fn group(&self, id: u16) -> GroupSettings {
        self.settings
            .groups
            .get(&id.to_string())
            .cloned()
            .unwrap_or_default()
    }

    /// The friendly name of a group (its ID when it has none).
    pub fn group_name(&self, id: u16) -> String {
        self.group(id)
            .friendly_name
            .unwrap_or_else(|| id.to_string())
    }

    /// Resolves a group friendly name or ID to the ID of a configured group.
    pub fn resolve_group(&self, id: &str) -> Option<u16> {
        self.settings
            .groups
            .iter()
            .find(|(gid, g)| g.friendly_name.as_deref() == Some(id) || *gid == id)
            .and_then(|(gid, _)| gid.parse().ok())
    }

    /// zigbee2mqtt `settings.addGroup`: the lowest free ID unless one is given.
    pub fn add_group(&mut self, name: &str, id: Option<u16>) -> Result<u16> {
        validate_friendly_name(name)?;
        if self.name_in_use(name, "") {
            bail!("friendly_name '{name}' is already in use");
        }
        let id = match id {
            Some(id) if self.settings.groups.contains_key(&id.to_string()) => {
                bail!("Group ID '{id}' is already in use")
            }
            Some(id) => id,
            None => (1..=u16::MAX)
                .find(|i| !self.settings.groups.contains_key(&i.to_string()))
                .ok_or_else(|| anyhow::anyhow!("no free group ID"))?,
        };
        let mut entry = serde_yaml::Mapping::new();
        entry.insert("friendly_name".into(), name.into());
        self.section("groups")
            .insert(id.to_string().into(), serde_yaml::Value::Mapping(entry));
        self.save()?;
        Ok(id)
    }

    pub fn rename_group(&mut self, id: u16, to: &str) -> Result<()> {
        validate_friendly_name(to)?;
        if self.name_in_use(to, &id.to_string()) {
            bail!("friendly_name '{to}' is already in use");
        }
        self.set_group_options(
            id,
            &Map::from_iter([("friendly_name".to_string(), Json::from(to))]),
        )
    }

    pub fn set_group_options(&mut self, id: u16, options: &Map<String, Json>) -> Result<()> {
        let groups = self.section("groups");
        let entry = groups
            .entry(id.to_string().into())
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

    pub fn remove_group(&mut self, id: u16) -> Result<()> {
        self.section("groups").remove(id.to_string());
        self.save()
    }

    pub fn remove_device(&mut self, ieee: &str) -> Result<()> {
        self.section("devices").remove(ieee);
        self.save()
    }

    /// `bridge/request/options`: merges `options` into the settings (`null` removes a key) and
    /// saves them. Returns the dotted paths of the changed settings. Nothing is changed when the
    /// result would not be valid settings.
    pub fn apply_options(&mut self, options: &Map<String, Json>) -> Result<Vec<String>> {
        let before = self.raw.clone();
        let mut changed = vec![];
        merge_yaml(
            &mut self.raw,
            &Json::Object(options.clone()),
            "",
            &mut changed,
        )?;
        if changed.is_empty() {
            return Ok(changed);
        }
        if let Err(e) = self.save() {
            self.raw = before;
            self.settings = settings_of(&self.raw, &self.path)?;
            return Err(e.context("invalid options"));
        }
        Ok(changed)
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

/// Merges `over` into the YAML `base`: objects key by key, anything else replaces the value,
/// `null` removes the key. Collects the dotted paths of changed values in `changed`.
fn merge_yaml(
    base: &mut serde_yaml::Value,
    over: &Json,
    path: &str,
    changed: &mut Vec<String>,
) -> Result<()> {
    let Json::Object(over) = over else {
        let value = serde_yaml::to_value(over)?;
        if *base != value {
            *base = value;
            changed.push(path.to_string());
        }
        return Ok(());
    };
    if !base.is_mapping() {
        *base = serde_yaml::Value::Mapping(Default::default());
    }
    let map = base.as_mapping_mut().expect("just ensured");
    for (key, value) in over {
        let child = if path.is_empty() {
            key.clone()
        } else {
            format!("{path}.{key}")
        };
        if value.is_null() {
            if map.remove(key.as_str()).is_some() {
                changed.push(child);
            }
            continue;
        }
        let entry = map
            .entry(key.as_str().into())
            .or_insert(serde_yaml::Value::Null);
        merge_yaml(entry, value, &child, changed)?;
    }
    Ok(())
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
        "health": s.health,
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

    fn config(name: &str, yaml: &str) -> Config {
        let dir = std::env::temp_dir().join(format!("z2m-rs-config-{name}-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("configuration.yaml");
        std::fs::write(&path, yaml).unwrap();
        Config::load(&path).unwrap()
    }

    #[test]
    fn apply_options_merges_and_saves() {
        let mut c = config(
            "merge",
            "mqtt:\n  server: mqtt://a\nadvanced:\n  log_level: info\n  channel: 15\n",
        );
        let options =
            json!({"advanced": {"log_level": "debug", "channel": 15}, "health": {"interval": 5}});
        let changed = c.apply_options(options.as_object().unwrap()).unwrap();
        assert_eq!(changed, ["advanced.log_level", "health.interval"]);
        assert_eq!(c.settings.advanced.log_level, "debug");
        assert_eq!(c.settings.health.interval, 5.0);
        assert_eq!(
            c.settings.mqtt.server, "mqtt://a",
            "untouched settings survive"
        );
        let saved = Config::load(&c.path).unwrap();
        assert_eq!(saved.settings.advanced.log_level, "debug");
        // null removes a key
        let changed = c
            .apply_options(json!({"health": null}).as_object().unwrap())
            .unwrap();
        assert_eq!(changed, ["health"]);
        assert_eq!(c.settings.health.interval, 10.0);
    }

    #[test]
    fn groups() {
        let mut c = config("groups", "devices:\n  '0x01':\n    friendly_name: lamp\n");
        assert_eq!(c.add_group("living", None).unwrap(), 1);
        assert_eq!(c.add_group("kitchen", Some(5)).unwrap(), 5);
        assert_eq!(c.add_group("hall", None).unwrap(), 2);
        assert!(c.add_group("lamp", None).is_err(), "device name");
        assert!(c.add_group("living", None).is_err(), "group name");
        assert!(c.add_group("x", Some(5)).is_err(), "ID in use");
        assert!(c.add_group("bad/1", None).is_err());
        assert_eq!(c.resolve_group("kitchen"), Some(5));
        assert_eq!(c.resolve_group("5"), Some(5));
        c.rename_group(5, "cooking").unwrap();
        assert_eq!(c.group_name(5), "cooking");
        assert!(c.rename_device("0x01", "living").is_err(), "group name");
        c.set_group_options(1, json!({"optimistic": false}).as_object().unwrap())
            .unwrap();
        assert!(!c.group(1).optimistic());
        c.remove_group(1).unwrap();
        assert_eq!(c.resolve_group("living"), None);
        let saved = Config::load(&c.path).unwrap();
        assert_eq!(saved.group_name(5), "cooking");
    }

    #[test]
    fn invalid_options_are_rejected() {
        let mut c = config("invalid", "advanced:\n  channel: 15\n");
        let options = json!({"advanced": {"channel": "eleven"}});
        assert!(c.apply_options(options.as_object().unwrap()).is_err());
        assert_eq!(c.settings.advanced.channel, 15);
        assert_eq!(Config::load(&c.path).unwrap().settings.advanced.channel, 15);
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
