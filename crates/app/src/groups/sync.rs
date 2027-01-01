//! The optimistic group state, zigbee2mqtt's groups extension (`onStateChange`): a member's
//! change goes to its groups, a group's change to its members and their other groups.

use std::sync::Arc;

use serde_json::Value as Json;

use crate::App;
use crate::AppEvent;
use devices::{Definition, Payload};
use model::database::{DeviceRecord, GroupMember};
use protocol::js;
use protocol::types::{EntityId, Ieee};

/// zigbee2mqtt `STATE_PROPERTIES`: the properties a group shares with its members.
const STATE_PROPERTIES: &[&str] = &["state", "brightness", "color_temp", "color", "color_mode"];

/// zigbee2mqtt `STATE_PROPERTIES[key](value, exposes)`: whether a member with `exposes` takes
/// the group's `key`. Only a light's features count.
fn member_takes(key: &str, value: &Json, exposes: &Json) -> bool {
    let light_has = |feature: &dyn Fn(&str) -> bool| {
        (exposes.as_array().into_iter().flatten())
            .filter(|e| e.get("type").and_then(Json::as_str) == Some("light"))
            .flat_map(|e| {
                e.get("features")
                    .and_then(Json::as_array)
                    .into_iter()
                    .flatten()
            })
            .filter_map(|f| f.get("name").and_then(Json::as_str))
            .any(feature)
    };
    match key {
        "state" => true,
        "brightness" => light_has(&|n| n == "brightness"),
        "color_temp" => light_has(&|n| n == "color_temp"),
        "color" => light_has(&|n| n == "color_xy" || n == "color_hs"),
        "color_mode" => {
            let mode = js::string(value);
            let named = format!("color_{mode}");
            light_has(&|n| n == named || (mode == "color_temp" && n == "color_temp"))
        }
        _ => false,
    }
}

/// A group member as zigbee2mqtt resolves it: the device, its definition and its settings.
struct Member {
    endpoint: u8,
    device: Arc<DeviceRecord>,
    definition: Option<Arc<Definition>>,
    disabled: bool,
}

impl Member {
    /// zigbee2mqtt `device.endpointName(member)` (`default` is no name).
    fn endpoint_name(&self) -> Option<String> {
        let def = self.definition.as_ref()?;
        (def.endpoints.name_of(Some(&self.device), self.endpoint)).filter(|n| n != "default")
    }

    /// The state key of the member endpoint (`areAllMembersOffOrClosed`): `state_<endpoint>`
    /// for a multi endpoint definition, unless `state` is published without it.
    fn state_key(&self) -> String {
        let multi = self.definition.as_ref().is_some_and(|d| {
            d.endpoints.multi_endpoint && !d.endpoints.skip.iter().any(|s| s == "state")
        });
        match self.endpoint_name().filter(|_| multi) {
            Some(name) => format!("state_{name}"),
            None => "state".into(),
        }
    }
}

/// `payload.state` turns a group off (or closes it).
fn turns_off(payload: &Payload) -> bool {
    matches!(
        payload.get("state").and_then(Json::as_str),
        Some("OFF" | "CLOSE")
    )
}

impl App {
    /// Merges `update` into the cached group state and publishes the full state; its members
    /// and their other groups follow (zigbee2mqtt `onStateChange` of a group).
    pub fn publish_group_state(&self, id: u16, update: Payload) {
        self.publish_group_optimistic(id, update.clone());
        self.sync_members_from_group(id, &update);
    }

    /// [`Self::publish_group_state`] without its members following (zigbee2mqtt's reason
    /// `groupOptimistic`).
    fn publish_group_optimistic(&self, id: u16, update: Payload) {
        let state = self.cache_state(EntityId::Group(id), update);
        self.emit(AppEvent::GroupStateChanged { id, state });
    }

    /// The members of group `id`, resolved (members whose device is gone are left out).
    fn members(&self, id: u16) -> Vec<Member> {
        let members: Vec<GroupMember> = self.zigbee.group_members(id);
        (members.into_iter())
            .filter_map(|m| {
                let device = self.zigbee.device(m.device_ieee_addr)?;
                let definition = self.zigbee.definition_for(&device);
                let disabled = self.device_settings(device.ieee_addr).disabled == Some(true);
                Some(Member {
                    endpoint: m.endpoint_id,
                    device,
                    definition,
                    disabled,
                })
            })
            .collect()
    }

    /// zigbee2mqtt `shouldPublishPayloadForGroup`: a payload that turns the group off goes to it
    /// only once every member is off (or closed), unless `off_state: last_member_state`.
    fn should_publish(&self, id: u16, payload: &Payload) -> bool {
        if !turns_off(payload) || !self.lock().config.group(id).off_when_all_members_off() {
            return true;
        }
        // `areAllMembersOffOrClosed`
        let members = self.members(id);
        let inner = self.lock();
        !members.iter().any(|m| {
            let state = inner.states.get(m.device.ieee_addr);
            let value = state
                .and_then(|s| s.get(&m.state_key()))
                .and_then(Json::as_str);
            matches!(value, Some("ON" | "OPEN"))
        })
    }

