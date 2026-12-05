//! herdsman-converters' scene converters (`scene_store`, `scene_recall`, `scene_add`,
//! `scene_remove`, `scene_remove_all`, `scene_rename`), which `prepareDefinition` puts ahead of
//! every definition's own. The scenes are kept with the endpoint (`meta.scenes`, see
//! [`crate::database::SceneRecord`]) or with every member endpoint of a group.

mod add;

use std::sync::Arc;

use anyhow::{Result, anyhow, bail};
use serde_json::{Value as Json, json};

use crate::database::SceneKey;
use crate::devices::light::{color_temp_range, sync_color_state};
use crate::devices::utils::{assert_number, assert_object};
use crate::devices::{
    Action, ConvertTarget, DefinitionFlags, GroupMeta, Payload, SceneChange, SceneState, SetImpl,
    SetMeta, SetResult, ToZigbee, ZclAction,
};
use crate::protocol::zcl::specific::ClusterCommand;
use crate::protocol::zcl::specific::gen_scenes::{Recall, Remove, RemoveAll, Store};

/// `Zcl.Status.SUCCESS`
const SUCCESS: u8 = 0x00;
/// `Zcl.Status.NOT_FOUND` / `INVALID_FIELD`, also accepted when `scene_add` removes the scene
const NOT_FOUND: u8 = 0x8b;
const INVALID_FIELD: u8 = 0x85;

/// genOnOff, genLevelCtrl, closuresWindowCovering, lightingColorCtrl
const ON_OFF: u16 = 6;
const LEVEL: u16 = 8;
const WINDOW_COVERING: u16 = 258;
const COLOR: u16 = 768;

/// The scene converters in herdsman's order; `flags` is the definition's meta.
pub fn scene_to_zigbee(flags: DefinitionFlags) -> Vec<ToZigbee> {
    vec![
        converter("scene_store", Arc::new(store)),
        converter("scene_recall", Arc::new(recall)),
        converter("scene_add", Arc::new(move |v, m| add::add(v, m, flags))),
        converter("scene_remove", Arc::new(remove)),
        converter("scene_remove_all", Arc::new(remove_all)),
        converter("scene_rename", Arc::new(rename)),
    ]
}

type Convert = Arc<dyn Fn(&Json, &SetMeta) -> Result<SetResult> + Send + Sync>;

fn converter(key: &'static str, convert: Convert) -> ToZigbee {
    ToZigbee {
        keys: vec![key.into()],
        set: Some(SetImpl::Native(Arc::new(move |_, value, set| {
            convert(value, set)
        }))),
        ..ToZigbee::default()
    }
}

/// herdsman's `entity` of a scene converter.
#[derive(Clone, Copy)]
enum Entity<'a> {
    Endpoint(u8),
    Group(&'a GroupMeta),
}

impl<'a> Entity<'a> {
    fn of(set: &SetMeta<'a>) -> Self {
        match set.target {
            ConvertTarget::Group(group) => Self::Group(group),
            ConvertTarget::Endpoint(Some(ep)) => Self::Endpoint(ep),
            ConvertTarget::Endpoint(None) => {
                Self::Endpoint(set.meta.device.ep_list.first().copied().unwrap_or(1))
            }
        }
    }

    /// `entity.groupID` of a group
    fn group_id(self) -> Option<u16> {
        match self {
            Self::Group(group) => Some(group.id),
            Self::Endpoint(_) => None,
        }
    }

    /// The endpoint of [`Action::Scene`] (a group: its members).
    fn endpoint(self) -> Option<u8> {
        match self {
            Self::Endpoint(ep) => Some(ep),
            Self::Group(_) => None,
        }
    }

