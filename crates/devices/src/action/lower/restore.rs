//! [`Action::Restore`] lowered: the bindings and reportings the database records, set up again.

use super::device_step;
use crate::{Action, ReportingItem, Restore, ZclAction};

/// [`Action::Restore`]: for each endpoint of the device, its recorded bindings (unless only
/// reporting) and configured reportings requested again. Restoring both, each request is on its
/// own (a failure is logged at debug and the rest go on, as Lumi's `try` around each); restoring
/// reporting, the first failure ends it (IKEA's and Legrand's loops, and
/// `m.reconfigureReportingsOnDeviceAnnounce`, have no `try`), as does restoring one endpoint.
/// Device only.
pub(super) fn restore(action: &Action, what: Restore) -> Action {
    device_step(action, move |cx| {
        let clusters = cx.clusters;
        let mut steps = vec![];
        let step = |request: ZclAction| match what {
            Restore::BindingsAndReporting => optional(request),
            Restore::Reporting(_) | Restore::Endpoint(_) => Action::Zcl(request),
        };
        let only = match what {
            Restore::Endpoint(id) | Restore::Reporting(Some(id)) => Some(id),
            Restore::BindingsAndReporting | Restore::Reporting(None) => None,
        };
        let endpoints = cx.meta.device.endpoints.values();
        for record in endpoints.filter(|e| only.is_none_or(|id| e.ep_id == id)) {
            let endpoint = Some(record.ep_id);
            let binds = match what {
                Restore::BindingsAndReporting | Restore::Endpoint(_) => record.binds.as_slice(),
                Restore::Reporting(_) => &[],
            };
            steps.extend(binds.iter().map(|b| {
                step(ZclAction::Bind {
                    endpoint,
                    cluster: clusters.cluster_name(b.cluster),
                    to: Some(b.target.clone()),
                })
            }));
            steps.extend(record.configured_reportings.iter().map(|c| {
                // herdsman's `configuredReportings` names the attribute with the recorded
                // manufacturer code; only `w100Restore` passes it on
                let manufacturer = c.manufacturer_code();
                let request = ZclAction::configure_reporting(
                    clusters.cluster_name(c.cluster),
                    ReportingItem::new(
                        clusters.attribute_name(c.cluster, c.attribute, manufacturer),
                        c.min,
                        c.max,
                        c.change.clone(),
                    ),
                )
                .endpoint(endpoint);
                step(match (what, manufacturer) {
                    (Restore::Endpoint(_), Some(code)) => request.manufacturer(code),
                    _ => request,
                })
            }));
        }
        steps
    })
}

/// `request` whose failure is only logged.
fn optional(request: ZclAction) -> Action {
    Action::Optional(Box::new(Action::Zcl(request)))
}
