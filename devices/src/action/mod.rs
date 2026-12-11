//! Requests produced by converters, configure steps and polls.

use serde_json::{Map, Value as Json};

use crate::Payload;
use anyhow::Result;
use model::database::BindTarget;
use protocol::types::Ieee;
use protocol::zcl::specific::ClusterCommand;
use protocol::zcl::{Clusters, SendPolicy};

mod condition;
mod device;
mod endpoints;
mod lower;
mod scene;
mod then;

pub use condition::DeviceCondition;
pub use device::BrightnessMove;
pub use endpoints::EndpointSelector;
pub use scene::{SceneChange, SceneState};
pub use then::{Continuation, ContinuationCx, ContinuationFn, GroupRead, ReadFailure, ReadThen};

/// A field of the device record that [`Action::SetDeviceField`] sets (`database.db` names).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DeviceField {
    /// `swBuildId`, shown by `bridge/devices`.
    SwBuildId,
    /// `hwVersion`
    HwVersion,
    /// `powerSource`; a missing one reads as `"Unknown"`.
    PowerSource,
    /// `modelId`: the definition is looked up again with it (zigbee2mqtt keeps the one it
    /// resolved until it resolves again, e.g. after a restart).
    ModelId,
    /// `meta.<key>`: a key of the device's `meta`.
    Meta(String),
    /// `checkinInterval` (seconds): also the expiry of requests waiting for the sleeping device
    /// (herdsman `pendingRequestTimeout`).
    CheckinInterval,
    /// herdsman `entity.meta[key]` (and `entity.save()`): `endpoints.<endpoint>.meta.<key>` of
    /// the device, or for a group the group's `meta.<key>` (any `endpoint`). Read with
    /// [`crate::SetMeta::entity_meta`].
    EntityMeta { endpoint: u8, key: String },
}

/// The cluster list of an endpoint that [`Action::AttachCluster`] adds to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClusterSide {
    Input,
    Output,
}

