//! Converters, responders and extends: `fromZigbee`, `toZigbee` and what scripts give them.

use std::sync::Arc;

use anyhow::Result;
use serde_json::Value as Json;

use super::{
    CustomReadResponse, DefinitionFlags, EndpointNames, EventHook, MessageType, Meta, Payload,
    Poll, SetMeta, ZclMessage,
};
use crate::action::Action;
use crate::exposes::Expose;
use model::database::DeviceRecord;
use protocol::zcl::CustomCluster;

/// Result of a `convertSet`.
#[derive(Debug, Default)]
pub struct SetResult {
    pub actions: Vec<Action>,
    /// Optimistic state update published after the actions succeeded.
    pub state: Payload,
}

impl From<Action> for SetResult {
    /// `action` and no state (yet: a [`crate::ReadThen`]'s continuation returns it).
    fn from(action: Action) -> Self {
        Self {
            actions: vec![action],
            state: Payload::new(),
        }
    }
}

impl From<Vec<Action>> for SetResult {
    /// `actions` and no state.
    fn from(actions: Vec<Action>) -> Self {
        Self {
            actions,
            state: Payload::new(),
        }
    }
}

pub type NativeFz = Arc<dyn Fn(&ZclMessage, &Meta) -> Option<Payload> + Send + Sync>;

pub type NativeSet = Arc<dyn Fn(&str, &Json, &SetMeta) -> Result<SetResult> + Send + Sync>;

pub type NativeGet = Arc<dyn Fn(&str, &SetMeta) -> Result<Vec<Action>> + Send + Sync>;

pub type NativeRespond = Arc<dyn Fn(&ZclMessage, &Meta) -> Vec<Action> + Send + Sync>;

/// Device dependent exposes; `None` is herdsman's dummy device (documentation, option lists).
pub type NativeExposes = Arc<dyn Fn(Option<&DeviceRecord>, &Payload) -> Vec<Expose> + Send + Sync>;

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
    /// The script (or a base module it imports) calls native converters (`fz::x().convert(..)`):
    /// only then does a call need the converter's context.
    pub calls_native: bool,
}

impl std::fmt::Debug for ScriptFn {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "ScriptFn({})", self.ptr.fn_name())
    }
}

/// A script closure kept by native code (a Tuya value converter): it is created while its script
/// is evaluated, before the AST it is called with exists, so [`ScriptEnv`] is filled in when the
/// evaluation has finished (`script::load_source`).
#[derive(Clone)]
pub struct ScriptClosure {
    pub(crate) ptr: rhai::FnPtr,
    pub(crate) env: Arc<std::sync::OnceLock<ScriptEnv>>,
}

/// What a [`ScriptClosure`] is called with.
pub struct ScriptEnv {
    pub(crate) engine: Arc<rhai::Engine>,
    pub(crate) ast: Arc<rhai::AST>,
}

impl std::fmt::Debug for ScriptClosure {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "ScriptClosure({})", self.ptr.fn_name())
    }
}

impl PartialEq for ScriptClosure {
    fn eq(&self, other: &Self) -> bool {
        self.ptr.fn_name() == other.ptr.fn_name() && Arc::ptr_eq(&self.env, &other.env)
    }
}

#[derive(Clone)]
pub enum FzImpl {
    Native(NativeFz),
    Script(ScriptFn),
    /// Attribute values in a frame herdsman can't parse (a `raw` message): what it returns goes
    /// to the definition's own converters and responders as an attribute report of the
    /// message's cluster and endpoint (the FP400's 0x8A frames).
    Decode(fn(&ZclMessage) -> Option<Payload>),
    /// herdsman's `delete msg.data.x` in a converter: these attributes are taken out of the
    /// message for the converters after it (Ariston's `ignoreRunningMode`)
    RemoveAttributes(Vec<String>),
}

#[derive(Clone)]
pub struct FromZigbee {
    pub cluster: String,
    pub types: Vec<MessageType>,
    pub options: Vec<Expose>,
    pub convert: FzImpl,
}

impl FromZigbee {
    /// The converter with another `convert`, keeping its cluster, types and options (herdsman
    /// `{...fz.x, convert: ..}`); call the original's named function from `f` to wrap it.
    #[must_use]
    pub fn with_convert(
        mut self,
        f: impl Fn(&ZclMessage, &Meta) -> Option<Payload> + Send + Sync + 'static,
    ) -> Self {
        self.convert = FzImpl::Native(Arc::new(f));
        self
    }

    /// The native `convert` to call from a wrapping converter (`None` for the other kinds).
    pub fn native(&self) -> Option<&NativeFz> {
        match &self.convert {
            FzImpl::Native(f) => Some(f),
            FzImpl::Script(_) | FzImpl::Decode(_) | FzImpl::RemoveAttributes(_) => None,
        }
    }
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
    /// The converter also takes a key addressed to an endpoint when `keys` has it with the
    /// endpoint's name (`state` for `l1` with `state_l1`). herdsman's `tuya.tz.datapoints` has no
    /// `key`, so it takes any.
    pub endpoint_keys: bool,
    /// herdsman's converter without `key`: it takes every key (`!c.key`). An empty `keys` alone
    /// takes none, like `key: []`.
    pub any_key: bool,
    /// herdsman's converter sends its requests with `utils.getOptions(meta.mapped, entity)`: the
    /// definition's `meta.timeout` goes with them
    pub meta_options: bool,
}