    /// The optimistic groups (all of them, `optimistic` unless set to false) of a member
    /// endpoint.
    fn optimistic_groups_of(&self, ieee: Ieee, endpoint: u8) -> Vec<u16> {
        let groups = self.zigbee.read(|v| v.db.groups_of(ieee, Some(endpoint)));
        let inner = self.lock();
        (groups.into_iter())
            .filter(|id| inner.config.group(*id).optimistic())
            .collect()
    }

    /// zigbee2mqtt groups extension, member -> groups: the group properties of `update`
    /// (an endpoint's `state_<endpoint>` as `state`) go to the optimistic groups that have
    /// that endpoint, unless a group got the same from a member last.
    pub(crate) fn sync_groups_from_member(&self, ieee: Ieee, update: &Payload) {
        let Some(device) = self.zigbee.device(ieee) else {
            return;
        };
        let definition = self.zigbee.definition_for(&device);
        let endpoints = definition.as_ref().map(|d| &d.endpoints);
        let names = endpoints
            .map(|e| e.names(Some(&device)))
            .unwrap_or_default();
        let mut payload = Payload::new();
        let mut endpoint_name = None;
        for (key, value) in update {
            let mut key = key.as_str();
            if let Some(name) = names.iter().find(|n| key.ends_with(&format!("_{n}"))) {
                key = &key[..key.len() - name.len() - 1];
                endpoint_name = Some(name.as_str());
            }
            if STATE_PROPERTIES.contains(&key) {
                payload.insert(key.to_string(), value.clone());
            }
        }
        if payload.is_empty() {
            return;
        }
        let names = devices::EndpointNames::default();
        let endpoint = endpoints.unwrap_or(&names).endpoint(&device, endpoint_name);
        let Some(endpoint) = endpoint else {
            return;
        };
        for id in self.optimistic_groups_of(ieee, endpoint) {
            let same = self.lock().states.last_optimistic(id) == Some(&payload);
            if !same && self.should_publish(id, &payload) {
                (self.lock().states).set_last_optimistic(id, Some(payload.clone()));
                self.publish_group_optimistic(id, payload.clone());
            }
        }
    }

    /// zigbee2mqtt groups extension, group -> members: each member endpoint takes the group
    /// properties its exposes have (with its endpoint name), disabled members aside; then the
    /// members' other optimistic groups take the change.
    fn sync_members_from_group(&self, id: u16, update: &Payload) {
        let payload: Payload = (update.iter())
            .filter(|(k, _)| STATE_PROPERTIES.contains(&k.as_str()))
            .map(|(k, v)| (k.clone(), v.clone()))
            .collect();
        if payload.is_empty() {
            return;
        }
        self.lock().states.set_last_optimistic(id, None);
        let mut others = vec![];
        for member in self.members(id) {
            // zigbee2mqtt can't read the exposes of a device without a definition
            let (true, Some(def)) = (!member.disabled, &member.definition) else {
                continue;
            };
            let ieee = member.device.ieee_addr;
            let settings = self.device_settings(ieee);
            let exposes = def.exposes_with_linkquality(Some(&member.device), &settings.options);
            let exposes = serde_json::to_value(exposes).unwrap_or_default();
            let suffix = member
                .endpoint_name()
                .map(|n| format!("_{n}"))
                .unwrap_or_default();
            let member_payload: Payload = (payload.iter())
                .filter(|(k, v)| member_takes(k, v, &exposes))
                .map(|(k, v)| (format!("{k}{suffix}"), v.clone()))
                .collect();
            self.publish_member_state(ieee, member_payload);
            for group in self.optimistic_groups_of(ieee, member.endpoint) {
                if group != id && !others.contains(&group) && self.should_publish(group, &payload) {
                    others.push(group);
                }
            }
        }
        for group in others {
            self.publish_group_optimistic(group, payload.clone());
        }
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    /// zigbee2mqtt `STATE_PROPERTIES`: a light's features decide; `color_mode` by its value.
    #[test]
    fn members_take_what_their_light_has() {
        let color_temp_light = json!([
            {"type": "light", "features": [{"name": "state"}, {"name": "brightness"}, {"name": "color_temp"}]},
            {"type": "numeric", "name": "color", "property": "color"},
        ]);
        let takes = |k, v| member_takes(k, &v, &color_temp_light);
        assert!(takes("state", json!("ON")));
        assert!(takes("brightness", json!(10)));
        assert!(takes("color_temp", json!(300)));
        assert!(!takes("color", json!({"x": 0.5})), "not a light's feature");
        assert!(takes("color_mode", json!("color_temp")));
        assert!(!takes("color_mode", json!("xy")));
        assert!(!takes("power", json!(5)));
        let switch = json!([{"type": "switch", "features": [{"name": "state"}]}]);
        assert!(member_takes("state", &json!("ON"), &switch));
        assert!(!member_takes("brightness", &json!(10), &switch));
    }
}
