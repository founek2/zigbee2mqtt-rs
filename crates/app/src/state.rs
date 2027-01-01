//! The state cache: device and group state, persisted in `state-v2.json`: `{id: {property: {"value": value,
//! "timestamp": epoch_ms}}}` (`id` is a device's IEEE address or a group ID), the time each
//! property was last updated (reported by the device or set optimistically).
//!
//! zigbee2mqtt's `state.json` (`{ieee: {property: value}}`) is only read, when there is no
//! `state-v2.json` yet (a zigbee2mqtt data directory): its properties get the file's
//! modification time. It is never written here (the settings migration to version 5 clears its
//! OTA states, as zigbee2mqtt's does).
//!
//! [`StateCache`] also holds what else is kept per device between messages: the converters'
//! store (herdsman-converters `globalStore`) and the time of the last message (`elapsed`).

use std::borrow::Borrow;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::SystemTime;

use anyhow::Result;
use serde_json::{Map, Value as Json, json};

use devices::{DeviceStore, Fields, Payload};
use model::util::FileWrite;
use protocol::types::{EntityId, Ieee};

/// Property values per device or group.
type Values = HashMap<EntityId, Payload>;
/// Update time (epoch ms) per device or group and property.
type Timestamps = HashMap<EntityId, HashMap<String, i64>>;

/// The device or group a key of the file names; other keys are dropped (logged).
fn entity_id(key: &str, path: &Path) -> Option<EntityId> {
    let id = key.parse().ok();
    if id.is_none() {
        tracing::warn!("Ignoring '{key}' in {}", path.display());
    }
    id
}

/// `state-v2.json` next to `state.json`.
pub fn v2_path(state_path: &Path) -> PathBuf {
    state_path.with_file_name("state-v2.json")
}

fn modified_ms(path: &Path) -> Option<i64> {
    let t = std::fs::metadata(path).ok()?.modified().ok()?;
    i64::try_from(t.duration_since(SystemTime::UNIX_EPOCH).ok()?.as_millis()).ok()
}

fn read_json(path: &Path) -> Option<Map<String, Json>> {
    let text = std::fs::read_to_string(path).ok()?;
    match serde_json::from_str::<Json>(&text) {
        Ok(Json::Object(m)) => Some(m),
        Ok(_) | Err(_) => {
            tracing::warn!("Ignoring invalid {}", path.display());
            None
        }
    }
}

/// Splits `state-v2.json` content into values and timestamps.
fn parse_v2(m: Map<String, Json>, path: &Path) -> (Values, Timestamps) {
    let (mut values, mut timestamps) = (Values::new(), Timestamps::new());
    for (key, props) in m {
        let Json::Object(props) = props else { continue };
        let Some(id) = entity_id(&key, path) else {
            continue;
        };
        let (v, t) = (
            values.entry(id).or_default(),
            timestamps.entry(id).or_default(),
        );
        for (prop, entry) in props {
            let Json::Object(mut entry) = entry else {
                continue;
            };
            v.insert(prop.clone(), entry.remove("value").unwrap_or(Json::Null));
            if let Some(ts) = entry.get_i64("timestamp") {
                t.insert(prop, ts);
            }
        }
    }
    (values, timestamps)
}

/// Loads `state-v2.json`, or zigbee2mqtt's `state.json` when there is no `state-v2.json` (see
/// the module documentation).
fn load(state_path: &Path) -> (Values, Timestamps) {
    let v2 = v2_path(state_path);
    if v2.exists() {
        return read_json(&v2).map(|m| parse_v2(m, &v2)).unwrap_or_default();
    }
    let Some(v1) = read_json(state_path) else {
        return Default::default();
    };
    let time = modified_ms(state_path).unwrap_or_else(model::util::now_ms);
    let mut values = Values::new();
    let mut timestamps = Timestamps::new();
    for (key, props) in v1 {
        let Json::Object(props) = props else { continue };
        let Some(id) = entity_id(&key, state_path) else {
            continue;
        };
        let ts = props.keys().map(|prop| (prop.clone(), time)).collect();
        timestamps.insert(id, ts);
        values.insert(id, props);
    }
    (values, timestamps)
}