/// A request to the device, produced by `toZigbee` converters, configure steps and polls.
#[derive(Debug, Clone, PartialEq)]
pub enum Action {
    /// A request to a cluster of the device (or its cached attributes).
    Zcl(ZclAction),
    /// A read and the rest of the converter, which decides from the values read (herdsman's
    /// `await entity.read(..)` inside a converter), see [`ReadThen`].
    ReadThen(Box<ReadThen>),
    /// Sets a field of the device in `database.db` (`powerSource`, `checkinInterval`, ...), like
    /// herdsman-converters' `device.powerSource = ...; device.save()`. With `only_if` the field
    /// is changed only when its current value equals it (e.g. `"Unknown"`).
    SetDeviceField {
        field: DeviceField,
        value: Json,
        only_if: Option<Json>,
    },
    /// herdsman-converters `ensureLumiIasEnrollment`: reads `zoneState` / `iasCieAddr` of the
    /// IAS zone on `endpoint`; when it is not enrolled with the coordinator, writes the CIE
    /// address, sends the enroll response and fails unless a read 500 ms later shows it enrolled.
    EnsureIasEnrollment { endpoint: u8 },
    /// Binds and / or configures reporting again as recorded in the database (herdsman
    /// `endpoint.binds` / `endpoint.configuredReportings`), for devices that forget them on a
    /// power loss. Failures are logged and skipped.
    Restore(Restore),
    /// Executes `action` after `ms` milliseconds without waiting for it (herdsman `setTimeout`).
    Delayed { ms: u64, action: Box<Action> },
    /// Waits `ms` milliseconds before the next action (herdsman `await utils.sleep(ms)`).
    Wait { ms: u64 },
    /// Executes `action`, a failure is only logged (herdsman `try { .. } catch { }`).
    Optional(Box<Action>),
    /// `action` sent with herdsman options the action doesn't carry (`{profileId}`, e.g.
    /// Shelly's 0xC001 clusters; `{sendPolicy}`, `{disableRecovery}`).
    WithOptions {
        options: ZclOptions,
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
    /// A cluster specific command answered with its herdsman `response` command, whose status
    /// must be one of `accept`; else the action fails with `{error} ('{status}')`
    /// (herdsman-converters checking `response.status`). A group gets the command without
    /// waiting for anything.
    ExpectStatus {
        command: Box<ZclCommand>,
        response: u8,
        accept: Vec<u8>,
        error: String,
    },
    /// A change of the scenes stored with the device's `endpoint` (the scene converters always
    /// resolve it), or with every member endpoint of a group (`None`).
    Scene {
        endpoint: Option<u8>,
        change: SceneChange,
    },
    /// zigbee2mqtt `result.membersState`: optimistic states of a group's members, by IEEE
    /// address (published when the group is optimistic). Nothing for a device.
    MembersState(Vec<(Ieee, Payload)>),
    /// herdsman-converters `tz.read`: a read whose values are logged and, with `state_property`,
    /// published as that state property (`{state_property: {attribute: value}}`).
    ReadResult {
        action: Box<ZclAction>,
        state_property: Option<String>,
    },
    /// Publishes `payload` as new state of the device (herdsman converters calling `publish`
    /// from a timer).
    PublishState(Payload),
    /// From a responder: published before the converters' payload of the same message (herdsman
    /// converters calling `publish(..)` before returning their own payload). Elsewhere like
    /// [`Action::PublishState`].
    PublishBefore(Payload),
    /// herdsman `endpoint.commandResponse("greenPower", "response", {options: 0, tempMaster,
    /// tempMasterTx: channel - 11, srcID, gpdCmd, gpdPayload}, {srcEndpoint: 242,
    /// disableDefaultResponse: true})` from a Green Power device's converter: `frame` (its
    /// command ID is `gpdCmd`) for the device with `source_id`, through the proxy
    /// `temp_master`, sent to the device's endpoint 242. The core fills in the channel.
    GreenPowerResponse {
        temp_master: u16,
        source_id: u32,
        frame: protocol::zcl::specific::GpdFrame,
    },
    /// Executes `action` after `ms` milliseconds; [`Action::CancelTimers`] with the same `key`
    /// cancels it (herdsman timers kept in `globalStore`, e.g. `no_occupancy_since`).
    Timer {
        key: String,
        ms: u64,
        action: Box<Action>,
    },
    /// Cancels the pending [`Action::Timer`]s of the device with this key.
    CancelTimers { key: String },
    /// herdsman `utils.attachInputCluster` / `attachOutputCluster(device, endpoint, cluster)`:
    /// records `cluster` as an input or output cluster of the endpoint in the database.
    AttachCluster {
        endpoint: u8,
        cluster: String,
        side: ClusterSide,
    },
    /// `actions` only when the device firmware (`softwareBuildID`) is at least (`higher`) or
    /// below `version` (and the model matches): herdsman configure steps behind
    /// `firmwareSupportFeaturesVersion(..)(device)`, `otherwise` when it doesn't (also for an
    /// unknown firmware).
    IfFirmware {
        version: String,
        higher: bool,
        model_id: Option<String>,
        actions: Vec<Action>,
        otherwise: Vec<Action>,
    },
    /// `actions` for devices matching `condition`, `otherwise` for the others: herdsman configure
    /// / poll steps behind device predicates (`[..].includes(device.manufacturerName)`,
    /// `device.applicationVersion`, `device.softwareBuildID`).
    IfDevice {
        condition: DeviceCondition,
        actions: Vec<Action>,
        otherwise: Vec<Action>,
    },
    /// herdsman `readAttributesInBatches` (SONOFF): reads `attributes` four at a time; a batch
    /// that fails (an attribute isn't read, as herdsman's `read` throws on any failed status)
    /// is read again attribute by attribute, failures are only logged.
    ReadInBatches {
        endpoint: Option<u8>,
        cluster: String,
        attributes: Vec<String>,
    },
    /// `actions` in order; when one fails, `fallback` runs instead of the rest (herdsman
    /// `try { .. } catch (error) { .. }`). In the string values of a fallback
    /// [`Action::PublishState`], `{error}` is replaced by the error (JSON escaped, for payloads
    /// holding stringified JSON). A fallback's [`Action::Fail`] ends the `Try` with its message
    /// (`{error}` replaced the same way), [`Action::rethrow`] with the error caught; a failure
    /// of any other fallback action is only logged.
    Try {
        actions: Vec<Action>,
        fallback: Vec<Action>,
    },
    /// `actions` in order, all of them again after `pause_ms` when one fails, at most `attempts`
    /// times; the last failure is the result (herdsman loops like Shelly's `rpcSendWithRetry`).
    Retry {
        attempts: u32,
        pause_ms: u64,
        actions: Vec<Action>,
    },
    /// `actions` in order; when one fails because the device answered with a ZCL status listed
    /// in `on_status`, its actions run instead and decide the result, any other failure is the
    /// result (herdsman `catch (error) { if (error.message.includes("INVALID_VALUE")) .. }`).
    OnStatus {
        actions: Vec<Action>,
        on_status: Vec<(u8, Vec<Action>)>,
    },
    /// Fails with `message` (herdsman converters throwing their own error).
    Fail(String),
    /// The write `action` (a [`ZclAction::Write`], possibly with options) with each attribute set
    /// to the local time in seconds since 2000 when it runs: `m.writeTimeDaily`'s genTime `time`,
    /// Sinopé's `currentTimeToDisplay` (herdsman `getTime() / 1000 - getTimezoneOffset() * 60 -
    /// OneJanuary2000`).
    WriteLocalTime(Box<Action>),
}

impl From<ZclAction> for Action {
    fn from(a: ZclAction) -> Self {
        Self::Zcl(a)
    }
}

/// herdsman's options of a ZCL request (`endpoint.read(.., options)`, ..) that a [`ZclAction`]
/// doesn't carry itself; [`Action::WithOptions`] attaches them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ZclOptions {
    /// `{profileId}` (`None`: Home Automation)
    pub profile: Option<u16>,
    /// `{sendPolicy}` (`None`: herdsman's default for the command)
    pub send_policy: Option<SendPolicy>,
    /// `{disableRecovery}`
    pub disable_recovery: bool,
    /// `{srcEndpoint}`: the coordinator endpoint it is sent from (`None`: endpoint 1)
    pub src_endpoint: Option<u8>,
    /// `{manufacturerCode: null}`: sent without a manufacturer code, the cluster's included
    pub no_manufacturer_code: bool,
}

