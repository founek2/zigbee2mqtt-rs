//! The converter model: messages, converter context ([`Meta`]), converters and extends.

use std::sync::Arc;

use anyhow::Result;
use serde_json::{Map, Value as Json};

use crate::action::Action;
use crate::exposes::Expose;
use crate::{Definition, DeviceStore};
use model::database::DeviceRecord;
use protocol::zcl::CustomCluster;

pub type Payload = Map<String, Json>;

/// The type of a message handed to `fromZigbee` converters (herdsman `msg.type`).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum MessageType {
    /// `attributeReport`
    AttributeReport,
    /// `readResponse`
    ReadResponse,
    /// `command<Name>`: a cluster specific command, by herdsman name (`on`,
    /// `statusChangeNotification`, `mcuSyncTime`, ...) or by id when unknown (`command17`).
    Command(String),
    /// `raw`: a cluster command herdsman cannot parse; the frame is [`ZclMessage::frame`]
    /// (scripts see it as `msg.data.raw`).
    Raw,
    /// `write`: the device writes attributes of the coordinator (scene buttons of Müller Licht /
    /// Paulmann remotes); the data are the written attributes, as in a report.
    Write,
}

impl MessageType {
    pub fn command(name: impl Into<String>) -> Self {
        Self::Command(name.into())
    }

    /// The command name of a `command<Name>` message.
    pub fn command_name(&self) -> Option<&str> {
        match self {
            Self::Command(name) => Some(name),
            _ => None,
        }
    }

    /// Attribute values (report or read response), cached in the database.
    pub fn is_attribute_data(&self) -> bool {
        matches!(self, Self::AttributeReport | Self::ReadResponse)
    }
}

/// `attributeReport` and `readResponse`, the types of most attribute converters.
pub const REPORT: [MessageType; 2] = [MessageType::AttributeReport, MessageType::ReadResponse];

/// `command<Name>` types for the given command names.
pub fn command_types<const N: usize>(names: [&str; N]) -> [MessageType; N] {
    names.map(MessageType::command)
}

impl std::fmt::Display for MessageType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::AttributeReport => f.write_str("attributeReport"),
            Self::ReadResponse => f.write_str("readResponse"),
            Self::Command(name) => write!(f, "command{}", model::util::capitalize(name)),
            Self::Raw => f.write_str("raw"),
            Self::Write => f.write_str("write"),
        }
    }
}

/// Error for a string that is not a herdsman message type.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("invalid message type '{0}' (attributeReport, readResponse, raw, write or command<Name>)")]
pub struct InvalidMessageType(String);

impl std::str::FromStr for MessageType {
    type Err = InvalidMessageType;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "attributeReport" => Ok(Self::AttributeReport),
            "readResponse" => Ok(Self::ReadResponse),
            "raw" => Ok(Self::Raw),
            "write" => Ok(Self::Write),
            _ => match s.strip_prefix("command") {
                Some(name) if !name.is_empty() => {
                    let mut c = name.chars();
                    let first = c.next().expect("not empty");
                    Ok(Self::Command(
                        first.to_lowercase().collect::<String>() + c.as_str(),
                    ))
                }
                _ => Err(InvalidMessageType(s.to_string())),
            },
        }
    }
}

/// A decoded ZCL message, shaped like zigbee-herdsman's message passed to `fromZigbee`.
#[derive(Debug, Clone)]
pub struct ZclMessage {
    /// Cluster name, e.g. `genOnOff`.
    pub cluster: String,
    pub msg_type: MessageType,
    pub endpoint: u8,
    pub data: Payload,
    pub linkquality: u8,
    /// ZCL transaction sequence number (`msg.meta.zclTransactionSequenceNumber`)
    pub tsn: u8,
    /// The whole ZCL frame (herdsman `msg.meta.rawData`, and the `msg.data` buffer of
    /// [`MessageType::Raw`] messages).
    pub raw: Vec<u8>,
    /// The APS group the frame was sent to, 0 for none (herdsman `msg.groupID`).
    pub group_id: u16,
}

impl ZclMessage {
    /// The whole ZCL frame, `None` when the message was not received as a frame.
    pub fn frame(&self) -> Option<&[u8]> {
        (!self.raw.is_empty()).then_some(self.raw.as_slice())
    }

