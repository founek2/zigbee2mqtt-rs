//! `bridge/request/group/*`: add, remove, rename, options and members.

use serde::Deserialize;
use serde_json::{Map, Value as Json, json};

use super::payload::{Loose, lenient, parse, parse_or};
use super::{Result, unsupported};
use crate::z2m::Bridge;
use crate::z2m::error::ApiError;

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

impl Member {
    /// The response data: the request's group, device and endpoint.
    fn data(&self) -> Json {
        let mut data = match &self.group {
            Some(g) => json!({"group": g.0, "device": self.device}),
            None => json!({"device": self.device}),
        };
        if let Some(ep) = self.endpoint.as_ref().filter(|e| !e.is_null()) {
            data["endpoint"] = ep.clone();
        }
        data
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

impl Bridge {
    pub(super) async fn group_request(&self, name: &str, p: &Json) -> Result<Json> {
        let c = &self.app;
        match name {
            "group/add" => {
                let r: Add = parse_or(p, "friendly_name")?;
                let friendly_name = r.friendly_name.trim();
                let id = c.add_group(friendly_name, new_group_id(r.id.as_ref())?)?;
                tracing::info!("Successfully added group '{friendly_name}'");
                Ok(json!({"friendly_name": friendly_name, "id": id}))
            }
            "group/remove" => {
                let r: Remove = parse_or(p, "id")?;
                let key = r.id.as_str().trim();
                let id = self.group_by_name(key)?;
                let name = c.group_name(id);
                c.remove_group(id, r.force).await?;
                tracing::info!("Successfully removed group '{name}'");
                Ok(json!({"id": key, "force": r.force}))
            }
            "group/rename" => {
                let r: Rename = parse(p)?;
                let id = self.group_by_name(r.from.as_str().trim())?;
                let to = r.to.trim();
                let from = c.rename_group(id, to, r.homeassistant_rename)?;
                Ok(json!({"from": from, "to": to, "homeassistant_rename": r.homeassistant_rename}))
            }
            "group/options" => {
                let r: Options = parse(p)?;
                let id = self.group_by_name(r.id.as_str().trim())?;
                let change = c.set_group_options(id, &r.options)?;
                Ok(self.entity_options_response("group", r.id.as_str(), change))
            }
            "group/members/add" | "group/members/remove" => {
                let r: Member = parse(p)?;
                let group = r.group.as_ref().ok_or(ApiError::InvalidPayload)?;
                let id = self.group_by_name(group.as_str().trim())?;
                let member = self.device_ref(&r.device, r.endpoint.as_ref())?;
                let group_name = c.group_name(id);
                if name == "group/members/add" {
                    c.zigbee()
                        .add_group_member(id, member.ieee, member.endpoint)
                        .await?;
                    tracing::info!("Successfully added '{}' to '{group_name}'", member.name);
                } else {
                    c.zigbee()
                        .remove_group_member(id, member.ieee, member.endpoint)
                        .await?;
                    tracing::info!("Successfully removed '{}' from '{group_name}'", member.name);
                }
                Ok(r.data())
            }
            "group/members/remove_all" => {
                let r: Member = parse(p)?;
                let member = self.device_ref(&r.device, r.endpoint.as_ref())?;
                c.zigbee()
                    .remove_from_all_groups(member.ieee, member.endpoint)
                    .await?;
                tracing::info!("Successfully removed '{}' from all groups", member.name);
                Ok(r.data())
            }
            other => Err(unsupported(other)),
        }
    }
}

#[cfg(test)]
mod tests {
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
