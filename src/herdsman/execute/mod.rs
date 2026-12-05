//! Executes the [`Action`]s produced by converters, configure steps and polls, for a device or a
//! group.
//!
//! [`Controller::execute_on`] dispatches each action to its handler: ZCL requests (`zcl.rs`),
//! reads with checks or batching (`reads.rs`), control flow (`control.rs`) and changes of the
//! device record / state (`device.rs`). Control flow is the same for both targets; only the
//! leaves differ: a group gets ZCL requests as one multicast frame and its own state, and skips
//! the steps that only make sense for one device (binding, reporting, the device record).

mod control;
mod device;
mod reads;
mod zcl;

use std::fmt;
use std::sync::Arc;

use anyhow::Result;
use futures::future::BoxFuture;

use super::Controller;
use crate::adapter::HA_PROFILE;
use crate::database::DeviceRecord;
use crate::devices::{Action, Definition, ZclAction};

/// What actions are executed for.
#[derive(Clone)]
pub enum Target {
    /// A device, by IEEE address.
    Device(String),
    /// A group: requests go to the group, conditions are answered by `member`, the device whose
    /// converter produced the actions (its definition also resolves cluster names).
    Group { id: u16, member: Arc<GroupMember> },
}

/// The member device a group's actions come from.
pub struct GroupMember {
    pub device: DeviceRecord,
    pub definition: Arc<Definition>,
}

impl Target {
    /// The owner of the target's timers in [`super::timers::Timers`].
    fn timer_owner(&self) -> String {
        match self {
            Self::Device(ieee) => ieee.clone(),
            Self::Group { id, .. } => group_timer_owner(*id),
        }
    }
}

/// The timer owner of a group (IEEE addresses never look like this).
pub(super) fn group_timer_owner(id: u16) -> String {
    format!("group/{id}")
}

impl fmt::Display for Target {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Device(ieee) => f.write_str(ieee),
            Self::Group { id, .. } => write!(f, "group {id}"),
        }
    }
}

impl Controller {
    /// Executes one action produced by a converter / configure / poll for a device.
    pub async fn execute(self: &Arc<Self>, ieee: &str, action: &Action) -> Result<()> {
        self.execute_on(&Target::Device(ieee.to_string()), action)
            .await
    }

    /// Executes one action for a device or a group.
    pub async fn execute_on(self: &Arc<Self>, target: &Target, action: &Action) -> Result<()> {
        self.execute_boxed(target, action).await
    }

    /// [`Self::execute_on`] as a named boxed future: composite actions recurse.
    fn execute_boxed<'a>(
        self: &'a Arc<Self>,
        target: &'a Target,
        action: &'a Action,
    ) -> BoxFuture<'a, Result<()>> {
        Box::pin(async move {
            match action {
                Action::Zcl(zcl) => self.zcl_for(target, zcl, HA_PROFILE).await,
                Action::WithProfile { profile, action } => {
                    self.zcl_for(target, action, *profile).await
                }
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
                        self.read_result(ieee, read, state_property.as_deref())
                            .await
                    }
                    // a group read gets no answer to publish
                    Target::Group { .. } => self.zcl_for(target, read, HA_PROFILE).await,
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
                Action::ForEachEndpoint { endpoints, actions } => match target {
                    Target::Device(ieee) => self.for_each_endpoint(ieee, endpoints, actions).await,
                    // a group has no endpoints: the actions are sent once
                    Target::Group { .. } => self.execute_all(target, actions).await,
                },
                Action::Optional(inner) => {
                    if let Err(e) = self.execute_boxed(target, inner).await {
                        tracing::debug!("{target}: optional step failed: {e:#}");
                    }
                    Ok(())
                }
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
                    let matches = condition.matches(&self.target_device(target)?);
                    self.execute_all(target, if matches { actions } else { otherwise })
                        .await
                }
                Action::ForDevice(f) => {
                    let dev = self.target_device(target)?;
                    let state = self.state(&dev.ieee_addr);
                    let actions = (f.0)(&dev, self.registry.store(), &state);
                    self.execute_all(target, &actions).await
                }
                Action::Try { actions, fallback } => {
                    self.execute_try(target, actions, fallback).await;
                    Ok(())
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
                Action::Fail(message) => Err(anyhow::anyhow!("{message}")),
                Action::Timer { key, ms, action } => {
                    self.start_timer(target, key, *ms, action);
                    Ok(())
                }
                Action::CancelTimers { key } => {
                    self.timers.cancel(&target.timer_owner(), key);
                    Ok(())
                }
                Action::Delayed { ms, action } => {
                    self.delayed(target, *ms, action);
                    Ok(())
                }
                Action::SetDeviceField {
                    field,
                    value,
                    only_if,
                } => match device_only(target, action) {
                    Some(ieee) => self.set_device_field(ieee, field, value, only_if.as_ref()),
                    None => Ok(()),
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
                        self.expect_status(ieee, command, *response, accept, error)
                            .await
                    }
                    // a group answers nothing
                    Target::Group { .. } => {
                        let action = ZclAction::Command(command.as_ref().clone());
                        self.zcl_for(target, &action, HA_PROFILE).await
                    }
                },
                Action::Scene { endpoint, change } => {
                    self.change_scenes(target, *endpoint, change);
                    Ok(())
                }
                Action::MembersState(states) => {
                    if let Target::Group { id, .. } = target {
                        self.publish_members_state(*id, states);
                    }
                    Ok(())
                }
                Action::PublishState(payload) | Action::PublishBefore(payload) => {
                    match target {
                        Target::Device(ieee) => self.publish_state(ieee, payload.clone()),
                        Target::Group { id, .. } => self.publish_group_state(*id, payload.clone()),
                    }
                    Ok(())
                }
            }
        })
    }

    /// The device record conditions are evaluated on: the device, or the group's member.
    fn target_device(&self, target: &Target) -> Result<DeviceRecord> {
        match target {
            Target::Device(ieee) => self.device_snapshot(ieee),
            Target::Group { member, .. } => Ok(member.device.clone()),
        }
    }
}

/// The IEEE address of a device target; `None` (logged) for a group, which skips steps that
/// only make sense for one device.
fn device_only<'t>(target: &'t Target, action: &Action) -> Option<&'t str> {
    match target {
        Target::Device(ieee) => Some(ieee),
        Target::Group { .. } => {
            tracing::debug!("{target}: skipping device specific step {action:?}");
            None
        }
    }
}
