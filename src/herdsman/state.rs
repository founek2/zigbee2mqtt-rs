//! Persistent device state in `state-v2.json`: `{ieee: {property: {"value": value, "timestamp":
//! epoch_ms}}}`, the time each property was last updated (reported by the device or set
//! optimistically).
//!
//! zigbee2mqtt's `state.json` (`{ieee: {property: value}}`) is only read, when there is no
//! `state-v2.json` yet (a zigbee2mqtt data directory): its properties get the file's
//! modification time. It is never written.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use anyhow::Result;
use serde_json::{Map, Value as Json, json};

use crate::devices::{Fields, Payload};
use crate::util::FileWrite;

/// Property values per device (IEEE address).
pub type Values = HashMap<String, Payload>;
/// Update time (epoch ms) per device and property.
pub type Timestamps = HashMap<String, HashMap<String, i64>>;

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
fn parse_v2(m: Map<String, Json>) -> (Values, Timestamps) {
    let (mut values, mut timestamps) = (Values::new(), Timestamps::new());
    for (ieee, props) in m {
        let Json::Object(props) = props else { continue };
        let (v, t) = (
            values.entry(ieee.clone()).or_default(),
            timestamps.entry(ieee).or_default(),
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
pub fn load(state_path: &Path) -> (Values, Timestamps) {
    let v2 = v2_path(state_path);
    if v2.exists() {
        return read_json(&v2).map(parse_v2).unwrap_or_default();
    }
    let Some(v1) = read_json(state_path) else {
        return Default::default();
    };
    let time = modified_ms(state_path).unwrap_or_else(crate::util::now_ms);
    let mut values = Values::new();
    let mut timestamps = Timestamps::new();
    for (ieee, props) in v1 {
        let Json::Object(props) = props else { continue };
        let ts = props.keys().map(|prop| (prop.clone(), time)).collect();
        timestamps.insert(ieee.clone(), ts);
        values.insert(ieee, props);
    }
    (values, timestamps)
}

/// `state-v2.json` (values with timestamps).
fn files(state_path: &Path, values: &Values, timestamps: &Timestamps) -> Result<Vec<FileWrite>> {
    let v2: Map<String, Json> = values
        .iter()
        .map(|(ieee, props)| {
            let ts = timestamps.get(ieee);
            let entries: Map<String, Json> = props
                .iter()
                .map(|(prop, value)| {
                    let t = ts.and_then(|t| t.get(prop)).copied();
                    (prop.clone(), json!({"value": value, "timestamp": t}))
                })
                .collect();
            (ieee.clone(), Json::Object(entries))
        })
        .collect();
    Ok(vec![FileWrite::new(
        v2_path(state_path),
        serde_json::to_string_pretty(&v2)?,
    )])
}

/// The cached device state with its update times, persisted to `state-v2.json`.
pub struct StateStore {
    path: PathBuf,
    values: Values,
    timestamps: Timestamps,
    dirty: bool,
}

impl StateStore {
    /// Loads `state-v2.json`, or `state.json` without one (missing or invalid files give an
    /// empty state).
    pub fn load(state_path: &Path) -> Self {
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
            values,
            timestamps,
            dirty: false,
        }
    }

    pub fn get(&self, ieee: &str) -> Option<&Payload> {
        self.values.get(ieee)
    }

    /// Merges `update` into the state of `ieee` (zigbee2mqtt `cache_state`) and returns the
    /// message to publish: the merged state including `update`'s transient properties (`action`,
    /// ...), which are not kept in the cache (zigbee2mqtt `CACHE_IGNORE_PROPERTIES`).
    pub fn merge(&mut self, ieee: &str, update: Payload, now: i64) -> Payload {
        self.dirty = true;
        let timestamps = self.timestamps.entry(ieee.to_string()).or_default();
        let state = self.values.entry(ieee.to_string()).or_default();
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

    pub fn remove(&mut self, ieee: &str) {
        self.dirty = true;
        self.values.remove(ieee);
        self.timestamps.remove(ieee);
    }

    /// Changes the state of every device in place.
    /// Changes the state of one device in place.
    pub fn edit(&mut self, ieee: &str, f: impl FnOnce(&mut Payload)) {
        if let Some(state) = self.values.get_mut(ieee) {
            self.dirty = true;
            f(state);
        }
    }

    pub fn edit_all(&mut self, mut f: impl FnMut(&mut Payload)) {
        self.dirty = true;
        self.values.values_mut().for_each(&mut f);
    }

    /// The files to write when the state changed since the last call, and clears the dirty
    /// flag. Call [`StateStore::mark_dirty`] when writing them fails.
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
    #[test]
    fn nested_objects_are_merged_like_zigbee2mqtt() {
        let dir = std::env::temp_dir().join(format!("z2m-rs-state-deep-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let mut states = StateStore::load(&dir.join("state.json"));
        let p = |j: serde_json::Value| j.as_object().unwrap().clone();
        states.merge("0x1", p(serde_json::json!({"wifi_config": {"ssid": "home", "enabled": true}, "list": [1, 2]})), 1);
        let m = states.merge(
            "0x1",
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
        let mut states = StateStore::load(&dir.join("state.json"));
        let update = |pairs: &[(&str, serde_json::Value)]| {
            pairs
                .iter()
                .map(|(k, v)| (k.to_string(), v.clone()))
                .collect::<Payload>()
        };
        let m = states.merge(
            "0x1",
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
            states.get("0x1").unwrap(),
            &update(&[("battery", 90.into())])
        );
        let m = states.merge("0x1", update(&[("linkquality", 100.into())]), 2);
        assert!(!m.contains_key("action"), "{m:?}");
    }
    use super::*;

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
        let values = Values::from([(
            "0x01".to_string(),
            map(json!({"state": "ON", "power": 12.5})),
        )]);
        let ts = Timestamps::from([(
            "0x01".to_string(),
            HashMap::from([("state".to_string(), 1000), ("power".to_string(), 2000)]),
        )]);
        for f in files(&path, &values, &ts).unwrap() {
            f.write().unwrap();
        }
        assert!(!path.exists(), "state.json is never written");
        let v2: Json =
            serde_json::from_str(&std::fs::read_to_string(d.join("state-v2.json")).unwrap())
                .unwrap();
        assert_eq!(
            v2,
            json!({"0x01": {"state": {"value": "ON", "timestamp": 1000}, "power": {"value": 12.5, "timestamp": 2000}}})
        );
        assert_eq!(load(&path), (values, ts));
        let _ = std::fs::remove_dir_all(d);
    }

    #[test]
    fn migrates_from_zigbee2mqtt_state_json() {
        let d = dir("migrate");
        let path = d.join("state.json");
        std::fs::write(&path, r#"{"0x01": {"state": "OFF"}}"#).unwrap();
        let (values, ts) = load(&path);
        assert_eq!(values["0x01"], map(json!({"state": "OFF"})));
        assert_eq!(ts["0x01"]["state"], modified_ms(&path).unwrap());
        let _ = std::fs::remove_dir_all(d);
    }

    #[test]
    fn state_json_is_ignored_when_state_v2_exists() {
        let d = dir("v2wins");
        let path = d.join("state.json");
        std::fs::write(
            v2_path(&path),
            r#"{"0x01": {"state": {"value": "ON", "timestamp": 1000}}}"#,
        )
        .unwrap();
        // e.g. zigbee2mqtt ran on the data directory afterwards
        std::fs::write(
            &path,
            r#"{"0x01": {"state": "OFF", "power": 7}, "0x02": {}}"#,
        )
        .unwrap();
        let (values, ts) = load(&path);
        assert_eq!(
            values,
            Values::from([("0x01".into(), map(json!({"state": "ON"})))])
        );
        assert_eq!(ts["0x01"]["state"], 1000);
        let _ = std::fs::remove_dir_all(d);
    }
}
