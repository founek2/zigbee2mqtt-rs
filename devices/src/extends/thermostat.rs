//! `m.thermostat()` and `m.customLocalTemperatureCalibrationRange()`: a climate expose of the
//! `hvacThermostat` attributes asked for, their converters and their reporting.

use crate::converters::thermostat as t;
use crate::exposes::climate::LOCAL_TEMPERATURE;
use crate::exposes::{Expose, access};
use crate::extends::ReportingConfig;
use crate::{ClusterSide, Extend, ToZigbee};
use protocol::zcl;

const CLUSTER: &str = "hvacThermostat";
/// `repConfigChange0` / `repConfigChange10`
const CHANGE_0: ReportingConfig = ReportingConfig {
    min: 0,
    max: 3600,
    change: Some(0.0),
};
const CHANGE_10: ReportingConfig = ReportingConfig {
    min: 0,
    max: 3600,
    change: Some(10.0),
};

/// The `toZigbee` / `fromZigbee` / `configure` options every part of `m.thermostat` takes.
#[derive(Clone, Debug, Default)]
pub struct ThermostatPart {
    pub from_zigbee_skip: bool,
    pub to_zigbee_skip: bool,
    pub configure_skip: bool,
    /// `configure.reporting`: unset (`None`) takes the part's default, `Some(None)` is `false`.
    pub reporting: Option<Option<ReportingConfig>>,
    /// `configure.access`
    pub access: Option<i64>,
}

/// `{min, max, step}` of a setpoint or the calibration.
#[derive(Clone, Copy, Debug)]
pub struct Range {
    pub min: f64,
    pub max: f64,
    pub step: f64,
}

/// The arguments of `m.thermostat()` this port supports.
#[derive(Clone, Debug, Default)]
pub struct ThermostatArgs {
    /// `localTemperature` with its `values.description`
    pub local_temperature: (ThermostatPart, Option<String>),
    /// `localTemperatureCalibration` (`values: true` is the ZCL range -2.5..2.5 step 0.1)
    pub local_temperature_calibration: Option<(ThermostatPart, Range)>,
    /// `setpoints`: attribute (`occupiedHeatingSetpoint`, ...) → range
    pub setpoints: (ThermostatPart, Vec<(String, Range)>),
    pub system_mode: Option<(ThermostatPart, Vec<String>)>,
    pub running_state: Option<(ThermostatPart, Vec<String>)>,
    pub running_mode: Option<(ThermostatPart, Vec<String>)>,
    /// `piHeatingDemand` with the expose access (`values`) and `dontMapPIHeatingDemand`
    pub pi_heating_demand: Option<(ThermostatPart, Option<i64>, bool)>,
    pub ctrl_seqe_of_oper: Option<(ThermostatPart, Vec<String>)>,
    /// `endpoint`: the climate expose's endpoint name; configure covers only that endpoint.
    pub endpoint: Option<String>,
}

impl ThermostatArgs {
    /// `endpointNames` of herdsman's `setupConfigureFor*`.
    fn endpoint_names(&self) -> Option<&[String]> {
        self.endpoint.as_ref().map(std::slice::from_ref)
    }
}

/// `m.customLocalTemperatureCalibrationRange({min, max})`: redefines the calibration attribute
/// (herdsman uses the range to validate writes; writes aren't validated here).
pub fn custom_local_temperature_calibration_range() -> Extend {
    Extend {
        custom_clusters: vec![crate::CustomCluster::new(
            0x0201,
            CLUSTER,
            &[(0x0010, "localTemperatureCalibration", zcl::dt::INT8)],
            None,
        )],
        ..Default::default()
    }
}

/// `m.thermostatUi({endpointNames, reporting})` (`reporting` `false` or its default, its other
/// arguments at their defaults): temperature display mode and keypad lockout of
/// `hvacUserInterfaceCfg`; configure binds the cluster and, with `reporting`, reports
/// `keypadLockout`.
pub fn thermostat_ui(endpoint_names: Option<Vec<String>>, reporting: bool) -> Extend {
    const UI: &str = "hvacUserInterfaceCfg";
    let names = endpoint_names.as_deref();
    let values = |table: &[(i64, &str)]| table.iter().map(|(_, v)| (*v).into()).collect();
    let mut exposes = super::expose_endpoints(
        Expose::enumeration(
            "temperature_display_mode",
            access::ALL,
            values(t::TEMPERATURE_DISPLAY),
        )
        .with_description("Temperature display mode"),
        names,
    );
    exposes.extend(super::expose_endpoints(
        Expose::enumeration("keypad_lockout", access::ALL, values(t::KEYPAD_LOCKOUT))
            .with_description("Keypad lockout mode"),
        names,
    ));
    let reporting = reporting.then_some(ReportingConfig {
        min: 10,
        max: 3600,
        change: Some(0.0),
    });
    let configure = [
        Some(super::configure_for_binding(UI, ClusterSide::Input, names)),
        super::configure_for_reporting(UI, "keypadLockout", reporting, access::STATE_GET, names),
    ];
    Extend {
        exposes,
        from_zigbee: vec![t::fz_hvac_user_interface()],
        to_zigbee: vec![t::tz_temperature_display_mode(), t::tz_keypad_lockout()],
        configure: configure.into_iter().flatten().collect(),
        ..Default::default()
    }
}

