//! Groups (zigbee-herdsman `Group`, zigbee2mqtt's groups extension): membership through the
//! genGroups cluster, commands to a group as one multicast frame (built by the converters of a
//! member device), and the optimistic group state, kept in sync with the members' states.

use std::collections::HashSet;
use std::sync::Arc;

use anyhow::{Result, anyhow, bail};
use futures::future::BoxFuture;
use serde_json::{Map, Value as Json, json};

use super::request::ZclRequest;
use super::{Controller, ControllerEvent};
use crate::adapter::{COORDINATOR_ENDPOINT, HA_PROFILE};
use crate::config::GroupSettings;
use crate::database::{DeviceRecord, GroupMember};
use crate::devices::{Action, Definition, Meta, Payload, Registry, ZclAction};
use crate::protocol::zcl::{self, Frame, cmd};
use crate::util::now_ms;

const GEN_GROUPS: u16 = 0x0004;
const ADD_GROUP: u8 = 0x00;
const REMOVE_GROUP: u8 = 0x03;
const REMOVE_ALL_GROUPS: u8 = 0x04;
/// ZCL status DUPLICATE_EXISTS (already a member)
const DUPLICATE_EXISTS: u8 = 0x8a;
/// ZCL status NOT_FOUND (not a member)
const NOT_FOUND: u8 = 0x8b;

/// Properties shared between a group and its members (zigbee2mqtt `STATE_PROPERTIES`).
const GROUP_PROPERTIES: &[&str] = &["state", "brightness", "color_temp", "color", "color_mode"];

/// A group as listed in `bridge/groups`.
#[derive(Debug, Clone)]
pub struct GroupInfo {
    pub id: u16,
    pub settings: GroupSettings,
    pub members: Vec<GroupMember>,
}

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
    v.and_then(Json::as_str)
        .is_some_and(|s| s.eq_ignore_ascii_case("on"))
}

impl Controller {
    // --- read access -----------------------------------------------------------------------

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
    pub fn resolve_group(&self, id: &str) -> Result<u16> {
        self.lock()
            .config
            .resolve_group(id)
            .ok_or_else(|| anyhow!("Group '{id}' does not exist"))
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
            .get(&id.to_string())
            .cloned()
            .unwrap_or_default()
    }

