//! Resolution of the devices, endpoints and groups that topics and requests name (zigbee2mqtt
//! `resolveEntity` / `resolveEntityAndEndpoint`).

use std::sync::Arc;

use serde_json::Value as Json;

use super::Bridge;
use super::error::ApiError;
use crate::database::DeviceRecord;
use crate::types::Ieee;

/// What a `<name>/set` topic addresses.
pub(super) enum Entity<'a> {
    /// A device, with the endpoint named after the device name (`<name>/<endpoint>`).
    Device {
        ieee: Ieee,
        endpoint: Option<&'a str>,
    },
    Group(u16),
}

/// A device a request names, with the endpoint it addresses.
pub(super) struct DeviceRef {
    pub ieee: Ieee,
    pub record: Arc<DeviceRecord>,
    /// The friendly name ("Coordinator" for the coordinator).
    pub name: String,
    pub endpoint: u8,
}

impl Bridge {
    /// zigbee2mqtt `resolveEntity`: a device first, then a group, then `<device>/<endpoint>`.
    pub(super) fn resolve_entity<'a>(&self, name: &'a str) -> Result<Entity<'a>, ApiError> {
        if self.controller.resolve_device(name).is_none()
            && let Some(id) = self.controller.resolve_group(name)
        {
            return Ok(Entity::Group(id));
        }
        let (ieee, endpoint) = self
            .resolve_device_endpoint(name)
            .ok_or_else(|| ApiError::EntityUnknown(name.into()))?;
        Ok(Entity::Device { ieee, endpoint })
    }

    /// A device by friendly name or IEEE address, or `<device>/<endpoint>`.
    pub(super) fn resolve_device_endpoint<'a>(
        &self,
        name: &'a str,
    ) -> Option<(Ieee, Option<&'a str>)> {
        let c = &self.controller;
        c.resolve_device(name).map(|ieee| (ieee, None)).or_else(|| {
            let (device, endpoint) = name.rsplit_once('/')?;
            let ieee = c.resolve_device(device).filter(|_| !endpoint.is_empty())?;
            Some((ieee, Some(endpoint)))
        })
    }

    /// The device `name` (friendly name or IEEE address).
    pub(super) fn device_by_name(&self, name: &str) -> Result<Ieee, ApiError> {
        self.controller
            .resolve_device(name)
            .ok_or_else(|| ApiError::DeviceNotFound(name.into()))
    }

    /// The group `name` (friendly name or ID).
    pub(super) fn group_by_name(&self, name: &str) -> Result<u16, ApiError> {
        self.controller
            .resolve_group(name)
            .ok_or_else(|| ApiError::GroupNotFound(name.into()))
    }

    /// The record of the device `name` (friendly name or IEEE address).
    pub(super) fn device_record(&self, name: &str) -> Result<Arc<DeviceRecord>, ApiError> {
        let ieee = self.device_by_name(name)?;
        self.controller
            .device(ieee)
            .ok_or_else(|| ApiError::DeviceNotFound(name.into()))
    }

    /// The device `name` (possibly `<device>/<endpoint>`) of a request and its endpoint:
    /// `endpoint` (a number, an endpoint name or `default`) when given, else the one in the name,
    /// else the default endpoint.
    pub(super) fn device_ref(
        &self,
        name: &str,
        endpoint: Option<&Json>,
    ) -> Result<DeviceRef, ApiError> {
        let c = &self.controller;
        let missing = || ApiError::DeviceNotFound(name.into());
        let (ieee, named) = self.resolve_device_endpoint(name).ok_or_else(missing)?;
        let record = c.device(ieee).ok_or_else(missing)?;
        let display = c.display_name(&record);
        let key = endpoint
            .filter(|e| !e.is_null())
            .cloned()
            .or_else(|| named.map(|n| Json::String(n.into())));
        let endpoint = self.resolve_endpoint(&record, &display, key.as_ref())?;
        Ok(DeviceRef {
            ieee,
            record,
            name: display,
            endpoint,
        })
    }

    /// Resolves an endpoint key (number, number as text, endpoint name, `default` or none) of a
    /// device.
    pub(super) fn resolve_endpoint(
        &self,
        dev: &DeviceRecord,
        name: &str,
        key: Option<&Json>,
    ) -> Result<u8, ApiError> {
        let key = key.filter(|k| !k.is_null()).and_then(|k| match k {
            Json::String(s) => Some(s.clone()),
            Json::Number(n) => Some(n.to_string()),
            _ => None,
        });
        let def = self.controller.definition_for(dev);
        let named = |n: &str| {
            def.as_ref().and_then(|d| {
                d.endpoints
                    .map
                    .iter()
                    .find(|(k, _)| k == n)
                    .map(|(_, e)| *e)
            })
        };
        let endpoint = match key.as_deref() {
            None | Some("default") => named("default").or_else(|| dev.first_endpoint()),
            Some(k) => k.parse::<u8>().ok().or_else(|| named(k)),
        };
        endpoint
            .filter(|e| dev.ep_list.contains(e) || dev.endpoint(*e).is_some())
            .ok_or_else(|| ApiError::NoEndpoint {
                device: name.into(),
                endpoint: key.unwrap_or_else(|| "default".into()),
            })
    }
}