    /// The group ID of the scene: the group's, else the message's `group_id` (default 0).
    fn scene_group(self, value: &Json) -> Result<u16> {
        if let Some(id) = self.group_id() {
            return Ok(id);
        }
        match value.get("group_id").filter(|v| !v.is_null()) {
            None => Ok(0),
            Some(v) => {
                let id = assert_number(v, Some("group_id"))?;
                integer(id).ok_or_else(|| anyhow!("Invalid group_id '{v}'"))
            }
        }
    }

    /// herdsman `getMetaValue(entity, meta.mapped, key, "allEqual", false)`.
    fn flag(self, own: DefinitionFlags, get: fn(DefinitionFlags) -> bool) -> bool {
        match self {
            Self::Endpoint(_) => get(own),
            Self::Group(group) => {
                let mut values = group.members.iter().map(|m| get(m.flags));
                let first = values.next().unwrap_or(false);
                values.all(|v| v == first) && first
            }
        }
    }
}

/// A number that is an integer in the range of `T`.
fn integer<T: TryFrom<i64>>(n: f64) -> Option<T> {
    if n.fract() != 0.0 {
        return None;
    }
    #[expect(
        clippy::cast_possible_truncation,
        reason = "an integral value; out of range ones are rejected by try_from"
    )]
    T::try_from(n as i64).ok()
}

/// `utils.assertNumber(sceneid, property)` of a scene ID.
fn scene_id(value: &Json, property: Option<&str>) -> Result<u8> {
    let id = assert_number(value, property)?;
    integer(id).ok_or_else(|| anyhow!("Invalid scene ID '{value}'"))
}

/// The key of a scene being created: ID 0 of group 0 is the global scene of genOnOff.
fn new_scene_key(scene_id: u8, group_id: u16) -> Result<SceneKey> {
    if scene_id == 0 && group_id == 0 {
        bail!("Scene ID 0 cannot be used with group ID 0 (reserved).");
    }
    Ok(SceneKey { scene_id, group_id })
}

/// The command answered with a status that must be one of `accept` (herdsman-converters
/// checking `response.status`; a group gets it without waiting).
fn checked<C: ClusterCommand>(command: &C, accept: &[u8], error: &str) -> Action {
    let action = ZclAction::cluster_command(command);
    match C::RESPONSE {
        Some(response) => Action::ExpectStatus {
            action: Box::new(action),
            response,
            accept: accept.to_vec(),
            error: error.into(),
        },
        None => action.into(),
    }
}

fn result(actions: Vec<Action>) -> SetResult {
    SetResult {
        actions,
        state: Payload::new(),
    }
}

fn name_of(value: &Json) -> Option<String> {
    value.get("name").and_then(Json::as_str).map(String::from)
}

/// `tz.scene_store`: `ID` or `{ID, name?, group_id?}`.
fn store(value: &Json, set: &SetMeta) -> Result<SetResult> {
    let entity = Entity::of(set);
    let (id, name) = match value {
        Json::Object(o) => (o.get("ID").unwrap_or(&Json::Null), name_of(value)),
        other => (other, None),
    };
    let group_id = entity.scene_group(value)?;
    let key = new_scene_key(scene_id(id, Some("ID"))?, group_id)?;
    let store = Store {
        groupid: key.group_id,
        sceneid: key.scene_id,
    };
    Ok(result(vec![
        checked(&store, &[SUCCESS], "Scene add not successful"),
        Action::Scene {
            endpoint: entity.endpoint(),
            change: SceneChange::Save {
                key,
                name,
                state: SceneState::Current,
            },
        },
    ]))
}

