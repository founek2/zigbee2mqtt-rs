//! `m.electricityMeter()` (herdsman `genericMeter` with `type: "electricity"`, AC, single phase)

use serde_json::json;

use super::commands::bind_action;
use crate::devices::converters::{fz_electrical_measurement, fz_metering, read, tz_read};
use crate::devices::exposes::{Expose, access, presets};
use crate::devices::{Action, Extend, ToZigbee, ZclAction, number_json};

/// `cluster`: where the measurements come from.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MeterCluster {
    /// haElectricalMeasurement for power / voltage / current, seMetering for energy
    #[default]
    Both,
    /// haElectricalMeasurement only: no energy, seMetering untouched
    Electrical,
    /// seMetering only: power (`instantaneousDemand`) and energy
    Metering,
}

impl std::str::FromStr for MeterCluster {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "both" => Ok(Self::Both),
            "electrical" => Ok(Self::Electrical),
            "metering" => Ok(Self::Metering),
            _ => Err(format!("unknown electricity meter cluster '{s}'")),
        }
    }
}

/// Reporting settings given for a property (`power: {min: 5, max: "1_HOUR", change: 1}`). A
/// forced change is used as it is, not scaled by divisor / multiplier.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ForcedReporting {
    pub min: Option<u16>,
    pub max: Option<u16>,
    pub change: Option<f64>,
}

/// `m.electricityMeter(args)` arguments.
#[derive(Clone, Default)]
pub struct MeterArgs {
    pub cluster: MeterCluster,
    pub produced_energy: bool,
    pub ac_frequency: bool,
    pub configure_reporting: bool,
    /// Exposes per endpoint (`endpointNames`); converters and configure cover every endpoint.
    pub endpoint_names: Option<Vec<String>>,
    /// Reporting settings by property (`{power: {min, max, change}}`).
    pub forced: Vec<(String, ForcedReporting)>,
    /// Fixed `(property, divisor, multiplier)` (`{current: {divisor: 1000, multiplier: 1}}`):
    /// saved instead of read from the device.
    pub scales: Vec<(String, f64, f64)>,
    /// `power: {cluster: "metering"}` with cluster `both`: power from seMetering
    pub power_from_metering: bool,
    /// `fzElectricalMeasurement`: replaces `fz.electrical_measurement` (its converters and
    /// responders are used).
    pub electrical_measurement: Option<Extend>,
    /// Properties set to `false` (`power`, `voltage`, `current`, `energy`): no expose, no reporting
    pub disabled: Vec<String>,
}

impl MeterArgs {
    fn on(&self, property: &str) -> bool {
        !self.disabled.iter().any(|d| d == property)
    }

    /// Power from seMetering (`instantaneousDemand`) instead of haElectricalMeasurement.
    fn metering_power(&self) -> bool {
        self.cluster == MeterCluster::Metering
            || (self.cluster == MeterCluster::Both && self.power_from_metering)
    }
}

/// herdsman `m.electricityMeter()`: power / voltage / current (+ AC frequency) from
/// haElectricalMeasurement, energy (+ produced energy) from seMetering, or one of them by
/// `cluster`. Configure reads each divisor / multiplier and scales the reportable change by it.
pub fn electricity_meter(args: MeterArgs) -> Extend {
    let (mut from_zigbee, responders) = match (&args.electrical_measurement, args.cluster) {
        (_, MeterCluster::Metering) => (vec![], vec![]),
        (Some(e), _) => (e.from_zigbee.clone(), e.responders.clone()),
        (None, _) => (vec![fz_electrical_measurement()], vec![]),
    };
    if args.cluster != MeterCluster::Electrical {
        from_zigbee.push(fz_metering());
    }
    Extend {
        exposes: exposes(&args),
        from_zigbee,
        to_zigbee: to_zigbee(&args),
        configure: if args.configure_reporting {
            configure(&args)
        } else {
            vec![]
        },
        responders,
        ..Default::default()
    }
}

