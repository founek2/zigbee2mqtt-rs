//! Device definitions.
//!
//! Building blocks (exposes, converters, extends, ZCL actions) are native Rust. Device
//! definitions are Rhai scripts in the `devices/` directory which compose those blocks and
//! can add their own converters as Rhai closures. A script is evaluated once at load time
//! into a native [`Definition`]; only script converters are interpreted afterwards.

pub mod exposes;
mod kelvin_xy;
mod light;
mod native;
mod script;

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value as Json, json};

use crate::database::DeviceRecord;
pub use crate::protocol::zcl::{CustomAttribute, CustomCluster};
pub use exposes::Expose;
pub use native::tuya;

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

/// A request to the device, produced by `toZigbee` converters, configure steps and polls.
#[derive(Debug, Clone, PartialEq)]
pub enum Action {
    /// A request to a cluster of the device (or its cached attributes).
    Zcl(ZclAction),
    /// Sets a field of the device in `database.db` (`powerSource`, `checkinInterval`, ...), like
    /// herdsman-converters' `device.powerSource = ...; device.save()`. With `only_if` the field
    /// is changed only when its current value equals it (e.g. `"Unknown"`).
    SetDeviceField {
        field: String,
        value: Json,
        only_if: Option<Json>,
    },
    /// Executes `action` after `ms` milliseconds without waiting for it (herdsman `setTimeout`).
    Delayed { ms: u64, action: Box<Action> },
    /// Executes `action`, a failure is only logged (herdsman `try { .. } catch { }`).
    Optional(Box<Action>),
    /// `action` sent with another application profile (herdsman `{profileId}` option, e.g.
    /// Shelly's 0xC001 clusters).
    WithProfile {
        profile: u16,
        action: Box<ZclAction>,
    },
    /// A `ConfigureReporting` whose reportable change is scaled by the cached
    /// `divisor / multiplier` attributes of its cluster (herdsman `genericMeter` configure).
    ScaledReporting {
        divisor: String,
        multiplier: String,
        action: Box<ZclAction>,
    },
    /// `actions` once per selected endpoint of the device, requests without an endpoint sent
    /// to it (herdsman configure loops like `for (const ep of getEndpointsWithCluster(...))`).
    ForEachEndpoint {
        endpoints: EndpointSelector,
        actions: Vec<Action>,
    },
    /// A read that fails with `error` unless the device answers `attribute` = `value` (herdsman
    /// converters checking `(await entity.read(...)).attribute`).
    ExpectRead {
        action: Box<ZclAction>,
        attribute: String,
        value: Json,
        error: String,
    },
}

impl From<ZclAction> for Action {
    fn from(a: ZclAction) -> Self {
        Self::Zcl(a)
    }
}

/// A request addressed to one cluster of the device. `endpoint: None` picks the first endpoint
/// implementing the cluster.
#[derive(Debug, Clone, PartialEq)]
pub enum ZclAction {
    Command {
        endpoint: Option<u8>,
        cluster: String,
        command: u8,
        cluster_specific: bool,
        payload: Vec<u8>,
        manufacturer_code: Option<u16>,
        /// Do not wait for (and ask the device not to send) a default response.
        disable_response: bool,
    },
    Read {
        endpoint: Option<u8>,
        cluster: String,
        attributes: Vec<String>,
        manufacturer_code: Option<u16>,
    },
    Write {
        endpoint: Option<u8>,
        cluster: String,
        /// `(attribute name or id, explicit data type, value)`
        attributes: Vec<(String, Option<u8>, Json)>,
        manufacturer_code: Option<u16>,
        disable_response: bool,
    },
    Bind {
        endpoint: Option<u8>,
        cluster: String,
    },
    ConfigureReporting {
        endpoint: Option<u8>,
        cluster: String,
        attribute: String,
        min: u16,
        max: u16,
        change: Json,
    },
    /// herdsman `endpoint.saveClusterAttributeKeyValue`: stores attribute values in the
    /// database cache without talking to the device (e.g. fixed divisors).
    SaveAttributes {
        endpoint: Option<u8>,
        cluster: String,
        data: Payload,
    },
}

/// Which endpoints an [`Action::ForEachEndpoint`] runs on.
#[derive(Debug, Clone, PartialEq)]
pub enum EndpointSelector {
    /// herdsman `getEndpointsWithCluster(device, cluster, "input")` (fails when there is none)
    InputCluster(String),
    /// `getEndpointsWithCluster(device, cluster, "output")`
    OutputCluster(String),
    /// The device's endpoints among the named ones (`endpointNames` of `setupConfigureFor*`).
    Names(Vec<String>),
    /// The device's endpoints among these IDs (`device.getEndpoint(id)` when it exists).
    Ids(Vec<u8>),
}

