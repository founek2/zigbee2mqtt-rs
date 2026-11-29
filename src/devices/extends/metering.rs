//! `m.electricityMeter()`

use std::sync::Arc;

use serde_json::json;

use super::commands::bind_action;
use crate::devices::converters::{fz_electrical_measurement, fz_metering, read};
use crate::devices::exposes::{access, presets};
use crate::devices::{Action, Extend, GetImpl, ToZigbee, ZclAction, number_json};

/// `m.electricityMeter(args)` arguments (cluster `both`, AC, single phase).
#[derive(Clone, Default)]
pub struct MeterArgs {
    pub produced_energy: bool,
    pub ac_frequency: bool,
    pub configure_reporting: bool,
    /// Exposes per endpoint (`endpointNames`); converters and configure cover every endpoint.
    pub endpoint_names: Option<Vec<String>>,
    /// Forced reportable changes (`{power: {change: 6}}`, ...) by property: used as they are,
    /// not scaled by divisor / multiplier.
    pub changes: Vec<(String, f64)>,
    /// Fixed `(property, divisor, multiplier)` (`{current: {divisor: 1000, multiplier: 1}}`):
    /// saved instead of read from the device.
    pub scales: Vec<(String, f64, f64)>,
    /// `fzElectricalMeasurement`: replaces `fz.electrical_measurement` (its converters and
    /// responders are used).
    pub electrical_measurement: Option<Extend>,
    /// `cluster: "electrical"`: haElectricalMeasurement only (no energy, seMetering untouched)
    pub electrical_only: bool,
    /// Properties set to `false` (`power`, `voltage`, `current`, `energy`): no expose, no reporting
    pub disabled: Vec<String>,
}

