//! Ports of herdsman-converters modern extends (`m.*`).

mod attribute;
mod basic;
mod battery;
mod commands;
mod ias;
mod measurement;
mod metering;

pub use attribute::{AttributeArgs, NumericArgs, binary, enum_lookup, numeric};
pub use basic::{
    bind_cluster, force_power_source, identify, on_off, quirk_checkin_interval,
    set_power_source_when_unknown,
};
pub use battery::{BatteryArgs, battery};
pub use commands::{commands_level_ctrl, commands_on_off, commands_window_covering};
pub use ias::ias_zone_alarm;
pub use measurement::{MEASUREMENT_REPORTING, humidity, temperature};
pub use metering::{MeterArgs, electricity_meter};

use serde_json::json;

use crate::devices::converters::read;
use crate::devices::exposes::Expose;
use crate::devices::{Action, ZclAction};

/// `setupAttributes`: bind + configure reporting (+ read when the expose is gettable).
pub(crate) fn setup_reporting(
    cluster: &str,
    attribute: &str,
    cfg: ReportingConfig,
    read_after: bool,
) -> Vec<Action> {
    let mut v = vec![
        Action::Zcl(ZclAction::Bind {
            endpoint: None,
            cluster: cluster.into(),
        }),
        Action::Zcl(ZclAction::ConfigureReporting {
            endpoint: None,
            cluster: cluster.into(),
            attribute: attribute.into(),
            min: cfg.min,
            max: cfg.max,
            change: json!(cfg.change),
        }),
    ];
    if read_after {
        v.push(Action::Optional(Box::new(read(cluster, &[attribute]))));
    }
    v
}

#[derive(Clone, Copy, Debug)]
pub struct ReportingConfig {
    pub min: u16,
    pub max: u16,
    pub change: i64,
}

/// `TIME_LOOKUP` of herdsman-converters' modernExtend.
pub fn reporting_time(name: &str) -> Option<u16> {
    Some(match name {
        "MAX" => 65000,
        "4_HOURS" => 14400,
        "1_HOUR" => 3600,
        "30_MINUTES" => 1800,
        "5_MINUTES" => 300,
        "2_MINUTES" => 120,
        "1_MINUTE" => 60,
        "10_SECONDS" => 10,
        "5_SECONDS" => 5,
        "1_SECOND" => 1,
        "MIN" => 0,
        _ => return None,
    })
}

/// herdsman `utils.exposeEndpoints`: one copy of `expose` per endpoint name.
pub fn expose_endpoints(expose: Expose, endpoint_names: Option<&[String]>) -> Vec<Expose> {
    match endpoint_names {
        Some(names) => names
            .iter()
            .map(|n| expose.clone().with_endpoint(n))
            .collect(),
        None => vec![expose],
    }
}
