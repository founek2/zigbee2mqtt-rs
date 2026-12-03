//! `configuration.yaml` — the subset of zigbee2mqtt settings this PoC understands.
//!
//! The raw YAML document is the source of truth (so unknown settings survive a write-back,
//! e.g. after a device rename); typed settings are derived from it.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use anyhow::{Context, Result, bail};
use serde_json::{Map, Value as Json, json};
use tokio::sync::Notify;

use crate::util::FileWrite;

mod network;
mod settings;

pub use network::NetworkSettings;
use network::settings_of;
pub use settings::{
    AvailabilitySettings, DeviceSettings, FrontendSettings, GroupSettings, HomeAssistantSettings,
    MqttSettings, OtaSettings, SerialSettings, Settings,
};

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

/// `configuration.yaml`. Changes are written back by the controller's persistence
/// ([`Config::take_dirty`]); `on_change` wakes it, so a change is written right away.
pub struct Config {
    path: PathBuf,
    raw: serde_yaml::Value,
    pub settings: Settings,
    dirty: bool,
    on_change: Option<Arc<Notify>>,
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
            dirty: false,
            on_change: None,
        })
    }

    /// Re-derives the settings from the changed document and marks it to be written.
    fn changed(&mut self) -> Result<()> {
        self.settings = settings_of(&self.raw, &self.path)?;
        self.dirty = true;
        if let Some(n) = &self.on_change {
            n.notify_one();
        }
        Ok(())
    }

    /// Wakes `notify` on every change (the controller's persistence).
    pub fn notify_changes(&mut self, notify: Arc<Notify>) {
        self.on_change = Some(notify);
    }

    /// The file to write when the configuration changed since the last call, and clears the
    /// dirty flag. Call [`Config::mark_dirty`] when writing it fails.
    pub fn take_dirty(&mut self) -> Result<Vec<FileWrite>> {
        if !std::mem::take(&mut self.dirty) {
            return Ok(vec![]);
        }
        let yaml = serde_yaml::to_string(&self.raw)?;
        Ok(vec![FileWrite::new(self.path.clone(), yaml)])
    }

    pub fn mark_dirty(&mut self) {
        self.dirty = true;
    }

    /// Writes pending changes now (startup, tests).
    pub fn write_now(&mut self) -> Result<()> {
        for f in self.take_dirty()? {
            f.write()
                .with_context(|| format!("writing {}", f.path().display()))?;
        }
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
        self.changed()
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
        self.changed()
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
        self.changed()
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
        self.changed()?;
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
        self.changed()
    }

    pub fn remove_group(&mut self, id: u16) -> Result<()> {
        self.section("groups").remove(id.to_string());
        self.changed()
    }

    pub fn remove_device(&mut self, ieee: &str) -> Result<()> {
        self.section("devices").remove(ieee);
        self.changed()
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
        if let Err(e) = self.changed() {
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
        assert!(c.dirty, "written by the controller's persistence");
        c.write_now().unwrap();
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
        c.write_now().unwrap();
        let saved = Config::load(&c.path).unwrap();
        assert_eq!(saved.group_name(5), "cooking");
    }

    #[test]
    fn invalid_options_are_rejected() {
        let mut c = config("invalid", "advanced:\n  channel: 15\n");
        let options = json!({"advanced": {"channel": "eleven"}});
        assert!(c.apply_options(options.as_object().unwrap()).is_err());
        assert_eq!(c.settings.advanced.channel, 15);
        assert!(!c.dirty, "nothing to write");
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
