//! `genericMeter`'s `configureLookup` and its configure: read (or save) each divisor /
//! multiplier, bind, then report every property with its change scaled by them.

use super::{MeasurementType, MeterArgs, MeterCluster, MeterType};
use crate::converters::read;
use crate::extends::commands::bind_action;
use crate::utils::{assert_number, not_a_number};
use crate::{
    Action, EndpointSelector, Payload, ReadThen, ReportingItem, SetResult, ZclAction, number_json,
};

/// One `configureLookup` entry.
struct Reported {
    property: &'static str,
    /// The argument whose settings (`forced`, `false`) apply: `power` for `power_phase_b`.
    arg: &'static str,
    attribute: &'static str,
    /// `(divisor, multiplier)` attributes; `power_factor` has none.
    scale: Option<(&'static str, &'static str)>,
    change: f64,
}

const fn entry(
    property: &'static str,
    arg: &'static str,
    attribute: &'static str,
    scale: Option<(&'static str, &'static str)>,
    change: f64,
) -> Reported {
    Reported {
        property,
        arg,
        attribute,
        scale,
        change,
    }
}

const AC_POWER: Option<(&str, &str)> = Some(("acPowerDivisor", "acPowerMultiplier"));
const AC_CURRENT: Option<(&str, &str)> = Some(("acCurrentDivisor", "acCurrentMultiplier"));
const AC_VOLTAGE: Option<(&str, &str)> = Some(("acVoltageDivisor", "acVoltageMultiplier"));
const METERING: Option<(&str, &str)> = Some(("divisor", "multiplier"));

/// haElectricalMeasurement in herdsman's order.
const ELECTRICAL: &[Reported] = &[
    entry("power", "power", "activePower", AC_POWER, 5.0),
    entry("power_phase_b", "power", "activePowerPhB", AC_POWER, 5.0),
    entry("power_phase_c", "power", "activePowerPhC", AC_POWER, 5.0),
    entry("current", "current", "rmsCurrent", AC_CURRENT, 0.05),
    entry(
        "ac_frequency",
        "ac_frequency",
        "acFrequency",
        Some(("acFrequencyDivisor", "acFrequencyMultiplier")),
        1.0,
    ),
    entry(
        "current_phase_b",
        "current",
        "rmsCurrentPhB",
        AC_CURRENT,
        0.05,
    ),
    entry(
        "current_phase_c",
        "current",
        "rmsCurrentPhC",
        AC_CURRENT,
        0.05,
    ),
    entry("power_factor", "power_factor", "powerFactor", None, 10.0),
    entry(
        "apparent_power",
        "apparent_power",
        "apparentPower",
        AC_POWER,
        5.0,
    ),
    entry("voltage", "voltage", "rmsVoltage", AC_VOLTAGE, 5.0),
    entry(
        "voltage_phase_b",
        "voltage",
        "rmsVoltagePhB",
        AC_VOLTAGE,
        5.0,
    ),
    entry(
        "voltage_phase_c",
        "voltage",
        "rmsVoltagePhC",
        AC_VOLTAGE,
        5.0,
    ),
    entry(
        "dc_power",
        "power",
        "dcPower",
        Some(("dcPowerDivisor", "dcPowerMultiplier")),
        0.1,
    ),
    entry(
        "dc_voltage",
        "voltage",
        "dcVoltage",
        Some(("dcVoltageDivisor", "dcVoltageMultiplier")),
        0.1,
    ),
    entry(
        "dc_current",
        "current",
        "dcCurrent",
        Some(("dcCurrentDivisor", "dcCurrentMultiplier")),
        0.1,
    ),
];

/// seMetering in herdsman's order (electricity changes; gas power is 0.01, see `change`).
const SE_METERING: &[Reported] = &[
    entry("power", "power", "instantaneousDemand", METERING, 0.005),
    entry("energy", "energy", "currentSummDelivered", METERING, 0.1),
    entry(
        "produced_energy",
        "produced_energy",
        "currentSummReceived",
        METERING,
        0.1,
    ),
    entry(
        "energy_tier_1",
        "tariffs",
        "currentTier1SummDelivered",
        METERING,
        0.1,
    ),
    entry(
        "energy_tier_2",
        "tariffs",
        "currentTier2SummDelivered",
        METERING,
        0.1,
    ),
    entry(
        "produced_energy_tier_1",
        "tariffs",
        "currentTier1SummReceived",
        METERING,
        0.1,
    ),
    entry(
        "produced_energy_tier_2",
        "tariffs",
        "currentTier2SummReceived",
        METERING,
        0.1,
    ),
    entry("status", "status", "status", None, 1.0),
    entry(
        "extended_status",
        "extended_status",
        "extendedStatus",
        None,
        1.0,
    ),
];

