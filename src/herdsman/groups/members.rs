//! Group membership through the genGroups cluster (add / remove / remove all).

use anyhow::Result;

use crate::database::GroupMember;
use crate::herdsman::request::ZclRequest;
use crate::herdsman::{Controller, ControllerEvent, CoreResult};
use crate::protocol::zcl::specific::gen_groups;
use crate::types::Ieee;

/// ZCL status DUPLICATE_EXISTS (already a member)
const DUPLICATE_EXISTS: u8 = 0x8a;
/// ZCL status NOT_FOUND (not a member)
const NOT_FOUND: u8 = 0x8b;

impl Controller {
    /// herdsman `endpoint.addToGroup`: genGroups `add`, then the member is recorded.
    pub async fn add_group_member(&self, id: u16, ieee: Ieee, endpoint: u8) -> CoreResult<()> {
        let dev = self.device_snapshot(ieee)?;
        let add = gen_groups::Add {
            groupid: id,
            groupname: String::new(),
        };
        let req = ZclRequest::command(dev.nwk_addr, endpoint, &add);
        self.check_group_response(req, DUPLICATE_EXISTS, "add to group")
            .await?;
        let member = GroupMember {
            device_ieee_addr: ieee,
            endpoint_id: endpoint,
        };
        {
            let mut inner = self.lock();
            inner.db.add_group(id);
            inner.db.update_group(id, |g| {
                if !g.members.contains(&member) {
                    g.members.push(member);
                }
            });
        }
        self.emit(ControllerEvent::GroupsChanged);
        Ok(())
    }

    /// herdsman `endpoint.removeFromGroup`: genGroups `remove`, then the member is forgotten.
    pub async fn remove_group_member(&self, id: u16, ieee: Ieee, endpoint: u8) -> CoreResult<()> {
        self.zcl_leave_group(ieee, endpoint, id).await?;
        self.lock().db.update_group(id, |g| {
            g.members
                .retain(|m| m.device_ieee_addr != ieee || m.endpoint_id != endpoint);
        });
        self.emit(ControllerEvent::GroupsChanged);
        Ok(())
    }

    /// herdsman `endpoint.removeFromAllGroups`: genGroups `removeAll`; returns the groups left.
    pub async fn remove_from_all_groups(&self, ieee: Ieee, endpoint: u8) -> CoreResult<Vec<u16>> {
        let dev = self.device_snapshot(ieee)?;
        let req = ZclRequest::command(dev.nwk_addr, endpoint, &gen_groups::RemoveAll);
        self.zcl_request(req).await?;
        let left = {
            let mut inner = self.lock();
            let left = inner.db.groups_of(ieee, Some(endpoint));
            for id in &left {
                inner.db.update_group(*id, |g| {
                    g.members
                        .retain(|m| m.device_ieee_addr != ieee || m.endpoint_id != endpoint);
                });
            }
            left
        };
        self.emit(ControllerEvent::GroupsChanged);
        Ok(left)
    }

    /// Records a member without asking the device (tests: the simulator has no genGroups).
    #[cfg(test)]
    pub fn insert_group_member(&self, id: u16, ieee: Ieee, endpoint: u8) {
        let mut inner = self.lock();
        inner.db.add_group(id);
        inner.db.update_group(id, |g| {
            g.members.push(GroupMember {
                device_ieee_addr: ieee,
                endpoint_id: endpoint,
            });
        });
    }

    pub(super) async fn zcl_leave_group(&self, ieee: Ieee, endpoint: u8, id: u16) -> Result<()> {
        let dev = self.device_snapshot(ieee)?;
        let remove = gen_groups::Remove { groupid: id };
        let req = ZclRequest::command(dev.nwk_addr, endpoint, &remove);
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
            return Err(crate::protocol::zcl::ZclStatusError::new(what, status).into());
        }
        Ok(())
    }
}
