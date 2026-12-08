//! Groups (zigbee-herdsman `Group`, zigbee2mqtt's groups extension): the groups of the
//! configuration and database (`mod.rs`), membership through the genGroups cluster
//! (`members.rs`), the optimistic group state kept in sync with the members' states (`sync.rs`)
//! and commands to a group as one multicast frame built by a member's converters (`set_get.rs`).

mod members;
mod set_get;
mod sync;

use serde_json::{Map, Value as Json};

use super::management::restart_needed;
use super::{Controller, ControllerEvent, CoreResult, EntityOptions};
use crate::config::GroupSettings;
use crate::database::GroupMember;
use crate::devices::{Payload, PayloadExt};
use crate::types::EntityId;

/// A group as listed in `bridge/groups`.
#[derive(Debug, Clone)]
pub struct GroupInfo {
    pub id: u16,
    pub settings: GroupSettings,
    pub members: Vec<GroupMember>,
}

impl Controller {
    /// The member endpoints of a group (none for an unknown group).
    pub(super) fn member_endpoints(&self, id: u16) -> Vec<GroupMember> {
        self.lock()
            .db
            .group(id)
            .map(|g| g.members.clone())
            .unwrap_or_default()
    }

    /// The configured groups with their members.
    pub fn groups(&self) -> Vec<GroupInfo> {
        let inner = self.lock();
        inner
            .config
            .settings
            .groups
            .iter()
            .filter_map(|(id, settings)| {
                let id: u16 = id.parse().ok()?;
                Some(GroupInfo {
                    id,
                    settings: settings.clone(),
                    members: inner
                        .db
                        .group(id)
                        .map(|g| g.members.clone())
                        .unwrap_or_default(),
                })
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
    pub fn group_state(&self, id: u16) -> Payload {
        self.lock()
            .states
            .get(EntityId::Group(id))
            .cloned()
            .unwrap_or_default()
    }

    /// Creates a database group for every configured one (zigbee2mqtt does this at startup).
    pub(in crate::herdsman) fn ensure_database_groups(inner: &mut super::Inner) {
        let ids: Vec<u16> = inner
            .config
            .settings
            .groups
            .keys()
            .filter_map(|id| id.parse().ok())
            .collect();
        for id in ids {
            inner.db.add_group(id);
        }
    }

    /// `bridge/request/group/add`: returns the ID of the new group.
    pub fn add_group(&self, name: &str, id: Option<u16>) -> CoreResult<u16> {
        let id = {
            let mut inner = self.lock();
            let id = inner.config.add_group(name, id)?;
            inner.db.add_group(id);
            id
        };
        self.emit(ControllerEvent::GroupsChanged);
        Ok(id)
    }

    /// `bridge/request/group/remove`: the members leave the group first, unless `force`.
    pub async fn remove_group(&self, id: u16, force: bool) -> CoreResult<()> {
        if !force {
            let members = self.member_endpoints(id);
            for m in members {
                self.zcl_leave_group(m.device_ieee_addr, m.endpoint_id, id)
                    .await?;
            }
        }
        let friendly_name = {
            let mut inner = self.lock();
            let name = inner.config.group_name(id);
            inner.config.remove_group(id)?;
            inner.db.remove_group(id);
            inner.states.remove(EntityId::Group(id));
            name
        };
        self.timers.clear(EntityId::Group(id));
        self.emit(ControllerEvent::GroupRemoved { id, friendly_name });
        self.emit(ControllerEvent::GroupsChanged);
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
        self.emit(ControllerEvent::GroupRenamed {
            id,
            from: from.clone(),
            homeassistant_rename,
        });
        self.emit(ControllerEvent::GroupsChanged);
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
            let changed = inner.config.set_group_options(id, options)?;
            let restart = restart_needed::<GroupSettings>(&changed);
            inner.restart_required |= restart;
            let to = settings_json(inner.config.group(id));
            EntityOptions { from, to, restart }
        };
        self.emit(ControllerEvent::GroupsChanged);
        Ok(change)
    }
}
