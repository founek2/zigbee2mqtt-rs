//! `configuration.yaml`: zigbee2mqtt's settings, typed, with the document they come from.
//!
//! The raw YAML document is the source of truth (so unknown settings survive a write-back,
//! e.g. after a device rename); typed settings are derived from it.

use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use anyhow::Result;
use serde_json::{Map, Value as Json};
use tokio::sync::{Notify, watch};

use model::util::FileWrite;
use protocol::types::Ieee;

mod advanced;
mod env;
mod error;
mod file_only;
mod info;
mod logging;
mod map_options;
mod migration;
mod network;
mod reference;
mod refs;
mod restart;
mod schema;
mod sections;
mod settings;
mod values;
mod yaml;

pub use advanced::AdvancedSettings;
use env::Applied;
pub use env::EnvVars;
pub(crate) use env::{EnvField, EnvOverrides};
pub use error::{ConfigError, ConfigResult, FileOp};
pub(crate) use file_only::FileOnly;
pub use logging::SyslogSettings;
pub use map_options::{GraphvizColors, MapOptions};
pub use migration::migrate_if_necessary;
use network::settings_of;
pub(crate) use reference::SettingsDoc;
pub use reference::{DocField, SettingReference, Status, settings_reference};
use refs::RefFiles;
pub use refs::read_ref_files;
pub(crate) use restart::RequiresRestart;
pub use sections::{
    ActiveAvailability, AvailabilitySettings, HealthSettings, HomeAssistantSettings, OtaSettings,
    PassiveAvailability,
};
pub use settings::{
    Delivery, DeviceSettings, FrontendSettings, GroupSettings, MqttSettings, Settings,
};
pub use values::{LastSeen, LogLevel, LogOutput, Output};

/// zigbee2mqtt `validateFriendlyName`.
pub fn validate_friendly_name(name: &str) -> ConfigResult<()> {
    match friendly_name_errors(name).into_iter().next() {
        Some(error) => Err(ConfigError::invalid(error)),
        None => Ok(()),
    }
}

/// zigbee2mqtt `utils.validateFriendlyName`: every rule `name` breaks.
pub(crate) fn friendly_name_errors(name: &str) -> Vec<String> {
    let mut errors = vec![];
    if name.is_empty() {
        errors.push("friendly_name must be at least 1 char long".to_owned());
    }
    if name.starts_with('/') || name.ends_with('/') {
        errors.push("friendly_name is not allowed to end or start with /".to_owned());
    }
    if name.chars().any(char::is_control) {
        errors.push("friendly_name is not allowed to contain control char".to_owned());
    }
    if name
        .rsplit_once('/')
        .is_some_and(|(_, last)| last.chars().all(|c| c.is_ascii_digit()))
    {
        errors.push(format!(
            "Friendly name cannot end with a \"/DIGIT\" ('{name}')"
        ));
    }
    if name.contains(['#', '+']) {
        errors.push(format!(
            "MQTT wildcard (+ and #) not allowed in friendly_name ('{name}')"
        ));
    }
    errors
}

/// The key of the entry of `devices` or `groups` that `id` stands for, as zigbee2mqtt's `getDevice`
/// and `getGroup` find it: the address or ID first, then the friendly name. A group may be named
/// like the ID of another one.
fn entry_key<'a, T>(
    entries: &'a BTreeMap<String, T>,
    id: &str,
    name: fn(&T) -> Option<&str>,
) -> Option<&'a str> {
    let named = || entries.iter().find(|(_, entry)| name(entry) == Some(id));
    let (key, _) = entries.get_key_value(id).or_else(named)?;
    Some(key)
}

/// The document of `configuration.yaml` (an empty file is an empty mapping).
fn read_raw(path: &Path) -> ConfigResult<serde_yaml::Value> {
    let text =
        std::fs::read_to_string(path).map_err(|e| ConfigError::file(FileOp::Read, path, e))?;
    let raw = yaml::parse(&text).map_err(|e| ConfigError::file(FileOp::Parse, path, e))?;
    Ok(if raw.is_null() {
        serde_yaml::Value::Mapping(Default::default())
    } else {
        raw
    })
}

/// Each device's settings merged with `device_options`, derived once per change of the
/// settings instead of once per message.
struct MergedDevices {
    /// keyed like zigbee2mqtt looks them up: entries named exactly as herdsman writes addresses
    listed: HashMap<Ieee, Arc<DeviceSettings>>,
    /// a device without an entry: `device_options` alone
    unlisted: Arc<DeviceSettings>,
}