/// `state-v2.json` (values with timestamps).
fn files<P: Borrow<Payload>>(
    state_path: &Path,
    values: &HashMap<EntityId, P>,
    timestamps: &Timestamps,
) -> Result<Vec<FileWrite>> {
    let v2: Map<String, Json> = values
        .iter()
        .map(|(id, props)| {
            let ts = timestamps.get(id);
            let entries: Map<String, Json> = props
                .borrow()
                .iter()
                .map(|(prop, value)| {
                    let t = ts.and_then(|t| t.get(prop)).copied();
                    (prop.clone(), json!({"value": value, "timestamp": t}))
                })
                .collect();
            (id.to_string(), Json::Object(entries))
        })
        .collect();
    Ok(vec![FileWrite::new(
        v2_path(state_path),
        serde_json::to_string_pretty(&v2)?,
    )])
}

/// The cached device and group state with its update times (persisted to `state-v2.json`), the
/// converters' store and the time of each device's last message.
pub struct StateCache {
    path: PathBuf,
    /// snapshots: readers clone the `Arc`, a change copies a state only while one is held
    values: HashMap<EntityId, Arc<Payload>>,
    timestamps: Timestamps,
    /// converter state per device (herdsman-converters `globalStore`), shared with the
    /// converters' script engine
    store: Arc<DeviceStore>,
    /// time (epoch ms) of each device's last converted message (`advanced.elapsed`)
    last_message: HashMap<Ieee, i64>,
    /// the last state a member gave each group (zigbee2mqtt groups `lastOptimisticState`)
    last_optimistic: HashMap<u16, Payload>,
    dirty: bool,
}

impl StateCache {
    /// Loads `state-v2.json`, or `state.json` without one (missing or invalid files give an
    /// empty state). `store` is the converters' store (the registry's).
    pub fn load(state_path: &Path, store: Arc<DeviceStore>) -> Self {
        let (mut values, mut timestamps) = load(state_path);
        // files written before transient properties were filtered may still hold them
        for state in values.values_mut() {
            state.retain(|key, _| !is_cache_ignored(key));
        }
        for state in timestamps.values_mut() {
            state.retain(|key, _| !is_cache_ignored(key));
        }
        Self {
            path: state_path.to_path_buf(),
            values: values
                .into_iter()
                .map(|(id, v)| (id, Arc::new(v)))
                .collect(),
            timestamps,
            store,
            last_message: HashMap::new(),
            last_optimistic: HashMap::new(),
            dirty: false,
        }
    }

    pub fn get(&self, id: impl Into<EntityId>) -> Option<&Arc<Payload>> {
        self.values.get(&id.into())
    }

    /// The converters' store.
    pub fn store(&self) -> &Arc<DeviceStore> {
        &self.store
    }

    /// Notes a converted message of `ieee` at `now`: the time since the previous one
    /// (zigbee2mqtt `elapsed`), `None` for the first.
    pub(super) fn elapsed(&mut self, ieee: Ieee, now: i64) -> Option<i64> {
        let previous = self.last_message.insert(ieee, now)?;
        Some(now - previous)
    }

    /// Merges `update` into the state of `id` (zigbee2mqtt `cache_state`) and returns the
    /// message to publish: the merged state including `update`'s transient properties (`action`,
    /// ...), which are not kept in the cache (zigbee2mqtt `CACHE_IGNORE_PROPERTIES`).
    pub fn merge(&mut self, id: impl Into<EntityId>, update: Payload, now: i64) -> Payload {
        let id = id.into();
        self.dirty = true;
        let timestamps = self.timestamps.entry(id).or_default();
        let state = Arc::make_mut(self.values.entry(id).or_default());
        let mut message = state.clone();
        for (key, value) in update {
            merge_value(&mut message, &key, value.clone());
            if !is_cache_ignored(&key) {
                timestamps.insert(key.clone(), now);
                merge_value(state, &key, value);
            }
        }
        message
    }

    /// Forgets a device or group that left or was removed: its state, and for a device its
    /// converters' store and last message.
    pub fn forget(&mut self, id: impl Into<EntityId>) {
        let id = id.into();
        self.dirty = true;
        self.values.remove(&id);
        self.timestamps.remove(&id);
        match id {
            EntityId::Device(ieee) => {
                self.store.clear(ieee);
                self.last_message.remove(&ieee);
            }
            EntityId::Group(group) => {
                self.last_optimistic.remove(&group);
            }
        }
    }

    /// The last state a member gave group `id`, unless the group changed since.
    pub fn last_optimistic(&self, id: u16) -> Option<&Payload> {
        self.last_optimistic.get(&id)
    }

