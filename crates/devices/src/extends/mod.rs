//! Ports of herdsman-converters modern extends (`m.*`).

mod action_lookup;
mod attribute;
mod basic;
mod battery;
mod commands;
mod commands_color;
mod cover;
mod fan;
mod green_power;
mod ias;
mod lock;
mod measurement;
mod metering;
mod occupancy;
mod setup;
mod thermostat;
mod warning;

pub use action_lookup::{ActionLookupArgs, action_enum_lookup};
pub use attribute::{
    AttributeArgs, NumericArgs, NumericValues, Scale, binary, enum_lookup, numeric, text,
};
pub use basic::{
    bind_cluster, force_power_source, identify, lighting_ballast, link_quality, on_off,
    poll_control, quirk_add_endpoint_cluster, quirk_checkin_interval,
    reconfigure_reportings_on_device_announce, set_power_source_when_unknown,
};
pub use battery::{BatteryArgs, battery};
pub use commands::{
    brightness_move_responder, commands_level_ctrl, commands_on_off, commands_scenes,
    commands_window_covering, fz_command_action, fz_command_cover, fz_command_ias_ace,
    fz_command_scene, level_ctrl_converters,
};
pub use commands_color::{commands_color_ctrl, fz_color_commands};
pub use cover::{
    CoverMeta, WindowCoveringArgs, cover_position_set, cover_position_tilt, cover_state_set,
    fz_cover_position_tilt, invert_cover, tz_cover_mode, tz_cover_position_tilt, tz_cover_state,
    window_covering,
};
pub use fan::fan_control;
pub use green_power::generic_green_power;
pub(crate) use green_power::new_command as new_green_power_command;
pub use ias::{IasZoneArgs, ManufacturerZoneAttribute, ias_zone_alarm};
pub use lock::{
    LockArgs, fz_lock, fz_lock_operation_event, fz_lock_pin_code_response,
    fz_lock_programming_event, fz_lock_set_pin_code_response, fz_lock_user_status_response, lock,
    lock_programming_event_read_pincode, tz_lock, tz_lock_auto_relock_time, tz_lock_sound_volume,
    tz_lock_userstatus, tz_pincode_lock,
};
pub use measurement::{
    IlluminanceArgs, MEASUREMENT_REPORTING, PRESSURE_REPORTING, humidity, illuminance, pressure,
    temperature,
};
pub use metering::{
    ForcedReporting, MeasurementType, MeterArgs, MeterCluster, MeterType, electricity_meter,
};
pub use occupancy::{OccupancyReporting, occupancy};
pub use thermostat::{
    Range, ThermostatArgs, ThermostatPart, custom_local_temperature_calibration_range, thermostat,
    thermostat_ui,
};
pub use warning::{ias_warning, tz_warning, warning_expose};

pub(crate) use setup::{
    configure_for_binding, configure_for_reading, configure_for_reporting, setup_attributes,
    setup_reporting,
};

use crate::exposes::Expose;

/// herdsman-converters' reporting config `{min, max, change}`.
#[derive(Clone, Copy, Debug)]
pub struct ReportingConfig {
    pub min: u16,
    pub max: u16,
    /// `None`: `change: null`, sent and recorded as herdsman does (`repChange: null`)
    pub change: Option<f64>,
}

impl ReportingConfig {
    /// The reportable change of a `configureReporting` request.
    pub fn change_json(&self) -> serde_json::Value {
        self.change
            .map_or(serde_json::Value::Null, crate::number_json)
    }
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

/// herdsman `utils.exposeEndpoints`: one copy ([`Expose::cloned`]) of `expose` per endpoint name.
pub fn expose_endpoints(expose: Expose, endpoint_names: Option<&[String]>) -> Vec<Expose> {
    match endpoint_names {
        Some(names) => names
            .iter()
            .map(|n| expose.cloned().with_endpoint(n))
            .collect(),
        None => vec![expose],
    }
}

/// herdsman `withConditionalExpose(extend, predicate, {exposeOnDummy})`: the extend's exposes
/// become device dependent, shown only for devices matching `predicate` (converters stay).
pub fn with_conditional_expose(
    mut ext: crate::Extend,
    predicate: std::sync::Arc<dyn Fn(&model::database::DeviceRecord) -> bool + Send + Sync>,
    expose_on_dummy: bool,
) -> crate::Extend {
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

/// stuckatprototype `whenClusterPresent(cluster, extend)`: the extend's exposes only for a device
/// with the input cluster `id` on an endpoint, and for the dummy device; each of its configure
/// steps runs only for such a device.
pub fn when_cluster_present(ext: crate::Extend, id: u16) -> crate::Extend {
    let condition = crate::DeviceCondition {
        any_input_clusters: vec![id],
        ..crate::DeviceCondition::default()
    };
    let present = {
        let condition = condition.clone();
        std::sync::Arc::new(move |d: &model::database::DeviceRecord| condition.matches(d))
    };
    let mut ext = with_conditional_expose(ext, present, true);
    ext.configure = (std::mem::take(&mut ext.configure).into_iter())
        .map(|step| crate::Action::IfDevice {
            condition: condition.clone(),
            actions: vec![step],
            otherwise: vec![],
        })
        .collect();
    ext
}

/// herdsman `withConditionalEnumValues(extend, gatedValues, isSupported)`: enum values in
/// `gated` are only exposed for supported devices (and the dummy device).
pub fn with_conditional_enum_values(
    mut ext: crate::Extend,
    gated: Vec<serde_json::Value>,
    supported: std::sync::Arc<dyn Fn(&model::database::DeviceRecord) -> bool + Send + Sync>,
) -> crate::Extend {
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