impl Action {
    /// The action with `endpoint` for every request that does not name one (herdsman converters
    /// sending to `entity`, the endpoint a `/set` is addressed to).
    pub fn with_default_endpoint(self, endpoint: u8) -> Action {
        match self {
            Action::Zcl(z) => Action::Zcl(z.with_default_endpoint(endpoint)),
            Action::WithProfile { profile, action } => Action::WithProfile {
                profile,
                action: Box::new(action.with_default_endpoint(endpoint)),
            },
            Action::ScaledReporting {
                divisor,
                multiplier,
                action,
            } => Action::ScaledReporting {
                divisor,
                multiplier,
                action: Box::new(action.with_default_endpoint(endpoint)),
            },
            Action::Delayed { ms, action } => Action::Delayed {
                ms,
                action: Box::new(action.with_default_endpoint(endpoint)),
            },
            Action::Optional(a) => Action::Optional(Box::new(a.with_default_endpoint(endpoint))),
            Action::ExpectRead {
                action,
                attribute,
                value,
                error,
            } => Action::ExpectRead {
                action: Box::new(action.with_default_endpoint(endpoint)),
                attribute,
                value,
                error,
            },
            other => other,
        }
    }
}

impl ZclAction {
    pub fn with_default_endpoint(mut self, ep: u8) -> ZclAction {
        let endpoint = match &mut self {
            Self::Command { endpoint, .. }
            | Self::Read { endpoint, .. }
            | Self::Write { endpoint, .. }
            | Self::Bind { endpoint, .. }
            | Self::ConfigureReporting { endpoint, .. }
            | Self::SaveAttributes { endpoint, .. } => endpoint,
        };
        endpoint.get_or_insert(ep);
        self
    }
}

impl ZclAction {
    /// The cluster (name or number) and the explicit endpoint the action targets.
    pub fn target(&self) -> (&str, Option<u8>) {
        match self {
            Self::Command {
                cluster, endpoint, ..
            }
            | Self::Read {
                cluster, endpoint, ..
            }
            | Self::Write {
                cluster, endpoint, ..
            }
            | Self::Bind { cluster, endpoint }
            | Self::ConfigureReporting {
                cluster, endpoint, ..
            }
            | Self::SaveAttributes {
                cluster, endpoint, ..
            } => (cluster, *endpoint),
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

/// herdsman-converters `Fingerprint` (the fields used by the supported devices).
#[derive(Clone, Debug, PartialEq, Default, Serialize, Deserialize)]
pub struct Fingerprint {
    pub model_id: Option<String>,
    pub manufacturer_name: Option<String>,
    /// `type`: `EndDevice`, `Router`
    pub device_type: Option<String>,
    pub endpoints: Option<Vec<FingerprintEndpoint>>,
    pub priority: i64,
}

#[derive(Clone, Debug, PartialEq, Default, Serialize, Deserialize)]
pub struct FingerprintEndpoint {
    pub id: Option<u8>,
    pub profile_id: Option<u16>,
    pub device_id: Option<u16>,
    pub input_clusters: Option<Vec<u16>>,
    pub output_clusters: Option<Vec<u16>>,
}

impl Fingerprint {
    /// `isFingerprintMatch`
    pub fn matches(&self, dev: &DeviceRecord) -> bool {
        let eq = |f: &Option<String>, d: &Option<String>| {
            f.as_deref().is_none_or(|f| d.as_deref() == Some(f))
        };
        let basic = eq(&self.model_id, &dev.model_id)
            && eq(&self.manufacturer_name, &dev.manuf_name)
            && self
                .device_type
                .as_deref()
                .is_none_or(|t| dev.device_type == t);
        let Some(endpoints) = &self.endpoints else {
            return basic;
        };
        if !basic
            || endpoints.iter().map(|e| e.id).collect::<Vec<_>>()
                != dev.ep_list.iter().map(|e| Some(*e)).collect::<Vec<_>>()
        {
            return false;
        }
        endpoints.iter().all(|f| {
            let d = f.id.and_then(|id| dev.endpoint(id));
            f.device_id
                .is_none_or(|v| d.is_some_and(|d| d.dev_id == Some(v)))
                && f.profile_id
                    .is_none_or(|v| d.is_some_and(|d| d.prof_id == Some(v)))
                && f.input_clusters
                    .as_ref()
                    .is_none_or(|v| d.is_some_and(|d| &d.in_cluster_list == v))
                && f.output_clusters
                    .as_ref()
                    .is_none_or(|v| d.is_some_and(|d| &d.out_cluster_list == v))
        })
    }
}

/// `whiteLabel` entry with a fingerprint: devices matching it are published with this model,
/// vendor and description.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct WhiteLabel {
    pub vendor: Option<String>,
    pub model: String,
    pub description: Option<String>,
    pub fingerprint: Vec<Fingerprint>,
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

/// Device definitions compiled into the binary from `devices/` (see `build.rs`).
pub mod bundled {
    include!(concat!(env!("OUT_DIR"), "/bundled_devices.rs"));
}

/// `*.rhai` files below `dir` (one folder per brand, any depth), sorted.
pub fn rhai_files(dir: &Path) -> Result<Vec<PathBuf>> {
    let mut files = vec![];
    let mut dirs = vec![dir.to_path_buf()];
    while let Some(d) = dirs.pop() {
        for entry in std::fs::read_dir(&d).with_context(|| format!("reading {}", d.display()))? {
            let path = entry?.path();
            if path.is_dir() {
                dirs.push(path);
            } else if path.extension().is_some_and(|e| e == "rhai") {
                files.push(path);
            }
        }
    }
    files.sort();
    Ok(files)
}

/// Index-entry prefix of bundled scripts (`bundled:<path below devices/>`).
const BUNDLED_PREFIX: &str = "bundled:";

/// Where the scripts of a definition set are read from.
#[derive(Clone, Copy, Debug)]
pub enum Location<'a> {
    /// `*.rhai` files below a directory
    Dir(&'a Path),
    /// the definitions bundled into the binary
    Bundled,
}

/// Where a definition comes from, published as `definition.source` in `bridge/devices`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Source {
    /// The definitions shipped with this program (`--devices`).
    #[default]
    Native,
    /// User supplied definitions (`--external-devices`), like zigbee2mqtt's external converters.
    External,
}

impl Source {
    pub fn as_str(self) -> &'static str {
        match self {
            Source::Native => "native",
            Source::External => "external",
        }
    }
}

/// A device definition: the matching / naming metadata plus the shared body (converters,
/// exposes, ...). A white label shares the body of its definition.
#[derive(Clone)]
pub struct Definition {
    pub zigbee_model: Vec<String>,
    pub fingerprint: Vec<Fingerprint>,
    pub model: String,
    pub vendor: String,
    pub description: String,
    pub white_label: Vec<WhiteLabel>,
    pub source: Source,
    pub body: Arc<DefinitionBody>,
}

impl std::ops::Deref for Definition {
    type Target = DefinitionBody;
    fn deref(&self) -> &DefinitionBody {
        &self.body
    }
}

#[derive(Clone, Default)]
pub struct DefinitionBody {
    pub exposes: Vec<Expose>,
    pub options: Vec<Expose>,
    pub from_zigbee: Vec<FromZigbee>,
    pub to_zigbee: Vec<ToZigbee>,
    pub configure: Vec<Action>,
    pub responders: Vec<Responder>,
    pub poll: Vec<Poll>,
    pub custom_clusters: Vec<CustomCluster>,
    pub dynamic_exposes: Vec<DynamicExposes>,
    /// Endpoint names (`m.deviceEndpoints`)
    pub endpoints: EndpointNames,
    /// `forceDeviceType`
    pub device_type: Option<String>,
    /// OTA support (`ota: true` or extra metadata for matching images)
    pub ota: Option<OtaExtraMetas>,
}

/// herdsman `OtaExtraMetas`: extra matching data when a vendor does not follow the spec.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct OtaExtraMetas {
    pub manufacturer_name: Option<String>,
    pub model_id: Option<String>,
    pub ota_header_string: Option<String>,
    pub hardware_version_min: Option<u16>,
    pub hardware_version_max: Option<u16>,
}