impl ToZigbee {
    /// Whether this is the converter for `key` of a group's message (zigbee2mqtt `publish.ts`:
    /// `c.key.includes(key)`; a group has no endpoint names, so the key is taken as it is, and
    /// the endpoints the converter is limited to don't count).
    /// The converter's requests take the definition's `meta.timeout` (herdsman's converter calls
    /// `utils.getOptions(meta.mapped, entity)`).
    #[must_use]
    pub fn with_meta_options(self) -> Self {
        Self {
            meta_options: true,
            ..self
        }
    }

    pub(crate) fn handles_in_group(&self, key: &str) -> bool {
        self.any_key || self.keys.iter().any(|k| k == key)
    }

    /// Whether this is the converter for `key`, sent to the endpoint `endpoint_name` when there
    /// is one.
    pub(crate) fn handles(&self, key: &str, endpoint_name: Option<&str>) -> bool {
        let listed = self.any_key
            || self.keys.iter().any(|k| k == key)
            || self.endpoint_keys
                && endpoint_name.is_some_and(|name| {
                    let suffixed = |k: &String| {
                        k.strip_prefix(key).and_then(|k| k.strip_prefix('_')) == Some(name)
                    };
                    self.keys.iter().any(suffixed)
                });
        listed
            && self
                .endpoints
                .as_ref()
                .is_none_or(|eps| endpoint_name.is_some_and(|n| eps.iter().any(|e| e == n)))
    }

    /// The native `convertSet` (`None` without one, or for a script converter).
    pub fn native_set(&self) -> Option<&NativeSet> {
        match &self.set {
            Some(SetImpl::Native(f)) => Some(f),
            _ => None,
        }
    }

    /// The native `convertGet` (`None` without one, or for a script converter).
    pub fn native_get(&self) -> Option<&NativeGet> {
        match &self.get {
            Some(GetImpl::Native(f)) => Some(f),
            _ => None,
        }
    }

    /// A converter for `keys` without `convertSet` / `convertGet`; add them with
    /// [`on_set`](Self::on_set), [`on_get`](Self::on_get) or [`get_actions`](Self::get_actions).
    pub fn new<K: AsRef<str>>(keys: impl IntoIterator<Item = K>) -> Self {
        Self {
            keys: keys.into_iter().map(|k| k.as_ref().to_owned()).collect(),
            ..Self::default()
        }
    }

    /// `convertSet`
    #[must_use]
    pub fn on_set(
        self,
        f: impl Fn(&str, &Json, &SetMeta) -> Result<SetResult> + Send + Sync + 'static,
    ) -> Self {
        self.with_set(Arc::new(f))
    }

    /// `convertSet`, already shared.
    #[must_use]
    pub fn with_set(mut self, set: NativeSet) -> Self {
        self.set = Some(SetImpl::Native(set));
        self
    }

    /// `convertGet`
    #[must_use]
    pub fn on_get(
        self,
        f: impl Fn(&str, &SetMeta) -> Result<Vec<Action>> + Send + Sync + 'static,
    ) -> Self {
        self.with_get(Arc::new(f))
    }

    /// `convertGet`, already shared.
    #[must_use]
    pub fn with_get(mut self, get: NativeGet) -> Self {
        self.get = Some(GetImpl::Native(get));
        self
    }

    /// A `convertGet` sending the same actions for every key (`entity.read(cluster, [..])`).
    #[must_use]
    pub fn get_actions(self, actions: Vec<Action>) -> Self {
        self.on_get(move |_, _| Ok(actions.clone()))
    }

    /// The converter's `options`.
    #[must_use]
    pub fn with_options(mut self, options: Vec<Expose>) -> Self {
        self.options = options;
        self
    }

    /// herdsman `endpoints`: only keys addressed to these endpoint names (`None`: any).
    #[must_use]
    pub fn with_endpoints(mut self, endpoints: Option<Vec<String>>) -> Self {
        self.endpoints = endpoints;
        self
    }
}

/// A `fromZigbee` converter that answers the device instead of producing state
/// (herdsman converters calling `msg.endpoint.command(...)`, e.g. Tuya time sync).
#[derive(Clone)]
pub struct Responder {
    pub cluster: String,
    pub types: Vec<MessageType>,
    pub respond: RespondImpl,
}

/// A responder in Rust or a script function `|msg, meta| [actions]`.
#[derive(Clone)]
pub enum RespondImpl {
    Native(NativeRespond),
    Script(ScriptFn),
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
    /// Executed on device events (herdsman `onEvent`).
    pub on_event: Vec<EventHook>,
    /// herdsman `device.customReadResponse` (`m.customTimeResponse(start)`, ..)
    pub read_response: Option<CustomReadResponse>,
    /// `m.skipDefaultResponse()`: incoming frames get no default response
    pub skip_default_response: bool,
    /// Definition meta set by the extend (`supportsEnhancedHue`, `coverInverted`).
    pub flags: DefinitionFlags,
    /// herdsman `meta.overrideHaDiscoveryPayload`.
    pub ha_discovery: Option<ScriptFn>,
}

/// `m.deviceAddCustomCluster(..)`: an extend that only adds the cluster.
impl From<CustomCluster> for Extend {
    fn from(cluster: CustomCluster) -> Self {
        Self {
            custom_clusters: vec![cluster],
            ..Default::default()
        }
    }
}
