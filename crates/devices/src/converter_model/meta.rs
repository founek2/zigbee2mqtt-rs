//! The context of a converter: [`Meta`], and [`SetMeta`] for `/set` / `/get`.

use std::sync::Arc;

use anyhow::Result;
use serde_json::{Map, Value as Json};

use super::{DefinitionFlags, EndpointNames, Payload, ZclMessage};
use crate::{Definition, DeviceStore};
use model::database::DeviceRecord;

/// Context of every converter (herdsman's `meta` of a `fromZigbee` converter): the device, its
/// definition, options and state. A `/set` / `/get` converter gets a [`SetMeta`].
#[derive(Clone, Copy)]
pub struct Meta<'a> {
    pub model: &'a str,
    /// The database's snapshot of the device: a converter that keeps it clones the `Arc`.
    pub device: &'a Arc<DeviceRecord>,
    /// Device options from `configuration.yaml` (calibration, precision, ...).
    pub options: &'a Payload,
    /// Current (cached) state of the device.
    pub state: &'a Payload,
    /// The definition's endpoint names (herdsman `definition.endpoint` / `meta.multiEndpoint`).
    pub endpoints: &'a EndpointNames,
    /// State converters keep between messages (herdsman `globalStore`).
    pub store: &'a DeviceStore,
    /// The definition's meta read by converters (herdsman `meta.mapped.meta`).
    pub flags: DefinitionFlags,
    /// Cluster and attribute names with the definition's custom clusters (herdsman's
    /// `device.customClusters`).
    pub clusters: protocol::zcl::Clusters<'a>,
}

/// Context of a `/set` / `/get` converter: herdsman's `toZigbee` `meta` and its `entity`.
#[derive(Clone, Copy)]
pub struct SetMeta<'a> {
    pub meta: Meta<'a>,
    /// The whole `/set` message (herdsman `meta.message`).
    pub message: &'a Payload,
    /// The endpoint the request is addressed to (zigbee2mqtt `meta.endpoint_name`), from the
    /// topic (`<device>/<endpoint>/set`) or the key (`state_l1`).
    pub endpoint_name: Option<&'a str>,
    /// herdsman's `entity`: the endpoint the request goes to, or the group of a `<group>/set`.
    pub target: ConvertTarget<'a>,
}

/// What a [`SetMeta`] holds besides its [`Meta`], owned: kept by code that runs a converter's
/// work later (a [`crate::ReadThen`] continuation, a native converter a script calls).
pub(crate) struct SetRequest {
    message: Payload,
    endpoint_name: Option<String>,
    target: OwnedTarget,
}

/// [`ConvertTarget`], owned.
enum OwnedTarget {
    Endpoint(Option<u8>),
    Group(GroupMeta),
}

impl SetRequest {
    pub(crate) fn of(set: &SetMeta) -> Self {
        Self {
            message: set.message.clone(),
            endpoint_name: set.endpoint_name.map(String::from),
            target: match set.target {
                ConvertTarget::Endpoint(ep) => OwnedTarget::Endpoint(ep),
                ConvertTarget::Group(group) => OwnedTarget::Group(group.clone()),
            },
        }
    }

    /// The endpoint the request goes to: `Some(None)` when it isn't known, `None` for a group.
    pub(crate) fn endpoint(&self) -> Option<Option<u8>> {
        match self.target {
            OwnedTarget::Endpoint(ep) => Some(ep),
            OwnedTarget::Group(_) => None,
        }
    }

    /// The request's [`SetMeta`] with `meta`.
    pub(crate) fn set_meta<'a>(&'a self, meta: Meta<'a>) -> SetMeta<'a> {
        self.set_meta_with(meta, &self.message)
    }

    /// The request's [`SetMeta`] with `meta` and another `message` (herdsman's
    /// `convertSet(entity, key, value, {...meta, message})`).
    pub(crate) fn set_meta_with<'a>(&'a self, meta: Meta<'a>, message: &'a Payload) -> SetMeta<'a> {
        let target = match &self.target {
            OwnedTarget::Endpoint(ep) => ConvertTarget::Endpoint(*ep),
            OwnedTarget::Group(group) => ConvertTarget::Group(group),
        };
        meta.for_set(message)
            .with_endpoint(self.endpoint_name.as_deref())
            .with_target(target)
    }
}

/// What a `/set` / `/get` converter sends to (herdsman's `entity`).
#[derive(Clone, Copy, Debug)]
pub enum ConvertTarget<'a> {
    /// An endpoint of the device (zigbee2mqtt's `re.endpoint(..)`; `None` when not known).
    Endpoint(Option<u8>),
    /// A group: the converter is the one of a member, the requests go to the group.
    Group(&'a GroupMeta),
}

/// The group of a `<group>/set` (herdsman's `entity.groupID` / `entity.members`).
#[derive(Clone, Debug, Default)]
pub struct GroupMeta {
    pub id: u16,
    pub members: Vec<GroupMemberMeta>,
    /// herdsman `group.meta`, which converters read as `entity.meta`.
    pub meta: Map<String, Json>,
}

/// A member endpoint of a group with its device.
#[derive(Clone, Debug)]
pub struct GroupMemberMeta {
    pub device: Arc<DeviceRecord>,
    pub endpoint: u8,
    /// The member's definition meta (herdsman `getMetaValue(.., "allEqual")` of a group).
    pub flags: DefinitionFlags,
}

