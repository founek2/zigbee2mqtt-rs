//! `m.electricityMeter()` and `m.gasMeter()` (herdsman `genericMeter`)

mod configure;

use serde_json::json;

use crate::converters::determine_endpoint;
use crate::converters::{
    fz_electrical_measurement, fz_gas_metering, fz_metering, tz_currentsummdelivered,
    tz_electrical_measurement_power, tz_metering_power, tz_read, tz_read_determined, write,
};
use crate::exposes::{Expose, access, presets};
use crate::utils::assert_number;
use crate::{Extend, ToZigbee};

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

/// `type`: what the meter measures.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MeterType {
    #[default]
    Electricity,
    /// `m.gasMeter()`: flow rate and volume from seMetering
    Gas,
}

/// `electricalMeasurementType`: which haElectricalMeasurement attributes are reported.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MeasurementType {
    #[default]
    Ac,
    Dc,
    Both,
}

impl std::str::FromStr for MeasurementType {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "ac" => Ok(Self::Ac),
            "dc" => Ok(Self::Dc),
            "both" => Ok(Self::Both),
            _ => Err(format!("unknown electrical measurement type '{s}'")),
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
    pub kind: MeterType,
    pub cluster: MeterCluster,
    pub measurement_type: MeasurementType,
    pub produced_energy: bool,
    pub ac_frequency: bool,
    pub power_factor: bool,
    pub apparent_power: bool,
    /// `threePhase`: power / voltage / current of phases B and C too
    pub three_phase: bool,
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
    /// `fzMetering`: replaces `fz.metering` (its converters and responders are used).
    pub metering: Option<Extend>,
    /// Properties set to `false` (`power`, `voltage`, `current`, `energy`): no expose, no reporting
    pub disabled: Vec<String>,
    /// `tariffs`: energy of tariffs 1 and 2 (consumed and produced)
    pub tariffs: bool,
    /// `status` / `extendedStatus`: report seMetering's status attributes
    pub status: bool,
    pub extended_status: bool,
}

impl MeterArgs {
    fn on(&self, property: &str) -> bool {
        !self.disabled.iter().any(|d| d == property)
    }