impl ZclOptions {
    /// `{profileId}` alone.
    pub fn profile(profile: u16) -> Self {
        Self {
            profile: Some(profile),
            ..Self::default()
        }
    }

    /// `{sendPolicy}` alone.
    pub fn send_policy(policy: SendPolicy) -> Self {
        Self {
            send_policy: Some(policy),
            ..Self::default()
        }
    }
}

/// A cluster specific ZCL command (herdsman `endpoint.command(..)`); global commands are
/// `ZclAction::Read` / `Write` / ...
///
/// A command given by name, or with its parameters, is looked up and encoded when it is sent,
/// with the custom clusters of the device's definition (herdsman's `Zcl.Frame.create(..,
/// device.customClusters)`): `resolve_command` in the core.
#[derive(Debug, Clone, PartialEq)]
pub struct ZclCommand {
    pub endpoint: Option<u8>,
    pub cluster: String,
    pub command: CommandKey,
    pub payload: CommandPayload,
    pub manufacturer_code: Option<u16>,
    /// herdsman's `disableResponse`: not waited for.
    pub disable_response: bool,
    /// herdsman's `disableDefaultResponse: true`: the device is asked not to send a default
    /// response, so only a command with a response command of its own is waited for. Without it
    /// herdsman's default applies: set for a command with a response command, else not.
    pub disable_default_response: bool,
}

/// A command of a cluster: its ID, or its name (herdsman's `commandKey`).
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
#[serde(untagged)]
pub enum CommandKey {
    Id(u8),
    Name(String),
}

impl CommandKey {
    /// A command given as JSON: a number is an ID, anything else a name (as JavaScript writes
    /// it in herdsman's error).
    pub fn of_json(key: &Json) -> Self {
        match key {
            Json::Number(n) => match n.as_u64().and_then(|id| u8::try_from(id).ok()) {
                Some(id) => Self::Id(id),
                None => Self::Name(n.to_string()),
            },
            Json::String(name) => Self::Name(name.clone()),
            other => Self::Name(other.to_string()),
        }
    }

