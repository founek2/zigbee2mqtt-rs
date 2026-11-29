//! `m.occupancy()`

use std::sync::Arc;

use serde_json::{Value as Json, json};

use crate::devices::RespondImpl;
use crate::devices::converters::{fz, read};
use crate::devices::exposes::{access, presets};
use crate::devices::extends::{ReportingConfig, expose_endpoints, setup_reporting};
use crate::devices::{
    Action, EndpointSelector, Extend, GetImpl, Payload, REPORT, Responder, ToZigbee,
};

/// `m.occupancy({reporting, reportingConfig, endpointNames})` (`pirConfig` / `ultrasonicConfig` /
/// `contactConfig` are not ported). `None` reporting (herdsman `reporting: false`) still reads the
/// occupancy at configure.
pub fn occupancy(
    reporting: Option<ReportingConfig>,
    endpoint_names: Option<Vec<String>>,
) -> Extend {
    let names = endpoint_names.clone();
    let exposes = expose_endpoints(
        presets::occupancy().with_access(access::STATE_GET),
        endpoint_names.as_deref(),
    );
    // the endpoint name of a message, when it counts for this extend
    let property = move |msg: &crate::devices::ZclMessage, meta: &crate::devices::Meta| match &names
    {
        None => Some("occupancy".to_string()),
        Some(names) => {
            let name = meta
                .endpoint_name_of(msg)
                .unwrap_or_else(|| msg.endpoint.to_string());
            names
                .contains(&name)
                .then(|| meta.postfix("occupancy", msg))
        }
    };
    let p2 = property.clone();
    let from_zigbee = vec![fz(
        "msOccupancySensing",
        REPORT,
        vec![presets::no_occupancy_since_false()],
        Arc::new(move |msg, meta| {
            let occupancy = msg.data.get("occupancy")?.as_u64()?;
            let name = property(msg, meta)?;
            Some(Payload::from_iter([(name, json!(occupancy & 1 > 0))]))
        }),
    )];
    // utils.noOccupancySince: timers publishing `no_occupancy_since` after occupancy cleared
    let responders = vec![Responder {
        cluster: "msOccupancySensing".into(),
        types: REPORT.to_vec(),
        respond: RespondImpl::Native(Arc::new(move |msg, meta| {
            let Some(occupancy) = msg.data.get("occupancy").and_then(Json::as_u64) else {
                return vec![];
            };
            if p2(msg, meta).is_none() {
                return vec![];
            }
            let Some(since) = meta
                .options
                .get("no_occupancy_since")
                .and_then(Json::as_array)
            else {
                return vec![];
            };
            let key = format!("no_occupancy_since_{}", msg.endpoint);
            let mut actions = vec![Action::CancelTimers { key: key.clone() }];
            if occupancy & 1 == 0 {
                for s in since {
                    let Some(secs) = s.as_f64() else { continue };
                    actions.push(Action::Timer {
                        key: key.clone(),
                        #[expect(
                            clippy::cast_possible_truncation,
                            reason = "milliseconds of a timer"
                        )]
                        ms: (secs * 1000.0).max(0.0) as u64,
                        action: Box::new(Action::PublishState(Payload::from_iter([(
                            "no_occupancy_since".to_string(),
                            s.clone(),
                        )]))),
                    });
                }
            }
            actions
        })),
    }];
    let to_zigbee = vec![ToZigbee {
        keys: vec!["occupancy".into()],
        get: Some(GetImpl::Native(Arc::new(|_, _| {
            Ok(vec![read("msOccupancySensing", &["occupancy"])])
        }))),
        ..Default::default()
    }];
    // setupConfigureForReporting: reporting + read, or only the read (access STATE_GET)
    let endpoints = match &endpoint_names {
        Some(names) => EndpointSelector::Names(names.clone()),
        None => EndpointSelector::InputCluster("msOccupancySensing".into()),
    };
    let actions = match reporting {
        Some(cfg) => setup_reporting("msOccupancySensing", "occupancy", cfg, true),
        None => vec![Action::Optional(Box::new(read(
            "msOccupancySensing",
            &["occupancy"],
        )))],
    };
    Extend {
        exposes,
        from_zigbee,
        to_zigbee,
        responders,
        configure: vec![Action::ForEachEndpoint { endpoints, actions }],
        ..Default::default()
    }
}