    /// herdsman's gas branch: `cluster: "metering"` and `type: "gas"`.
    fn gas(&self) -> bool {
        self.kind == MeterType::Gas && self.cluster == MeterCluster::Metering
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
/// With `kind: Gas` it is `m.gasMeter()`.
pub fn electricity_meter(args: MeterArgs) -> Extend {
    let mut from_zigbee = vec![];
    let mut responders = vec![];
    let mut custom = |ext: &Option<Extend>, default: fn() -> crate::FromZigbee| match ext {
        Some(e) => {
            from_zigbee.extend(e.from_zigbee.iter().cloned());
            responders.extend(e.responders.iter().cloned());
        }
        None => from_zigbee.push(default()),
    };
    if args.cluster != MeterCluster::Metering {
        custom(&args.electrical_measurement, fz_electrical_measurement);
    }
    if args.cluster != MeterCluster::Electrical {
        custom(
            &args.metering,
            if args.gas() {
                fz_gas_metering
            } else {
                fz_metering
            },
        );
    }
    Extend {
        exposes: exposes(&args),
        from_zigbee,
        to_zigbee: to_zigbee(&args),
        configure: if args.configure_reporting {
            configure::configure(&args)
        } else {
            vec![]
        },
        responders,
        ..Default::default()
    }
}

/// In herdsman's order for the cluster, then phases B and C.
fn exposes(args: &MeterArgs) -> Vec<Expose> {
    let get = |e: Expose| e.with_access(access::STATE_GET);
    let diagnostic = |e: Expose| get(e).with_homeassistant(json!({"entityCategory": "diagnostic"}));
    let plain = |e: Expose| e;
    let mut exposes = vec![];
    let mut add = |enabled: bool, e: Expose, wrap: &dyn Fn(Expose) -> Expose| {
        if enabled {
            exposes.push(wrap(e));
        }
    };
    let (power, voltage, current) = (args.on("power"), args.on("voltage"), args.on("current"));
    let energy = args.on("energy");
    match args.cluster {
        MeterCluster::Both => {
            add(power, presets::power(), &get);
            add(voltage, presets::voltage(), &diagnostic);
            add(args.ac_frequency, presets::ac_frequency(), &diagnostic);
            add(args.power_factor, presets::power_factor(), &get);
            add(args.apparent_power, presets::power_apparent(), &plain);
            add(current, presets::current(), &get);
            add(energy, presets::energy(), &get);
            add(args.produced_energy, presets::produced_energy(), &get);
            for e in tariff_exposes() {
                add(args.tariffs, e, &plain);
            }
        }
        MeterCluster::Metering if args.gas() => {
            let numeric = |name: &str, unit: &str, description: &str| {
                Expose::numeric(name, access::STATE_GET)
                    .with_unit(unit)
                    .with_description(description)
            };
            let flow = numeric("volume_flow_rate", "m³/h", "Instantaneous gas flow in m³/h");
            add(power, flow, &plain);
            add(
                energy,
                numeric("gas", "m³", "Total gas consumption in m³"),
                &plain,
            );
        }
        MeterCluster::Metering => {
            add(power, presets::power(), &get);
            add(energy, presets::energy(), &get);
            add(args.produced_energy, presets::produced_energy(), &get);
            for e in tariff_exposes() {
                add(args.tariffs, e, &plain);
            }
        }
        MeterCluster::Electrical => {
            add(power, presets::power(), &get);
            add(voltage, presets::voltage(), &diagnostic);
            add(current, presets::current(), &get);
            add(args.ac_frequency, presets::ac_frequency(), &diagnostic);
            add(args.power_factor, presets::power_factor(), &get);
            add(args.apparent_power, presets::power_apparent(), &plain);
        }
    }
    if args.three_phase {
        add(power, presets::power_phase_b(), &get);
        add(power, presets::power_phase_c(), &get);
        add(voltage, presets::voltage_phase_b(), &diagnostic);
        add(voltage, presets::voltage_phase_c(), &diagnostic);
        add(current, presets::current_phase_b(), &get);
        add(current, presets::current_phase_c(), &get);
    }
    match &args.endpoint_names {
        Some(names) => exposes
            .into_iter()
            .flat_map(|e| names.iter().map(move |n| e.clone().with_endpoint(n)))
            .collect(),
        None => exposes,
    }
}

/// `tariffs: true`: energy consumed and produced in tariffs 1 and 2.
fn tariff_exposes() -> Vec<Expose> {
    [
        (
            "energy_tier_1",
            "Energy consumed in tariff 1 (peak/high) - OBIS 1.8.1",
        ),
        (
            "energy_tier_2",
            "Energy consumed in tariff 2 (off-peak/low) - OBIS 1.8.2",
        ),
        (
            "produced_energy_tier_1",
            "Energy produced in tariff 1 (peak/high) - OBIS 2.8.1",
        ),
        (
            "produced_energy_tier_2",
            "Energy produced in tariff 2 (off-peak/low) - OBIS 2.8.2",
        ),
    ]
    .map(|(name, description)| {
        Expose::numeric(name, access::STATE_GET)
            .with_unit("kWh")
            .with_description(description)
    })
    .into()
}

/// The gas meter's `gas` key: reads `currentSummDelivered`, sets it in hundredths of m³ (and
/// publishes the value as `energy`, as herdsman does).
fn tz_gas() -> ToZigbee {
    ToZigbee::new(["gas"])
        .on_set(|_, value, _| {
            let v = assert_number(value, None)?;
            Ok(crate::SetResult {
                actions: vec![write(
                    "seMetering",
                    "currentSummDelivered",
                    crate::number_json((v * 100.0).round()),
                )],
                state: crate::Payload::from_iter([("energy".to_string(), value.clone())]),
            })
        })
        .on_get(|_, set| {
            let read = crate::ZclAction::read("seMetering", ["currentSummDelivered"]);
            Ok(vec![crate::Action::Zcl(
                read.endpoint(determine_endpoint(set, 0x0702)),
            )])
        })
}

fn to_zigbee(args: &MeterArgs) -> Vec<ToZigbee> {
    if args.gas() {
        return vec![
            tz_gas(),
            tz_metering_power(),
            tz_read("status", "seMetering", &["status"]),
            tz_read("extended_status", "seMetering", &["extendedStatus"]),
        ];
    }
    // herdsman's getters (tz.acvoltage, tz.currentsummdelivered, ...) read from
    // `determineEndpoint(entity, meta, cluster)`
    let electrical = |key: &str, attributes: &'static [&'static str]| {
        tz_read_determined(key, ("haElectricalMeasurement", 0x0b04), attributes)
    };
    let power = if args.metering_power() {
        tz_metering_power()
    } else {
        tz_electrical_measurement_power()
    };
    let energy = tz_currentsummdelivered;
    let produced = || {
        tz_read_determined(
            "produced_energy",
            ("seMetering", 0x0702),
            &["currentSummReceived"],
        )
    };
    let mut to_zigbee = match args.cluster {
        MeterCluster::Both => vec![
            power,
            electrical("voltage", &["rmsVoltage"]),
            electrical("current", &["rmsCurrent"]),
            energy(),
            produced(),
            electrical("ac_frequency", &["acFrequency"]),
            electrical("power_factor", &["powerFactor"]),
        ],
        MeterCluster::Metering => vec![power, energy(), produced()],
        MeterCluster::Electrical if args.measurement_type == MeasurementType::Dc => vec![
            electrical("voltage", &["dcVoltage"]),
            electrical("current", &["dcCurrent"]),
            electrical("power", &["dcPower"]),
        ],
        MeterCluster::Electrical => vec![
            power,
            electrical("voltage", &["rmsVoltage"]),
            electrical("current", &["rmsCurrent"]),
            electrical("ac_frequency", &["acFrequency"]),
            electrical("power_factor", &["powerFactor"]),
        ],
    };
    if args.three_phase {
        type Phases = [(&'static str, &'static [&'static str]); 2];
        let phases: [(&str, Phases); 3] = [
            (
                "power",
                [
                    ("power_phase_b", &["activePowerPhB"]),
                    ("power_phase_c", &["activePowerPhC"]),
                ],
            ),
            (
                "voltage",
                [
                    ("voltage_phase_b", &["rmsVoltagePhB"]),
                    ("voltage_phase_c", &["rmsVoltagePhC"]),
                ],
            ),
            (
                "current",
                [
                    ("current_phase_b", &["rmsCurrentPhB"]),
                    ("current_phase_c", &["rmsCurrentPhC"]),
                ],
            ),
        ];
        for (arg, keys) in phases {
            if args.on(arg) {
                to_zigbee.extend(keys.map(|(key, attributes)| electrical(key, attributes)));
            }
        }
    }
    to_zigbee
}