    /// The data as zigbee2mqtt logs it (`Received Zigbee message ..., data '..'`): the frame
    /// buffer of a [`MessageType::Raw`] message, else the payload.
    pub fn logged_data(&self) -> String {
        if self.msg_type == MessageType::Raw {
            serde_json::json!({"data": self.raw, "type": "Buffer"}).to_string()
        } else {
            format!("{:?}", self.data)
        }
    }
}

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

    /// The request's [`SetMeta`] with `meta`.
    pub(crate) fn set_meta<'a>(&'a self, meta: Meta<'a>) -> SetMeta<'a> {
        let target = match &self.target {
            OwnedTarget::Endpoint(ep) => ConvertTarget::Endpoint(*ep),
            OwnedTarget::Group(group) => ConvertTarget::Group(group),
        };
        meta.for_set(&self.message)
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

impl From<Action> for SetResult {
    /// `action` and no state (yet: a [`crate::ReadThen`]'s continuation returns it).
    fn from(action: Action) -> Self {
        Self {
            actions: vec![action],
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

    /// The native `convert` to call from a wrapping converter (`None` for a script converter).
    pub fn native(&self) -> Option<&NativeFz> {
        match &self.convert {
            FzImpl::Native(f) => Some(f),
            FzImpl::Script(_) => None,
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
}

impl ToZigbee {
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
    /// `m.customTimeResponse(start)`: how genTime read requests are answered
    pub time_response: Option<TimeResponse>,
    /// `m.skipDefaultResponse()`: incoming frames get no default response
    pub skip_default_response: bool,
    /// Definition meta set by the extend (`supportsEnhancedHue`, `coverInverted`).
    pub flags: DefinitionFlags,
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

/// herdsman definition `meta` read by converters other than the extend's own: the scene
/// converters (`scene_add`) read `supportsEnhancedHue` and `coverInverted`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DefinitionFlags {
    /// `meta.supportsEnhancedHue`
    pub supports_enhanced_hue: bool,
    /// `meta.coverInverted`
    pub cover_inverted: bool,
    /// `meta.omitOptionalLevelAndColorParams`: level / color commands without herdsman's
    /// `optionalParams` (`optionsMask`, `optionsOverride`)
    pub omit_optional_level_and_color_params: bool,
    /// `meta.publishDuplicateTransaction`: converters never drop a repeated transaction number
    pub publish_duplicate_transaction: bool,
    /// `meta.disableActionGroup`: command converters publish no `action_group`
    pub disable_action_group: bool,
    /// `meta.disableDefaultResponse`: cluster commands of `/set` are sent with the frame's
    /// disable default response bit, without waiting for one (herdsman `utils.getOptions`).
    pub disable_default_response: bool,
    /// `meta.pinCodeCount`: the number of pincode users of a lock (`tz.pincode_lock`, ..)
    pub pin_code_count: Option<u16>,
}

/// A [`DefinitionFlags`] flag that a definition sets for the devices matching a condition
/// (herdsman meta given as a function of the entity, `(entity) => ..`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DefinitionFlag {
    SupportsEnhancedHue,
    DisableDefaultResponse,
}

impl DefinitionFlags {
    /// The flags of either (`Object.assign` of extend metas only ever sets them).
    #[must_use]
    pub fn or(self, other: Self) -> Self {
        Self {
            supports_enhanced_hue: self.supports_enhanced_hue || other.supports_enhanced_hue,
            cover_inverted: self.cover_inverted || other.cover_inverted,
            omit_optional_level_and_color_params: self.omit_optional_level_and_color_params
                || other.omit_optional_level_and_color_params,
            publish_duplicate_transaction: self.publish_duplicate_transaction
                || other.publish_duplicate_transaction,
            disable_action_group: self.disable_action_group || other.disable_action_group,
            disable_default_response: self.disable_default_response
                || other.disable_default_response,
            // the first extend's value wins (`{...ext.meta, ...meta}`)
            pin_code_count: self.pin_code_count.or(other.pin_code_count),
        }
    }

    /// Sets `flag`.
    pub fn set(&mut self, flag: DefinitionFlag) {
        match flag {
            DefinitionFlag::SupportsEnhancedHue => self.supports_enhanced_hue = true,
            DefinitionFlag::DisableDefaultResponse => self.disable_default_response = true,
        }
    }
}

/// The zigbee2mqtt events a definition's `onEvent` sees and that may run actions.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DeviceEvent {
    /// `start`: zigbee2mqtt started (every device not disabled)
    Start,
    /// `deviceJoined`
    Joined,
    /// `deviceAnnounce`
    Announce,
    /// `deviceInterview`: any interview status (started, successful, failed)
    Interview,
    /// `deviceInterview` with `status: "successful"` (`deviceInterview:successful`)
    InterviewSuccessful,
}

impl DeviceEvent {
    /// Whether a hook on `self` runs when `event` happens: a successful interview is also a
    /// `deviceInterview`.
    pub fn fires_on(self, event: DeviceEvent) -> bool {
        self == event || (self == Self::Interview && event == Self::InterviewSuccessful)
    }
}

impl std::str::FromStr for DeviceEvent {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(match s {
            "start" => Self::Start,
            "deviceJoined" => Self::Joined,
            "deviceAnnounce" => Self::Announce,
            "deviceInterview" => Self::Interview,
            "deviceInterview:successful" => Self::InterviewSuccessful,
            _ => anyhow::bail!("unknown device event '{s}'"),
        })
    }
}

/// An `onEvent` handler that only sends requests: `actions` run, in order, on any of `events`.
/// A failing step is logged and the next one runs, like herdsman's `.catch`.
#[derive(Clone, Debug)]
pub struct EventHook {
    pub events: Vec<DeviceEvent>,
    pub actions: Vec<Action>,
}

impl EventHook {
    /// A `deviceAnnounce` handler.
    pub fn on_announce(actions: Vec<Action>) -> Self {
        Self {
            events: vec![DeviceEvent::Announce],
            actions,
        }
    }
}

/// `m.customTimeResponse(start)`
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TimeResponse {
    /// `1970_UTC`: Unix time, and the local time
    Unix,
    /// `2000_LOCAL`: local seconds since 2000
    Local2000,
    /// SONOFF `swvznGenTimeCompatResponse`: the coordinator's time, zone, local time and DST
    /// shift, with DST start and end 0
    ZeroDst,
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
    #[expect(
        clippy::cast_possible_truncation,
        reason = "poll intervals are whole seconds"
    )]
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

#[cfg(test)]
mod tests {
    use super::*;

    /// herdsman's `deviceInterview` comes with a status; a hook on `deviceInterview:successful`
    /// is a handler checking `event.data.status === "successful"`.
    #[test]
    fn a_successful_interview_is_also_an_interview() {
        let successful: DeviceEvent = "deviceInterview:successful".parse().unwrap();
        assert_eq!(successful, DeviceEvent::InterviewSuccessful);
        assert!(DeviceEvent::Interview.fires_on(DeviceEvent::InterviewSuccessful));
        assert!(DeviceEvent::Interview.fires_on(DeviceEvent::Interview));
        assert!(!successful.fires_on(DeviceEvent::Interview));
        assert!(!DeviceEvent::Announce.fires_on(DeviceEvent::InterviewSuccessful));
    }

    /// zigbee2mqtt logs a message herdsman cannot parse with its frame buffer
    /// (`data '{"type":"Buffer","data":[..]}'`), a parsed one with its payload.
    #[test]
    fn logged_data_shows_the_frame_of_raw_messages() {
        let mut msg = ZclMessage {
            cluster: "manuSpecificTuya".into(),
            msg_type: MessageType::Raw,
            endpoint: 1,
            data: Payload::new(),
            linkquality: 100,
            tsn: 7,
            raw: vec![0x09, 0x07, 0x24, 0x00],
            group_id: 0,
        };
        assert_eq!(msg.logged_data(), r#"{"data":[9,7,36,0],"type":"Buffer"}"#);
        msg.msg_type = MessageType::AttributeReport;
        assert_eq!(msg.logged_data(), "{}");
    }

    #[test]
    fn message_types_use_herdsman_names() {
        for (text, t) in [
            ("attributeReport", MessageType::AttributeReport),
            ("readResponse", MessageType::ReadResponse),
            ("commandOn", MessageType::command("on")),
            ("commandMcuSyncTime", MessageType::command("mcuSyncTime")),
            ("command17", MessageType::command("17")),
            ("raw", MessageType::Raw),
            ("write", MessageType::Write),
        ] {
            assert_eq!(text.parse::<MessageType>(), Ok(t.clone()), "{text}");
            assert_eq!(t.to_string(), text);
        }
        assert!("command".parse::<MessageType>().is_err());
        assert!("attributereport".parse::<MessageType>().is_err());
        assert_eq!(MessageType::command("on").command_name(), Some("on"));
        assert!(MessageType::ReadResponse.is_attribute_data());
    }
}
