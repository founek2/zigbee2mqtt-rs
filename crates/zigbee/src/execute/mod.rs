//! Executes the [`Action`]s produced by converters, configure steps and polls, for a device or a
//! group.
//!
//! [`Zigbee::execute_on`] dispatches each action to its handler: ZCL requests (`zcl.rs`),
//! reads with checks or batching (`reads.rs`), control flow (`control.rs`) and changes of the
//! device record / state (`device.rs`). Control flow is the same for both targets; only the
//! leaves differ: a group gets ZCL requests as one multicast frame and its own state, and skips
//! the steps that only make sense for one device (binding, reporting, the device record).

mod control;
mod device;
mod read_then;
mod reads;
mod zcl;

use std::fmt;
use std::sync::Arc;

use anyhow::Result;
use futures::future::BoxFuture;

use super::{CoreResult, Zigbee};
use devices::{Action, Definition, DeviceField, LogLevel, Payload, ZclAction, ZclOptions};
use model::database::DeviceRecord;
use protocol::types::{EntityId, Ieee};

/// What actions are executed for.
#[derive(Clone)]
pub enum Target {
    /// A device, by IEEE address.
    Device(Ieee),
    /// A device, for a message it sent: the converters' responses to it and their timers. Its
    /// `Publish` actions go out as received state ([`crate::Host::publish_received`]), which the
    /// device's `throttle` option holds back, like the `publish` zigbee2mqtt's receive
    /// extension gives the converters.
    Received(Ieee),
    /// A group: requests go to the group, conditions are answered by `member`, the device whose
    /// converter produced the actions (its definition also resolves cluster names).
    Group { id: u16, member: Arc<GroupMember> },
}

/// The member device a group's actions come from.
pub struct GroupMember {
    pub device: Arc<DeviceRecord>,
    pub definition: Arc<Definition>,
}

impl Target {
    /// The device or group of the target: the owner of its timers in
    /// [`super::timers::Timers`], the state its `Publish` actions go to.
    fn entity(&self) -> EntityId {
        match self {
            Self::Device(ieee) | Self::Received(ieee) => EntityId::Device(*ieee),
            Self::Group { id, .. } => EntityId::Group(*id),
        }
    }
}

impl fmt::Display for Target {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Device(ieee) | Self::Received(ieee) => ieee.fmt(f),
            Self::Group { id, .. } => write!(f, "group {id}"),
        }
    }
}

impl Zigbee {
    /// Executes one action produced by a converter / configure / poll for a device; the state
    /// its continuations returned ([`Action::ReadThen`]), for the result of a `/set`.
    pub async fn execute(self: &Arc<Self>, ieee: Ieee, action: &Action) -> CoreResult<Payload> {
        self.execute_on(&Target::Device(ieee), action).await
    }

    /// [`Self::execute`] for a message the device sent ([`Target::Received`]).
    pub(crate) async fn execute_received(
        self: &Arc<Self>,
        ieee: Ieee,
        action: &Action,
    ) -> CoreResult<Payload> {
        self.execute_on(&Target::Received(ieee), action).await
    }

    /// Executes one action for a device or a group, see [`Self::execute`].
    pub async fn execute_on(
        self: &Arc<Self>,
        target: &Target,
        action: &Action,
    ) -> CoreResult<Payload> {
        Ok(self.execute_boxed(target, action).await?)
    }