impl DefinitionBody {
    /// Port of herdsman-converters' `processExtensions` + `prepareDefinition`.
    fn finalize(mut self, extends: Vec<Extend>) -> Self {
        for ext in extends {
            self.exposes.extend(ext.exposes);
            let index = self.exposes.len();
            self.dynamic_exposes.extend(
                ext.dynamic_exposes
                    .into_iter()
                    .map(|exposes| DynamicExposes { index, exposes }),
            );
            for c in ext.custom_clusters {
                // deviceAddCustomCluster: a cluster with the same name gets the attributes added
                match self.custom_clusters.iter_mut().find(|e| e.name == c.name) {
                    Some(e) => e.attributes.extend(c.attributes),
                    None => self.custom_clusters.push(c),
                }
            }
            self.options.extend(ext.options);
            self.from_zigbee.extend(ext.from_zigbee);
            self.to_zigbee.extend(ext.to_zigbee);
            self.configure.extend(ext.configure);
            self.responders.extend(ext.responders);
            self.poll.extend(ext.poll);
            if let Some(endpoints) = ext.endpoints {
                // `meta = Object.assign({}, ext.meta, meta)`: the definition's own meta wins
                self.endpoints = EndpointNames {
                    multi_endpoint: self.endpoints.multi_endpoint || endpoints.multi_endpoint,
                    skip: if self.endpoints.skip.is_empty() {
                        endpoints.skip
                    } else {
                        self.endpoints.skip.clone()
                    },
                    ..endpoints
                };
            }
        }
        // herdsman processExtensions: the static `action` exposes become one, appended last
        // (actions of device dependent exposes stay where they are)
        if self
            .exposes
            .iter()
            .any(|e| e.name.as_deref() == Some("action"))
        {
            // device dependent exposes keep their place among the remaining static ones
            for d in &mut self.dynamic_exposes {
                d.index -= self.exposes[..d.index]
                    .iter()
                    .filter(|e| e.name.as_deref() == Some("action"))
                    .count();
            }
            let mut values: Vec<Json> = vec![];
            for e in self
                .exposes
                .iter()
                .filter(|e| e.name.as_deref() == Some("action"))
            {
                if e.kind == "enum" {
                    for v in e.values.iter().flatten() {
                        let v = match v {
                            Json::String(_) => v.clone(),
                            other => json!(other.to_string()),
                        };
                        if !values.contains(&v) {
                            values.push(v);
                        }
                    }
                }
            }
            self.exposes.retain(|e| e.name.as_deref() != Some("action"));
            self.exposes.push(exposes::presets::action(values));
        }
        let mut keys: Vec<String> = self.options.iter().filter_map(|o| o.name.clone()).collect();
        // calibration / precision options derived from the exposes
        let mut extra = vec![];
        // herdsman: `exposes({isDummyDevice: true}, {})`
        let all = Definition::exposes_of(&self, None);
        for e in &all {
            let Some(name) = e.name.as_deref() else {
                continue;
            };
            if e.kind != "numeric" || keys.iter().any(|k| k == name) {
                continue;
            }
            let Some(precision) = exposes::default_precision(name) else {
                continue;
            };
            if name == "voltage" && e.unit.as_deref() == Some("mV") {
                continue;
            }
            let kind = if exposes::is_percentual(name) {
                "percentual"
            } else {
                "absolute"
            };
            extra.push(exposes::presets::calibration(name, kind).with_value_step(json!(0.1)));
            if precision != 0 {
                extra.push(exposes::presets::precision(name));
            }
            keys.push(name.to_string());
        }
        self.options.extend(extra);
        // options contributed by converters (toZigbee first, like herdsman)
        let converter_options: Vec<Expose> = self
            .to_zigbee
            .iter()
            .flat_map(|t| t.options.clone())
            .chain(self.from_zigbee.iter().flat_map(|f| f.options.clone()))
            .collect();
        for o in converter_options {
            let name = o.name.clone().unwrap_or_default();
            if !keys.contains(&name) {
                keys.push(name);
                self.options.push(o);
            }
        }
        self
    }
}