    /// Creates a database group for every configured one (zigbee2mqtt does this at startup).
    pub(super) fn ensure_database_groups(inner: &mut super::Inner) {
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

    // --- group management ------------------------------------------------------------------

    /// `bridge/request/group/add`: returns the ID of the new group.
    pub fn add_group(&self, name: &str, id: Option<u16>) -> Result<u16> {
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
    pub async fn remove_group(&self, id: u16, force: bool) -> Result<()> {
        if !force {
            let members = self
                .lock()
                .db
                .group(id)
                .map(|g| g.members.clone())
                .unwrap_or_default();
            for m in members {
                self.zcl_leave_group(&m.device_ieee_addr, m.endpoint_id, id)
                    .await?;
            }
        }
        let friendly_name = {
            let mut inner = self.lock();
            let name = inner.config.group_name(id);
            inner.config.remove_group(id)?;
            inner.db.remove_group(id);
            inner.states.remove(&id.to_string());
            name
        };
        self.emit(ControllerEvent::GroupRemoved { id, friendly_name });
        self.emit(ControllerEvent::GroupsChanged);
        Ok(())
    }

    /// Returns the old friendly name.
    pub fn rename_group(&self, id: u16, to: &str, homeassistant_rename: bool) -> Result<String> {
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

    /// Changes group options in configuration.yaml, returns the settings `(before, after)`.
    pub fn set_group_options(&self, id: u16, options: &Map<String, Json>) -> Result<(Json, Json)> {
        let settings_json = |g: GroupSettings| {
            let mut m = g.options;
            if let Some(n) = g.friendly_name {
                m.insert("friendly_name".into(), json!(n));
            }
            if let Some(r) = g.retain {
                m.insert("retain".into(), json!(r));
            }
            if let Some(d) = g.description {
                m.insert("description".into(), json!(d));
            }
            Json::Object(m)
        };
        let changed = {
            let mut inner = self.lock();
            let from = settings_json(inner.config.group(id));
            inner.config.set_group_options(id, options)?;
            (from, settings_json(inner.config.group(id)))
        };
        self.emit(ControllerEvent::GroupsChanged);
        Ok(changed)
    }

    /// herdsman `endpoint.addToGroup`: genGroups `add`, then the member is recorded.
    pub async fn add_group_member(&self, id: u16, ieee: &str, endpoint: u8) -> Result<()> {
        let dev = self.device_snapshot(ieee)?;
        let mut payload = id.to_le_bytes().to_vec();
        payload.push(0); // empty group name
        let req = ZclRequest::specific(dev.nwk_addr, endpoint, GEN_GROUPS, ADD_GROUP, payload)
            .response(ADD_GROUP);
        self.check_group_response(req, DUPLICATE_EXISTS, "add to group")
            .await?;
        let member = GroupMember {
            device_ieee_addr: ieee.to_string(),
            endpoint_id: endpoint,
        };
        {
            let mut inner = self.lock();
            inner.db.add_group(id);
            if let Some(g) = inner.db.group_mut(id)
                && !g.members.contains(&member)
            {
                g.members.push(member);
            }
        }
        self.emit(ControllerEvent::GroupsChanged);
        Ok(())
    }

    /// herdsman `endpoint.removeFromGroup`: genGroups `remove`, then the member is forgotten.
    pub async fn remove_group_member(&self, id: u16, ieee: &str, endpoint: u8) -> Result<()> {
        self.zcl_leave_group(ieee, endpoint, id).await?;
        if let Some(g) = self.lock().db.group_mut(id) {
            g.members
                .retain(|m| m.device_ieee_addr != ieee || m.endpoint_id != endpoint);
        }
        self.emit(ControllerEvent::GroupsChanged);
        Ok(())
    }

    /// herdsman `endpoint.removeFromAllGroups`: genGroups `removeAll`; returns the groups left.
    pub async fn remove_from_all_groups(&self, ieee: &str, endpoint: u8) -> Result<Vec<u16>> {
        let dev = self.device_snapshot(ieee)?;
        let req = ZclRequest::specific(
            dev.nwk_addr,
            endpoint,
            GEN_GROUPS,
            REMOVE_ALL_GROUPS,
            vec![],
        );
        self.zcl_request(req).await?;
        let left = {
            let mut inner = self.lock();
            let left = inner.db.groups_of(ieee, Some(endpoint));
            for id in &left {
                if let Some(g) = inner.db.group_mut(*id) {
                    g.members
                        .retain(|m| m.device_ieee_addr != ieee || m.endpoint_id != endpoint);
                }
            }
            left
        };
        self.emit(ControllerEvent::GroupsChanged);
        Ok(left)
    }

    /// Records a member without asking the device (tests: the simulator has no genGroups).
    #[cfg(test)]
    pub fn insert_group_member(&self, id: u16, ieee: &str, endpoint: u8) {
        let mut inner = self.lock();
        inner.db.add_group(id);
        if let Some(g) = inner.db.group_mut(id) {
            g.members.push(GroupMember {
                device_ieee_addr: ieee.to_string(),
                endpoint_id: endpoint,
            });
        }
    }

    async fn zcl_leave_group(&self, ieee: &str, endpoint: u8, id: u16) -> Result<()> {
        let dev = self.device_snapshot(ieee)?;
        let req = ZclRequest::specific(
            dev.nwk_addr,
            endpoint,
            GEN_GROUPS,
            REMOVE_GROUP,
            id.to_le_bytes().to_vec(),
        )
        .response(REMOVE_GROUP);
        self.check_group_response(req, NOT_FOUND, "remove from group")
            .await
    }

    /// Sends a genGroups request; its response `[status, groupId]` must be success or `tolerated`.
    async fn check_group_response(&self, req: ZclRequest, tolerated: u8, what: &str) -> Result<()> {
        if let Some(f) = self.zcl_request(req).await?
            && f.header.cluster_specific
            && let Some(&status) = f.payload.first()
            && status != 0
            && status != tolerated
        {
            bail!("{what} failed with status {status:#04x}");
        }
        Ok(())
    }

    // --- state -----------------------------------------------------------------------------

    /// Merges `update` into the cached group state and publishes the full state.
    pub fn publish_group_state(&self, id: u16, update: Payload) {
        let state = self.lock().states.merge(&id.to_string(), update, now_ms());
        self.emit(ControllerEvent::GroupStateChanged { id, state });
    }

    /// zigbee2mqtt groups extension, device -> group: a member's change of a group property
    /// updates the optimistic groups it is in. Turning off turns the group off only when all
    /// members are off (unless `off_state: last_member_state`).
    pub(super) fn sync_groups_from_member(&self, ieee: &str, update: &Payload) {
        let shared: Payload = update
            .iter()
            .filter(|(k, _)| GROUP_PROPERTIES.contains(&k.as_str()))
            .map(|(k, v)| (k.clone(), v.clone()))
            .collect();
        if shared.is_empty() {
            return;
        }
        let updates: Vec<(u16, Payload)> = {
            let inner = self.lock();
            inner
                .db
                .groups_of(ieee, None)
                .into_iter()
                .filter_map(|id| {
                    let settings = inner.config.group(id);
                    if !settings.optimistic() {
                        return None;
                    }
                    let mut payload = shared.clone();
                    if payload.contains_key("state")
                        && !is_on(payload.get("state"))
                        && settings.off_when_all_members_off()
                    {
                        let others_on = inner.db.group(id).is_some_and(|g| {
                            g.members.iter().any(|m| {
                                m.device_ieee_addr != ieee
                                    && is_on(
                                        inner
                                            .states
                                            .get(&m.device_ieee_addr)
                                            .and_then(|s| s.get("state")),
                                    )
                            })
                        });
                        if others_on {
                            payload.remove("state");
                        }
                    }
                    let current = inner.states.get(&id.to_string());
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
    fn sync_members_from_group(&self, id: u16, update: &Payload) {
        let members = self
            .lock()
            .db
            .group(id)
            .map(|g| g.members.clone())
            .unwrap_or_default();
        let mut done = HashSet::new();
        for m in members {
            if !done.insert(m.device_ieee_addr.clone()) {
                continue;
            }
            let Some(dev) = self.device(&m.device_ieee_addr) else {
                continue;
            };
            let Some(def) = self.definition_for(&dev) else {
                continue;
            };
            let options = self.device_settings(&dev.ieee_addr).options;
            let exposed = exposed_properties(&def.payload_with(Some(&dev), &options)["exposes"]);
            let payload = member_update(update, &exposed);
            if !payload.is_empty() {
                self.publish_member_state(&dev.ieee_addr, payload);
            }
        }
    }

    // --- set / get -------------------------------------------------------------------------

    /// Member devices of a group with their definitions (members without one are skipped).
    fn group_members(&self, id: u16) -> Vec<(DeviceRecord, Arc<Definition>)> {
        let members = self
            .lock()
            .db
            .group(id)
            .map(|g| g.members.clone())
            .unwrap_or_default();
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
        for (key, value) in entries {
            let found = members.iter().enumerate().find_map(|(i, (dev, def))| {
                let routed = self.registry.route(def, dev, None, key).ok()?;
                routed.converter.map(|c| (i, c, routed))
            });
            let Some((member, index, routed)) = found else {
                let e = format!("No converter available for '{key}' ({value})");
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
            let meta = Meta {
                store: self.registry.store(),
                endpoint_name: routed.endpoint_name.as_deref(),
                endpoints: &def.endpoints,
                model: &def.model,
                device: dev,
                options: &settings.options,
                state: &state,
                message: &message,
            };
            let result = match self.registry.run_set(def, index, &routed.key, value, &meta) {
                Ok(r) => r,
                Err(e) => {
                    let e = format!("Publish 'set' '{key}' to group failed: '{e:#}'");
                    tracing::error!("{e}");
                    errors.push(e);
                    continue;
                }
            };
            let mut failed = false;
            for action in &result.actions {
                if let Err(e) = self.execute_group(id, dev, def, action).await {
                    let e = format!("Publish 'set' '{key}' to group failed: '{e:#}'");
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
            let meta = Meta {
                store: self.registry.store(),
                endpoint_name: routed.endpoint_name.as_deref(),
                endpoints: &def.endpoints,
                model: &def.model,
                device: dev,
                options: &options,
                state: &state,
                message: &message,
            };
            for action in self.registry.convert_get(def, &routed.key, &meta)? {
                self.execute_group(id, dev, def, &action).await?;
            }
        }
        Ok(())
    }

    /// Executes an action of a member's converter for the whole group: ZCL requests become one
    /// multicast frame, conditions are evaluated on the member, device specific steps (binding,
    /// reporting, database changes, timers) are skipped.
    fn execute_group<'a>(
        self: &'a Arc<Self>,
        id: u16,
        dev: &'a DeviceRecord,
        def: &'a Arc<Definition>,
        action: &'a Action,
    ) -> BoxFuture<'a, Result<()>> {
        Box::pin(async move {
            match action {
                Action::Zcl(zcl) => self.group_zcl(id, def, zcl, HA_PROFILE).await,
                Action::WithProfile { profile, action } => {
                    self.group_zcl(id, def, action, *profile).await
                }
                Action::Optional(inner) => {
                    if let Err(e) = self.execute_group(id, dev, def, inner).await {
                        tracing::debug!("group {id}: optional step failed: {e:#}");
                    }
                    Ok(())
                }
                Action::Try { actions, fallback } => {
                    for a in actions {
                        if self.execute_group(id, dev, def, a).await.is_err() {
                            for f in fallback {
                                self.execute_group(id, dev, def, f).await?;
                            }
                            break;
                        }
                    }
                    Ok(())
                }
                Action::IfFirmware {
                    version,
                    higher,
                    model_id,
                    actions,
                    otherwise,
                } => {
                    let branch = if dev.firmware_supports(version, *higher, model_id.as_deref()) {
                        actions
                    } else {
                        otherwise
                    };
                    for a in branch {
                        self.execute_group(id, dev, def, a).await?;
                    }
                    Ok(())
                }
                Action::IfDevice {
                    condition,
                    actions,
                    otherwise,
                } => {
                    let branch = if condition.matches(dev) {
                        actions
                    } else {
                        otherwise
                    };
                    for a in branch {
                        self.execute_group(id, dev, def, a).await?;
                    }
                    Ok(())
                }
                Action::ForDevice(f) => {
                    for a in &(f.0)(dev, self.registry.store()) {
                        self.execute_group(id, dev, def, a).await?;
                    }
                    Ok(())
                }
                // the group has no endpoints: the actions are sent once
                Action::ForEachEndpoint { actions, .. } => {
                    for a in actions {
                        self.execute_group(id, dev, def, a).await?;
                    }
                    Ok(())
                }
                Action::PublishState(payload) | Action::PublishBefore(payload) => {
                    self.publish_group_state(id, payload.clone());
                    Ok(())
                }
                Action::Delayed { ms, action } => {
                    let (this, dev, def, action) =
                        (self.clone(), dev.clone(), def.clone(), (**action).clone());
                    let ms = *ms;
                    tokio::spawn(async move {
                        tokio::time::sleep(std::time::Duration::from_millis(ms)).await;
                        if let Err(e) = this.execute_group(id, &dev, &def, &action).await {
                            tracing::warn!("group {id}: delayed step failed: {e:#}");
                        }
                    });
                    Ok(())
                }
                other => {
                    tracing::debug!("group {id}: skipping device specific step {other:?}");
                    Ok(())
                }
            }
        })
    }

    /// One ZCL request to a group (destination endpoint 0xff, no response).
    async fn group_zcl(
        &self,
        id: u16,
        def: &Definition,
        action: &ZclAction,
        profile: u16,
    ) -> Result<()> {
        let clusters = def.clusters();
        let (cluster_name, _) = action.target();
        let cluster = clusters
            .resolve_cluster(cluster_name)
            .ok_or_else(|| anyhow!("unknown cluster '{cluster_name}'"))?;
        let resolve = |name: &str| {
            clusters
                .resolve_attribute(cluster, name)
                .ok_or_else(|| anyhow!("unknown attribute '{name}'"))
        };
        let (cluster_specific, command, manufacturer_code, payload) = match action {
            ZclAction::Command {
                command,
                cluster_specific,
                payload,
                manufacturer_code,
                ..
            } => (
                *cluster_specific,
                *command,
                *manufacturer_code,
                payload.clone(),
            ),
            ZclAction::Write {
                attributes,
                manufacturer_code,
                ..
            } => {
                let mut attribute_manufacturer = None;
                let attrs = attributes
                    .iter()
                    .map(|(name, dt, value)| {
                        let (aid, known, manuf) = resolve(name)?;
                        attribute_manufacturer = attribute_manufacturer.or(manuf);
                        let dt = dt
                            .or(known)
                            .ok_or_else(|| anyhow!("data type of attribute '{name}' unknown"))?;
                        Ok((aid, dt, value.clone()))
                    })
                    .collect::<Result<Vec<_>>>()?;
                (
                    false,
                    cmd::WRITE,
                    manufacturer_code.or(attribute_manufacturer),
                    zcl::encode_write(&attrs)?,
                )
            }
            ZclAction::Read {
                attributes,
                manufacturer_code,
                ..
            } => {
                let resolved = attributes
                    .iter()
                    .map(|a| resolve(a))
                    .collect::<Result<Vec<_>>>()?;
                let ids: Vec<u16> = resolved.iter().map(|r| r.0).collect();
                (
                    false,
                    cmd::READ,
                    manufacturer_code.or_else(|| resolved.iter().find_map(|r| r.2)),
                    zcl::encode_read(&ids),
                )
            }
            other => {
                tracing::debug!("group {id}: skipping device specific request {other:?}");
                return Ok(());
            }
        };
        let seq = self.requests.next_zcl_seq();
        let frame = Frame::request(cluster_specific, command, seq, manufacturer_code, payload);
        self.require_adapter()?
            .send_multicast(id, profile, cluster, COORDINATOR_ENDPOINT, &frame.encode())
            .await
    }
}

#[cfg(test)]
mod tests {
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