/// The converter and reporting of one part, unless skipped.
fn part(
    args: &ThermostatArgs,
    p: &ThermostatPart,
    tz: ToZigbee,
    attribute: &str,
    default_reporting: Option<ReportingConfig>,
    default_access: i64,
    out: &mut Extend,
) {
    if !p.to_zigbee_skip {
        out.to_zigbee.push(tz);
    }
    if !p.configure_skip {
        let config = p.reporting.unwrap_or(default_reporting);
        out.configure.extend(super::configure_for_reporting(
            CLUSTER,
            attribute,
            config,
            p.access.unwrap_or(default_access),
            args.endpoint_names(),
        ));
    }
}

/// The local temperature: `fz.thermostat`, its `/get` and the reporting.
fn local_temperature(args: &ThermostatArgs, out: &mut Extend) {
    let (lt, _) = &args.local_temperature;
    if !lt.from_zigbee_skip {
        let dont_map = args.pi_heating_demand.as_ref().is_some_and(|(_, _, d)| *d);
        out.from_zigbee.push(t::fz_thermostat(dont_map));
    }
    if !lt.to_zigbee_skip {
        out.to_zigbee.push(t::tz_local_temperature());
    }
    if !lt.configure_skip {
        out.configure.push(super::configure_for_binding(
            CLUSTER,
            ClusterSide::Input,
            args.endpoint_names(),
        ));
        let config = lt.reporting.unwrap_or(Some(CHANGE_10));
        let read_access = lt.access.unwrap_or(access::STATE_GET);
        out.configure.extend(super::configure_for_reporting(
            CLUSTER,
            "localTemp",
            config,
            read_access,
            args.endpoint_names(),
        ));
    }
}

/// An enum feature of the climate expose (`system_mode`, `running_state`, ...) and its part.
struct ClimateEnum<'a> {
    property: &'static str,
    attribute: &'static str,
    tz: fn() -> ToZigbee,
    reading: i64,
    values: &'a Option<(ThermostatPart, Vec<String>)>,
}

impl ClimateEnum<'_> {
    fn apply(self, args: &ThermostatArgs, climate: Expose, out: &mut Extend) -> Expose {
        let Some((p, values)) = self.values else {
            return climate;
        };
        part(
            args,
            p,
            (self.tz)(),
            self.attribute,
            Some(CHANGE_0),
            self.reading,
            out,
        );
        climate.with_climate_enum_default(self.property, values)
    }
}

/// `m.thermostat(args)`
pub fn thermostat(args: &ThermostatArgs) -> anyhow::Result<Extend> {
    let mut out = Extend::default();
    local_temperature(args, &mut out);
    let description = args.local_temperature.1.as_deref();
    let mut climate = Expose::climate()
        .with_local_temperature(access::STATE_GET, description.unwrap_or(LOCAL_TEMPERATURE));
    if let Some((p, r)) = &args.local_temperature_calibration {
        climate = climate.with_local_temperature_calibration(r.min, r.max, r.step, access::ALL);
        if r.min != -2.5 || r.max != 2.5 {
            out.custom_clusters
                .extend(custom_local_temperature_calibration_range().custom_clusters);
        }
        let tz = t::tz_local_temperature_calibration();
        part(
            args,
            p,
            tz,
            "localTemperatureCalibration",
            None,
            access::STATE_GET,
            &mut out,
        );
    }
    let (p, setpoints) = &args.setpoints;
    for (attribute, r) in setpoints {
        let setpoint = t::Setpoint::from_attribute(attribute)
            .ok_or_else(|| anyhow::anyhow!("thermostat: unknown setpoint '{attribute}'"))?;
        climate = climate.with_setpoint(setpoint.key(), r.min, r.max, r.step, access::ALL);
        let tz = t::tz_setpoint(setpoint);
        part(
            args,
            p,
            tz,
            attribute,
            Some(CHANGE_10),
            access::STATE_GET,
            &mut out,
        );
    }
    let enums = |property, attribute, tz, values| ClimateEnum {
        property,
        attribute,
        tz,
        reading: access::STATE_GET,
        values,
    };
    climate = enums(
        "system_mode",
        "systemMode",
        t::tz_system_mode,
        &args.system_mode,
    )
    .apply(args, climate, &mut out);
    climate = enums(
        "running_state",
        "runningState",
        t::tz_running_state,
        &args.running_state,
    )
    .apply(args, climate, &mut out);
    climate = enums(
        "running_mode",
        "runningMode",
        t::tz_running_mode,
        &args.running_mode,
    )
    .apply(args, climate, &mut out);
    if let Some((p, expose_access, _)) = &args.pi_heating_demand {
        climate = climate.with_pi_demand("heating", expose_access.unwrap_or(access::STATE));
        let tz = t::tz_pi_heating_demand();
        part(
            args,
            p,
            tz,
            "pIHeatingDemand",
            Some(CHANGE_0),
            access::STATE_GET,
            &mut out,
        );
    }
    climate = ClimateEnum {
        reading: access::ALL,
        ..enums(
            "control_sequence_of_operation",
            "ctrlSeqeOfOper",
            t::tz_control_sequence_of_operation,
            &args.ctrl_seqe_of_oper,
        )
    }
    .apply(args, climate, &mut out);
    if let Some(endpoint) = &args.endpoint {
        climate = climate.with_endpoint(endpoint);
    }
    out.exposes.insert(0, climate);
    Ok(out)
}
