//! Derived actions and the core actions they stand for (step 11.4). Definitions keep the
//! derived variants as data (inspectable, comparable in tests); the executor implements only
//! the core set and runs a derived action as [`Action::lower`] gives it.

use super::then::computed;
use super::{Action, ContinuationCx, EndpointSelector};

mod ias;
mod reads;
mod restore;
mod time;

impl Action {
    /// The core actions a derived action stands for; `None` for an action of the core set.
    #[must_use]
    pub fn lower(&self) -> Option<Action> {
        match self {
            // herdsman `try { .. } catch { }`
            Action::Optional(action) => Some(Action::Try {
                actions: vec![(**action).clone()],
                fallback: vec![],
            }),
            Action::IfDevice {
                condition,
                actions,
                otherwise,
            } => {
                let condition = condition.clone();
                Some(choose(actions, otherwise, move |cx| {
                    condition.matches(cx.meta.device)
                }))
            }
            Action::IfFirmware {
                version,
                higher,
                model_id,
                actions,
                otherwise,
            } => {
                let (version, higher, model_id) = (version.clone(), *higher, model_id.clone());
                Some(choose(actions, otherwise, move |cx| {
                    let device = cx.meta.device;
                    device.firmware_supports(&version, higher, model_id.as_deref())
                }))
            }
            Action::ForEachEndpoint { endpoints, actions } => {
                Some(for_each_endpoint(endpoints.clone(), actions.clone()))
            }
            Action::ExpectRead {
                action: read,
                attribute,
                value,
                error,
            } => Some(reads::expect_read(self, read, attribute, value, error)),
            Action::ReadResult {
                action: read,
                state_property,
            } => Some(reads::read_result(read, state_property.as_deref())),
            Action::ScaledReporting {
                divisor,
                multiplier,
                action: report,
            } => Some(reads::scaled_reporting(self, divisor, multiplier, report)),
            Action::ReadInBatches {
                endpoint,
                cluster,
                attributes,
            } => Some(reads::read_in_batches(self, *endpoint, cluster, attributes)),
            Action::EnsureIasEnrollment { endpoint } => {
                Some(ias::ensure_enrollment(self, *endpoint))
            }
            Action::Restore(what) => Some(restore::restore(self, *what)),
            Action::WriteLocalTime { endpoint } => Some(time::write_local_time(self, *endpoint)),
            _ => None,
        }
    }
}

/// The actions `f` computes for a device; a group skips `action`, which makes no sense for it.
fn device_step(
    action: &Action,
    f: impl Fn(&ContinuationCx) -> Vec<Action> + Send + Sync + 'static,
) -> Action {
    let action = action.clone();
    computed(move |cx| match cx.group {
        Some(id) => {
            tracing::debug!("group {id}: skipping device specific step {action:?}");
            vec![]
        }
        None => f(cx),
    })
}

/// [`Action::ForEachEndpoint`]: `actions` for each selected endpoint of the device, in endpoint
/// order, requests without an endpoint sent to it; a selection that fails (herdsman
/// `getEndpointsWithCluster` throwing) fails the step. A group has no endpoints: it gets the
/// actions once.
fn for_each_endpoint(selector: EndpointSelector, actions: Vec<Action>) -> Action {
    computed(move |cx| {
        if cx.group.is_some() {
            return actions.clone();
        }
        match selector.select(cx.meta.device, cx.meta.endpoints, cx.clusters) {
            Ok(endpoints) => (endpoints.into_iter())
                .flat_map(|ep| (actions.iter()).map(move |a| a.clone().with_default_endpoint(ep)))
                .collect(),
            Err(e) => vec![Action::Fail(e)],
        }
    })
}

/// `actions` when `test` holds for the device (a group's member) when they run, else
/// `otherwise`.
fn choose(
    actions: &[Action],
    otherwise: &[Action],
    test: impl Fn(&ContinuationCx) -> bool + Send + Sync + 'static,
) -> Action {
    let (actions, otherwise) = (actions.to_vec(), otherwise.to_vec());
    computed(move |cx| {
        if test(cx) {
            actions.clone()
        } else {
            otherwise.clone()
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ZclAction;

    #[test]
    fn optional_is_a_try_without_fallback() {
        let read = Action::Zcl(ZclAction::read("genBasic", ["swBuildId"]));
        assert_eq!(
            Action::Optional(Box::new(read.clone())).lower(),
            Some(Action::Try {
                actions: vec![read.clone()],
                fallback: vec![],
            })
        );
        assert_eq!(read.lower(), None, "core");
    }
}
