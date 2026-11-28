//! The converter model: messages, converter context ([`Meta`]), converters and extends.

use std::sync::Arc;

use anyhow::Result;
use serde_json::{Map, Value as Json};

use crate::database::DeviceRecord;
use crate::devices::DeviceStore;
use crate::devices::action::Action;
use crate::devices::exposes::Expose;
use crate::protocol::zcl::CustomCluster;

pub type Payload = Map<String, Json>;

/// A decoded ZCL message, shaped like zigbee-herdsman's message passed to `fromZigbee`.
#[derive(Debug, Clone)]
pub struct ZclMessage {
    /// Cluster name, e.g. `genOnOff`.
    pub cluster: String,
    /// `attributeReport`, `readResponse`, `command<Name>`, ...
    pub msg_type: String,
    pub endpoint: u8,
    pub data: Payload,
    pub linkquality: u8,
    /// ZCL transaction sequence number (`msg.meta.zclTransactionSequenceNumber`)
    pub tsn: u8,
}

/// Context given to converters.
pub struct Meta<'a> {
    pub model: &'a str,
    pub device: &'a DeviceRecord,
    /// Device options from `configuration.yaml` (calibration, precision, ...).
    pub options: &'a Payload,
    /// Current (cached) state of the device.
    pub state: &'a Payload,
    /// The whole `/set` message (herdsman `meta.message`); empty outside of `convertSet`.
    pub message: &'a Payload,
    /// The endpoint a `/set` / `/get` is addressed to (zigbee2mqtt `meta.endpoint_name`), from the
    /// topic (`<device>/<endpoint>/set`) or the key (`state_l1`).
    pub endpoint_name: Option<&'a str>,
    /// The definition's endpoint names (herdsman `definition.endpoint` / `meta.multiEndpoint`).
    pub endpoints: &'a EndpointNames,
    /// State converters keep between messages (herdsman `globalStore`).
    pub store: &'a DeviceStore,
}

impl Meta<'_> {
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
}

/// A definition without endpoint names.
#[cfg(test)]
pub static NO_ENDPOINTS: EndpointNames = EndpointNames {
    map: Vec::new(),
    existing_only: false,
    multi_endpoint: false,
    skip: Vec::new(),
};

impl EndpointNames {
    /// Whether the definition names endpoints at all (`definition.endpoint` is set).
    pub fn is_defined(&self) -> bool {
        !self.map.is_empty() || self.existing_only
    }

    /// `definition.endpoint(device)`; without a device (herdsman's dummy device) all names.
    pub fn resolve(&self, device: Option<&DeviceRecord>) -> Vec<(String, u8)> {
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

/// Result of a `convertSet`.
#[derive(Debug, Default)]
pub struct SetResult {
    pub actions: Vec<Action>,
    /// Optimistic state update published after the actions succeeded.
    pub state: Payload,
}

pub type NativeFz = Arc<dyn Fn(&ZclMessage, &Meta) -> Option<Payload> + Send + Sync>;

pub type NativeSet = Arc<dyn Fn(&str, &Json, &Meta) -> Result<SetResult> + Send + Sync>;

pub type NativeGet = Arc<dyn Fn(&str, &Meta) -> Result<Vec<Action>> + Send + Sync>;

pub type NativeRespond = Arc<dyn Fn(&ZclMessage, &Meta) -> Vec<Action> + Send + Sync>;

/// Device dependent exposes; `None` is herdsman's dummy device (documentation, option lists).
pub type NativeExposes = Arc<dyn Fn(Option<&DeviceRecord>) -> Vec<Expose> + Send + Sync>;

/// Exposes depending on the device (herdsman `exposes: [(device, options) => [...]]`), inserted
/// at `index` of the static exposes.
#[derive(Clone)]
pub struct DynamicExposes {
    pub index: usize,
    pub exposes: NativeExposes,
}

#[derive(Clone)]
pub struct ScriptFn {
    pub ptr: rhai::FnPtr,
    pub ast: Arc<rhai::AST>,
}

#[derive(Clone)]
pub enum FzImpl {
    Native(NativeFz),
    Script(ScriptFn),
}

#[derive(Clone)]
pub struct FromZigbee {
    pub cluster: String,
    pub types: Vec<String>,
    pub options: Vec<Expose>,
    pub convert: FzImpl,
}

#[derive(Clone)]
pub enum SetImpl {
    Native(NativeSet),
    Script(ScriptFn),
}

#[derive(Clone)]
pub enum GetImpl {
    Native(NativeGet),
    Script(ScriptFn),
}

#[derive(Clone, Default)]
pub struct ToZigbee {
    pub keys: Vec<String>,
    pub options: Vec<Expose>,
    pub set: Option<SetImpl>,
    pub get: Option<GetImpl>,
    /// herdsman `endpoints`: the converter only handles keys addressed to these endpoint names.
    pub endpoints: Option<Vec<String>>,
}

/// A `fromZigbee` converter that answers the device instead of producing state
/// (herdsman converters calling `msg.endpoint.command(...)`, e.g. Tuya time sync).
#[derive(Clone)]
pub struct Responder {
    pub cluster: String,
    pub types: Vec<String>,
    pub respond: NativeRespond,
}

/// A reusable bundle of exposes, converters and configure steps (herdsman `modernExtend`).
#[derive(Clone, Default)]
pub struct Extend {
    pub exposes: Vec<Expose>,
    pub options: Vec<Expose>,
    pub from_zigbee: Vec<FromZigbee>,
    pub to_zigbee: Vec<ToZigbee>,
    pub configure: Vec<Action>,
    pub responders: Vec<Responder>,
    pub poll: Vec<Poll>,
    pub custom_clusters: Vec<CustomCluster>,
    /// Exposes computed per device, appended after this extend's static exposes.
    pub dynamic_exposes: Vec<NativeExposes>,
    /// herdsman `endpoint` / `meta.multiEndpoint` (`m.deviceEndpoints`).
    pub endpoints: Option<EndpointNames>,
}

/// herdsman `m.poll()`: actions executed periodically.
#[derive(Clone, Debug)]
pub struct Poll {
    /// Default interval; `<= 0` disables the poll.
    pub interval_secs: i64,
    /// Device option overriding the interval (e.g. `measurement_poll_interval`).
    pub option: Option<String>,
    pub actions: Vec<Action>,
}

impl Poll {
    /// Interval in seconds for a device with `options`, `None` when polling is disabled.
    pub fn interval(&self, options: &Payload) -> Option<u64> {
        let secs = self
            .option
            .as_deref()
            .and_then(|o| options.get(o))
            .and_then(|v| {
                v.as_f64()
                    .or_else(|| v.as_str().and_then(|s| s.parse().ok()))
            })
            .map_or(self.interval_secs, |v| v as i64);
        u64::try_from(secs).ok().filter(|s| *s > 0)
    }
}