    /// The key as herdsman's lookups take it: a number or a name.
    pub fn to_json(&self) -> Json {
        match self {
            Self::Id(id) => Json::from(*id),
            Self::Name(name) => Json::from(name.as_str()),
        }
    }
}

/// The payload of a command: already encoded, or the command's parameters, encoded with its
/// definition when it is sent.
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
#[serde(untagged)]
pub enum CommandPayload {
    Bytes(Vec<u8>),
    Params(Map<String, Json>),
}

impl ZclCommand {
    /// A cluster specific command with its payload already encoded.
    pub fn new(cluster: impl Into<String>, command: u8, payload: Vec<u8>) -> Self {
        Self::with(
            cluster,
            CommandKey::Id(command),
            CommandPayload::Bytes(payload),
        )
    }

    /// herdsman `endpoint.command(cluster, command, payload)`: a command by name (or ID) with
    /// its parameters, encoded when it is sent.
    pub fn named(
        cluster: impl Into<String>,
        command: CommandKey,
        params: Map<String, Json>,
    ) -> Self {
        Self::with(cluster, command, CommandPayload::Params(params))
    }

    pub fn with(cluster: impl Into<String>, command: CommandKey, payload: CommandPayload) -> Self {
        Self {
            endpoint: None,
            cluster: cluster.into(),
            command,
            payload,
            manufacturer_code: None,
            disable_response: false,
            disable_default_response: false,
        }
    }

    /// A command of herdsman's cluster table (`zcl::specific`).
    pub fn cluster_command<C: ClusterCommand>(command: &C) -> Self {
        Self::new(C::CLUSTER, C::ID, command.payload())
    }

    /// The command's ID, when it is given by ID.
    pub fn id(&self) -> Option<u8> {
        match self.command {
            CommandKey::Id(id) => Some(id),
            CommandKey::Name(_) => None,
        }
    }

    /// The encoded payload, when it is given encoded.
    pub fn bytes(&self) -> Option<&[u8]> {
        self.payload.as_bytes()
    }

    /// The command's ID, its encoded payload and its response command (herdsman
    /// `command.response`), with `clusters` (the device's, custom clusters first) for the
    /// cluster `cluster_id`: herdsman's `Zcl.Frame.create(..)`. A command given by ID with its
    /// bytes needs no definition; one found still gives its response command.
    pub fn encode(
        &self,
        clusters: &Clusters<'_>,
        cluster_id: u16,
    ) -> Result<(u8, Vec<u8>, Option<u8>)> {
        let found = clusters.find_command(&self.cluster, cluster_id, &self.command.to_json());
        if let (Some(id), CommandPayload::Bytes(bytes)) = (self.id(), &self.payload) {
            return Ok((id, bytes.clone(), found.ok().and_then(|d| d.response)));
        }
        let def = found?;
        let payload = match &self.payload {
            CommandPayload::Bytes(bytes) => bytes.clone(),
            CommandPayload::Params(params) => def.encode(params)?,
        };
        Ok((def.id, payload, def.response))
    }
}

impl CommandPayload {
    /// The encoded payload, when it is given encoded.
    pub fn as_bytes(&self) -> Option<&[u8]> {
        match self {
            Self::Bytes(b) => Some(b),
            Self::Params(_) => None,
        }
    }
}

impl std::fmt::Display for CommandKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Id(id) => write!(f, "{id}"),
            Self::Name(name) => f.write_str(name),
        }
    }
}

/// A command given by this ID.
impl PartialEq<u8> for CommandKey {
    fn eq(&self, id: &u8) -> bool {
        *self == Self::Id(*id)
    }
}

/// A payload given as these bytes.
impl<const N: usize> PartialEq<[u8; N]> for CommandPayload {
    fn eq(&self, bytes: &[u8; N]) -> bool {
        self.as_bytes() == Some(bytes)
    }
}