impl Definition {
    /// The definition published for a device matching white label `w`.
    pub fn with_white_label(&self, w: &WhiteLabel) -> Definition {
        Definition {
            model: w.model.clone(),
            vendor: w.vendor.clone().unwrap_or_else(|| self.vendor.clone()),
            description: w
                .description
                .clone()
                .unwrap_or_else(|| self.description.clone()),
            white_label: vec![],
            ..self.clone()
        }
    }

    /// Cluster / attribute names for devices of this definition.
    pub fn clusters(&self) -> crate::protocol::zcl::Clusters<'_> {
        crate::protocol::zcl::Clusters::new(&self.custom_clusters)
    }

    /// Exposes of a device; device dependent exposes are evaluated for `device` (`None`: like
    /// herdsman's dummy device).
    pub fn exposes_for(&self, device: Option<&DeviceRecord>) -> Vec<Expose> {
        Self::exposes_of(&self.body, device)
    }

    /// Static exposes with the device dependent ones inserted (`None`: herdsman's dummy device).
    fn exposes_of(body: &DefinitionBody, device: Option<&DeviceRecord>) -> Vec<Expose> {
        let mut out = body.exposes.clone();
        for d in body.dynamic_exposes.iter().rev() {
            let items = (d.exposes)(device);
            let at = d.index.min(out.len());
            out.splice(at..at, items);
        }
        out
    }

    /// Exposes as published in `bridge/devices` (zigbee2mqtt appends `linkquality`).
    pub fn exposes_with_linkquality(&self, device: Option<&DeviceRecord>) -> Vec<Expose> {
        let mut e = self.exposes_for(device);
        e.push(exposes::presets::linkquality());
        e
    }

    /// The `definition` object of `bridge/devices`.
    pub fn payload(&self, device: Option<&DeviceRecord>) -> Json {
        json!({
            "source": self.source.as_str(),
            "model": self.model,
            "vendor": self.vendor,
            "description": self.description,
            "exposes": self.exposes_with_linkquality(device),
            "supports_ota": self.ota.is_some(),
            "options": self.options,
        })
    }
}

/// What the registry keeps of every definition without compiling its script: enough to find
/// the definition of a device (herdsman's model index + fingerprints + white labels).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct IndexEntry {
    /// Script file path.
    pub file: String,
    #[serde(default)]
    pub source: Source,
    /// Position of the `device(...)` call in the script.
    pub position: usize,
    pub model: String,
    pub vendor: String,
    #[serde(default)]
    pub zigbee_model: Vec<String>,
    #[serde(default)]
    pub fingerprint: Vec<Fingerprint>,
    #[serde(default)]
    pub white_label: Vec<WhiteLabel>,
}

impl IndexEntry {
    pub fn from_definition(file: &str, source: Source, position: usize, d: &Definition) -> Self {
        Self {
            file: file.into(),
            source,
            position,
            model: d.model.clone(),
            vendor: d.vendor.clone(),
            zigbee_model: d.zigbee_model.clone(),
            fingerprint: d.fingerprint.clone(),
            white_label: d
                .white_label
                .iter()
                .filter(|w| !w.fingerprint.is_empty())
                .cloned()
                .collect(),
        }
    }

