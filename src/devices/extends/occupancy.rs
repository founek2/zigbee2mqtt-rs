//! `m.occupancy()`

use std::sync::Arc;

use serde_json::{Value as Json, json};

use crate::devices::RespondImpl;
use crate::devices::converters::{fz, read};
use crate::devices::exposes::{access, presets};
use crate::devices::extends::{ReportingConfig, expose_endpoints, setup_reporting};
use crate::devices::{
    Action, EndpointSelector, Extend, Fields, GetImpl, Payload, REPORT, Responder, ToZigbee,
};

/// What configure does with `occupancy`.
#[derive(Clone, Copy, Debug)]
pub enum OccupancyReporting {
    /// `reporting: false`: nothing
    Off,
    /// `reportingConfig: false`: only a read
    ReadOnly,
    /// bind, configure reporting, read
    Report(ReportingConfig),
}

/// A `pirConfig` setting of `m.occupancy()`: a config numeric of a `msOccupancySensing`
/// attribute.
struct PirSetting {
    config: &'static str,
    name: &'static str,
    attribute: &'static str,
    min: u16,
    max: u16,
    unit: Option<&'static str>,
    description: &'static str,
}

const PIR_SETTINGS: [PirSetting; 3] = [
    PirSetting {
        config: "otu_delay",
        name: "occupancy_timeout",
        attribute: "pirOToUDelay",
        min: 0,
        max: 65534,
        unit: Some("s"),
        description: "Time in seconds before occupancy is cleared after the last detected movement.",
    },
    PirSetting {
        config: "uto_delay",
        name: "pir_uto_delay",
        attribute: "pirUToODelay",
        min: 0,
        max: 65534,
        unit: None,
        description: "",
    },
    PirSetting {
        config: "uto_threshold",
        name: "pir_uto_threshold",
        attribute: "pirUToOThreshold",
        min: 1,
        max: 254,
        unit: None,
        description: "",
    },
];

/// `m.occupancy({pirConfig})`: a config numeric per setting (`settingsTemplate`).
fn pir_settings(
    pir_config: &[String],
    endpoint_names: Option<&Vec<String>>,
) -> Vec<(Extend, &'static str)> {
    PIR_SETTINGS
        .iter()
        .filter(|s| pir_config.iter().any(|c| c == s.config))
        .map(|s| {
            let ext = super::numeric(
                super::AttributeArgs {
                    name: s.name.into(),
                    cluster: CLUSTER.into(),
                    attribute: s.attribute.into(),
                    data_type: None,
                    description: s.description.into(),
                    access: access::ALL,
                    reporting: None,
                    entity_category: Some("config".into()),
                    label: None,
                    manufacturer_code: None,
                    disable_default_response: false,
                    endpoint_names: endpoint_names.cloned(),
                    homeassistant: None,
                },
                super::NumericArgs {
                    unit: s.unit.map(Into::into),
                    value_min: Some(s.min.into()),
                    value_max: Some(s.max.into()),
                    ..Default::default()
                },
            );
            (ext, s.attribute)
        })
        .collect()
}

const CLUSTER: &str = "msOccupancySensing";

/// `m.occupancy({reporting, reportingConfig, pirConfig, endpointNames})` (`ultrasonicConfig` /
/// `contactConfig` are not ported).
pub fn occupancy(
    reporting: OccupancyReporting,
    pir_config: &[String],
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
            let Some(occupancy) = msg.data.get_u64("occupancy") else {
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
    let mut ext = Extend {
        exposes,
        from_zigbee,
        to_zigbee,
        responders,
        ..Default::default()
    };
    let endpoints = || match &endpoint_names {
        Some(names) => EndpointSelector::Names(names.clone()),
        None => EndpointSelector::InputCluster(CLUSTER.into()),
    };
    let mut reads = vec![];
    for (settings, attribute) in pir_settings(pir_config, endpoint_names.as_ref()) {
        ext.exposes.extend(settings.exposes);
        ext.from_zigbee.extend(settings.from_zigbee);
        ext.to_zigbee.extend(settings.to_zigbee);
        reads.push(attribute);
    }
    // setupConfigureForReading
    if !reads.is_empty() {
        ext.configure.push(Action::ForEachEndpoint {
            endpoints: endpoints(),
            actions: vec![read(CLUSTER, &reads)],
        });
    }
    // setupConfigureForReporting: reporting + read, or only the read (access STATE_GET)
    let actions = match reporting {
        OccupancyReporting::Off => vec![],
        OccupancyReporting::Report(cfg) => setup_reporting(CLUSTER, "occupancy", cfg, true),
        OccupancyReporting::ReadOnly => {
            vec![Action::Optional(Box::new(read(CLUSTER, &["occupancy"])))]
        }
    };
    if !actions.is_empty() {
        ext.configure.push(Action::ForEachEndpoint {
            endpoints: endpoints(),
            actions,
        });
    }
    ext
}
