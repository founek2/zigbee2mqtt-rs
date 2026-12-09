//! The optimistic group state: group -> members and members -> group.

use std::collections::HashSet;

use serde_json::Value as Json;

use crate::app::App;
use crate::app::AppEvent;
use crate::database::GroupMember;
use crate::devices::Payload;
use protocol::types::{EntityId, Ieee, OnOff};

/// Properties shared between a group and its members (zigbee2mqtt `STATE_PROPERTIES`).
const GROUP_PROPERTIES: &[&str] = &["state", "brightness", "color_temp", "color", "color_mode"];

/// The state keys of a group update a member takes (the ones its exposes have).
fn member_update(update: &Payload, exposed: &HashSet<String>) -> Payload {
    update
        .iter()
        .filter(|(k, _)| GROUP_PROPERTIES.contains(&k.as_str()))
        .filter(|(k, _)| *k == "state" || *k == "color_mode" || exposed.contains(k.as_str()))
        .map(|(k, v)| (k.clone(), v.clone()))
        .collect()
}

/// Property names of a definition's exposes (features of composites included).
fn exposed_properties(exposes: &Json) -> HashSet<String> {
    fn walk(e: &Json, out: &mut HashSet<String>) {
        for key in ["property", "name"] {
            if let Some(p) = e.get(key).and_then(Json::as_str) {
                out.insert(p.to_string());
            }
        }
        for f in e
            .get("features")
            .and_then(Json::as_array)
            .into_iter()
            .flatten()
        {
            walk(f, out);
        }
    }
    let mut out = HashSet::new();
    for e in exposes.as_array().into_iter().flatten() {
        walk(e, &mut out);
    }
    out
}

fn is_on(v: Option<&Json>) -> bool {
    v.and_then(Json::as_str).and_then(|s| s.parse().ok()) == Some(OnOff::On)
}

impl App {
    /// Merges `update` into the cached group state and publishes the full state.
    pub fn publish_group_state(&self, id: u16, update: Payload) {
        let state = self.cache_state(EntityId::Group(id), update);
        self.emit(AppEvent::GroupStateChanged { id, state });
    }

    /// zigbee2mqtt groups extension, device -> group: a member's change of a group property
    /// updates the optimistic groups it is in. Turning off turns the group off only when all
    /// members are off (unless `off_state: last_member_state`).
    pub(in crate::app) fn sync_groups_from_member(&self, ieee: Ieee, update: &Payload) {
        let shared: Payload = update
            .iter()
            .filter(|(k, _)| GROUP_PROPERTIES.contains(&k.as_str()))
            .map(|(k, v)| (k.clone(), v.clone()))
            .collect();
        if shared.is_empty() {
            return;
        }
        // the device's groups with their members, from the core first (the locks aren't nested)
        let groups: Vec<(u16, Vec<GroupMember>)> = self.zigbee.read(|v| {
            (v.db.groups_of(ieee, None).into_iter())
                .map(|id| {
                    (
                        id,
                        v.db.group(id)
                            .map(|g| g.members.clone())
                            .unwrap_or_default(),
                    )
                })
                .collect()
        });
        let updates: Vec<(u16, Payload)> = {
            let inner = self.lock();
            groups
                .into_iter()
                .filter_map(|(id, members)| {
                    let settings = inner.config.group(id);
                    if !settings.optimistic() {
                        return None;
                    }
                    let mut payload = shared.clone();
                    if payload.contains_key("state")
                        && !is_on(payload.get("state"))
                        && settings.off_when_all_members_off()
                    {
                        let others_on = members.iter().any(|m| {
                            m.device_ieee_addr != ieee
                                && is_on(
                                    inner
                                        .states
                                        .get(m.device_ieee_addr)
                                        .and_then(|s| s.get("state")),
                                )
                        });
                        if others_on {
                            payload.remove("state");
                        }
                    }
                    let current = inner.states.get(EntityId::Group(id));
                    let changed = payload
                        .iter()
                        .any(|(k, v)| current.and_then(|c| c.get(k)) != Some(v));
                    (changed && !payload.is_empty()).then_some((id, payload))
                })
                .collect()
        };
        for (id, payload) in updates {
            self.publish_group_state(id, payload);
        }
    }

    /// Group -> members: the members take the group properties they expose.
    pub(super) fn sync_members_from_group(&self, id: u16, update: &Payload) {
        let members = self.zigbee.group_members(id);
        let mut done = HashSet::new();
        for m in members {
            if !done.insert(m.device_ieee_addr) {
                continue;
            }
            let Some(dev) = self.zigbee.device(m.device_ieee_addr) else {
                continue;
            };
            let Some(def) = self.zigbee.definition_for(&dev) else {
                continue;
            };
            let settings = self.device_settings(dev.ieee_addr);
            let exposes = def.exposes_with_linkquality(Some(&dev), &settings.options);
            let exposed = exposed_properties(&serde_json::to_value(exposes).unwrap_or_default());
            let payload = member_update(update, &exposed);
            if !payload.is_empty() {
                self.publish_member_state(dev.ieee_addr, payload);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn members_take_the_properties_they_expose() {
        let exposes = json!([
            {"type": "light", "features": [{"name": "state", "property": "state"}, {"name": "brightness", "property": "brightness"}]},
            {"type": "numeric", "name": "power", "property": "power"},
        ]);
        let exposed = exposed_properties(&exposes);
        let update: Payload =
            json!({"state": "ON", "brightness": 10, "color_temp": 300, "power": 5})
                .as_object()
                .unwrap()
                .clone();
        assert_eq!(
            Json::Object(member_update(&update, &exposed)),
            json!({"state": "ON", "brightness": 10})
        );
    }
}