    fn matches_zigbee_model(&self, model_id: &str) -> bool {
        let m = model_id.to_lowercase();
        self.zigbee_model.iter().any(|z| z.to_lowercase() == m)
    }

    /// Highest priority of a matching fingerprint.
    fn fingerprint_priority(&self, dev: &DeviceRecord) -> Option<i64> {
        self.fingerprint
            .iter()
            .filter(|f| f.matches(dev))
            .map(|f| f.priority)
            .max()
    }
}

/// On-disk cache of the index (`<data>/device_definitions_index.json`), valid per script file
/// while its size and modification time are unchanged.
#[derive(Serialize, Deserialize, Default)]
struct IndexCache {
    build: String,
    files: Vec<CachedFile>,
}

#[derive(Serialize, Deserialize, Clone)]
struct CachedFile {
    name: String,
    size: u64,
    modified_ns: u128,
    definitions: Vec<IndexEntry>,
}

/// Identifies this build, so an upgraded binary re-indexes the scripts.
fn build_id() -> String {
    let exe = std::env::current_exe()
        .ok()
        .and_then(|p| std::fs::metadata(p).ok())
        .and_then(|m| m.modified().ok());
    let ns = exe
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .map_or(0, |d| d.as_nanos());
    format!("{}-{ns}", env!("CARGO_PKG_VERSION"))
}

fn file_stamp(path: &Path) -> Result<(u64, u128)> {
    let m = std::fs::metadata(path)?;
    let ns = m
        .modified()?
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos());
    Ok((m.len(), ns))
}

/// Compiled definitions of one script file (`None`: the script failed to load).
type LoadedFile = Option<Arc<Vec<Arc<Definition>>>>;

/// Device definitions, loaded lazily: at startup only an index (model IDs, fingerprints, white
/// labels) is kept; a script is compiled when a device needs one of its definitions.
pub struct Registry {
    engine: Arc<rhai::Engine>,
    collector: script::Collector,
    pub index: Vec<IndexEntry>,
    /// lower case modelID -> index entries listing it (zigbee model or fingerprint)
    by_model: HashMap<String, Vec<usize>>,
    loaded: Mutex<HashMap<String, LoadedFile>>,
    /// `(entry, white label)` -> definition with the white label's model / vendor / description
    white_labels: Mutex<HashMap<(usize, usize), Arc<Definition>>>,
}

impl Registry {
    /// Indexes every `*.rhai` file below `dir` without keeping the compiled scripts.
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn load_dir(dir: &Path) -> Result<Self> {
        Self::load_dirs(&[(Location::Dir(dir), Source::Native)], None)
    }