impl MergedDevices {
    fn of(settings: &Settings) -> Self {
        let merge =
            |d: &DeviceSettings| Arc::new(d.clone().with_defaults(&settings.device_options));
        let listed = (settings.devices.iter())
            .filter_map(|(key, d)| Some((Ieee::parse_exact(key)?, merge(d))))
            .collect();
        Self {
            listed,
            unlisted: merge(&DeviceSettings::default()),
        }
    }

    fn get(&self, ieee: Ieee) -> Arc<DeviceSettings> {
        self.listed.get(&ieee).unwrap_or(&self.unlisted).clone()
    }
}

/// `configuration.yaml`. Changes are written back by the application's persistence
/// ([`Config::take_dirty`]); `on_change` wakes it, so a change is written right away.
/// Every change also sends the new settings to [`Config::subscribe`]rs.
pub struct Config {
    path: PathBuf,
    raw: serde_yaml::Value,
    settings: Arc<Settings>,
    /// derived from `settings`
    devices: MergedDevices,
    watch: watch::Sender<Arc<Settings>>,
    /// `ZIGBEE2MQTT_CONFIG_*` variables, applied over the file's settings
    env: EnvVars,
    /// the settings taken from `env`
    applied: Vec<Applied>,
    /// the files `!secret`-style references point to
    refs: RefFiles,
    /// a changed setting takes effect only after a restart
    restart_required: bool,
    dirty: bool,
    on_change: Option<Arc<Notify>>,
}

/// What the `ZIGBEE2MQTT_CONFIG_*` variables did ([`Config::env_notes`]).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct EnvNotes {
    /// the variables settings were taken from
    pub applied: Vec<String>,
    /// the variables no setting took
    pub unused: Vec<String>,
}

impl Config {
    /// The configuration of `path`, with the process's `ZIGBEE2MQTT_CONFIG_*` variables; what
    /// they did is in [`Config::env_notes`], for the log once it is set up.
    pub fn load(path: &Path) -> ConfigResult<Self> {
        Self::load_with_env(path, EnvVars::from_process())
    }

    /// What the `ZIGBEE2MQTT_CONFIG_*` variables did: the variables settings were taken from,
    /// and those no setting took (misspelled, or a setting zigbee2mqtt-rs doesn't use).
    pub fn env_notes(&self) -> EnvNotes {
        EnvNotes {
            applied: self.applied.iter().map(|a| a.var.clone()).collect(),
            unused: self.env.unused(&self.applied).map(String::from).collect(),
        }
    }

    /// [`Config::load`] with the given `ZIGBEE2MQTT_CONFIG_*` variables.
    pub fn load_with_env(path: &Path, env: EnvVars) -> ConfigResult<Self> {
        let raw = read_raw(path)?;
        let refs = RefFiles::load(&raw, &env, path)?;
        let (settings, applied) = settings_of(&raw, path, &env, &refs)?;
        let settings = Arc::new(settings);
        Ok(Self {
            path: path.to_path_buf(),
            raw,
            watch: watch::Sender::new(settings.clone()),
            devices: MergedDevices::of(&settings),
            settings,
            env,
            applied,
            refs,
            restart_required: false,
            dirty: false,
            on_change: None,
        })
    }

    /// The current settings.
    pub fn settings(&self) -> &Arc<Settings> {
        &self.settings
    }

    /// The settings from now on: the receiver sees every change.
    pub fn subscribe(&self) -> watch::Receiver<Arc<Settings>> {
        self.watch.subscribe()
    }

    /// Re-derives the settings from the changed document, marks it to be written and sends the
    /// new settings. Changes nothing when the document isn't valid settings.
    fn changed(&mut self) -> ConfigResult<()> {
        let (settings, applied) = settings_of(&self.raw, &self.path, &self.env, &self.refs)?;
        self.settings = Arc::new(settings);
        self.devices = MergedDevices::of(&self.settings);
        self.applied = applied;
        self.watch.send_replace(self.settings.clone());
        self.dirty = true;
        if let Some(n) = &self.on_change {
            n.notify_one();
        }
        Ok(())
    }

    /// [`Config::changed`], or `before` restored when the changed document isn't valid settings.
    fn commit(&mut self, before: serde_yaml::Value) -> ConfigResult<()> {
        let result = self.changed();
        if result.is_err() {
            self.raw = before;
        }
        result
    }

