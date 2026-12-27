//! Requests produced by converters, configure steps and polls.

use serde_json::Value as Json;

use crate::Payload;
use model::database::BindTarget;
use protocol::types::Ieee;

mod command;
mod condition;
mod device;
mod endpoints;
mod lower;
mod scene;
mod then;
mod zcl;

pub use command::{CommandKey, CommandPayload, ZclCommand};
pub use condition::DeviceCondition;
pub use device::BrightnessMove;
pub use endpoints::EndpointSelector;
pub use lower::ias_enrolled;
pub use scene::{SceneChange, SceneState};
pub use then::{Continuation, ContinuationCx, ContinuationFn, GroupRead, ReadFailure, ReadThen};
pub use zcl::{Answer, ReportingItem, StructuredRecord, ZclAction, ZclOptions, encode_response};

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
    /// `meta.<key>`: a key of the device's `meta` (`null`: removed).
    Meta(String),
    /// `checkinInterval` (seconds): also the expiry of requests waiting for the sleeping device
    /// (herdsman `pendingRequestTimeout`).
    CheckinInterval,
    /// herdsman `entity.meta[key]` (and `entity.save()`): `endpoints.<endpoint>.meta.<key>` of
    /// the device, or for a group the group's `meta.<key>` (any `endpoint`). Read with
    /// [`crate::SetMeta::entity_meta`].
    EntityMeta { endpoint: u8, key: String },
}

/// The level of an [`Action::Log`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LogLevel {
    Warning,
    Error,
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
    /// Merges `payload` into the cached state of the device without publishing it: it goes out
    /// with the next message (herdsman `onEvent` handlers changing `event.data.state`).
    CacheState(Payload),
    /// herdsman `meta.deviceExposesChanged()`: the device's exposes depend on something that
    /// changed (e.g. its `meta`): `bridge/devices` and the Home Assistant discovery are redone.
    ExposesChanged,
    /// herdsman `device.interview(ignoreCache)` from device code (Sunricher's
    /// `configureReadModelID`, Yandex's re-interview on `deviceAnnounce`): the interview alone,
    /// without zigbee2mqtt's events, configure and polls; it fails when it fails or one runs.
    /// Nothing for a group.
    Interview { ignore_cache: bool },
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
    /// Cancels the pending [`Action::Timer`]s with this key of every device and group (herdsman
    /// timers kept in `globalStore` under a name instead of an entity, Bosch's alarm).
    CancelTimersOfAll { key: String },
    /// `actions` in order, after the device's other `Serialized` actions with the same `key`
    /// that came before (herdsman converters chaining promises kept in `globalStore`).
    Serialized { key: String, actions: Vec<Action> },
    /// herdsman `utils.attachInputCluster` / `attachOutputCluster(device, endpoint, cluster)`:
    /// records `cluster` as an input or output cluster of the endpoint in the database.
    AttachCluster {
        endpoint: u8,
        cluster: String,
        side: ClusterSide,
    },
    /// herdsman `const i = device.endpoints.indexOf(device.getEndpoint(n)); if (i !== -1) {
    /// device.endpoints.splice(i, 1); device.save(); }`: forgets an endpoint of the device in
    /// the database (Candeo's rotary dimmers, whose endpoint 3 isn't used).
    RemoveEndpoint { endpoint: u8 },
    /// herdsman `endpoint.addBinding(cluster, target)`: records a binding the device has by
    /// itself (a factory default) in the database, without asking for it.
    RecordBinding {
        endpoint: u8,
        cluster: String,
        target: BindTarget,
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
    /// Every one of `actions`, also after one failed; then the first failure, if any, is the
    /// result (herdsman `(await Promise.allSettled(..)).filter(rejected).forEach((e) => { throw
    /// e.reason })`, the requests sent one after another).
    AllSettled(Vec<Action>),
    /// `actions` in order, all of them again after `pause_ms` when one fails, at most `attempts`
    /// times; the last failure is the result (herdsman loops like Shelly's `rpcSendWithRetry`).
    /// `options` grow the pause and log the failures ([`Action::retry`] has none).
    Retry {
        attempts: u32,
        pause_ms: u64,
        actions: Vec<Action>,
        options: Option<Box<RetryOptions>>,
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
    /// Logs `message` when it runs (herdsman `logger.warning(..)` / `logger.error(..)`, mostly in
    /// a `catch`): in a [`Action::Try`] fallback `{error}` is replaced by the error.
    Log { level: LogLevel, message: String },
    /// The write `action` (a [`ZclAction::Write`], possibly with options) with each attribute set
    /// to the local time in seconds since the epoch when it runs: `m.writeTimeDaily`'s genTime
    /// `time`, Sinopé's `currentTimeToDisplay` (herdsman `getTime() / 1000 -
    /// getTimezoneOffset() * 60 - OneJanuary2000`), RD-250ZG's genTime (since 1970).
    WriteLocalTime(Box<Action>, TimeEpoch),
}

/// How an [`Action::Retry`] pauses and what it logs (Sunricher's configure loop: `utils.sleep(2000
/// * retryCount)`, `logger.warning(`Configure attempt ${retryCount} failed: ${error}`)`).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct RetryOptions {
    /// The pause after the n-th failure is `n` times `pause_ms`.
    pub growing_pause: bool,
    /// A warning after each failed attempt: `{attempt}` (counted from 1) and `{error}` are
    /// replaced.
    pub warn: Option<String>,
    /// An error when the last attempt failed: `{attempts}` is replaced.
    pub exhausted: Option<String>,
}

