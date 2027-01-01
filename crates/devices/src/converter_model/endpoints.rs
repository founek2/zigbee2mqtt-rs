//! The names of a device's endpoints ([`EndpointNames`]) and the routing of `/set` keys.

use std::sync::Arc;

use model::database::DeviceRecord;

/// Names of a device's endpoints: herdsman `definition.endpoint(device)` (`m.deviceEndpoints`)
/// plus `meta.multiEndpoint` / `meta.multiEndpointSkip`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct EndpointNames {
    /// name -> endpoint ID, in definition order
    pub map: Vec<(String, u8)>,
    /// Only the endpoints the device has are named (Shelly's `shellyDeviceEndpoints`).
    pub existing_only: bool,
    /// `meta.multiEndpoint`: converters postfix their properties with the endpoint name.
    pub multi_endpoint: bool,
    /// `meta.multiEndpointSkip`: properties published without the endpoint name.
    pub skip: Vec<String>,
    /// `endpoint: (device) => ({..})` computed from the device (its endpoints), instead of `map`.
    pub function: Option<EndpointsFn>,
}

/// The names of a device's endpoints computed from the device (a script's `endpoints: |device|`).
pub type NativeEndpoints = Arc<dyn Fn(&DeviceRecord) -> Vec<(String, u8)> + Send + Sync>;

/// [`NativeEndpoints`] of [`EndpointNames`] (equal when it is the same function).
#[derive(Clone)]
pub struct EndpointsFn(pub NativeEndpoints);

impl std::fmt::Debug for EndpointsFn {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("EndpointsFn")
    }
}

impl PartialEq for EndpointsFn {
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }
}

impl EndpointNames {
    /// Whether the definition names endpoints at all (`definition.endpoint` is set).
    pub fn is_defined(&self) -> bool {
        !self.map.is_empty() || self.existing_only || self.function.is_some()
    }

    /// `definition.endpoint(device)`; without a device (herdsman's dummy device) all names (none
    /// for a function, which needs the device's endpoints).
    pub fn resolve(&self, device: Option<&DeviceRecord>) -> Vec<(String, u8)> {
        if let Some(EndpointsFn(f)) = &self.function {
            return device.map(|d| f(d)).unwrap_or_default();
        }
        match device {
            Some(d) if self.existing_only => self
                .map
                .iter()
                .filter(|(_, id)| d.ep_list.contains(id))
                .cloned()
                .collect(),
            _ => self.map.clone(),
        }
    }

    /// Endpoint names for the property / topic parser (zigbee2mqtt `getEndpointNames`).
    pub fn names(&self, device: Option<&DeviceRecord>) -> Vec<String> {
        self.resolve(device)
            .into_iter()
            .map(|(n, _)| n)
            .filter(|n| n != "default")
            .collect()
    }

    /// The name of endpoint `id` (herdsman `getKey(definition.endpoint(device), id)`).
    pub fn name_of(&self, device: Option<&DeviceRecord>, id: u8) -> Option<String> {
        self.resolve(device)
            .into_iter()
            .find(|(_, e)| *e == id)
            .map(|(n, _)| n)
    }

    /// The ID of the endpoint named `name`.
    pub fn id_of(&self, device: Option<&DeviceRecord>, name: &str) -> Option<u8> {
        self.resolve(device)
            .into_iter()
            .find(|(n, _)| n == name)
            .map(|(_, e)| e)
    }

    /// zigbee2mqtt `Device.endpoint(key)`: the endpoint named `name` (a number is the endpoint
    /// ID), without a name the `default` one or else the device's first; only an endpoint the
    /// device has.
    pub fn endpoint(&self, device: &DeviceRecord, name: Option<&str>) -> Option<u8> {
        let id = match name {
            Some(n) => match n.parse::<u8>() {
                Ok(id) => Some(id),
                Err(_) => self.id_of(Some(device), n),
            },
            None => {
                let default = self.id_of(Some(device), "default");
                return default
                    .filter(|id| device.ep_list.contains(id))
                    .or_else(|| device.first_endpoint());
            }
        };
        id.filter(|id| device.ep_list.contains(id))
    }

    /// herdsman `postfixWithEndpointName`: `value_<endpoint name>` for multi endpoint
    /// definitions (unless the value is skipped or the endpoint has no name).
    pub fn postfix(&self, value: &str, device: Option<&DeviceRecord>, id: u8) -> String {
        if !self.multi_endpoint || self.skip.iter().any(|s| s == value) {
            return value.to_string();
        }
        let name = if self.is_defined() {
            self.name_of(device, id)
        } else {
            Some(id.to_string())
        };
        match name {
            Some(n) => format!("{value}_{n}"),
            None => value.to_string(),
        }
    }
}

/// A key of a `/set` / `/get` message routed to its endpoint and converter.
#[derive(Debug, Clone, PartialEq)]
pub struct Routed {
    /// The key without the endpoint name.
    pub key: String,
    /// zigbee2mqtt `meta.endpoint_name`
    pub endpoint_name: Option<String>,
    /// The endpoint the key is addressed to (topic or key), `None` for the default one.
    pub endpoint: Option<u8>,
    /// The endpoint the converter talks to (`localTarget`): the addressed or the default one.
    pub target: u8,
    pub converter: Option<usize>,
}