    /// [`Self::execute_on`] as a named boxed future: composite actions recurse. Control flow
    /// is handled here and passes on the state of the continuations it ran; the rest are
    /// [`Self::execute_leaf`]s.
    fn execute_boxed<'a>(
        self: &'a Arc<Self>,
        target: &'a Target,
        action: &'a Action,
    ) -> BoxFuture<'a, Result<Payload>> {
        Box::pin(async move {
            // a derived action runs as the core actions it stands for
            if let Some(core) = action.lower() {
                return self.execute_boxed(target, &core).await;
            }
            match action {
                Action::ReadThen(read_then) => self.read_then(target, read_then).await,
                Action::Try { actions, fallback } => {
                    self.execute_try(target, actions, fallback).await
                }
                Action::AllSettled(actions) => self.execute_all_settled(target, actions).await,
                Action::Retry {
                    attempts,
                    pause_ms,
                    actions,
                    options,
                } => {
                    let options = options.as_deref().cloned().unwrap_or_default();
                    self.execute_retry(target, (*attempts, *pause_ms), actions, &options)
                        .await
                }
                Action::OnStatus { actions, on_status } => {
                    self.execute_on_status(target, actions, on_status).await
                }
                Action::Serialized { key, actions } => {
                    let turn = self.queues.turn(target.entity(), key);
                    let _turn = turn.lock().await;
                    self.execute_all(target, actions).await
                }
                leaf => self
                    .execute_leaf(target, leaf)
                    .await
                    .map(|()| Payload::new()),
            }
        })
    }

    /// The core actions that run nothing else in their place (requests, the device record,
    /// timers, publishing).
    async fn execute_leaf(self: &Arc<Self>, target: &Target, action: &Action) -> Result<()> {
        match action {
            Action::Zcl(zcl) => self.zcl_for(target, zcl, &ZclOptions::default()).await,
            Action::WithOptions { options, action } => self.zcl_for(target, action, options).await,
            Action::Fail(message) => Err(anyhow::anyhow!("{message}")),
            Action::Log { level, message } => {
                match level {
                    LogLevel::Warning => tracing::warn!("{target}: {message}"),
                    LogLevel::Error => tracing::error!("{target}: {message}"),
                }
                Ok(())
            }
            Action::Timer { key, ms, action } => {
                self.start_timer(target, key, *ms, action);
                Ok(())
            }
            Action::CancelTimers { key } => {
                self.timers.cancel(target.entity(), key);
                Ok(())
            }
            Action::CancelTimersOfAll { key } => {
                self.timers.cancel_all(key);
                Ok(())
            }
            Action::Delayed { ms, action } => {
                self.delayed(target, *ms, action);
                Ok(())
            }
            Action::Wait { ms } => {
                tokio::time::sleep(std::time::Duration::from_millis(*ms)).await;
                Ok(())
            }
            Action::SetDeviceField {
                field,
                value,
                only_if,
            } => match (target, field) {
                // herdsman `entity.meta` of a group is the group's
                (Target::Group { id, .. }, DeviceField::EntityMeta { key, .. }) => {
                    self.set_group_meta(*id, key, value, only_if.as_ref())
                }
                _ => match device_only(target, action) {
                    Some(ieee) => self.set_device_field(ieee, field, value, only_if.as_ref()),
                    None => Ok(()),
                },
            },
            Action::AttachCluster {
                endpoint,
                cluster,
                side,
            } => match device_only(target, action) {
                Some(ieee) => self.attach_cluster(ieee, *endpoint, cluster, *side),
                None => Ok(()),
            },
            Action::RemoveEndpoint { endpoint } => {
                if let Some(ieee) = device_only(target, action) {
                    self.remove_endpoint(ieee, *endpoint);
                }
                Ok(())
            }
            Action::RecordBinding {
                endpoint,
                cluster,
                target: to,
            } => match device_only(target, action) {
                Some(ieee) => self.record_binding(ieee, *endpoint, cluster, to),
                None => Ok(()),
            },
            Action::ExpectStatus {
                command,
                response,
                accept,
                error,
            } => match target {
                Target::Device(ieee) | Target::Received(ieee) => {
                    self.expect_status(*ieee, command, *response, accept, error)
                        .await
                }
                // a group answers nothing
                Target::Group { .. } => {
                    let action = ZclAction::Command(command.as_ref().clone());
                    self.zcl_for(target, &action, &ZclOptions::default()).await
                }
            },
            Action::Scene { endpoint, change } => {
                self.change_scenes(target, *endpoint, change);
                Ok(())
            }
            Action::MembersState(states) => {
                if let Target::Group { id, .. } = target {
                    self.host().publish_members_state(*id, states);
                }
                Ok(())
            }
            Action::GreenPowerResponse {
                temp_master,
                source_id,
                frame,
            } => match device_only(target, action) {
                Some(ieee) => {
                    let nwk = self.device_snapshot(ieee)?.nwk_addr;
                    (self.answer_green_power(nwk, *temp_master, *source_id, frame.clone())).await
                }
                None => Ok(()),
            },
            Action::PublishState(payload) | Action::PublishBefore(payload) => {
                match target {
                    Target::Received(ieee) => self.host().publish_received(*ieee, payload.clone()),
                    _ => self.host().publish_state(target.entity(), payload.clone()),
                }
                Ok(())
            }
            Action::CacheState(payload) => {
                self.host().cache_state(target.entity(), payload.clone());
                Ok(())
            }
            // zigbee2mqtt `emitExposesAndDevicesChanged`
            Action::ExposesChanged => {
                self.changed(crate::Changed::Devices);
                Ok(())
            }
            Action::Interview { ignore_cache } => match device_only(target, action) {
                Some(ieee) => self.interview_device(ieee, *ignore_cache).await,
                None => Ok(()),
            },
            // not reached: `execute_boxed` runs control flow itself and lowers derived actions
            Action::ReadThen(_)
            | Action::ForEachEndpoint { .. }
            | Action::ExpectRead { .. }
            | Action::ReadResult { .. }
            | Action::ScaledReporting { .. }
            | Action::ReadInBatches { .. }
            | Action::EnsureIasEnrollment { .. }
            | Action::Restore(_)
            | Action::WriteLocalTime(..)
            | Action::Optional(_)
            | Action::IfFirmware { .. }
            | Action::IfDevice { .. }
            | Action::Try { .. }
            | Action::AllSettled(_)
            | Action::Retry { .. }
            | Action::OnStatus { .. }
            | Action::Serialized { .. } => self.execute_boxed(target, action).await.map(drop),
        }
    }

    /// The device record conditions are evaluated on: the device, or the group's member.
    fn target_device(&self, target: &Target) -> Result<Arc<DeviceRecord>> {
        match target {
            Target::Device(ieee) | Target::Received(ieee) => Ok(self.device_snapshot(*ieee)?),
            Target::Group { member, .. } => Ok(member.device.clone()),
        }
    }
}

/// The IEEE address of a device target; `None` (logged) for a group, which skips steps that
/// only make sense for one device.
fn device_only(target: &Target, action: &Action) -> Option<Ieee> {
    match target {
        Target::Device(ieee) | Target::Received(ieee) => Some(*ieee),
        Target::Group { .. } => {
            tracing::debug!("{target}: skipping device specific step {action:?}");
            None
        }
    }
}