/// A payload given as these bytes.
impl PartialEq<[u8]> for CommandPayload {
    fn eq(&self, bytes: &[u8]) -> bool {
        self.as_bytes() == Some(bytes)
    }
}

/// A payload given as these bytes.
impl PartialEq<Vec<u8>> for CommandPayload {
    fn eq(&self, bytes: &Vec<u8>) -> bool {
        self.as_bytes() == Some(bytes.as_slice())
    }
}

/// A request addressed to one cluster of the device. `endpoint: None` picks the first endpoint
/// implementing the cluster.
#[derive(Debug, Clone, PartialEq)]
pub enum ZclAction {
    Command(ZclCommand),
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
        /// herdsman `disableResponse`: a Write (not a Write No Response, which herdsman never
        /// sends) whose write response isn't waited for or checked.
        disable_response: bool,
    },
    /// herdsman `endpoint.bind(cluster, target)`, recorded in the database.
    Bind {
        endpoint: Option<u8>,
        cluster: String,
        /// Where it binds to; `None`: the coordinator endpoint (herdsman `coordinatorEndpoint`).
        to: Option<BindTarget>,
    },
    /// herdsman `if (endpoint.binds.some((b) => b.cluster.name === cluster))
    /// endpoint.unbind(cluster, coordinatorEndpoint)`: skipped when the database records no
    /// binding of the cluster.
    Unbind {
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
    /// An answer to the device, sent server to client and not waited for: herdsman
    /// `endpoint.commandResponse(..)` / `endpoint.defaultResponse(..)` (responders answering a
    /// command, `tz.arm_mode`). Groups skip it.
    Response {
        endpoint: Option<u8>,
        cluster: String,
        answer: Answer,
    },
}

/// What a [`ZclAction::Response`] sends.
#[derive(Debug, Clone, PartialEq)]
pub enum Answer {
    /// herdsman `commandResponse(cluster, command, payload, {}, tsn)`: a response command of
    /// herdsman's `commandsResponse` with its encoded payload, with the transaction sequence
    /// number of the command it answers (`None`: a new one).
    Command {
        command: u8,
        payload: Vec<u8>,
        tsn: Option<u8>,
    },
    /// herdsman `defaultResponse(command, status, cluster, tsn)`.
    Default { command: u8, status: u8, tsn: u8 },
}

impl Action {
    /// In a [`Action::Try`] fallback, the error caught (in an [`Action::Fail`] message and the
    /// strings of an [`Action::PublishState`]).
    pub const CAUGHT_ERROR: &str = "{error}";

    /// In a [`Action::Try`] fallback: fails with the error caught, as it is (herdsman's
    /// `throw error` in a `catch`).
    pub fn rethrow() -> Action {
        Action::Fail(Self::CAUGHT_ERROR.into())
    }

    /// [`Action::SetDeviceField`] without a condition.
    pub fn set_device_field(field: impl Into<DeviceField>, value: impl Into<Json>) -> Action {
        Action::SetDeviceField {
            field: field.into(),
            value: value.into(),
            only_if: None,
        }
    }