/// herdsman `m.electricityMeter()` (`genericMeter` with `cluster: "both"`): power / voltage /
/// current (+ AC frequency) from haElectricalMeasurement, energy (+ produced energy) from
/// seMetering. Configure reads each divisor / multiplier and scales the reportable change by it.
pub fn electricity_meter(args: MeterArgs) -> Extend {
    let diagnostic = json!({"entityCategory": "diagnostic"});
    let on = |p: &str| !args.disabled.iter().any(|d| d == p);
    let mut exposes = vec![];
    if on("power") {
        exposes.push(presets::power().with_access(access::STATE_GET));
    }
    if on("voltage") {
        exposes.push(
            presets::voltage()
                .with_access(access::STATE_GET)
                .with_homeassistant(diagnostic.clone()),
        );
    }
    if args.ac_frequency {
        exposes.push(
            presets::ac_frequency()
                .with_access(access::STATE_GET)
                .with_homeassistant(diagnostic),
        );
    }
    if on("current") {
        exposes.push(presets::current().with_access(access::STATE_GET));
    }
    if on("energy") && !args.electrical_only {
        exposes.push(presets::energy().with_access(access::STATE_GET));
    }
    if args.produced_energy {
        exposes.push(presets::produced_energy().with_access(access::STATE_GET));
    }
    if let Some(names) = &args.endpoint_names {
        exposes = exposes
            .into_iter()
            .flat_map(|e| names.iter().map(move |n| e.clone().with_endpoint(n)))
            .collect();
    }
    let getter = |key: &str, cluster: &'static str, attribute: &'static str| ToZigbee {
        endpoints: None,
        keys: vec![key.into()],
        options: vec![],
        set: None,
        get: Some(GetImpl::Native(Arc::new(move |_, _| {
            Ok(vec![read(cluster, &[attribute])])
        }))),
    };
    let mut to_zigbee = vec![
        getter("power", "haElectricalMeasurement", "activePower"),
        getter("voltage", "haElectricalMeasurement", "rmsVoltage"),
        getter("current", "haElectricalMeasurement", "rmsCurrent"),
        getter("energy", "seMetering", "currentSummDelivered"),
        getter("produced_energy", "seMetering", "currentSummReceived"),
        getter("ac_frequency", "haElectricalMeasurement", "acFrequency"),
        getter("power_factor", "haElectricalMeasurement", "powerFactor"),
    ];
    if args.electrical_only {
        to_zigbee.retain(|t| !["energy", "produced_energy"].contains(&t.keys[0].as_str()));
    }
    let mut configure = vec![];
    if args.configure_reporting {
        // (property, attribute, divisor, multiplier, change) in herdsman's configureLookup order
        let mut electrical = vec![
            (
                "power",
                "activePower",
                "acPowerDivisor",
                "acPowerMultiplier",
                5.0,
            ),
            (
                "current",
                "rmsCurrent",
                "acCurrentDivisor",
                "acCurrentMultiplier",
                0.05,
            ),
        ];
        if args.ac_frequency {
            electrical.push((
                "ac_frequency",
                "acFrequency",
                "acFrequencyDivisor",
                "acFrequencyMultiplier",
                1.0,
            ));
        }
        electrical.push((
            "voltage",
            "rmsVoltage",
            "acVoltageDivisor",
            "acVoltageMultiplier",
            5.0,
        ));
        let mut metering = vec![(
            "energy",
            "currentSummDelivered",
            "divisor",
            "multiplier",
            0.1,
        )];
        if args.produced_energy {
            metering.push((
                "produced_energy",
                "currentSummReceived",
                "divisor",
                "multiplier",
                0.1,
            ));
        }
        electrical.retain(|p| on(p.0));
        metering.retain(|p| on(p.0));
        let clusters = if args.electrical_only {
            vec![("haElectricalMeasurement", electrical)]
        } else {
            vec![
                ("haElectricalMeasurement", electrical),
                ("seMetering", metering),
            ]
        };
        for (cluster, props) in clusters {
            // every endpoint with the cluster (`getEndpointsWithCluster(device, cluster, "input")`)
            let mut actions = vec![];
            for (property, _, divisor, multiplier, _) in &props {
                // a forced divisor / multiplier is saved instead of read
                let forced = args.scales.iter().find(|(p, ..)| p == property);
                actions.push(match forced {
                    Some((_, d, m)) => Action::Zcl(ZclAction::SaveAttributes {
                        endpoint: None,
                        cluster: cluster.into(),
                        data: crate::devices::Payload::from_iter([
                            ((*divisor).to_string(), number_json(*d)),
                            ((*multiplier).to_string(), number_json(*m)),
                        ]),
                    }),
                    None => read(cluster, &[divisor, multiplier]),
                });
            }
            actions.push(bind_action(cluster));
            for (property, attribute, divisor, multiplier, change) in &props {
                let forced = args
                    .changes
                    .iter()
                    .find(|(p, _)| p == property)
                    .map(|(_, c)| *c);
                let report = ZclAction::ConfigureReporting {
                    endpoint: None,
                    cluster: cluster.into(),
                    attribute: (*attribute).into(),
                    min: 10,
                    max: 65000,
                    change: number_json(forced.unwrap_or(*change)),
                };
                actions.push(match forced {
                    Some(_) => Action::Zcl(report),
                    None => Action::ScaledReporting {
                        divisor: (*divisor).into(),
                        multiplier: (*multiplier).into(),
                        action: Box::new(report),
                    },
                });
            }
            let attributes: Vec<&str> = props.iter().map(|p| p.1).collect();
            for chunk in attributes.chunks(4) {
                actions.push(Action::Optional(Box::new(read(cluster, chunk))));
            }
            configure.push(Action::ForEachEndpoint {
                endpoints: crate::devices::EndpointSelector::InputCluster(cluster.into()),
                actions,
            });
        }
    }
    let (mut from_zigbee, responders) = match args.electrical_measurement {
        Some(e) => (e.from_zigbee, e.responders),
        None => (vec![fz_electrical_measurement()], vec![]),
    };
    if !args.electrical_only {
        from_zigbee.push(fz_metering());
    }
    Extend {
        exposes,
        from_zigbee,
        to_zigbee,
        configure,
        responders,
        ..Default::default()
    }
}
