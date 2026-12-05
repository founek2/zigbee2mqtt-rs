//! The scenes stored with endpoints ([`Action::Scene`](crate::devices::Action::Scene)):
//! herdsman-converters `saveSceneState` / `deleteSceneState` on the endpoint a scene converter
//! sent to, or on every member endpoint of a group.

use crate::database::{EndpointRecord, SceneInfo, SceneRecord, scene_list};
use crate::devices::{Payload, SceneChange, SceneState};
use crate::herdsman::execute::Target;
use crate::herdsman::{Controller, ControllerEvent, SceneOwner};

impl Controller {
    /// Applies `change` to the scenes of the device's endpoint (`None`: its first endpoint) or of
    /// every member endpoint of the group, then announces the change.
    pub(super) fn change_scenes(
        &self,
        target: &Target,
        endpoint: Option<u8>,
        change: &SceneChange,
    ) {
        let (owner, endpoints) = match target {
            Target::Device(ieee) => {
                let Some(dev) = self.device(ieee) else {
                    return;
                };
                let ep = endpoint
                    .or_else(|| dev.ep_list.first().copied())
                    .unwrap_or(1);
                (SceneOwner::Device(ieee.clone()), vec![(ieee.clone(), ep)])
            }
            Target::Group { id, .. } => {
                let members = self.member_endpoints(*id);
                let endpoints = members
                    .into_iter()
                    .map(|m| (m.device_ieee_addr, m.endpoint_id))
                    .collect();
                (SceneOwner::Group(*id), endpoints)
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
            .then(|| self.state(&ieee));
            self.update_device(&ieee, |d| {
                if let Some(record) = d.endpoints.get_mut(&ep.to_string()) {
                    apply(record, change, current.as_ref());
                }
            });
        }
        self.emit(ControllerEvent::ScenesChanged(owner));
    }

    /// The scenes of a group stored with its member endpoints (zigbee2mqtt `getScenes(group)`).
    pub fn group_scenes(&self, id: u16) -> Vec<SceneInfo> {
        let members = self.member_endpoints(id);
        let devices: Vec<_> = members
            .iter()
            .filter_map(|m| Some((self.device(&m.device_ieee_addr)?, m.endpoint_id)))
            .collect();
        let endpoints = devices
            .iter()
            .filter_map(|(d, ep)| d.endpoints.get(&ep.to_string()));
        scene_list(endpoints, id)
    }

    /// zigbee2mqtt `result.membersState`: the members' optimistic states, when the group is
    /// optimistic.
    pub(super) fn publish_members_state(&self, id: u16, states: &[(String, Payload)]) {
        if !self.group_settings(id).optimistic() {
            return;
        }
        for (ieee, state) in states.iter().filter(|(_, s)| !s.is_empty()) {
            self.publish_state(ieee, state.clone());
        }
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
