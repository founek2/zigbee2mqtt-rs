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
use devices::{Action, Definition, DeviceField, Payload, ZclAction, ZclOptions};
use model::database::DeviceRecord;
use protocol::types::{EntityId, Ieee};

/// What actions are executed for.
#[derive(Clone)]
pub enum Target {
    /// A device, by IEEE address.
    Device(Ieee),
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
            Self::Device(ieee) => EntityId::Device(*ieee),
            Self::Group { id, .. } => EntityId::Group(*id),
        }
    }
}

impl fmt::Display for Target {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Device(ieee) => ieee.fmt(f),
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
            match action {
                Action::ReadThen(read_then) => self.read_then(target, read_then).await,
                Action::ForEachEndpoint { endpoints, actions } => match target {
                    Target::Device(ieee) => self.for_each_endpoint(*ieee, endpoints, actions).await,
                    // a group has no endpoints: the actions are sent once
                    Target::Group { .. } => self.execute_all(target, actions).await,
                },
                Action::Optional(inner) => match self.execute_boxed(target, inner).await {
                    Ok(state) => Ok(state),
                    Err(e) => {
                        tracing::debug!("{target}: optional step failed: {e:#}");
                        Ok(Payload::new())
                    }
                },
                Action::IfFirmware {
                    version,
                    higher,
                    model_id,
                    actions,
                    otherwise,
                } => {
                    let dev = self.target_device(target)?;
                    let supported = dev.firmware_supports(version, *higher, model_id.as_deref());
                    self.execute_all(target, if supported { actions } else { otherwise })
                        .await
                }
                Action::IfDevice {
                    condition,
                    actions,
                    otherwise,
                } => {
                    let dev = self.target_device(target)?;
                    let matches = condition.matches(&dev);
                    self.execute_all(target, if matches { actions } else { otherwise })
                        .await
                }
                Action::ForDevice(f) => {
                    let dev = self.target_device(target)?;
                    let cx = self.host().converter_context(target.entity());
                    let actions = (f.0)(&dev, &cx.store, &cx.state);
                    self.execute_all(target, &actions).await
                }
                Action::Try { actions, fallback } => {
                    Ok(self.execute_try(target, actions, fallback).await)
                }
                Action::Retry {
                    attempts,
                    pause_ms,
                    actions,
                } => {
                    self.execute_retry(target, *attempts, *pause_ms, actions)
                        .await
                }
                Action::OnStatus { actions, on_status } => {
                    self.execute_on_status(target, actions, on_status).await
                }
                leaf => self
                    .execute_leaf(target, leaf)
                    .await
                    .map(|()| Payload::new()),
            }
        })
    }

    /// The actions that run nothing else in their place (requests, reads with checks, the
    /// device record, timers, publishing).
    async fn execute_leaf(self: &Arc<Self>, target: &Target, action: &Action) -> Result<()> {
        match action {
            Action::Zcl(zcl) => self.zcl_for(target, zcl, &ZclOptions::default()).await,
            Action::WithOptions { options, action } => self.zcl_for(target, action, options).await,
            Action::ExpectRead {
                action: read,
                attribute,
                value,
                error,
            } => match device_only(target, action) {
                Some(ieee) => self.expect_read(ieee, read, attribute, value, error).await,
                None => Ok(()),
            },
            Action::ReadResult {
                action: read,
                state_property,
            } => match target {
                Target::Device(ieee) => {
                    self.read_result(*ieee, read, state_property.as_deref())
                        .await
                }
                // a group read gets no answer to publish
                Target::Group { .. } => self.zcl_for(target, read, &ZclOptions::default()).await,
            },
            Action::ScaledReporting {
                divisor,
                multiplier,
                action: report,
            } => match device_only(target, action) {
                Some(ieee) => {
                    self.scaled_reporting(ieee, divisor, multiplier, report)
                        .await
                }
                None => Ok(()),
            },
            Action::ReadInBatches {
                endpoint,
                cluster,
                attributes,
            } => {
                if let Some(ieee) = device_only(target, action) {
                    self.read_in_batches(ieee, *endpoint, cluster, attributes)
                        .await;
                }
                Ok(())
            }
            Action::Fail(message) => Err(anyhow::anyhow!("{message}")),
            Action::Timer { key, ms, action } => {
                self.start_timer(target, key, *ms, action);
                Ok(())
            }
            Action::CancelTimers { key } => {
                self.timers.cancel(target.entity(), key);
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
            Action::EnsureIasEnrollment { endpoint } => match device_only(target, action) {
                Some(ieee) => self.ensure_ias_enrollment(ieee, *endpoint).await,
                None => Ok(()),
            },
            Action::Restore(what) => match device_only(target, action) {
                Some(ieee) => self.restore_bindings(ieee, *what).await,
                None => Ok(()),
            },
            Action::AttachCluster {
                endpoint,
                cluster,
                side,
            } => match device_only(target, action) {
                Some(ieee) => self.attach_cluster(ieee, *endpoint, cluster, *side),
                None => Ok(()),
            },
            Action::ExpectStatus {
                command,
                response,
                accept,
                error,
            } => match target {
                Target::Device(ieee) => {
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
            Action::PublishState(payload) | Action::PublishBefore(payload) => {
                self.host().publish_state(target.entity(), payload.clone());
                Ok(())
            }
            Action::ReadThen(_)
            | Action::ForEachEndpoint { .. }
            | Action::Optional(_)
            | Action::IfFirmware { .. }
            | Action::IfDevice { .. }
            | Action::ForDevice(_)
            | Action::Try { .. }
            | Action::Retry { .. }
            | Action::OnStatus { .. } => self.execute_boxed(target, action).await.map(drop),
        }
    }

    /// The device record conditions are evaluated on: the device, or the group's member.
    fn target_device(&self, target: &Target) -> Result<Arc<DeviceRecord>> {
        match target {
            Target::Device(ieee) => Ok(self.device_snapshot(*ieee)?),
            Target::Group { member, .. } => Ok(member.device.clone()),
        }
    }
}

/// The IEEE address of a device target; `None` (logged) for a group, which skips steps that
/// only make sense for one device.
fn device_only(target: &Target, action: &Action) -> Option<Ieee> {
    match target {
        Target::Device(ieee) => Some(*ieee),
        Target::Group { .. } => {
            tracing::debug!("{target}: skipping device specific step {action:?}");
            None
        }
    }
}