/// `tz.scene_recall`: the scene's command, then the state it restores (a group: each member's).
fn recall(value: &Json, set: &SetMeta) -> Result<SetResult> {
    let entity = Entity::of(set);
    let key = SceneKey {
        scene_id: scene_id(value, None)?,
        group_id: entity.group_id().unwrap_or(0),
    };
    let recall = Recall {
        groupid: key.group_id,
        sceneid: key.scene_id,
        transition_time: Some(0xffff),
    };
    let mut actions = vec![ZclAction::cluster_command(&recall).into()];
    let recalled = |device: &crate::database::DeviceRecord, ep: u8| {
        let scene = device.endpoints.get(&ep.to_string())?.scene(key)?;
        Some(recalled_state(scene.state, set))
    };
    let unknown = |ieee: &str| {
        tracing::warn!("Unknown scene was recalled for {ieee}, can't restore state.");
        Payload::new()
    };
    match entity {
        Entity::Group(group) => {
            let states = group
                .members
                .iter()
                .map(|m| {
                    let ieee = &m.device.ieee_addr;
                    let state = recalled(&m.device, m.endpoint).unwrap_or_else(|| unknown(ieee));
                    (ieee.clone(), state)
                })
                .collect();
            actions.push(Action::MembersState(states));
            Ok(result(actions))
        }
        Entity::Endpoint(ep) => {
            let state = recalled(set.meta.device, ep)
                .unwrap_or_else(|| unknown(&set.meta.device.ieee_addr));
            Ok(SetResult { actions, state })
        }
    }
}

/// A recalled scene's state with `color_mode` (when it was saved without) and the color
/// properties synced (`libColor.syncColorState`).
fn recalled_state(mut state: Payload, set: &SetMeta) -> Payload {
    if !state.contains_key("color_mode") {
        let mode = if state.contains_key("color_temp") {
            Some("color_temp")
        } else {
            state
                .get("color")
                .map(|c| if c.get("x").is_some() { "xy" } else { "hs" })
        };
        if let Some(mode) = mode {
            state.insert("color_mode".into(), json!(mode));
        }
    }
    let synced = sync_color_state(
        &state,
        set.meta.state,
        color_temp_range(set),
        set.meta.options,
    );
    state.extend(synced);
    state
}

/// `tz.scene_remove`: the scene ID.
fn remove(value: &Json, set: &SetMeta) -> Result<SetResult> {
    let entity = Entity::of(set);
    let key = SceneKey {
        scene_id: scene_id(value, None)?,
        group_id: entity.group_id().unwrap_or(0),
    };
    let remove = Remove {
        groupid: key.group_id,
        sceneid: key.scene_id,
    };
    Ok(result(vec![
        checked(&remove, &[SUCCESS], "Scene remove not successful"),
        Action::Scene {
            endpoint: entity.endpoint(),
            change: SceneChange::Delete(Some(key)),
        },
    ]))
}

/// `tz.scene_remove_all`: any value.
fn remove_all(_: &Json, set: &SetMeta) -> Result<SetResult> {
    let entity = Entity::of(set);
    let remove = RemoveAll {
        groupid: entity.group_id().unwrap_or(0),
    };
    Ok(result(vec![
        checked(&remove, &[SUCCESS], "Scene remove all not successful"),
        Action::Scene {
            endpoint: entity.endpoint(),
            change: SceneChange::Delete(None),
        },
    ]))
}

/// `tz.scene_rename`: `{ID, name, group_id?}`, only the stored name changes.
fn rename(value: &Json, set: &SetMeta) -> Result<SetResult> {
    assert_object(value, None)?;
    let entity = Entity::of(set);
    let group_id = entity.scene_group(value)?;
    let key = value
        .get("ID")
        .and_then(Json::as_f64)
        .and_then(integer)
        .map(|scene_id| SceneKey { scene_id, group_id });
    if let Entity::Endpoint(ep) = entity {
        let known = key.is_some_and(|key| {
            set.meta
                .device
                .endpoints
                .get(&ep.to_string())
                .is_some_and(|e| e.scene(key).is_some())
        });
        if !known {
            bail!("No such scene in device meta data");
        }
    }
    let Some(key) = key else {
        return Ok(result(vec![]));
    };
    Ok(result(vec![Action::Scene {
        endpoint: entity.endpoint(),
        change: SceneChange::Rename {
            key,
            name: name_of(value),
        },
    }]))
}