impl MeterArgs {
    /// Whether `configureLookup` keeps the entry (herdsman's `delete`s).
    fn keeps(&self, cluster: &str, r: &Reported) -> bool {
        let phase = r.property.contains("_phase_");
        let dc = r.property.starts_with("dc_");
        let ac_only = !dc
            && matches!(
                r.property,
                "power"
                    | "voltage"
                    | "current"
                    | "power_factor"
                    | "ac_frequency"
                    | "apparent_power"
            );
        let kept_by_type = match self.measurement_type {
            MeasurementType::Ac => !dc,
            MeasurementType::Dc => cluster != "haElectricalMeasurement" || !(ac_only || phase),
            MeasurementType::Both => true,
        };
        let enabled = match r.arg {
            "ac_frequency" => self.ac_frequency,
            "produced_energy" => self.produced_energy,
            "power_factor" => self.power_factor,
            "apparent_power" => self.apparent_power,
            "tariffs" => self.tariffs,
            "status" => self.status,
            "extended_status" => self.extended_status,
            arg => self.on(arg),
        };
        // power is reported from one cluster only (cluster both)
        let power_elsewhere = r.property == "power"
            && self.cluster == MeterCluster::Both
            && (cluster == "seMetering") != self.metering_power();
        enabled && kept_by_type && (!phase || self.three_phase) && !power_elsewhere
    }

    /// herdsman's `changeLookup[type]`: gas power reports every 0.01.
    fn change(&self, r: &Reported) -> f64 {
        if self.kind == MeterType::Gas && r.attribute == "instantaneousDemand" {
            0.01
        } else {
            r.change
        }
    }

    fn reported(&self) -> Vec<(&'static str, Vec<&'static Reported>)> {
        let keep = |cluster: &'static str, table: &'static [Reported]| {
            (
                cluster,
                table.iter().filter(|r| self.keeps(cluster, r)).collect(),
            )
        };
        match self.cluster {
            MeterCluster::Both => vec![
                keep("haElectricalMeasurement", ELECTRICAL),
                keep("seMetering", SE_METERING),
            ],
            MeterCluster::Electrical => vec![keep("haElectricalMeasurement", ELECTRICAL)],
            MeterCluster::Metering => vec![keep("seMetering", SE_METERING)],
        }
    }
}

/// herdsman's `await endpoint.read(cluster, [divisor, multiplier])`, then
/// `assertNumber(endpoint.getClusterAttributeValue(cluster, divisor), divisor)` and the same for
/// the multiplier: a device that doesn't answer them fails the configure there, even when the
/// args force the reportable change. The values read, else those cached before on the endpoint
/// read.
fn checked_scale_read(cluster: &str, divisor: &str, multiplier: &str) -> Action {
    let (cluster_name, names) = (
        cluster.to_owned(),
        [divisor.to_owned(), multiplier.to_owned()],
    );
    let read = ZclAction::read(cluster, [divisor, multiplier]);
    ReadThen::with_cx(Some(read), move |cx| {
        for name in &names {
            let cached = || {
                (cx.meta.device.endpoints.values())
                    .filter(|e| cx.endpoint.is_none_or(|ep| e.ep_id == ep))
                    .find_map(|e| e.cached_attribute(&cluster_name, name))
            };
            match cx.values.get(name).or_else(cached) {
                Some(value) => {
                    assert_number(value, Some(name))?;
                }
                None => return Err(not_a_number("undefined", "undefined", Some(name))),
            }
        }
        Ok(SetResult::default())
    })
    .into()
}

/// On every endpoint with the cluster (`getEndpointsWithCluster(device, cluster, "input")`).
pub(super) fn configure(args: &MeterArgs) -> Vec<Action> {
    let mut configure = vec![];
    for (cluster, props) in args.reported() {
        if props.is_empty() {
            continue;
        }
        let mut actions = vec![];
        for (r, (divisor, multiplier)) in props.iter().filter_map(|r| Some((r, r.scale?))) {
            // a forced divisor / multiplier is saved instead of read
            let fixed = args.scales.iter().find(|(p, ..)| p == r.arg);
            actions.push(match fixed {
                Some((_, d, m)) => Action::Zcl(ZclAction::SaveAttributes {
                    endpoint: None,
                    cluster: cluster.into(),
                    data: Payload::from_iter([
                        (divisor.to_string(), number_json(*d)),
                        (multiplier.to_string(), number_json(*m)),
                    ]),
                }),
                None => checked_scale_read(cluster, divisor, multiplier),
            });
        }
        actions.push(bind_action(cluster));
        for r in &props {
            let forced = args
                .forced
                .iter()
                .find(|(p, _)| p == r.arg)
                .map(|(_, f)| *f)
                .unwrap_or_default();
            let report = ZclAction::configure_reporting(
                cluster,
                ReportingItem::new(
                    r.attribute,
                    forced.min.unwrap_or(10),
                    forced.max.unwrap_or(65000),
                    number_json(forced.change.unwrap_or(args.change(r))),
                ),
            );
            actions.push(match (forced.change, r.scale) {
                (None, Some((divisor, multiplier))) => Action::ScaledReporting {
                    divisor: divisor.into(),
                    multiplier: multiplier.into(),
                    action: Box::new(report),
                },
                _ => Action::Zcl(report),
            });
        }
        let attributes: Vec<&str> = props.iter().map(|r| r.attribute).collect();
        for chunk in attributes.chunks(4) {
            actions.push(Action::Optional(Box::new(read(cluster, chunk))));
        }
        configure.push(Action::ForEachEndpoint {
            endpoints: EndpointSelector::InputCluster(cluster.into()),
            actions,
        });
    }
    configure
}