    /// The action with `endpoint` for every request that does not name one (herdsman converters
    /// sending to `entity`, the endpoint a `/set` is addressed to).
    pub fn with_default_endpoint(self, endpoint: u8) -> Action {
        match self {
            Action::Zcl(z) => Action::Zcl(z.with_default_endpoint(endpoint)),
            Action::WithOptions { options, action } => Action::WithOptions {
                options,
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
            Action::ReadResult {
                action,
                state_property,
            } => Action::ReadResult {
                action: Box::new(action.with_default_endpoint(endpoint)),
                state_property,
            },
            Action::ReadInBatches {
                endpoint: ep,
                cluster,
                attributes,
            } => Action::ReadInBatches {
                endpoint: ep.or(Some(endpoint)),
                cluster,
                attributes,
            },
            Action::ExpectStatus {
                mut command,
                response,
                accept,
                error,
            } => Action::ExpectStatus {
                command: {
                    command.endpoint.get_or_insert(endpoint);
                    command
                },
                response,
                accept,
                error,
            },
            Action::ReadThen(r) => Action::ReadThen(Box::new(r.with_default_endpoint(endpoint))),
            Action::WriteLocalTime(write) => {
                Action::WriteLocalTime(Box::new(write.with_default_endpoint(endpoint)))
            }
            // the loop picks the endpoints of its actions itself
            each @ Action::ForEachEndpoint { .. } => each,
            other => other.map_children(|a| a.with_default_endpoint(endpoint)),
        }
    }

    /// The action with `f` applied to every action it directly contains: the branches of
    /// `IfFirmware` / `IfDevice`, the actions of `Try` (and its fallback), `ForEachEndpoint`,
    /// `Delayed`, `Optional` and `Timer`. Other actions are returned unchanged. Traversals of
    /// the action tree use this, so a new composite variant only needs handling here.
    #[must_use]
    pub fn map_children(self, mut f: impl FnMut(Action) -> Action) -> Action {
        let all = |actions: Vec<Action>, f: &mut dyn FnMut(Action) -> Action| -> Vec<Action> {
            actions.into_iter().map(f).collect()
        };
        match self {
            Action::Delayed { ms, action } => Action::Delayed {
                ms,
                action: Box::new(f(*action)),
            },
            Action::Optional(action) => Action::Optional(Box::new(f(*action))),
            Action::Timer { key, ms, action } => Action::Timer {
                key,
                ms,
                action: Box::new(f(*action)),
            },
            Action::ForEachEndpoint { endpoints, actions } => Action::ForEachEndpoint {
                endpoints,
                actions: all(actions, &mut f),
            },
            Action::IfFirmware {
                version,
                higher,
                model_id,
                actions,
                otherwise,
            } => Action::IfFirmware {
                version,
                higher,
                model_id,
                actions: all(actions, &mut f),
                otherwise: all(otherwise, &mut f),
            },
            Action::IfDevice {
                condition,
                actions,
                otherwise,
            } => Action::IfDevice {
                condition,
                actions: all(actions, &mut f),
                otherwise: all(otherwise, &mut f),
            },
            Action::Try { actions, fallback } => Action::Try {
                actions: all(actions, &mut f),
                fallback: all(fallback, &mut f),
            },
            Action::Retry {
                attempts,
                pause_ms,
                actions,
            } => Action::Retry {
                attempts,
                pause_ms,
                actions: all(actions, &mut f),
            },
            Action::OnStatus { actions, on_status } => Action::OnStatus {
                actions: all(actions, &mut f),
                on_status: on_status
                    .into_iter()
                    .map(|(s, a)| (s, all(a, &mut f)))
                    .collect(),
            },
            leaf @ (Action::Zcl(_)
            | Action::SetDeviceField { .. }
            | Action::WithOptions { .. }
            | Action::GreenPowerResponse { .. }
            | Action::ScaledReporting { .. }
            | Action::ExpectRead { .. }
            | Action::ExpectStatus { .. }
            | Action::Scene { .. }
            | Action::MembersState(_)
            | Action::ReadResult { .. }
            | Action::PublishState(_)
            | Action::PublishBefore(_)
            | Action::ReadThen(_)
            | Action::Wait { .. }
            | Action::CancelTimers { .. }
            | Action::AttachCluster { .. }
            | Action::EnsureIasEnrollment { .. }
            | Action::Restore(_)
            | Action::Fail(_)
            | Action::WriteLocalTime(_)
            | Action::ReadInBatches { .. }) => leaf,
        }
    }
}

/// What [`Action::Restore`] sets up again.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Restore {
    /// binds and reporting (herdsman-converters `lumiOutageCountRestoreBindReporting`, for devices
    /// that lose both without announcing themselves)
    BindingsAndReporting,
    /// reporting only, stopping at the first failure (`ikeaLight`'s `bulbOnEvent`: the binds
    /// survive a power loss; `m.reconfigureReportingsOnDeviceAnnounce`)
    Reporting,
}

/// Builders: `ZclAction::read("genBasic", ["modelId"]).manufacturer(0x115f).endpoint(1)`.
impl ZclAction {
    /// `endpoint.read(cluster, attributes)` (names or numeric ids).
    pub fn read<A: Into<String>>(
        cluster: impl Into<String>,
        attributes: impl IntoIterator<Item = A>,
    ) -> Self {
        Self::Read {
            endpoint: None,
            cluster: cluster.into(),
            attributes: attributes.into_iter().map(Into::into).collect(),
            manufacturer_code: None,
        }
    }

