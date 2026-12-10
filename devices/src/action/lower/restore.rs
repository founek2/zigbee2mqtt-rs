//! [`Action::Restore`] lowered: the bindings and reportings the database records, set up again.

use super::device_step;
use crate::{Action, Restore, ZclAction};

/// [`Action::Restore`]: for each endpoint of the device, its recorded bindings (unless only
/// reporting) and configured reportings requested again. Restoring both, each request is on its
/// own (a failure is logged at debug and the rest go on, as Lumi's `try` around each); restoring
/// reporting, the first failure ends it (IKEA's and Legrand's loops, and
/// `m.reconfigureReportingsOnDeviceAnnounce`, have no `try`). Device only.
pub(super) fn restore(action: &Action, what: Restore) -> Action {
    device_step(action, move |cx| {
        let clusters = cx.clusters;
        let mut steps = vec![];
        for record in cx.meta.device.endpoints.values() {
            let endpoint = Some(record.ep_id);
            let binds = match what {
                Restore::BindingsAndReporting => record.binds.as_slice(),
                Restore::Reporting => &[],
            };
            steps.extend(binds.iter().map(|b| {
                optional(ZclAction::Bind {
                    endpoint,
                    cluster: clusters.cluster_name(b.cluster),
                    to: Some(b.target.clone()),
                })
            }));
            steps.extend(record.configured_reportings.iter().map(|c| {
                let request = ZclAction::ConfigureReporting {
                    endpoint,
                    cluster: clusters.cluster_name(c.cluster),
                    attribute: clusters.attribute_name(c.cluster, c.attribute, None),
                    min: c.min,
                    max: c.max,
                    change: c.change.clone(),
                };
                match what {
                    Restore::BindingsAndReporting => optional(request),
                    Restore::Reporting => Action::Zcl(request),
                }
            }));
        }
        steps
    })
}

/// `request` whose failure is only logged.
fn optional(request: ZclAction) -> Action {
    Action::Optional(Box::new(Action::Zcl(request)))
}