    /// `payload` is what a member gave group `id`; `None`: the group changed itself.
    pub fn set_last_optimistic(&mut self, id: u16, payload: Option<Payload>) {
        match payload {
            Some(p) => self.last_optimistic.insert(id, p),
            None => self.last_optimistic.remove(&id),
        };
    }

    /// Changes the state of one device or group in place.
    pub fn edit(&mut self, id: impl Into<EntityId>, f: impl FnOnce(&mut Payload)) {
        if let Some(state) = self.values.get_mut(&id.into()) {
            self.dirty = true;
            f(Arc::make_mut(state));
        }
    }

    /// Changes the state of every device and group in place.
    pub fn edit_all(&mut self, mut f: impl FnMut(&mut Payload)) {
        self.dirty = true;
        for state in self.values.values_mut() {
            f(Arc::make_mut(state));
        }
    }

    /// The files to write when the state changed since the last call, and clears the dirty
    /// flag. Call [`StateCache::mark_dirty`] when writing them fails.
    pub fn take_dirty(&mut self) -> Result<Vec<FileWrite>> {
        if !std::mem::take(&mut self.dirty) {
            return Ok(vec![]);
        }
        files(&self.path, &self.values, &self.timestamps)
    }

    pub fn mark_dirty(&mut self) {
        self.dirty = true;
    }
}

/// zigbee2mqtt `objectAssignDeep`: objects are merged recursively, arrays and scalars replace.
fn merge_value(target: &mut Payload, key: &str, value: Json) {
    match (target.get_mut(key), value) {
        (Some(Json::Object(existing)), Json::Object(update)) => {
            for (k, v) in update {
                merge_value(existing, &k, v);
            }
        }
        (_, value) => {
            target.insert(key.to_string(), value);
        }
    }
}

/// zigbee2mqtt `CACHE_IGNORE_PROPERTIES`: published, never cached.
fn is_cache_ignored(key: &str) -> bool {
    matches!(
        key,
        "action"
            | "button"
            | "button_left"
            | "button_right"
            | "forgotten"
            | "keyerror"
            | "step_size"
            | "transition_time"
            | "group_list"
            | "group_capacity"
            | "no_occupancy_since"
            | "step_mode"
            | "elapsed"
            | "from_side"
            | "to_side"
            | "illuminance_lux"
    ) || key.starts_with("action_")
}

#[cfg(test)]
mod tests {
    use super::*;
    use protocol::types::Ieee;

    const DEVICE: EntityId = EntityId::Device(Ieee(0x0012_4b00_0000_0001));

