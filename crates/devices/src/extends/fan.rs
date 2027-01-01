//! `m.fanControl()`: the fan of `hvacFanCtrl`.

use crate::converters::thermostat as t;
use crate::exposes::{Expose, access};
use crate::extends::ReportingConfig;
use crate::{ClusterSide, Extend};

/// `m.fanControl({endpointNames, reporting})` (cluster `hvacFanCtrl`, binding on): a fan with
/// `state` and herdsman's modes, `fz.fan` / `tz.fan_mode`; configure binds the cluster and, with
/// `reporting`, reports `fanMode` (`{min: 0, max: "1_HOUR", change: 0}`).
pub fn fan_control(endpoint_names: Option<Vec<String>>, reporting: bool) -> Extend {
    const CLUSTER: &str = "hvacFanCtrl";
    let names = endpoint_names.as_deref();
    let modes = t::FAN_MODES.iter().map(|(m, _)| (*m).into()).collect();
    let fan = Expose::fan()
        .with_fan_state("state", access::ALL)
        .with_fan_modes(modes, access::ALL)
        .expect("a fan without speed takes modes");
    let reporting = reporting.then_some(ReportingConfig {
        min: 0,
        max: 3600,
        change: Some(0.0),
    });
    let configure = [
        Some(super::configure_for_binding(
            CLUSTER,
            ClusterSide::Input,
            names,
        )),
        super::configure_for_reporting(CLUSTER, "fanMode", reporting, access::STATE_GET, names),
    ];
    Extend {
        exposes: super::expose_endpoints(fan, names),
        from_zigbee: vec![t::fz_fan()],
        to_zigbee: vec![t::tz_fan_mode()],
        configure: configure.into_iter().flatten().collect(),
        ..Default::default()
    }
}
