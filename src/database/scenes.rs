//! Scenes stored with an endpoint: herdsman-converters `saveSceneState` / `getSceneState` /
//! `deleteSceneState` keep them in the endpoint's `meta.scenes`, keyed `"<sceneId>_<groupId>"`.

use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value as Json};

use super::EndpointRecord;

/// The key of a scene: its ID and the group it belongs to (0: the device's own scenes).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SceneKey {
    pub scene_id: u8,
    pub group_id: u16,
}

impl fmt::Display for SceneKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}_{}", self.scene_id, self.group_id)
    }
}

impl FromStr for SceneKey {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, ()> {
        let (scene, group) = s.split_once('_').ok_or(())?;
        Ok(Self {
            scene_id: scene.parse().map_err(drop)?,
            group_id: group.parse().map_err(drop)?,
        })
    }
}

/// A stored scene: its name (if given) and the state it restores.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct SceneRecord {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(default)]
    pub state: Map<String, Json>,
}

/// The state properties a scene keeps (herdsman-converters `saveSceneState`).
const SCENE_ATTRIBUTES: [&str; 5] = ["state", "brightness", "color", "color_temp", "color_mode"];

impl SceneRecord {
    /// A scene restoring the scene properties of `state`.
    pub fn new(name: Option<String>, state: &Map<String, Json>) -> Self {
        let state = state
            .iter()
            .filter(|(k, _)| SCENE_ATTRIBUTES.contains(&k.as_str()))
            .map(|(k, v)| (k.clone(), v.clone()))
            .collect();
        Self { name, state }
    }
}

/// A scene as zigbee2mqtt lists it in `bridge/devices` / `bridge/groups`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SceneInfo {
    pub id: u8,
    pub name: String,
}

/// zigbee2mqtt `getScenes`: the scenes of `group_id` (0: an endpoint's own) stored with
/// `endpoints`, by ascending ID (the last endpoint's name wins), unnamed ones as `Scene <id>`.
pub fn scene_list<'a>(
    endpoints: impl IntoIterator<Item = &'a EndpointRecord>,
    group_id: u16,
) -> Vec<SceneInfo> {
    let mut scenes = std::collections::BTreeMap::new();
    for endpoint in endpoints {
        for (key, record) in endpoint.scenes() {
            if key.group_id == group_id {
                let name = record
                    .name
                    .filter(|n| !n.is_empty())
                    .unwrap_or_else(|| format!("Scene {}", key.scene_id));
                scenes.insert(key.scene_id, name);
            }
        }
    }
    scenes
        .into_iter()
        .map(|(id, name)| SceneInfo { id, name })
        .collect()
}

impl EndpointRecord {
    fn scene_map(&self) -> Option<&Map<String, Json>> {
        self.meta.get("scenes").and_then(Json::as_object)
    }

    /// The stored scenes in order (malformed entries are skipped).
    pub fn scenes(&self) -> Vec<(SceneKey, SceneRecord)> {
        self.scene_map()
            .into_iter()
            .flatten()
            .filter_map(|(k, v)| {
                let key = k.parse().ok()?;
                let record = serde_json::from_value(v.clone()).ok()?;
                Some((key, record))
            })
            .collect()
    }

    /// herdsman-converters `getSceneState` (with the name).
    pub fn scene(&self, key: SceneKey) -> Option<SceneRecord> {
        let value = self.scene_map()?.get(&key.to_string())?;
        serde_json::from_value(value.clone()).ok()
    }

    /// herdsman-converters `saveSceneState`.
    pub fn save_scene(&mut self, key: SceneKey, record: &SceneRecord) {
        let scenes = self
            .meta
            .entry("scenes")
            .or_insert_with(|| Json::Object(Map::new()));
        if !scenes.is_object() {
            *scenes = Json::Object(Map::new());
        }
        if let (Json::Object(scenes), Ok(value)) = (scenes, serde_json::to_value(record)) {
            scenes.insert(key.to_string(), value);
        }
    }

    /// herdsman-converters `deleteSceneState`: the scene `key`, or all scenes for `None`.
    /// Returns whether the endpoint had scenes (herdsman only saves the endpoint then).
    pub fn delete_scenes(&mut self, key: Option<SceneKey>) -> bool {
        let Some(Json::Object(scenes)) = self.meta.get_mut("scenes") else {
            return false;
        };
        match key {
            Some(key) => {
                scenes.shift_remove(&key.to_string());
            }
            None => scenes.clear(),
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn endpoint(meta: Json) -> EndpointRecord {
        serde_json::from_value(json!({"epId": 1, "meta": meta})).unwrap()
    }

    #[test]
    fn scenes_are_kept_in_meta_like_herdsman_converters() {
        let mut ep = endpoint(json!({}));
        let state = json!({"state": "ON", "brightness": 200, "linkquality": 80, "color_temp": 300});
        let key = SceneKey {
            scene_id: 3,
            group_id: 0,
        };
        ep.save_scene(key, &SceneRecord::new(None, state.as_object().unwrap()));
        assert_eq!(
            serde_json::to_value(&ep.meta).unwrap(),
            json!({"scenes": {"3_0": {"state": {"state": "ON", "brightness": 200, "color_temp": 300}}}})
        );
        let named = SceneKey {
            scene_id: 1,
            group_id: 5,
        };
        ep.save_scene(
            named,
            &SceneRecord::new(Some("Evening".into()), &Map::new()),
        );
        assert_eq!(ep.scene(named).unwrap().name.as_deref(), Some("Evening"));
        let keys: Vec<String> = ep.scenes().iter().map(|(k, _)| k.to_string()).collect();
        assert_eq!(keys, ["3_0", "1_5"]);

        assert!(ep.delete_scenes(Some(key)));
        assert!(ep.scene(key).is_none());
        assert!(ep.delete_scenes(None));
        assert_eq!(
            serde_json::to_value(&ep.meta).unwrap(),
            json!({"scenes": {}})
        );
        // without scenes nothing changes
        assert!(!endpoint(json!({})).delete_scenes(None));
    }

    #[test]
    fn scene_list_is_zigbee2mqtts_get_scenes() {
        let a = endpoint(json!({"scenes": {
            "5_0": {"name": "Own", "state": {}},
            "3_7": {"state": {}},
            "1_7": {"name": "First", "state": {}},
        }}));
        let b = endpoint(json!({"scenes": {"3_7": {"name": "Named", "state": {}}}}));
        let names = |l: Vec<SceneInfo>| l.into_iter().map(|s| (s.id, s.name)).collect::<Vec<_>>();
        assert_eq!(names(scene_list([&a], 0)), [(5, "Own".to_string())]);
        assert_eq!(
            names(scene_list([&a, &b], 7)),
            [(1, "First".to_string()), (3, "Named".to_string())]
        );
        assert_eq!(names(scene_list([&a], 7))[1].1, "Scene 3");
    }

    #[test]
    fn malformed_scene_entries_are_skipped() {
        let ep =
            endpoint(json!({"scenes": {"x": {}, "2_0": {"name": "A", "state": {}}, "3_1": 5}}));
        let scenes = ep.scenes();
        assert_eq!(scenes.len(), 1);
        assert_eq!(scenes[0].0.to_string(), "2_0");
    }
}