/// In herdsman's order for the cluster.
fn exposes(args: &MeterArgs) -> Vec<Expose> {
    let diagnostic = json!({"entityCategory": "diagnostic"});
    let power = || presets::power().with_access(access::STATE_GET);
    let voltage = || {
        presets::voltage()
            .with_access(access::STATE_GET)
            .with_homeassistant(diagnostic.clone())
    };
    let ac_frequency = || {
        presets::ac_frequency()
            .with_access(access::STATE_GET)
            .with_homeassistant(diagnostic.clone())
    };
    let current = || presets::current().with_access(access::STATE_GET);
    let energy = || presets::energy().with_access(access::STATE_GET);
    let produced = || presets::produced_energy().with_access(access::STATE_GET);
    let mut exposes = vec![];
    let mut add = |enabled: bool, e: &dyn Fn() -> Expose| {
        if enabled {
            exposes.push(e());
        }
    };
    match args.cluster {
        MeterCluster::Both => {
            add(args.on("power"), &power);
            add(args.on("voltage"), &voltage);
            add(args.ac_frequency, &ac_frequency);
            add(args.on("current"), &current);
            add(args.on("energy"), &energy);
            add(args.produced_energy, &produced);
        }
        MeterCluster::Metering => {
            add(args.on("power"), &power);
            add(args.on("energy"), &energy);
            add(args.produced_energy, &produced);
        }
        MeterCluster::Electrical => {
            add(args.on("power"), &power);
            add(args.on("voltage"), &voltage);
            add(args.on("current"), &current);
            add(args.ac_frequency, &ac_frequency);
        }
    }
    match &args.endpoint_names {
        Some(names) => exposes
            .into_iter()
            .flat_map(|e| names.iter().map(move |n| e.clone().with_endpoint(n)))
            .collect(),
        None => exposes,
    }
}

fn to_zigbee(args: &MeterArgs) -> Vec<ToZigbee> {
    // tz.metering_power / tz.electrical_measurement_power
    let power = if args.metering_power() {
        tz_read("power", "seMetering", &["instantaneousDemand"])
    } else {
        tz_read("power", "haElectricalMeasurement", &["activePower"])
    };
    let voltage = || tz_read("voltage", "haElectricalMeasurement", &["rmsVoltage"]);
    let current = || tz_read("current", "haElectricalMeasurement", &["rmsCurrent"]);
    let energy = || tz_read("energy", "seMetering", &["currentSummDelivered"]);
    let produced = || tz_read("produced_energy", "seMetering", &["currentSummReceived"]);
    let frequency = || tz_read("ac_frequency", "haElectricalMeasurement", &["acFrequency"]);
    let power_factor = || tz_read("power_factor", "haElectricalMeasurement", &["powerFactor"]);
    match args.cluster {
        MeterCluster::Both => vec![
            power,
            voltage(),
            current(),
            energy(),
            produced(),
            frequency(),
            power_factor(),
        ],
        MeterCluster::Metering => vec![power, energy(), produced()],
        MeterCluster::Electrical => vec![power, voltage(), current(), frequency(), power_factor()],
    }
}

/// `(property, attribute, divisor, multiplier, change)` in herdsman's `configureLookup` order.
type Reported = (&'static str, &'static str, &'static str, &'static str, f64);

fn reported(args: &MeterArgs) -> Vec<(&'static str, Vec<Reported>)> {
    let mut electrical: Vec<Reported> = vec![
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
    let mut metering: Vec<Reported> = vec![
        (
            "power",
            "instantaneousDemand",
            "divisor",
            "multiplier",
            0.005,
        ),
        (
            "energy",
            "currentSummDelivered",
            "divisor",
            "multiplier",
            0.1,
        ),
    ];
    if args.produced_energy {
        metering.push((
            "produced_energy",
            "currentSummReceived",
            "divisor",
            "multiplier",
            0.1,
        ));
    }
    // power is reported from one cluster only
    if args.metering_power() {
        electrical.retain(|p| p.0 != "power");
    } else {
        metering.retain(|p| p.0 != "power");
    }
    electrical.retain(|p| args.on(p.0));
    metering.retain(|p| args.on(p.0));
    match args.cluster {
        MeterCluster::Both => vec![
            ("haElectricalMeasurement", electrical),
            ("seMetering", metering),
        ],
        MeterCluster::Electrical => vec![("haElectricalMeasurement", electrical)],
        MeterCluster::Metering => vec![("seMetering", metering)],
    }
}

/// On every endpoint with the cluster (`getEndpointsWithCluster(device, cluster, "input")`).
fn configure(args: &MeterArgs) -> Vec<Action> {
    let mut configure = vec![];
    for (cluster, props) in reported(args) {
        let mut actions = vec![];
        for (property, _, divisor, multiplier, _) in &props {
            // a forced divisor / multiplier is saved instead of read
            let fixed = args.scales.iter().find(|(p, ..)| p == property);
            actions.push(match fixed {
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
                .forced
                .iter()
                .find(|(p, _)| p == property)
                .map(|(_, f)| *f)
                .unwrap_or_default();
            let report = ZclAction::ConfigureReporting {
                endpoint: None,
                cluster: cluster.into(),
                attribute: (*attribute).into(),
                min: forced.min.unwrap_or(10),
                max: forced.max.unwrap_or(65000),
                change: number_json(forced.change.unwrap_or(*change)),
            };
            actions.push(match forced.change {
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
    configure
}