/// Where the seconds of [`Action::WriteLocalTime`] count from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TimeEpoch {
    /// 2000-01-01 (herdsman `OneJanuary2000`, ZCL `UTCTime`)
    Y2000,
    /// 1970-01-01 (`Date.now() / 1000`)
    Unix,
}

impl From<ZclAction> for Action {
    fn from(a: ZclAction) -> Self {
        Self::Zcl(a)
    }
}

impl Action {
    /// In a [`Action::Try`] fallback, the error caught (in an [`Action::Fail`] message and the
    /// strings of an [`Action::PublishState`]).
    pub const CAUGHT_ERROR: &str = "{error}";

    /// [`Action::Log`] at warning level.
    pub fn warn(message: impl Into<String>) -> Action {
        Action::Log {
            level: LogLevel::Warning,
            message: message.into(),
        }
    }

    /// In a [`Action::Try`] fallback: fails with the error caught, as it is (herdsman's
    /// `throw error` in a `catch`).
    pub fn rethrow() -> Action {
        Action::Fail(Self::CAUGHT_ERROR.into())
    }

    /// [`Action::Retry`] with a fixed pause, logging nothing.
    pub fn retry(attempts: u32, pause_ms: u64, actions: Vec<Action>) -> Action {
        Action::Retry {
            attempts,
            pause_ms,
            actions,
            options: None,
        }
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
            Action::WriteLocalTime(write, epoch) => {
                Action::WriteLocalTime(Box::new(write.with_default_endpoint(endpoint)), epoch)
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
            Action::AllSettled(actions) => Action::AllSettled(all(actions, &mut f)),
            Action::Retry {
                attempts,
                pause_ms,
                actions,
                options,
            } => Action::Retry {
                attempts,
                pause_ms,
                actions: all(actions, &mut f),
                options,
            },
            Action::OnStatus { actions, on_status } => Action::OnStatus {
                actions: all(actions, &mut f),
                on_status: on_status
                    .into_iter()
                    .map(|(s, a)| (s, all(a, &mut f)))
                    .collect(),
            },
            Action::Serialized { key, actions } => Action::Serialized {
                key,
                actions: all(actions, &mut f),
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
            | Action::CacheState(_)
            | Action::ExposesChanged
            | Action::Interview { .. }
            | Action::ReadThen(_)
            | Action::Wait { .. }
            | Action::CancelTimers { .. }
            | Action::CancelTimersOfAll { .. }
            | Action::AttachCluster { .. }
            | Action::RemoveEndpoint { .. }
            | Action::RecordBinding { .. }
            | Action::EnsureIasEnrollment { .. }
            | Action::Restore(_)
            | Action::Fail(_)
            | Action::Log { .. }
            | Action::WriteLocalTime(..)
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
    /// reporting only, of every endpoint or of one, stopping at the first failure
    /// (`ikeaLight`'s `bulbOnEvent`: the binds survive a power loss;
    /// `m.reconfigureReportingsOnDeviceAnnounce`; Aurora's rotary dimmers, endpoint by endpoint)
    Reporting(Option<u8>),
    /// binds and reporting of one endpoint, stopping at the first failure; a manufacturer
    /// specific attribute with its code (Aqara's `w100Restore`)
    Endpoint(u8),
}

#[cfg(test)]
mod tests;
