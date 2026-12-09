//! The scenes stored with endpoints ([`Action::Scene`](crate::devices::Action::Scene)):
//! herdsman-converters `saveSceneState` / `deleteSceneState` on the endpoint a scene converter
//! sent to, or on every member endpoint of a group.

use crate::core::execute::Target;
use crate::core::{ControllerEvent, Zigbee};
use crate::database::{Change, EndpointRecord, SceneInfo, SceneRecord, scene_list};
use crate::devices::{Payload, SceneChange, SceneState};
use crate::types::EntityId;

impl Zigbee {
    /// Applies `change` to the scenes of the device's `endpoint` or of every member endpoint of
    /// the group, then announces the change.
    pub(super) fn change_scenes(
        &self,
        target: &Target,
        endpoint: Option<u8>,
        change: &SceneChange,
    ) {
        let (owner, endpoints) = match target {
            Target::Device(ieee) => {
                let Some(ep) = endpoint else {
                    tracing::warn!("{ieee}: a scene change without an endpoint is ignored");
                    return;
                };
                (EntityId::Device(*ieee), vec![(*ieee, ep)])
            }
            Target::Group { id, .. } => {
                let members = self.group_members(*id);
                let endpoints = members
                    .into_iter()
                    .map(|m| (m.device_ieee_addr, m.endpoint_id))
                    .collect();
                (EntityId::Group(*id), endpoints)
            }
        };
        for (ieee, ep) in endpoints {
            let current = matches!(
                change,
                SceneChange::Save {
                    state: SceneState::Current,
                    ..
                }
            )
            .then(|| self.host().state(EntityId::Device(ieee)));
            self.update_device(ieee, Change::Structural, |d| {
                if let Some(record) = d.endpoints.get_mut(&ep) {
                    apply(record, change, current.as_deref());
                }
            });
        }
        self.emit(ControllerEvent::ScenesChanged(owner));
    }

    /// The scenes of a group stored with its member endpoints (zigbee2mqtt `getScenes(group)`).
    pub fn group_scenes(&self, id: u16) -> Vec<SceneInfo> {
        let members = self.group_members(id);
        let devices: Vec<_> = members
            .iter()
            .filter_map(|m| Some((self.device(m.device_ieee_addr)?, m.endpoint_id)))
            .collect();
        let endpoints = devices.iter().filter_map(|(d, ep)| d.endpoints.get(ep));
        scene_list(endpoints, id)
    }
}

/// One endpoint's part of a [`SceneChange`]; `current` is its device's state for
/// [`SceneState::Current`].
fn apply(endpoint: &mut EndpointRecord, change: &SceneChange, current: Option<&Payload>) {
    match change {
        SceneChange::Save { key, name, state } => {
            let empty = Payload::new();
            let state = match state {
                SceneState::Given(state) => state,
                SceneState::Current => current.unwrap_or(&empty),
            };
            endpoint.save_scene(*key, &SceneRecord::new(name.clone(), state));
        }
        SceneChange::Delete(key) => {
            endpoint.delete_scenes(*key);
        }
        SceneChange::Rename { key, name } => {
            if let Some(mut scene) = endpoint.scene(*key) {
                scene.name.clone_from(name);
                endpoint.save_scene(*key, &scene);
            }
        }
    }
}
