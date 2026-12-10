//! `<group>/set` and `<group>/get`: a member's converters build the requests, sent to the group.

use std::sync::Arc;

use serde_json::{Map, Value as Json};

use crate::App;
use devices::{
    ConvertError, ConvertTarget, Definition, Fields, GroupMemberMeta, GroupMeta, Meta, Payload,
    Registry,
};
use model::database::DeviceRecord;
use protocol::types::OnOff;
use zigbee::{CoreResult, KeyError, Target, TargetMember};

/// A member device of a group with its definition.
type Member = (Arc<DeviceRecord>, Arc<Definition>);

/// The target of the actions a member's converter built for the group.
fn group_target(id: u16, dev: &Arc<DeviceRecord>, def: &Arc<Definition>) -> Target {
    Target::Group {
        id,
        member: Arc::new(TargetMember {
            device: dev.clone(),
            definition: def.clone(),
        }),
    }
}

impl App {
    /// A group as its members' converters see it: the member devices with a definition (each
    /// once), and herdsman's group entity (every member endpoint with its definition's meta,
    /// the group's `meta`).
    fn group_entity(&self, id: u16) -> (Vec<Member>, GroupMeta) {
        let mut devices: Vec<(Arc<DeviceRecord>, Option<Arc<Definition>>)> = vec![];
        let mut endpoints = vec![];
        for m in self.zigbee.group_members(id) {
            let known = devices
                .iter()
                .position(|(d, _)| d.ieee_addr == m.device_ieee_addr);
            let index = match known {
                Some(i) => i,
                None => {
                    let Some(dev) = self.zigbee.device(m.device_ieee_addr) else {
                        continue;
                    };
                    let def = self.zigbee.definition_for(&dev);
                    devices.push((dev, def));
                    devices.len() - 1
                }
            };
            let (device, def) = &devices[index];
            endpoints.push(GroupMemberMeta {
                device: device.clone(),
                endpoint: m.endpoint_id,
                flags: def
                    .as_ref()
                    .map(|d| d.flags_for(device))
                    .unwrap_or_default(),
            });
        }
        let members = devices
            .into_iter()
            .filter_map(|(dev, def)| Some((dev, def?)))
            .collect();
        let meta = (self.zigbee).read(|v| v.db.group(id).map(|g| g.meta.clone()));
        (
            members,
            GroupMeta {
                id,
                members: endpoints,
                meta: meta.unwrap_or_default(),
            },
        )
    }

    /// `<group>/set` (zigbee2mqtt `publish.ts` for a group): each key is converted by the first
    /// member whose definition handles it, the resulting requests go to the group as multicast,
    /// and the optimistic state goes to the group and its members.
    pub async fn set_group(&self, id: u16, values: Map<String, Json>) -> CoreResult<()> {
        let (members, group) = self.group_entity(id);
        let settings = self.group_settings(id);
        let state = self.group_state(id);
        let store = self.lock().states.store().clone();
        let off = values.get_on_off("state") == Some(OnOff::Off);
        let is_state = |k: &str| ["state", "brightness", "brightness_percent"].contains(&k);
        let mut entries: Vec<(&String, &Json)> = values.iter().collect();
        entries.sort_by_key(|(k, _)| is_state(k) == off);
        // (member, converter) already used
        let mut used: Vec<(usize, usize)> = vec![];
        let mut to_publish = Payload::new();
        let mut errors = vec![];
        for (key, value) in entries {
            let found = members.iter().enumerate().find_map(|(i, (dev, def))| {
                let routed = self.zigbee.registry().route(def, dev, None, key).ok()?;
                routed.converter.map(|c| (i, c, routed))
            });
            let Some((member, index, routed)) = found else {
                errors.push(KeyError::new(key, value, ConvertError::NoConverter));
                continue;
            };
            if used.contains(&(member, index)) {
                continue;
            }
            used.push((member, index));
            let (dev, def) = &members[member];
            let message = Registry::strip_endpoint(&values, routed.endpoint_name.as_deref());
            let meta = Meta::new(def, dev, &store, &settings.options, &state)
                .for_set(&message)
                .with_endpoint(routed.endpoint_name.as_deref())
                .with_target(ConvertTarget::Group(&group));
            let result = match self
                .zigbee
                .registry()
                .run_set(def, index, &routed.key, value, &meta)
            {
                Ok(r) => r,
                Err(e) => {
                    errors.push(KeyError::new(key, value, e));
                    continue;
                }
            };
            let target = group_target(id, dev, def);
            // the converter's state, then what its continuations returned
            let mut state = result.state;
            let mut failed = false;
            for action in &result.actions {
                match self.zigbee.execute_on(&target, action).await {
                    Ok(continued) => state.extend(continued),
                    Err(e) => {
                        errors.push(KeyError::new(key, value, anyhow::Error::from(e)));
                        failed = true;
                        break;
                    }
                }
            }
            if !failed {
                to_publish.extend(state);
            }
        }
        if !to_publish.is_empty() && settings.optimistic() {
            self.publish_group_state(id, to_publish.clone());
            self.sync_members_from_group(id, &to_publish);
        }
        KeyError::result(errors)
    }

    /// `<group>/get`: the read requests of the first member handling each key, sent to the group
    /// (the members answer one by one, their states are updated by the answers). A key that
    /// fails doesn't stop the others.
    pub async fn get_group(&self, id: u16, keys: Vec<String>) -> CoreResult<()> {
        let (members, group) = self.group_entity(id);
        let state = self.group_state(id);
        let store = self.lock().states.store().clone();
        let empty = Json::String(String::new());
        let message: Payload = keys.iter().map(|k| (k.clone(), empty.clone())).collect();
        let mut errors = vec![];
        for key in &keys {
            let Some((dev, def, routed)) = members.iter().find_map(|(dev, def)| {
                let routed = self.zigbee.registry().route(def, dev, None, key).ok()?;
                routed.converter.map(|_| (dev, def, routed))
            }) else {
                errors.push(KeyError::new(key, &empty, ConvertError::NoConverter));
                continue;
            };
            let options = self.group_settings(id).options;
            let meta = Meta::new(def, dev, &store, &options, &state)
                .for_set(&message)
                .with_endpoint(routed.endpoint_name.as_deref())
                .with_target(ConvertTarget::Group(&group));
            let target = group_target(id, dev, def);
            let actions = match self.zigbee.registry().convert_get(def, &routed.key, &meta) {
                Ok(a) => a,
                Err(e) => {
                    errors.push(KeyError::new(key, &empty, e));
                    continue;
                }
            };
            for action in &actions {
                if let Err(e) = self.zigbee.execute_on(&target, action).await {
                    errors.push(KeyError::new(key, &empty, anyhow::Error::from(e)));
                    break;
                }
            }
        }
        KeyError::result(errors)
    }
}