    #[test]
    fn nested_objects_are_merged_like_zigbee2mqtt() {
        let dir = std::env::temp_dir().join(format!("z2m-rs-state-deep-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let mut states = StateCache::load(&dir.join("state.json"), Arc::default());
        let p = |j: serde_json::Value| j.as_object().unwrap().clone();
        states.merge(DEVICE, p(serde_json::json!({"wifi_config": {"ssid": "home", "enabled": true}, "list": [1, 2]})), 1);
        let m = states.merge(
            DEVICE,
            p(serde_json::json!({"wifi_config": {"static_ip": "10.0.0.2"}, "list": [3]})),
            2,
        );
        assert_eq!(
            serde_json::Value::Object(m),
            serde_json::json!({"wifi_config": {"ssid": "home", "enabled": true, "static_ip": "10.0.0.2"}, "list": [3]})
        );
    }

    #[test]
    fn transient_properties_are_published_but_not_cached() {
        let dir =
            std::env::temp_dir().join(format!("z2m-rs-state-transient-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let mut states = StateCache::load(&dir.join("state.json"), Arc::default());
        let update = |pairs: &[(&str, serde_json::Value)]| {
            pairs
                .iter()
                .map(|(k, v)| (k.to_string(), v.clone()))
                .collect::<Payload>()
        };
        let m = states.merge(
            DEVICE,
            update(&[
                ("action", "single".into()),
                ("battery", 90.into()),
                ("action_group", 1.into()),
            ]),
            1,
        );
        assert_eq!(m["action"], "single");
        assert_eq!(m["action_group"], 1);
        assert_eq!(
            **states.get(DEVICE).unwrap(),
            update(&[("battery", 90.into())])
        );
        let m = states.merge(DEVICE, update(&[("linkquality", 100.into())]), 2);
        assert!(!m.contains_key("action"), "{m:?}");
    }

    fn dir(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("z2m-rs-state-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    fn map(j: Json) -> Payload {
        j.as_object().cloned().unwrap()
    }

    #[test]
    fn saves_only_state_v2_and_roundtrips() {
        let d = dir("roundtrip");
        let path = d.join("state.json");
        let values = Values::from([
            (DEVICE, map(json!({"state": "ON", "power": 12.5}))),
            (EntityId::Group(5), map(json!({"state": "OFF"}))),
        ]);
        let ts = Timestamps::from([
            (
                DEVICE,
                HashMap::from([("state".to_string(), 1000), ("power".to_string(), 2000)]),
            ),
            (
                EntityId::Group(5),
                HashMap::from([("state".to_string(), 3000)]),
            ),
        ]);
        for f in files(&path, &values, &ts).unwrap() {
            f.write().unwrap();
        }
        assert!(!path.exists(), "state.json is never written");
        let v2: Json =
            serde_json::from_str(&std::fs::read_to_string(d.join("state-v2.json")).unwrap())
                .unwrap();
        assert_eq!(
            v2,
            json!({
                "0x00124b0000000001": {"state": {"value": "ON", "timestamp": 1000}, "power": {"value": 12.5, "timestamp": 2000}},
                "5": {"state": {"value": "OFF", "timestamp": 3000}},
            })
        );
        assert_eq!(load(&path), (values, ts));
        let _ = std::fs::remove_dir_all(d);
    }

    /// A device that left or was removed leaves nothing behind: state, converter store, last
    /// message.
    #[test]
    fn forget_drops_everything_kept_about_a_device() {
        let d = dir("forget");
        let mut states = StateCache::load(&d.join("state.json"), Arc::default());
        let EntityId::Device(ieee) = DEVICE else {
            unreachable!()
        };
        states.merge(DEVICE, map(json!({"state": "ON"})), 1);
        states.store().with(ieee, "key", |v: &mut u8| *v = 7);
        assert_eq!(states.elapsed(ieee, 1000), None);
        assert_eq!(states.elapsed(ieee, 1500), Some(500));
        let snapshot = states.get(DEVICE).unwrap().clone();
        states.edit(DEVICE, |s| {
            s.insert("state".into(), json!("OFF"));
        });
        assert_eq!(snapshot["state"], "ON", "a snapshot doesn't change");
        states.forget(DEVICE);
        assert!(states.get(DEVICE).is_none());
        assert_eq!(states.store().get(ieee, "key", |v: &u8| *v), None);
        assert_eq!(states.elapsed(ieee, 2000), None);
        let _ = std::fs::remove_dir_all(d);
    }

    #[test]
    fn migrates_from_zigbee2mqtt_state_json() {
        let d = dir("migrate");
        let path = d.join("state.json");
        // keys that are neither a group ID nor an IEEE address as herdsman writes it are dropped
        std::fs::write(
            &path,
            r#"{"0x00124b0000000001": {"state": "OFF"}, "5": {"state": "ON"}, "0x01": {}, "0x00124B0000000002": {}}"#,
        )
        .unwrap();
        let (values, ts) = load(&path);
        assert_eq!(values.len(), 2, "{values:?}");
        assert_eq!(values[&DEVICE], map(json!({"state": "OFF"})));
        assert_eq!(values[&EntityId::Group(5)], map(json!({"state": "ON"})));
        assert_eq!(ts[&DEVICE]["state"], modified_ms(&path).unwrap());
        let _ = std::fs::remove_dir_all(d);
    }

    #[test]
    fn state_json_is_ignored_when_state_v2_exists() {
        let d = dir("v2wins");
        let path = d.join("state.json");
        std::fs::write(
            v2_path(&path),
            r#"{"0x00124b0000000001": {"state": {"value": "ON", "timestamp": 1000}}}"#,
        )
        .unwrap();
        // e.g. zigbee2mqtt ran on the data directory afterwards
        std::fs::write(
            &path,
            r#"{"0x00124b0000000001": {"state": "OFF", "power": 7}, "0x00124b0000000002": {}}"#,
        )
        .unwrap();
        let (values, ts) = load(&path);
        assert_eq!(
            values,
            Values::from([(DEVICE, map(json!({"state": "ON"})))])
        );
        assert_eq!(ts[&DEVICE]["state"], 1000);
        let _ = std::fs::remove_dir_all(d);
    }
}