impl<'a> Meta<'a> {
    /// The meta of `def`'s converters for `device`.
    pub fn new(
        def: &'a Definition,
        device: &'a Arc<DeviceRecord>,
        store: &'a DeviceStore,
        options: &'a Payload,
        state: &'a Payload,
    ) -> Self {
        Self {
            model: &def.model,
            device,
            options,
            state,
            endpoints: &def.endpoints,
            store,
            flags: def.flags_for(device),
            clusters: def.clusters(),
        }
    }

    /// The meta of a `/set` / `/get` with `message`, to the default endpoint (see
    /// [`SetMeta::with_endpoint`] / [`SetMeta::with_target`]).
    #[must_use]
    pub fn for_set(self, message: &'a Payload) -> SetMeta<'a> {
        SetMeta {
            meta: self,
            message,
            endpoint_name: None,
            target: ConvertTarget::Endpoint(None),
        }
    }

    /// Cached attribute of the device (first endpoint having it), e.g. `colorTempPhysicalMin`.
    pub fn cached(&self, cluster: &str, attribute: &str) -> Option<&Json> {
        self.device
            .endpoints
            .values()
            .find_map(|e| e.cached_attribute(cluster, attribute))
    }

    /// herdsman `utils.postfixWithEndpointName(value, msg, model, meta)`.
    pub fn postfix(&self, value: &str, msg: &ZclMessage) -> String {
        self.endpoints
            .postfix(value, Some(self.device), msg.endpoint)
    }

    /// herdsman `utils.getEndpointName(msg, model, meta)`.
    pub fn endpoint_name_of(&self, msg: &ZclMessage) -> Option<String> {
        self.endpoints.name_of(Some(self.device), msg.endpoint)
    }
}

impl<'a> SetMeta<'a> {
    /// herdsman `if (Array.isArray(meta.mapped)) throw new Error("Not supported for groups")`.
    pub fn not_for_groups(&self) -> Result<()> {
        if matches!(self.target, ConvertTarget::Group(_)) {
            anyhow::bail!("Not supported for groups");
        }
        Ok(())
    }

    /// herdsman `utils.assertEndpoint(entity)`: a group isn't an endpoint.
    pub fn assert_endpoint(&self) -> Result<()> {
        if matches!(self.target, ConvertTarget::Group(_)) {
            anyhow::bail!("Not an endpoint");
        }
        Ok(())
    }

    /// herdsman `getMetaValue(entity, meta.mapped, key, "allEqual", false)`: the definition's
    /// flag, for a group only when every member's definition has it.
    pub fn definition_flag(&self, get: fn(DefinitionFlags) -> bool) -> bool {
        match self.target {
            ConvertTarget::Group(group) => {
                let mut values = group.members.iter().map(|m| get(m.flags));
                let first = values.next().unwrap_or(false);
                first && values.all(|v| v == first)
            }
            ConvertTarget::Endpoint(_) => get(self.meta.flags),
        }
    }

    /// `utils.getMetaValue(entity, meta.mapped, "pinCodeCount")`: of a group, the first member's
    /// with one.
    pub fn pin_code_count(&self) -> Option<u16> {
        match self.target {
            ConvertTarget::Group(group) => {
                group.members.iter().find_map(|m| m.flags.pin_code_count)
            }
            ConvertTarget::Endpoint(_) => self.meta.flags.pin_code_count,
        }
    }

    /// `utils.getOptions(meta.mapped, entity).timeout`: of a group, the last member's with one
    /// (`getMetaValues` lets each definition overwrite it).
    pub fn request_timeout(&self) -> Option<u32> {
        match self.target {
            ConvertTarget::Group(group) => {
                group.members.iter().rev().find_map(|m| m.flags.timeout_ms)
            }
            ConvertTarget::Endpoint(_) => self.meta.flags.timeout_ms,
        }
    }

    /// herdsman `entity.ID` of a request to an endpoint: the target endpoint, else the one
    /// `endpoint_name` names, else the device's first.
    pub fn endpoint_id(&self) -> u8 {
        match self.target {
            ConvertTarget::Endpoint(Some(ep)) => ep,
            _ => self
                .endpoint_name
                .and_then(|n| self.meta.endpoints.id_of(Some(self.meta.device), n))
                .unwrap_or_else(|| self.meta.device.default_endpoint()),
        }
    }

    /// herdsman `entity.meta[key]`: of the target endpoint (`endpoints.<id>.meta` in
    /// `database.db`), or of the group. [`crate::DeviceField::EntityMeta`] sets it.
    pub fn entity_meta(&self, key: &str) -> Option<&Json> {
        match self.target {
            ConvertTarget::Group(group) => group.meta.get(key),
            ConvertTarget::Endpoint(_) => {
                let endpoint = self.meta.device.endpoints.get(&self.endpoint_id())?;
                endpoint.meta.get(key)
            }
        }
    }

    /// The meta for a request sent to `target`.
    #[must_use]
    pub fn with_target(self, target: ConvertTarget<'a>) -> Self {
        Self { target, ..self }
    }

    /// The meta for a request addressed to the endpoint `endpoint_name`.
    #[must_use]
    pub fn with_endpoint(self, endpoint_name: Option<&'a str>) -> Self {
        Self {
            endpoint_name,
            ..self
        }
    }

    /// The same request with another `message`.
    #[must_use]
    pub fn with_message(self, message: &'a Payload) -> Self {
        Self { message, ..self }
    }
}