    /// Indexes several definition sets (directories or the bundled scripts; an external
    /// directory may be missing). Earlier sets win when definitions match the same device
    /// (external before native, like zigbee-herdsman's external definitions). Scripts unchanged
    /// since they were written to `cache` are not evaluated at all.
    pub fn load_dirs(dirs: &[(Location, Source)], cache: Option<&Path>) -> Result<Self> {
        let (engine, collector) = script::engine();
        let engine = Arc::new(engine);
        let build = build_id();
        let old: IndexCache = cache
            .and_then(|c| std::fs::read(c).ok())
            .and_then(|b| serde_json::from_slice::<IndexCache>(&b).ok())
            .filter(|c| c.build == build)
            .unwrap_or_default();
        let (mut index, mut cached_files, mut from_cache) = (vec![], vec![], 0);
        for (location, source) in dirs {
            // (index key, size, modification time, script text for bundled ones)
            let mut scripts: Vec<(String, u64, u128, Option<&'static str>)> = vec![];
            let what = match location {
                Location::Dir(dir) => {
                    // external definitions are optional: a missing directory just means there are none
                    if *source == Source::External && !dir.exists() {
                        tracing::info!(
                            "No external device definitions ({} does not exist)",
                            dir.display()
                        );
                        continue;
                    }
                    for path in rhai_files(dir)? {
                        let (size, modified_ns) = file_stamp(&path)?;
                        scripts.push((
                            path.to_string_lossy().into_owned(),
                            size,
                            modified_ns,
                            None,
                        ));
                    }
                    dir.display().to_string()
                }
                Location::Bundled => {
                    for (name, text) in bundled::BUNDLED {
                        // the build id of the cache covers changes of bundled scripts
                        scripts.push((
                            format!("{BUNDLED_PREFIX}{name}"),
                            text.len() as u64,
                            0,
                            Some(*text),
                        ));
                    }
                    "the binary (bundled)".to_string()
                }
            };
            let before = index.len();
            let count = scripts.len();
            for (name, size, modified_ns, text) in scripts {
                let cached = old
                    .files
                    .iter()
                    .find(|f| f.name == name && f.size == size && f.modified_ns == modified_ns);
                let entries: Vec<IndexEntry> = match cached {
                    Some(f) => {
                        from_cache += 1;
                        f.definitions
                            .iter()
                            .cloned()
                            .map(|e| IndexEntry {
                                source: *source,
                                ..e
                            })
                            .collect()
                    }
                    None => {
                        let defs = match text {
                            Some(text) => script::load_source(&engine, &collector, &name, text)?,
                            None => script::load_file(&engine, &collector, Path::new(&name))?,
                        };
                        defs.iter()
                            .enumerate()
                            .map(|(i, d)| IndexEntry::from_definition(&name, *source, i, d))
                            .collect()
                    }
                };
                cached_files.push(CachedFile {
                    name,
                    size,
                    modified_ns,
                    definitions: entries.clone(),
                });
                index.extend(entries);
            }
            tracing::info!(
                "Indexed {} {} device definition(s) from {count} script(s) in {what}",
                index.len() - before,
                source.as_str()
            );
        }
        if let Some(cache) = cache
            && (from_cache != cached_files.len() || old.files.len() != cached_files.len())
        {
            let new = IndexCache {
                build,
                files: cached_files,
            };
            let tmp = cache.with_extension("json.tmp");
            if let Err(e) = serde_json::to_vec(&new)
                .map_err(anyhow::Error::from)
                .and_then(|b| Ok(std::fs::write(&tmp, b)?))
                .and_then(|()| Ok(std::fs::rename(&tmp, cache)?))
            {
                tracing::warn!("Could not write {}: {e:#}", cache.display());
            }
        }
        let mut by_model: HashMap<String, Vec<usize>> = HashMap::new();
        for (i, e) in index.iter().enumerate() {
            let models = e
                .zigbee_model
                .iter()
                .chain(e.fingerprint.iter().filter_map(|f| f.model_id.as_ref()));
            for m in models {
                let list = by_model.entry(m.to_lowercase()).or_default();
                if !list.contains(&i) {
                    list.push(i);
                }
            }
        }
        Ok(Self {
            engine,
            collector,
            index,
            by_model,
            loaded: Mutex::default(),
            white_labels: Mutex::default(),
        })
    }

    /// Number of compiled script files (lazy loading).
    pub fn loaded_files(&self) -> usize {
        self.loaded
            .lock()
            .expect("poisoned")
            .values()
            .filter(|f| f.is_some())
            .count()
    }

    /// Compiles the script of index entry `i` (once) and returns its definition.
    fn definition(&self, i: usize) -> Option<Arc<Definition>> {
        let entry = &self.index[i];
        let mut loaded = self.loaded.lock().expect("poisoned");
        let file = loaded.entry(entry.file.clone()).or_insert_with(|| {
            let loaded = match entry.file.strip_prefix(BUNDLED_PREFIX) {
                Some(name) => match bundled::BUNDLED.iter().find(|(n, _)| *n == name) {
                    Some((_, text)) => {
                        script::load_source(&self.engine, &self.collector, &entry.file, text)
                    }
                    None => Err(anyhow::anyhow!("bundled definition {name} not found")),
                },
                None => script::load_file(&self.engine, &self.collector, Path::new(&entry.file)),
            };
            match loaded {
                Ok(defs) => {
                    tracing::info!(
                        "Loaded {} {} device definition(s) from {}",
                        defs.len(),
                        entry.source.as_str(),
                        entry.file
                    );
                    Some(Arc::new(
                        defs.into_iter()
                            .map(|d| {
                                Arc::new(Definition {
                                    source: entry.source,
                                    ..d
                                })
                            })
                            .collect(),
                    ))
                }
                Err(e) => {
                    tracing::error!(
                        "Failed to load device definitions from {}: {e:#}",
                        entry.file
                    );
                    None
                }
            }
        });
        let def = file.as_ref()?.get(entry.position).cloned();
        if def.as_ref().is_some_and(|d| d.model != entry.model) {
            tracing::warn!(
                "{} changed since it was indexed, restart to re-index",
                entry.file
            );
        }
        def
    }

    /// herdsman `findByDevice`: candidates are the definitions listing the modelID (as zigbee
    /// model or in a fingerprint); a matching fingerprint (highest priority) wins over a zigbee
    /// model match; then a white label with a matching fingerprint replaces model / vendor /
    /// description. Only the matched definition's script is compiled.
    pub fn find_device(&self, dev: &DeviceRecord) -> Option<Arc<Definition>> {
        let model_id = dev.model_id.as_deref()?;
        let candidates = self.by_model.get(&model_id.to_lowercase())?;
        let index = if candidates.len() == 1 && !self.index[candidates[0]].zigbee_model.is_empty() {
            Some(candidates[0])
        } else {
            let mut best: Option<(i64, usize)> = None;
            for &i in candidates {
                if let Some(p) = self.index[i].fingerprint_priority(dev)
                    && best.is_none_or(|(bp, _)| p > bp)
                {
                    best = Some((p, i));
                }
            }
            best.map(|(_, i)| i).or_else(|| {
                candidates
                    .iter()
                    .copied()
                    .find(|i| self.index[*i].matches_zigbee_model(model_id))
            })
        }?;
        let def = self.definition(index)?;
        let Some(w) = self.index[index]
            .white_label
            .iter()
            .position(|w| w.fingerprint.iter().any(|f| f.matches(dev)))
        else {
            return Some(def);
        };
        let mut wl = self.white_labels.lock().expect("poisoned");
        let label = &self.index[index].white_label[w];
        Some(
            wl.entry((index, w))
                .or_insert_with(|| Arc::new(def.with_white_label(label)))
                .clone(),
        )
    }

    /// [`Self::find_device`] for a device known only by modelID and manufacturer name.
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn find(
        &self,
        model_id: Option<&str>,
        manufacturer: Option<&str>,
    ) -> Option<Arc<Definition>> {
        let dev = DeviceRecord {
            model_id: model_id.map(String::from),
            manuf_name: manufacturer.map(String::from),
            device_type: "Unknown".into(),
            ..Default::default()
        };
        self.find_device(&dev)
    }

    /// Actions with which the matching responders answer `msg`.
    pub fn respond(&self, def: &Definition, msg: &ZclMessage, meta: &Meta) -> Vec<Action> {
        def.responders
            .iter()
            .filter(|r| r.cluster == msg.cluster && r.types.contains(&msg.msg_type))
            .flat_map(|r| (r.respond)(msg, meta))
            .collect()
    }

    /// Runs all matching `fromZigbee` converters and applies calibration / precision.
    pub fn convert_from_zigbee(&self, def: &Definition, msg: &ZclMessage, meta: &Meta) -> Payload {
        let mut payload = Payload::new();
        for fz in def
            .from_zigbee
            .iter()
            .filter(|f| f.cluster == msg.cluster && f.types.contains(&msg.msg_type))
        {
            let result = match &fz.convert {
                FzImpl::Native(f) => f(msg, meta),
                FzImpl::Script(s) => match script::call_fz(&self.engine, s, msg, meta) {
                    Ok(p) => p,
                    Err(e) => {
                        tracing::error!(
                            "{}: fromZigbee script for {} failed: {e}",
                            def.model,
                            msg.cluster
                        );
                        None
                    }
                },
            };
            if let Some(p) = result {
                payload.extend(p);
            }
        }
        post_process(def, &mut payload, meta);
        payload
    }

    /// Index of the `toZigbee` converter for `key` (zigbee2mqtt: the first one listing it).
    pub fn find_converter(&self, def: &Definition, key: &str) -> Option<usize> {
        self.find_converter_on(def, key, None)
    }

    /// [`Self::find_converter`] for a key addressed to an endpoint: converters limited to some
    /// endpoints (`endpoints`) only handle those.
    pub fn find_converter_on(
        &self,
        def: &Definition,
        key: &str,
        endpoint_name: Option<&str>,
    ) -> Option<usize> {
        def.to_zigbee.iter().position(|t| {
            t.keys.iter().any(|k| k == key)
                && t.endpoints
                    .as_ref()
                    .is_none_or(|eps| endpoint_name.is_some_and(|n| eps.iter().any(|e| e == n)))
        })
    }

    /// zigbee2mqtt `publish.ts`: the endpoint and converter of one key of a `/set` / `/get`
    /// message. `topic_endpoint` is the endpoint of `<device>/<endpoint>/set`; a key with an
    /// endpoint name (`state_l1`) overrides it.
    pub fn route(
        &self,
        def: &Definition,
        device: &DeviceRecord,
        topic_endpoint: Option<&str>,
        key: &str,
    ) -> Result<Routed> {
        let endpoints = &def.endpoints;
        // `re.endpoint(key)`
        let resolve = |name: Option<&str>| -> Option<u8> {
            match name {
                Some(n) if n.parse::<u8>().is_ok() => {
                    let id = n.parse::<u8>().ok()?;
                    device.ep_list.contains(&id).then_some(id)
                }
                Some(n) => endpoints
                    .id_of(Some(device), n)
                    .filter(|id| device.ep_list.contains(id)),
                None => endpoints
                    .id_of(Some(device), "default")
                    .filter(|id| device.ep_list.contains(id))
                    .or_else(|| device.ep_list.first().copied()),
            }
        };
        let mut endpoint_name = topic_endpoint.map(String::from);
        let mut target = resolve(topic_endpoint).ok_or_else(|| {
            anyhow::anyhow!(
                "Device '{}' has no endpoint '{}'",
                device.ieee_addr,
                topic_endpoint.unwrap_or("default")
            )
        })?;
        let mut key = key.to_string();
        // `^(.*?)_(<endpoint names>)$`
        let names = endpoints.names(Some(device));
        let matched = key.match_indices('_').find_map(|(i, _)| {
            let suffix = &key[i + 1..];
            names.iter().any(|n| n == suffix).then_some(i)
        });
        let mut addressed = topic_endpoint.is_some();
        if let Some(i) = matched {
            let name = key[i + 1..].to_string();
            key.truncate(i);
            target = resolve(Some(&name))
                .ok_or_else(|| anyhow::anyhow!("Device has no endpoint '{name}'"))?;
            endpoint_name = Some(name);
            addressed = true;
        }
        // a numeric endpoint is published with its name when it has one
        if let Some(n) = &endpoint_name
            && n.parse::<f64>().is_ok()
            && let Some(name) = endpoints.name_of(Some(device), target)
            && name != "default"
        {
            endpoint_name = Some(name);
        }
        let converter = self.find_converter_on(def, &key, endpoint_name.as_deref());
        Ok(Routed {
            key,
            endpoint_name,
            endpoint: addressed.then_some(target),
            target,
            converter,
        })
    }

    /// zigbee2mqtt strips the endpoint name from the keys of `meta.message`.
    pub fn strip_endpoint(message: &Payload, endpoint_name: Option<&str>) -> Payload {
        let Some(name) = endpoint_name else {
            return message.clone();
        };
        let mut out = message.clone();
        for (k, v) in message {
            if k.ends_with(name) {
                out.remove(k);
                let base = k
                    .get(..k.len().saturating_sub(name.len() + 1))
                    .unwrap_or_default();
                out.insert(base.to_string(), v.clone());
            }
        }
        out
    }

    /// Runs `convertSet` of converter `index`.
    pub fn run_set(
        &self,
        def: &Definition,
        index: usize,
        key: &str,
        value: &Json,
        meta: &Meta,
    ) -> Result<SetResult> {
        match def.to_zigbee.get(index).and_then(|t| t.set.as_ref()) {
            Some(SetImpl::Native(f)) => f(key, value, meta),
            Some(SetImpl::Script(s)) => script::call_set(&self.engine, s, key, value, meta),
            None => anyhow::bail!("No converter available for 'set' '{key}' ({value})"),
        }
    }

    /// Finds the `toZigbee` converter handling `key` and runs its `convertSet`.
    #[cfg_attr(not(test), allow(dead_code))]
    /// A single key `/set` (the message is `{key: value}` unless `meta.message` has the key).
    pub fn convert_set(
        &self,
        def: &Definition,
        key: &str,
        value: &Json,
        meta: &Meta,
    ) -> Result<SetResult> {
        let index = self
            .find_converter_on(def, key, meta.endpoint_name)
            .ok_or_else(|| anyhow::anyhow!("No converter available for '{key}' ({value})"))?;
        if meta.message.contains_key(key) {
            return self.run_set(def, index, key, value, meta);
        }
        let message = Payload::from_iter([(key.to_string(), value.clone())]);
        self.run_set(
            def,
            index,
            key,
            value,
            &Meta {
                message: &message,
                ..*meta
            },
        )
    }

    pub fn convert_get(&self, def: &Definition, key: &str, meta: &Meta) -> Result<Vec<Action>> {
        let index = self
            .find_converter_on(def, key, meta.endpoint_name)
            .ok_or_else(|| anyhow::anyhow!("No converter available for '{key}'"))?;
        match def.to_zigbee[index].get.as_ref() {
            Some(GetImpl::Native(f)) => f(key, meta),
            Some(GetImpl::Script(s)) => script::call_get(&self.engine, s, key, meta),
            None => anyhow::bail!("No converter available for 'get' '{key}'"),
        }
    }
}

/// Port of `postProcessConvertedFromZigbeeMessage` (calibration and precision rounding).
fn post_process(def: &Definition, payload: &mut Payload, meta: &Meta) {
    let options = meta.options;
    // `definition.exposes(device, options)`
    let dynamic;
    let exposes = if def.dynamic_exposes.is_empty() {
        &def.exposes
    } else {
        dynamic = def.exposes_for(Some(meta.device));
        &dynamic
    };
    for (key, value) in payload.iter_mut() {
        let Some(number) = value.as_f64() else {
            continue;
        };
        let Some(expose) = exposes.iter().find(|e| e.property.as_deref() == Some(key)) else {
            continue;
        };
        let Some(name) = expose.name.as_deref() else {
            continue;
        };
        let Some(default_precision) = exposes::default_precision(name) else {
            continue;
        };
        let calibration = options
            .get(&format!("{name}_calibration"))
            .and_then(Json::as_f64)
            .unwrap_or(0.0);
        let mut v = number;
        if exposes::is_percentual(name) {
            v += v * calibration / 100.0;
        } else {
            v += calibration;
        }
        let precision = options
            .get(&format!("{name}_precision"))
            .and_then(Json::as_u64)
            .map_or(default_precision, |p| p as u32);
        *value = number_json(precision_round(v, precision));
    }
}

pub fn precision_round(v: f64, precision: u32) -> f64 {
    let f = 10f64.powi(precision as i32);
    (v * f).round() / f
}

/// Integers are published without a fractional part (like JavaScript numbers).
pub fn number_json(v: f64) -> Json {
    if v.fract() == 0.0 && v.abs() < 9.0e15 {
        json!(v as i64)
    } else {
        json!(v)
    }
}

#[cfg(test)]
mod tests;