    /// Wakes `notify` on every change (the application's persistence).
    pub fn notify_changes(&mut self, notify: Arc<Notify>) {
        self.on_change = Some(notify);
    }

    /// The file to write when the configuration changed since the last call, and clears the
    /// dirty flag. Call [`Config::mark_dirty`] when writing it fails.
    pub fn take_dirty(&mut self) -> ConfigResult<Vec<FileWrite>> {
        if !std::mem::take(&mut self.dirty) {
            return Ok(vec![]);
        }
        // the referenced files first: configuration.yaml may name a new one
        let mut writes = self.refs.take_dirty()?;
        let yaml = serde_yaml::to_string(&self.raw).map_err(anyhow::Error::from)?;
        writes.push(FileWrite::new(self.path.clone(), yaml));
        Ok(writes)
    }

    pub fn mark_dirty(&mut self) {
        self.dirty = true;
        self.refs.mark_dirty();
    }

    /// Writes pending changes now (startup, tests).
    pub fn write_now(&mut self) -> ConfigResult<()> {
        for f in self.take_dirty()? {
            f.write()
                .map_err(|e| ConfigError::file(FileOp::Write, f.path(), e))?;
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

    pub fn friendly_name(&self, ieee: Ieee) -> String {
        let key = ieee.to_string();
        self.settings
            .devices
            .get(&key)
            .and_then(|d| d.friendly_name.clone())
            .unwrap_or(key)
    }

    /// zigbee2mqtt `settings.validate`: a device's `retention` (MQTT message expiry) needs
    /// MQTT 5.
    fn check_mqtt_retention(&self) -> ConfigResult<()> {
        if self.settings.mqtt.version == Some(5) {
            return Ok(());
        }
        let retention = |d: &DeviceSettings| {
            d.clone()
                .with_defaults(&self.settings.device_options)
                .delivery()
                .expiry
                .is_some_and(|r| r != 0)
        };
        if self.settings.devices.values().any(retention) {
            return Err(ConfigError::invalid(
                "MQTT retention requires protocol version 5",
            ));
        }
        Ok(())
    }

    /// A device's settings over `device_options` (zigbee2mqtt `settings.getDevice`).
    pub fn device(&self, ieee: Ieee) -> Arc<DeviceSettings> {
        self.devices.get(ieee)
    }

    /// Resolves an IEEE address or friendly name to the IEEE address of a configured device
    /// (zigbee2mqtt `settings.getDevice`: names are compared as strings).
    pub fn resolve(&self, id: &str) -> Option<Ieee> {
        let key = entry_key(&self.settings.devices, id, |d| d.friendly_name.as_deref())?;
        Ieee::parse_exact(key)
    }

    pub fn ensure_device(&mut self, ieee: Ieee) -> ConfigResult<()> {
        let key = ieee.to_string();
        if self.settings.devices.contains_key(&key) {
            return Ok(());
        }
        let devices = self.section("devices");
        let mut entry = serde_yaml::Mapping::new();
        entry.insert("friendly_name".into(), key.as_str().into());
        devices.insert(key.into(), serde_yaml::Value::Mapping(entry));
        self.changed()
    }

    /// zigbee2mqtt `addGroup` / `changeFriendlyName`: a new name is valid, and neither `getGroup`
    /// nor `getDevice` finds anything with it. So it can't be an ID or address in use either, nor
    /// the name that the renamed device or group already has.
    fn check_new_name(&self, name: &str) -> ConfigResult<()> {
        validate_friendly_name(name)?;
        let group = entry_key(&self.settings.groups, name, |g| g.friendly_name.as_deref());
        let device = entry_key(&self.settings.devices, name, |d| d.friendly_name.as_deref());
        if group.or(device).is_some() {
            return Err(ConfigError::NameInUse(name.into()));
        }
        Ok(())
    }

    pub fn rename_device(&mut self, ieee: Ieee, to: &str) -> ConfigResult<()> {
        self.check_new_name(to)?;
        self.set_friendly_name("devices", ieee.to_string(), to)
    }

    /// zigbee2mqtt `changeEntityOptions` of a device, see `set_entity_options`.
    pub fn set_device_options(
        &mut self,
        ieee: Ieee,
        options: &Map<String, Json>,
    ) -> ConfigResult<Changed> {
        self.set_entity_options::<DeviceSettings>("devices", ieee.to_string(), options)
    }

    /// The entry `key` of `section` (`devices` / `groups`), created when missing.
    fn entity(&mut self, section: &str, key: String) -> &mut serde_yaml::Value {
        self.section(section)
            .entry(key.into())
            .or_insert_with(|| serde_yaml::Value::Mapping(Default::default()))
    }

    fn set_friendly_name(&mut self, section: &str, key: String, to: &str) -> ConfigResult<()> {
        if let Some(m) = self.entity(section, key).as_mapping_mut() {
            m.insert("friendly_name".into(), to.into());
        }
        self.changed()
    }

    /// zigbee2mqtt `settings.changeEntityOptions`: merges `options` into the settings of a
    /// device or group (`S`) like `objectAssignDeep` (`null` removes a key), ignoring
    /// `friendly_name` and `devices`. Nothing is changed when the result would not be valid
    /// settings.
    fn set_entity_options<S: RequiresRestart>(
        &mut self,
        section: &str,
        key: String,
        options: &Map<String, Json>,
    ) -> ConfigResult<Changed> {
        let before = self.raw.clone();
        let mut options = options.clone();
        options.remove("friendly_name");
        options.remove("devices");
        let mut changed = vec![];
        merge_yaml(
            self.entity(section, key),
            &Json::Object(options),
            "",
            &mut changed,
        )?;
        if !changed.is_empty() {
            self.commit(before)?;
        }
        Ok(self.restart_if_needed::<S>(changed))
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

    /// Resolves a group ID or friendly name to the ID of a configured group (zigbee2mqtt
    /// `settings.getGroup`).
    pub fn resolve_group(&self, id: &str) -> Option<u16> {
        let key = entry_key(&self.settings.groups, id, |g| g.friendly_name.as_deref())?;
        key.parse().ok()
    }

    /// zigbee2mqtt `group.ensureInSettings`: a group of the database missing from the settings is
    /// added under its ID as name.
    pub fn ensure_group(&mut self, id: u16) -> ConfigResult<()> {
        if id == protocol::types::DEFAULT_BIND_GROUP_ID
            || self.settings.groups.contains_key(&id.to_string())
        {
            return Ok(());
        }
        self.add_group(&id.to_string(), Some(id)).map(|_| ())
    }

    /// zigbee2mqtt `settings.addGroup`: the lowest free ID unless one is given.
    pub fn add_group(&mut self, name: &str, id: Option<u16>) -> ConfigResult<u16> {
        self.check_new_name(name)?;
        let id = match id {
            Some(id) if self.settings.groups.contains_key(&id.to_string()) => {
                return Err(ConfigError::GroupIdInUse(id));
            }
            Some(id) => id,
            None => (1..=u16::MAX)
                .find(|i| !self.settings.groups.contains_key(&i.to_string()))
                .ok_or_else(|| ConfigError::Other(anyhow::anyhow!("no free group ID")))?,
        };
        let mut entry = serde_yaml::Mapping::new();
        entry.insert("friendly_name".into(), name.into());
        self.section("groups")
            .insert(id.to_string().into(), serde_yaml::Value::Mapping(entry));
        self.changed()?;
        Ok(id)
    }

    pub fn rename_group(&mut self, id: u16, to: &str) -> ConfigResult<()> {
        self.check_new_name(to)?;
        self.set_friendly_name("groups", id.to_string(), to)
    }

    /// zigbee2mqtt `changeEntityOptions` of a group, see `set_entity_options`.
    pub fn set_group_options(
        &mut self,
        id: u16,
        options: &Map<String, Json>,
    ) -> ConfigResult<Changed> {
        self.set_entity_options::<GroupSettings>("groups", id.to_string(), options)
    }

    pub fn remove_group(&mut self, id: u16) -> ConfigResult<()> {
        self.section("groups").remove(id.to_string());
        self.changed()
    }

    pub fn remove_device(&mut self, ieee: Ieee) -> ConfigResult<()> {
        self.section("devices").remove(ieee.to_string());
        self.changed()
    }

    /// zigbee2mqtt `settings.blockDevice`: appends the device to `blocklist`.
    pub fn block_device(&mut self, ieee: Ieee) -> ConfigResult<()> {
        let root = self.raw.as_mapping_mut().expect("root is a mapping");
        let list = root
            .entry("blocklist".into())
            .or_insert_with(|| serde_yaml::Value::Sequence(vec![]));
        if !list.is_sequence() {
            *list = serde_yaml::Value::Sequence(vec![]);
        }
        if let serde_yaml::Value::Sequence(items) = list {
            items.push(ieee.to_string().into());
        }
        self.changed()
    }

    /// `bridge/request/options`: merges `options` into the settings (`null` removes a key) and
    /// saves them; a setting `configuration.yaml` gives as a `!secret`-style reference is saved
    /// in the referenced file ([`Config::set_referenced`]). Nothing is changed when the result
    /// would not be valid settings.
    pub fn apply_options(&mut self, options: &Map<String, Json>) -> ConfigResult<Changed> {
        let (raw, refs) = (self.raw.clone(), self.refs.clone());
        let result = self.merge_options(options.clone());
        if result.is_err() {
            (self.raw, self.refs) = (raw, refs);
        }
        result
    }

    fn merge_options(&mut self, mut options: Map<String, Json>) -> ConfigResult<Changed> {
        let mut changed = self.set_referenced(&mut options)?;
        merge_yaml(&mut self.raw, &Json::Object(options), "", &mut changed)?;
        if changed.is_empty() {
            return Ok(Changed::default());
        }
        // a value set is a path of its own (`merge_yaml` goes into objects); removing one is
        // allowed, the default takes its place
        let file_only = changed.iter().find(|path| {
            let keys: Vec<_> = path.split('.').collect();
            Settings::file_only(&keys) && value_at(&self.raw, &keys).is_some()
        });
        if let Some(path) = file_only {
            let message = format!("Setting '{path}' can only be set in configuration.yaml");
            return Err(ConfigError::invalid(message));
        }
        // a variable would win over the new value as soon as the settings are derived again
        if let Some((path, var)) = self.env_overridden(&changed) {
            let message = format!(
                "Setting '{path}' is set by the environment variable {var}, it can't be changed"
            );
            return Err(ConfigError::invalid(message));
        }
        // zigbee2mqtt `apply`: the changed settings must match the schema, or nothing changes
        let (candidate, _) = settings_of(&self.raw, &self.path, &self.env, &self.refs)?;
        schema::first_error(&candidate, &self.raw)?;
        self.changed()?;
        Ok(self.restart_if_needed::<Settings>(changed))
    }

    /// Settings were changed that take effect only after a restart (zigbee2mqtt's
    /// `restartRequired`, set until the restart).
    pub fn restart_required(&self) -> bool {
        self.restart_required
    }

    /// The `changed` settings (dotted paths below `S`), noting whether one needs a restart.
    fn restart_if_needed<S: RequiresRestart>(&mut self, changed: Vec<String>) -> Changed {
        let restart = changed
            .iter()
            .any(|path| S::requires_restart(&path.split('.').collect::<Vec<_>>()));
        self.restart_required |= restart;
        Changed {
            paths: changed,
            restart,
        }
    }
}

/// What a change of the settings changed.
#[derive(Debug, Default)]
pub struct Changed {
    /// the changed settings, dotted paths
    pub paths: Vec<String>,
    /// one of them takes effect only after a restart (zigbee2mqtt's `requiresRestart`; only
    /// changed values count)
    pub restart: bool,
}

impl Config {
    /// The first of the `changed` settings (dotted paths) that a `ZIGBEE2MQTT_CONFIG_*` variable
    /// sets, or that contains one (`mqtt` removed while `mqtt.server` comes from a variable),
    /// with the variable's name.
    fn env_overridden<'a>(&'a self, changed: &'a [String]) -> Option<(&'a str, &'a str)> {
        let overlaps = |a: &str, b: &str| {
            a == b
                || a.strip_prefix(b).is_some_and(|r| r.starts_with('.'))
                || b.strip_prefix(a).is_some_and(|r| r.starts_with('.'))
        };
        changed.iter().find_map(|path| {
            self.applied
                .iter()
                .find(|a| overlaps(path, &a.path.join(".")))
                .map(|a| (path.as_str(), a.var.as_str()))
        })
    }
}

/// The value at a path of keys, unless there is none or it is `null`.
fn value_at<'a>(value: &'a serde_yaml::Value, keys: &[&str]) -> Option<&'a serde_yaml::Value> {
    let found = keys.iter().try_fold(value, |value, key| value.get(key))?;
    (!found.is_null()).then_some(found)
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

#[cfg(test)]
mod tests;
