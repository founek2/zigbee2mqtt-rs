//! herdsman `lumiOutageCountRestoreBindReporting`: the Aqara TVOC sensor doesn't announce itself
//! after a power loss, but counts outages (element 5 of the `0x00F7` struct). A count above the
//! one in the device's `meta.outageCount` restores its bindings and reportings.

use std::sync::Arc;

use crate::devices::action::DeviceActions;
use crate::devices::utils::assert_number;
use crate::devices::{Action, Extend, REPORT, RespondImpl, Responder, Restore, number_json};
use crate::js;

use super::attributes::struct_247;

/// The outage count of a report: element 5 of the `0x00F7` struct, minus one.
fn outage_count(data: &crate::devices::Payload) -> anyhow::Result<Option<f64>> {
    let Some(v) = data.get("247") else {
        return Ok(None);
    };
    match struct_247(v)?.get("5") {
        Some(count) => Ok(Some(assert_number(count, None)? - 1.0)),
        None => Ok(None),
    }
}

/// A count above `meta.outageCount`: record it, then bind and configure reporting again.
fn restore_after(count: f64) -> Action {
    Action::ForDevice(DeviceActions(Arc::new(move |dev, _, _| {
        let previous = dev
            .meta
            .get("outageCount")
            .filter(|v| js::truthy(v))
            .map_or(0.0, js::number);
        if count <= previous {
            return vec![];
        }
        tracing::debug!(
            "Restoring binding and reporting, {} came back after losing power.",
            dev.ieee_addr
        );
        vec![
            Action::SetDeviceField {
                field: "meta.outageCount".into(),
                value: number_json(count),
                only_if: None,
            },
            Action::Restore(Restore::BindingsAndReporting),
        ]
    })))
}

pub fn outage_count_restore_bind_reporting() -> Extend {
    let responder = Responder {
        cluster: "manuSpecificLumi".into(),
        types: REPORT.to_vec(),
        respond: RespondImpl::Native(Arc::new(|msg, meta| match outage_count(&msg.data) {
            Ok(Some(count)) => vec![restore_after(count)],
            Ok(None) => vec![],
            Err(e) => {
                tracing::error!("{}: {} conversion failed: {e:#}", meta.model, msg.cluster);
                vec![]
            }
        })),
    };
    Extend {
        responders: vec![responder],
        ..Default::default()
    }
}
