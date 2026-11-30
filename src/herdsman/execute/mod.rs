//! Executes the [`Action`]s produced by converters, configure steps and polls.
//!
//! [`Controller::execute`] dispatches each action to its handler: ZCL requests (`zcl.rs`), reads
//! with checks or batching (`reads.rs`), control flow (`control.rs`) and changes of the device
//! record / state (`device.rs`).

mod control;
mod device;
mod reads;
mod zcl;

use std::sync::Arc;

use anyhow::Result;
use futures::future::BoxFuture;

use super::Controller;
use crate::adapter::HA_PROFILE;
use crate::devices::Action;

impl Controller {
    /// Executes one action produced by a converter / configure / poll.
    pub async fn execute(self: &Arc<Self>, ieee: &str, action: &Action) -> Result<()> {
        self.execute_boxed(ieee, action).await
    }

    /// [`Self::execute`] as a named boxed future: composite actions recurse.
    fn execute_boxed<'a>(
        self: &'a Arc<Self>,
        ieee: &'a str,
        action: &'a Action,
    ) -> BoxFuture<'a, Result<()>> {
        Box::pin(async move {
            match action {
                Action::Zcl(zcl) => self.execute_zcl(ieee, zcl, HA_PROFILE).await.map(drop),
                Action::WithProfile { profile, action } => {
                    self.execute_zcl(ieee, action, *profile).await.map(drop)
                }
                Action::ExpectRead {
                    action,
                    attribute,
                    value,
                    error,
                } => {
                    self.expect_read(ieee, action, attribute, value, error)
                        .await
                }
                Action::ScaledReporting {
                    divisor,
                    multiplier,
                    action,
                } => {
                    self.scaled_reporting(ieee, divisor, multiplier, action)
                        .await
                }
                Action::ReadInBatches {
                    endpoint,
                    cluster,
                    attributes,
                } => {
                    self.read_in_batches(ieee, *endpoint, cluster, attributes)
                        .await;
                    Ok(())
                }
                Action::ForEachEndpoint { endpoints, actions } => {
                    self.for_each_endpoint(ieee, endpoints, actions).await
                }
                Action::Optional(inner) => {
                    if let Err(e) = self.execute_boxed(ieee, inner).await {
                        tracing::debug!("{ieee}: optional step failed: {e:#}");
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
                    let dev = self.device_snapshot(ieee)?;
                    let supported = dev.firmware_supports(version, *higher, model_id.as_deref());
                    self.execute_all(ieee, if supported { actions } else { otherwise })
                        .await
                }
                Action::IfDevice {
                    condition,
                    actions,
                    otherwise,
                } => {
                    let dev = self.device_snapshot(ieee)?;
                    let matches = condition.matches(&dev);
                    self.execute_all(ieee, if matches { actions } else { otherwise })
                        .await
                }
                Action::ForDevice(f) => {
                    let dev = self.device_snapshot(ieee)?;
                    let actions = (f.0)(&dev, self.registry.store());
                    self.execute_all(ieee, &actions).await
                }
                Action::Try { actions, fallback } => {
                    self.execute_try(ieee, actions, fallback).await;
                    Ok(())
                }
                Action::Timer { key, ms, action } => {
                    self.start_timer(ieee, key, *ms, action);
                    Ok(())
                }
                Action::CancelTimers { key } => {
                    self.timers.cancel(ieee, key);
                    Ok(())
                }
                Action::Delayed { ms, action } => {
                    self.delayed(ieee, *ms, action);
                    Ok(())
                }
                Action::SetDeviceField {
                    field,
                    value,
                    only_if,
                } => self.set_device_field(ieee, field, value, only_if.as_ref()),
                Action::AttachOutputCluster { endpoint, cluster } => {
                    self.attach_output_cluster(ieee, *endpoint, cluster)
                }
                Action::PublishState(payload) | Action::PublishBefore(payload) => {
                    self.publish_state(ieee, payload.clone());
                    Ok(())
                }
            }
        })
    }
}