    /// `endpoint.write(cluster, {attribute: {value, type}})`: `(attribute, explicit data type,
    /// value)`; without a data type it comes from the cluster definition.
    pub fn write(cluster: impl Into<String>, attributes: Vec<(String, Option<u8>, Json)>) -> Self {
        Self::Write {
            endpoint: None,
            cluster: cluster.into(),
            attributes,
            manufacturer_code: None,
            disable_response: false,
        }
    }

    /// `endpoint.command(cluster, name, parameters)` for a command of herdsman's cluster table
    /// (`zcl::specific`): `ZclAction::cluster_command(&gen_on_off::Toggle)`.
    pub fn cluster_command<C: ClusterCommand>(command: &C) -> Self {
        Self::Command(ZclCommand::cluster_command(command))
    }

    /// `endpoint.command(cluster, command, payload)`: a cluster specific command with its
    /// payload already encoded (clusters herdsman's table doesn't know).
    pub fn command(cluster: impl Into<String>, command: u8, payload: Vec<u8>) -> Self {
        Self::Command(ZclCommand::new(cluster, command, payload))
    }

    /// `endpoint.command(cluster, command, payload)` by name, its parameters encoded when it is
    /// sent (with the device's custom clusters).
    pub fn named_command(cluster: impl Into<String>, command: &str, params: Json) -> Self {
        let params = match params {
            Json::Object(p) => p,
            _ => Map::new(),
        };
        Self::Command(ZclCommand::named(
            cluster,
            CommandKey::Name(command.into()),
            params,
        ))
    }

    /// Sends to this endpoint (`None`: the first endpoint with the cluster).
    #[must_use]
    pub fn endpoint(mut self, ep: impl Into<Option<u8>>) -> Self {
        *self.endpoint_mut() = ep.into();
        self
    }

    /// The endpoint the action is sent to (`None`: the first endpoint with the cluster).
    fn endpoint_mut(&mut self) -> &mut Option<u8> {
        match self {
            Self::Command(ZclCommand { endpoint, .. })
            | Self::Read { endpoint, .. }
            | Self::Write { endpoint, .. }
            | Self::Bind { endpoint, .. }
            | Self::Unbind { endpoint, .. }
            | Self::ConfigureReporting { endpoint, .. }
            | Self::SaveAttributes { endpoint, .. }
            | Self::Response { endpoint, .. } => endpoint,
        }
    }

    /// `{manufacturerCode}` of a read / write / command.
    #[must_use]
    pub fn manufacturer(mut self, code: impl Into<Option<u16>>) -> Self {
        let code = code.into();
        if let Self::Command(ZclCommand {
            manufacturer_code, ..
        })
        | Self::Read {
            manufacturer_code, ..
        }
        | Self::Write {
            manufacturer_code, ..
        } = &mut self
        {
            *manufacturer_code = code;
        }
        self
    }

    /// herdsman's `{disableDefaultResponse: true}` of a command (see
    /// [`ZclCommand::disable_default_response`]). Reads, writes and the other global commands
    /// are sent with the flag set anyway (herdsman's default for them), so it changes nothing
    /// there.
    #[must_use]
    pub fn disable_default_response(mut self, disable: bool) -> Self {
        if let Self::Command(c) = &mut self {
            c.disable_default_response |= disable;
        }
        self
    }

    /// herdsman's `{disableResponse}` of a write or command: sent without waiting for its
    /// response.
    #[must_use]
    pub fn disable_response(mut self, disable: bool) -> Self {
        if let Self::Command(ZclCommand {
            disable_response, ..
        })
        | Self::Write {
            disable_response, ..
        } = &mut self
        {
            *disable_response = disable;
        }
        self
    }
}

impl ZclAction {
    pub fn with_default_endpoint(mut self, ep: u8) -> ZclAction {
        self.endpoint_mut().get_or_insert(ep);
        self
    }
}

