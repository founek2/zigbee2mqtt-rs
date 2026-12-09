//! `bridge/request/group/*`: add, remove, rename, options and members.

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value as Json};

use super::payload::{Loose, lenient};
use super::router::{Request, Routes, route};
use super::{EntityOptionsResponse, Renamed, Result};
use crate::z2m::Bridge;
use crate::z2m::entity::DeviceRef;
use crate::z2m::error::ApiError;

/// `bridge/request/group/*` (zigbee2mqtt's bridge and groups extensions).
pub(super) const GROUP_REQUESTS: Routes = &[
    ("group/add", route::<Add>),
    ("group/remove", route::<Remove>),
    ("group/rename", route::<Rename>),
    ("group/options", route::<Options>),
    ("group/members/add", route::<AddMember>),
    ("group/members/remove", route::<RemoveMember>),
    ("group/members/remove_all", route::<RemoveFromAll>),
];

#[derive(Deserialize)]
struct Add {
    friendly_name: String,
    #[serde(default)]
    id: Option<Json>,
}

#[derive(Deserialize)]
struct Remove {
    id: Loose<String>,
    #[serde(default, deserialize_with = "lenient")]
    force: bool,
}

#[derive(Deserialize)]
struct Rename {
    from: Loose<String>,
    to: String,
    #[serde(default, deserialize_with = "lenient")]
    homeassistant_rename: bool,
}

#[derive(Deserialize)]
struct Options {
    id: Loose<String>,
    options: Map<String, Json>,
}

/// `group/members/add`, `remove` (with `group`) and `remove_all` (without).
#[derive(Deserialize)]
struct Member {
    group: Option<Loose<String>>,
    /// a device, or `<device>/<endpoint>`
    device: String,
    #[serde(default)]
    endpoint: Option<Json>,
}

#[derive(Deserialize)]
#[serde(transparent)]
struct AddMember(Member);

#[derive(Deserialize)]
#[serde(transparent)]
struct RemoveMember(Member);

#[derive(Deserialize)]
#[serde(transparent)]
struct RemoveFromAll(Member);

#[derive(Serialize)]
struct Added {
    friendly_name: String,
    id: u16,
}

#[derive(Serialize)]
struct Removed {
    id: String,
    force: bool,
}

/// The response of the member requests: the request's group, device and endpoint.
#[derive(Serialize)]
struct MemberResponse {
    #[serde(skip_serializing_if = "Option::is_none")]
    group: Option<String>,
    device: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    endpoint: Option<Json>,
}

impl From<Member> for MemberResponse {
    fn from(m: Member) -> Self {
        Self {
            group: m.group.map(|g| g.0),
            device: m.device,
            endpoint: m.endpoint.filter(|e| !e.is_null()),
        }
    }
}

/// The `id` of `group/add`: none, a number or a number as text.
fn new_group_id(id: Option<&Json>) -> Result<Option<u16>> {
    let invalid = || ApiError::InvalidGroupId;
    match id {
        None | Some(Json::Null) => Ok(None),
        Some(Json::Number(n)) => n
            .as_u64()
            .and_then(|n| u16::try_from(n).ok())
            .map(Some)
            .ok_or_else(invalid),
        Some(Json::String(s)) => s.parse().map(Some).map_err(|_| invalid()),
        _ => Err(ApiError::InvalidPayload),
    }
}

impl Request for Add {
    const BARE: Option<&'static str> = Some("friendly_name");
    type Response = Added;

    async fn handle(self, b: &Bridge) -> Result<Added> {
        let friendly_name = self.friendly_name.trim();
        let id = b
            .app
            .add_group(friendly_name, new_group_id(self.id.as_ref())?)?;
        tracing::info!("Successfully added group '{friendly_name}'");
        Ok(Added {
            friendly_name: friendly_name.into(),
            id,
        })
    }
}

impl Request for Remove {
    const BARE: Option<&'static str> = Some("id");
    type Response = Removed;

    async fn handle(self, b: &Bridge) -> Result<Removed> {
        let key = self.id.as_str().trim();
        let id = b.group_by_name(key)?;
        let name = b.app.group_name(id);
        b.app.remove_group(id, self.force).await?;
        tracing::info!("Successfully removed group '{name}'");
        Ok(Removed {
            id: key.into(),
            force: self.force,
        })
    }
}

impl Request for Rename {
    type Response = Renamed;

    async fn handle(self, b: &Bridge) -> Result<Renamed> {
        let id = b.group_by_name(self.from.as_str().trim())?;
        let to = self.to.trim();
        let from = b.app.rename_group(id, to, self.homeassistant_rename)?;
        Ok(Renamed {
            from,
            to: to.into(),
            homeassistant_rename: self.homeassistant_rename,
        })
    }
}

impl Request for Options {
    type Response = EntityOptionsResponse;

    async fn handle(self, b: &Bridge) -> Result<EntityOptionsResponse> {
        let id = b.group_by_name(self.id.as_str().trim())?;
        let change = b.app.set_group_options(id, &self.options)?;
        Ok(b.entity_options_response("group", self.id.as_str(), change))
    }
}

impl Request for AddMember {
    type Response = MemberResponse;

    async fn handle(self, b: &Bridge) -> Result<MemberResponse> {
        let r = self.0;
        let (id, member) = b.group_member(&r)?;
        let group_name = b.app.group_name(id);
        b.app
            .zigbee()
            .add_group_member(id, member.ieee, member.endpoint)
            .await?;
        tracing::info!("Successfully added '{}' to '{group_name}'", member.name);
        Ok(r.into())
    }
}

impl Request for RemoveMember {
    type Response = MemberResponse;

    async fn handle(self, b: &Bridge) -> Result<MemberResponse> {
        let r = self.0;
        let (id, member) = b.group_member(&r)?;
        let group_name = b.app.group_name(id);
        b.app
            .zigbee()
            .remove_group_member(id, member.ieee, member.endpoint)
            .await?;
        tracing::info!("Successfully removed '{}' from '{group_name}'", member.name);
        Ok(r.into())
    }
}

impl Request for RemoveFromAll {
    type Response = MemberResponse;

    async fn handle(self, b: &Bridge) -> Result<MemberResponse> {
        let r = self.0;
        let member = b.device_ref(&r.device, r.endpoint.as_ref())?;
        b.app
            .zigbee()
            .remove_from_all_groups(member.ieee, member.endpoint)
            .await?;
        tracing::info!("Successfully removed '{}' from all groups", member.name);
        Ok(r.into())
    }
}

impl Bridge {
    /// The group and the member of `group/members/add` / `remove`.
    fn group_member(&self, r: &Member) -> Result<(u16, DeviceRef)> {
        let group = r.group.as_ref().ok_or(ApiError::InvalidPayload)?;
        let id = self.group_by_name(group.as_str().trim())?;
        Ok((id, self.device_ref(&r.device, r.endpoint.as_ref())?))
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn group_ids_of_add_requests() {
        assert_eq!(new_group_id(None).unwrap(), None);
        assert_eq!(new_group_id(Some(&json!(7))).unwrap(), Some(7));
        assert_eq!(new_group_id(Some(&json!("7"))).unwrap(), Some(7));
        assert_eq!(
            new_group_id(Some(&json!(70000))).err().unwrap().to_string(),
            "Invalid group ID"
        );
        assert_eq!(
            new_group_id(Some(&json!([]))).err().unwrap().to_string(),
            "Invalid payload"
        );
    }
}
