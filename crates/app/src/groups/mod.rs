//! Groups (zigbee2mqtt's groups extension): the groups of the configuration (`mod.rs`), the
//! optimistic group state kept in sync with the members' states (`sync.rs`) and commands to a
//! group as one multicast frame built by a member's converters (`set_get.rs`). Membership
//! through the genGroups cluster is the core's ([`zigbee::Zigbee::add_group_member`]).

mod set_get;
mod sync;
#[cfg(test)]
mod tests;

use std::sync::Arc;

use serde_json::{Map, Value as Json};

use super::{App, EntityOptions};
use crate::AppEvent;
use crate::config::GroupSettings;
use devices::{Payload, PayloadExt};
use model::database::GroupMember;
use protocol::types::EntityId;
use zigbee::{Changed, CoreResult};

/// A group as listed in `bridge/groups`.
#[derive(Debug, Clone)]
pub struct GroupInfo {
    pub id: u16,
    pub settings: GroupSettings,
    pub members: Vec<GroupMember>,
}

impl App {
    /// The configured groups with their members.
    pub fn groups(&self) -> Vec<GroupInfo> {
        let configured: Vec<(u16, GroupSettings)> = (self.lock().config.settings().groups.iter())
            .filter_map(|(id, settings)| Some((id.parse().ok()?, settings.clone())))
            .collect();
        configured
            .into_iter()
            .map(|(id, settings)| GroupInfo {
                id,
                settings,
                members: self.zigbee.group_members(id),
            })
            .collect()
    }

    /// Resolves a group friendly name or ID.
    pub fn resolve_group(&self, id: &str) -> Option<u16> {
        self.lock().config.resolve_group(id)
    }

    pub fn group_name(&self, id: u16) -> String {
        self.lock().config.group_name(id)
    }

    pub fn group_settings(&self, id: u16) -> GroupSettings {
        self.lock().config.group(id)
    }

    /// Cached state of a group.
    pub fn group_state(&self, id: u16) -> Arc<Payload> {
        self.state(EntityId::Group(id))
    }

    /// `bridge/request/group/add`: returns the ID of the new group.
    pub fn add_group(&self, name: &str, id: Option<u16>) -> CoreResult<u16> {
        let id = self.lock().config.add_group(name, id)?;
        self.zigbee.add_group(id);
        self.emit(Changed::Groups);
        Ok(id)
    }

    /// `bridge/request/group/remove`: the members leave the group first, unless `force`.
    pub async fn remove_group(&self, id: u16, force: bool) -> CoreResult<()> {
        if !force {
            for m in self.zigbee.group_members(id) {
                (self.zigbee)
                    .zcl_leave_group(m.device_ieee_addr, m.endpoint_id, id)
                    .await?;
            }
        }
        let friendly_name = {
            let mut inner = self.lock();
            let name = inner.config.group_name(id);
            inner.config.remove_group(id)?;
            inner.states.forget(EntityId::Group(id));
            name
        };
        self.zigbee.forget_group(id);
        self.emit(AppEvent::GroupRemoved { id, friendly_name });
        self.emit(Changed::Groups);
        Ok(())
    }

    /// Returns the old friendly name.
    pub fn rename_group(
        &self,
        id: u16,
        to: &str,
        homeassistant_rename: bool,
    ) -> CoreResult<String> {
        let from = {
            let mut inner = self.lock();
            let from = inner.config.group_name(id);
            inner.config.rename_group(id, to)?;
            from
        };
        self.emit(AppEvent::GroupRenamed {
            id,
            from: from.clone(),
            homeassistant_rename,
        });
        self.emit(Changed::Groups);
        // republish the state under the new name
        self.publish_group_state(id, Payload::new());
        Ok(from)
    }

    /// Changes group options in configuration.yaml (zigbee2mqtt `group/options`).
    pub fn set_group_options(
        &self,
        id: u16,
        options: &Map<String, Json>,
    ) -> CoreResult<EntityOptions> {
        let settings_json = |g: GroupSettings| {
            let mut m = g.options;
            if let Some(n) = g.friendly_name {
                m.set("friendly_name", n);
            }
            if let Some(r) = g.retain {
                m.set("retain", r);
            }
            if let Some(d) = g.description {
                m.set("description", d);
            }
            Json::Object(m)
        };
        let change = {
            let mut inner = self.lock();
            let from = settings_json(inner.config.group(id));
            let restart = inner.config.set_group_options(id, options)?.restart;
            let to = settings_json(inner.config.group(id));
            EntityOptions { from, to, restart }
        };
        self.emit(Changed::Groups);
        // `bridge/info` holds the options of the groups
        self.emit(Changed::Info);
        Ok(change)
    }
}
