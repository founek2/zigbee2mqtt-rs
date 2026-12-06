//! Ports of herdsman-converters modern extends (`m.*`).

mod action_lookup;
mod attribute;
mod basic;
mod battery;
mod commands;
mod commands_color;
mod cover;
mod ias;
mod measurement;
mod metering;
mod occupancy;
mod thermostat;
mod warning;

pub use action_lookup::{ActionLookupArgs, action_enum_lookup};
pub use attribute::{AttributeArgs, NumericArgs, binary, enum_lookup, numeric};
pub use basic::{
    bind_cluster, force_power_source, identify, on_off, quirk_checkin_interval,
    set_power_source_when_unknown,
};
pub use battery::{BatteryArgs, battery};
pub use commands::{
    brightness_move_responder, commands_level_ctrl, commands_on_off, commands_scenes,
    commands_window_covering, fz_command_action, fz_command_scene, level_ctrl_converters,
};
pub use commands_color::{commands_color_ctrl, fz_color_commands};
pub use cover::{
    CoverMeta, WindowCoveringArgs, cover_position_set, cover_position_tilt, fz_cover_position_tilt,
    invert_cover, tz_cover_mode, tz_cover_position_tilt, tz_cover_state, window_covering,
};
pub use ias::ias_zone_alarm;
pub use measurement::{
    MEASUREMENT_REPORTING, PRESSURE_REPORTING, humidity, illuminance, pressure, temperature,
};
pub use metering::{ForcedReporting, MeterArgs, MeterCluster, electricity_meter};
pub use occupancy::occupancy;
pub use thermostat::{
    Range, ThermostatArgs, ThermostatPart, custom_local_temperature_calibration_range, thermostat,
};
pub use warning::{ias_warning, tz_warning};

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
            change: crate::devices::number_json(cfg.change),
        }),
    ];
    if read_after {
        v.push(Action::Optional(Box::new(read(cluster, &[attribute]))));
    }
    v
}

/// `setupAttributes(endpoint, ..)`: bind, configure reporting of `attributes`, read them (a read
/// failure is ignored); the requests go to the endpoint the caller selects.
pub(crate) fn setup_attributes(
    cluster: &str,
    attributes: &[(&str, ReportingConfig)],
) -> Vec<Action> {
    let mut actions = vec![Action::Zcl(ZclAction::Bind {
        endpoint: None,
        cluster: cluster.into(),
    })];
    actions.extend(attributes.iter().map(|(attribute, cfg)| {
        Action::Zcl(ZclAction::ConfigureReporting {
            endpoint: None,
            cluster: cluster.into(),
            attribute: (*attribute).into(),
            min: cfg.min,
            max: cfg.max,
            change: crate::devices::number_json(cfg.change),
        })
    }));
    let names: Vec<&str> = attributes.iter().map(|(a, _)| *a).collect();
    actions.push(Action::Optional(Box::new(read(cluster, &names))));
    actions
}

#[derive(Clone, Copy, Debug)]
pub struct ReportingConfig {
    pub min: u16,
    pub max: u16,
    pub change: f64,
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

/// herdsman `withConditionalExpose(extend, predicate, {exposeOnDummy})`: the extend's exposes
/// become device dependent, shown only for devices matching `predicate` (converters stay).
pub fn with_conditional_expose(
    mut ext: crate::devices::Extend,
    predicate: std::sync::Arc<dyn Fn(&crate::database::DeviceRecord) -> bool + Send + Sync>,
    expose_on_dummy: bool,
) -> crate::devices::Extend {
    let statics = std::mem::take(&mut ext.exposes);
    let dynamics = std::mem::take(&mut ext.dynamic_exposes);
    ext.dynamic_exposes = vec![std::sync::Arc::new(move |device, options| {
        let show = match device {
            None => expose_on_dummy,
            Some(d) => predicate(d),
        };
        if !show {
            return vec![];
        }
        let mut out = statics.clone();
        for d in &dynamics {
            out.extend(d(device, options));
        }
        out
    })];
    ext
}

/// herdsman `withConditionalEnumValues(extend, gatedValues, isSupported)`: enum values in
/// `gated` are only exposed for supported devices (and the dummy device).
pub fn with_conditional_enum_values(
    mut ext: crate::devices::Extend,
    gated: Vec<serde_json::Value>,
    supported: std::sync::Arc<dyn Fn(&crate::database::DeviceRecord) -> bool + Send + Sync>,
) -> crate::devices::Extend {
    let statics = std::mem::take(&mut ext.exposes);
    let dynamics = std::mem::take(&mut ext.dynamic_exposes);
    ext.dynamic_exposes = vec![std::sync::Arc::new(move |device, options| {
        let mut items = statics.clone();
        for d in &dynamics {
            items.extend(d(device, options));
        }
        if device.is_none_or(|d| supported(d)) {
            return items;
        }
        items
            .into_iter()
            .map(|mut e| {
                if e.kind == "enum"
                    && let Some(values) = &mut e.values
                {
                    values.retain(|v| !gated.contains(v));
                }
                e
            })
            .collect()
    })];
    ext
}
