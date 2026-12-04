//! Group membership through the genGroups cluster (add / remove / remove all).

use anyhow::Result;

use crate::database::GroupMember;
use crate::herdsman::request::ZclRequest;
use crate::herdsman::{Controller, ControllerEvent};

const GEN_GROUPS: u16 = 0x0004;
const ADD_GROUP: u8 = 0x00;
const REMOVE_GROUP: u8 = 0x03;
const REMOVE_ALL_GROUPS: u8 = 0x04;
/// ZCL status DUPLICATE_EXISTS (already a member)
const DUPLICATE_EXISTS: u8 = 0x8a;
/// ZCL status NOT_FOUND (not a member)
const NOT_FOUND: u8 = 0x8b;

impl Controller {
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

    pub(super) async fn zcl_leave_group(&self, ieee: &str, endpoint: u8, id: u16) -> Result<()> {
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
    pub(super) async fn check_group_response(
        &self,
        req: ZclRequest,
        tolerated: u8,
        what: &str,
    ) -> Result<()> {
        if let Some(f) = self.zcl_request(req).await?
            && f.header.cluster_specific
            && let Some(&status) = f.payload.first()
            && status != 0
            && status != tolerated
        {
            return Err(crate::protocol::zcl::ZclStatusError {
                request: what.to_string(),
                status,
            }
            .into());
        }
        Ok(())
    }
}