impl ZclAction {
    /// The cluster (name or number) and the explicit endpoint the action targets.
    pub fn target(&self) -> (&str, Option<u8>) {
        match self {
            Self::Command(ZclCommand {
                cluster, endpoint, ..
            })
            | Self::Read {
                cluster, endpoint, ..
            }
            | Self::Write {
                cluster, endpoint, ..
            }
            | Self::Bind {
                cluster, endpoint, ..
            }
            | Self::Unbind { cluster, endpoint }
            | Self::ConfigureReporting {
                cluster, endpoint, ..
            }
            | Self::SaveAttributes {
                cluster, endpoint, ..
            }
            | Self::Response {
                cluster, endpoint, ..
            } => (cluster, *endpoint),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use model::database::DeviceRecord;

    #[test]
    fn device_condition_matches_any_listed_value() {
        let dev = DeviceRecord {
            manuf_name: Some("_TZ3000_266azbg3".into()),
            app_version: Some(64),
            sw_build_id: Some("1.0.5\0".into()),
            ..Default::default()
        };
        let by_version = DeviceCondition {
            app_versions: vec![100, 64],
            ..Default::default()
        };
        assert!(by_version.matches(&dev));
        let by_firmware = DeviceCondition {
            sw_build_ids: vec!["1.0.5\0".into()],
            ..Default::default()
        };
        assert!(by_firmware.matches(&dev));
        let other = DeviceCondition {
            manufacturer_names: vec!["_TZ3000_other".into()],
            app_versions: vec![160],
            ..Default::default()
        };
        assert!(!other.matches(&dev));
        assert!(!DeviceCondition::default().matches(&dev));
    }

    /// TS0001_power's poll: `(m in [a, b] && v in [162, 100]) || m == c`
    #[test]
    fn device_condition_all_and_any() {
        let cond = DeviceCondition {
            any: vec![
                DeviceCondition {
                    manufacturer_names: vec!["a".into(), "b".into()],
                    app_versions: vec![162, 100],
                    all: true,
                    ..Default::default()
                },
                DeviceCondition {
                    manufacturer_names: vec!["c".into()],
                    ..Default::default()
                },
            ],
            ..Default::default()
        };
        let dev = |m: &str, v: u64| DeviceRecord {
            manuf_name: Some(m.into()),
            app_version: Some(v),
            ..Default::default()
        };
        assert!(cond.matches(&dev("b", 100)));
        assert!(!cond.matches(&dev("b", 74)), "both must match");
        assert!(cond.matches(&dev("c", 1)));
        assert!(!cond.matches(&dev("d", 100)));
    }

    fn read(endpoint: Option<u8>) -> Action {
        ZclAction::read("genBasic", ["zclVersion"])
            .endpoint(endpoint)
            .into()
    }

    #[test]
    fn default_endpoint_reaches_every_nested_request_but_loops() {
        let action = Action::Try {
            actions: vec![
                Action::IfFirmware {
                    version: "1.0".into(),
                    higher: true,
                    model_id: None,
                    actions: vec![read(None)],
                    otherwise: vec![read(Some(3))],
                },
                Action::Timer {
                    key: "t".into(),
                    ms: 10,
                    action: Box::new(read(None)),
                },
                Action::ForEachEndpoint {
                    endpoints: EndpointSelector::Ids(vec![1]),
                    actions: vec![read(None)],
                },
            ],
            fallback: vec![Action::Optional(Box::new(read(None)))],
        };
        let expected = Action::Try {
            actions: vec![
                Action::IfFirmware {
                    version: "1.0".into(),
                    higher: true,
                    model_id: None,
                    actions: vec![read(Some(2))],
                    otherwise: vec![read(Some(3))],
                },
                Action::Timer {
                    key: "t".into(),
                    ms: 10,
                    action: Box::new(read(Some(2))),
                },
                Action::ForEachEndpoint {
                    endpoints: EndpointSelector::Ids(vec![1]),
                    actions: vec![read(None)],
                },
            ],
            fallback: vec![Action::Optional(Box::new(read(Some(2))))],
        };
        assert_eq!(action.with_default_endpoint(2), expected);
    }
}
