//! `<group>/set` and `<group>/get`: a member's converters build the requests, sent to the group.

use std::sync::Arc;

use anyhow::{Result, bail};
use serde_json::{Map, Value as Json};

use crate::database::DeviceRecord;
use crate::devices::{
    ConvertTarget, Definition, DefinitionFlags, GroupMemberMeta, GroupMeta, Meta, Payload, Registry,
};
use crate::herdsman::execute::{GroupMember as TargetMember, Target};
use crate::herdsman::{Controller, no_converter, publish_failed};

/// The target of the actions a member's converter built for the group.
fn group_target(id: u16, dev: &DeviceRecord, def: &Arc<Definition>) -> Target {
    Target::Group {
        id,
        member: Arc::new(TargetMember {
            device: dev.clone(),
            definition: def.clone(),
        }),
    }
}

impl Controller {
    /// Member devices of a group with their definitions (members without one are skipped).
    pub(super) fn group_members(&self, id: u16) -> Vec<(DeviceRecord, Arc<Definition>)> {
        let members = self.member_endpoints(id);
        let mut out: Vec<(DeviceRecord, Arc<Definition>)> = vec![];
        for m in members {
            if out.iter().any(|(d, _)| d.ieee_addr == m.device_ieee_addr) {
                continue;
            }
            if let Some(dev) = self.device(&m.device_ieee_addr)
                && let Some(def) = self.definition_for(&dev)
            {
                out.push((dev, def));
            }
        }
        out
    }

    /// herdsman's group entity for the converters: its ID and member endpoints, with their
    /// devices' definition meta.
    fn group_meta(&self, id: u16, members: &[(DeviceRecord, Arc<Definition>)]) -> GroupMeta {
        let endpoints = self.member_endpoints(id);
        let members = endpoints
            .into_iter()
            .filter_map(|m| {
                let device = match members
                    .iter()
                    .find(|(d, _)| d.ieee_addr == m.device_ieee_addr)
                {
                    Some((d, def)) => (d.clone(), def.flags),
                    None => (
                        self.device(&m.device_ieee_addr)?,
                        DefinitionFlags::default(),
                    ),
                };
                Some(GroupMemberMeta {
                    device: device.0,
                    endpoint: m.endpoint_id,
                    flags: device.1,
                })
            })
            .collect();
        GroupMeta { id, members }
    }

    /// `<group>/set` (zigbee2mqtt `publish.ts` for a group): each key is converted by the first
    /// member whose definition handles it, the resulting requests go to the group as multicast,
    /// and the optimistic state goes to the group and its members.
    pub async fn set_group(self: &Arc<Self>, id: u16, values: Map<String, Json>) -> Result<()> {
        let members = self.group_members(id);
        let settings = self.group_settings(id);
        let state = self.group_state(id);
        let off = values
            .get("state")
            .and_then(Json::as_str)
            .is_some_and(|s| s.eq_ignore_ascii_case("off"));
        let is_state = |k: &str| ["state", "brightness", "brightness_percent"].contains(&k);
        let mut entries: Vec<(&String, &Json)> = values.iter().collect();
        entries.sort_by_key(|(k, _)| is_state(k) == off);
        // (member, converter) already used
        let mut used: Vec<(usize, usize)> = vec![];
        let mut to_publish = Payload::new();
        let mut errors = vec![];
        let name = self.group_name(id);
        let group = self.group_meta(id, &members);
        for (key, value) in entries {
            let found = members.iter().enumerate().find_map(|(i, (dev, def))| {
                let routed = self.registry.route(def, dev, None, key).ok()?;
                routed.converter.map(|c| (i, c, routed))
            });
            let Some((member, index, routed)) = found else {
                let e = no_converter(key, value);
                tracing::error!("{e}");
                errors.push(e);
                continue;
            };
            if used.contains(&(member, index)) {
                continue;
            }
            used.push((member, index));
            let (dev, def) = &members[member];
            let message = Registry::strip_endpoint(&values, routed.endpoint_name.as_deref());
            let meta = Meta::new(
                def,
                dev,
                self.registry.store(),
                &settings.options,
                &state,
                &message,
            )
            .with_endpoint(routed.endpoint_name.as_deref())
            .with_target(ConvertTarget::Group(&group));
            let result = match self.registry.run_set(def, index, &routed.key, value, &meta) {
                Ok(r) => r,
                Err(e) => {
                    let e = publish_failed(key, &name, &e);
                    tracing::error!("{e}");
                    errors.push(e);
                    continue;
                }
            };
            let target = group_target(id, dev, def);
            let mut failed = false;
            for action in &result.actions {
                if let Err(e) = self.execute_on(&target, action).await {
                    let e = publish_failed(key, &name, &e);
                    tracing::error!("{e}");
                    errors.push(e);
                    failed = true;
                    break;
                }
            }
            if !failed {
                to_publish.extend(result.state);
            }
        }
        if !to_publish.is_empty() && settings.optimistic() {
            self.publish_group_state(id, to_publish.clone());
            self.sync_members_from_group(id, &to_publish);
        }
        if errors.is_empty() {
            Ok(())
        } else {
            bail!("{}", errors.join("; "))
        }
    }

    /// `<group>/get`: the read requests of the first member handling each key, sent to the group
    /// (the members answer one by one, their states are updated by the answers).
    pub async fn get_group(self: &Arc<Self>, id: u16, keys: Vec<String>) -> Result<()> {
        let members = self.group_members(id);
        let state = self.group_state(id);
        let message: Payload = keys
            .iter()
            .map(|k| (k.clone(), Json::String(String::new())))
            .collect();
        for key in &keys {
            let Some((dev, def, routed)) = members.iter().find_map(|(dev, def)| {
                let routed = self.registry.route(def, dev, None, key).ok()?;
                routed.converter.map(|_| (dev, def, routed))
            }) else {
                bail!("No converter available for '{key}'");
            };
            let options = self.group_settings(id).options;
            let meta = Meta::new(def, dev, self.registry.store(), &options, &state, &message)
                .with_endpoint(routed.endpoint_name.as_deref());
            let target = group_target(id, dev, def);
            for action in self.registry.convert_get(def, &routed.key, &meta)? {
                self.execute_on(&target, &action).await?;
            }
        }
        Ok(())
    }
}
