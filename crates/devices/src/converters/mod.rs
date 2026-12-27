//! Ports of herdsman-converters `fz.*` / `tz.*` converters and the action builders they use.

mod ballast;
mod fz;
mod generic;
mod ias;
mod ias_ace;
mod legacy;
mod legacy_tz;
mod occupancy;
mod scenes;
pub mod thermostat;
mod tz;
mod via_level;

pub use ballast::{fz_lighting_ballast_configuration, tz_ballast_config};
pub use fz::{
    VoltageToPercentage, battery_voltage_to_percentage, electrical_measurement, fz_battery,
    fz_command_status_change_notification_action, fz_command_toggle, fz_device_temperature,
    fz_electrical_measurement, fz_ewelink_action, fz_gas_metering, fz_humidity,
    fz_linkquality_from_basic, fz_metering, fz_on_off, fz_on_off_skip_duplicate_transaction,
    fz_power_on_behavior, fz_pressure, fz_temperature,
};
pub(crate) use fz::{on_off, pressure};
pub use generic::generic_to_zigbee;
pub use ias::{
    LEGACY_IAS, fz_ias_alarm_1, fz_ias_alarm_1_report, fz_ias_enroll, fz_ias_zone,
    ias_ace_occupancy_with_timeout, ias_occupancy_alarm_1_with_timeout,
    ias_vibration_alarm_1_with_timeout,
};
pub use ias_ace::{
    fz_command_arm, ias_arm_command_default_response, ias_get_panel_status_response, tz_arm_mode,
};
pub use legacy::{
    fz_co2, fz_command_move_to_color_temp, fz_command_state, fz_curtain_position_analog_output,
    fz_hw_version, fz_ias_smoke_alarm_1, fz_identify, fz_meter_identification,
    fz_occupancy_timeout, fz_on_off_force_multiendpoint, fz_power_source, fz_soil_moisture,
    tz_occupancy_timeout,
};
pub use legacy_tz::{tz_identify, tz_squawk, tz_thermostat_ac_louver_position, tz_tyzb01_on_off};
pub(crate) use occupancy::{clear_after, occupancy_timers, option_number, publish_after};
pub use occupancy::{fz_occupancy, occupancy_with_timeout};
pub(crate) use tz::determine_endpoint;
pub use tz::{
    on_off_command, on_off_set, tz_currentsummdelivered, tz_electrical_measurement_power,
    tz_metering_power, tz_on_off, tz_power_on_behavior, tz_read, tz_read_determined,
};
pub use via_level::{
    fz_cover_position_via_brightness, fz_cover_state_via_onoff, fz_fan_speed,
    tz_cover_via_brightness, tz_fan_speed,
};

use serde_json::Value as Json;

use crate::MessageType;
use crate::exposes::Expose;
use crate::{
    Action, FromZigbee, FzImpl, Meta, NativeFz, Payload, PayloadExt, TransactionKey, ZclAction,
    ZclMessage,
};
use protocol::zcl::specific::ClusterCommand;

pub(crate) fn fz(
    cluster: &str,
    types: impl IntoIterator<Item = MessageType>,
    options: Vec<Expose>,
    f: NativeFz,
) -> FromZigbee {
    FromZigbee {
        cluster: cluster.into(),
        types: types.into_iter().collect(),
        options,
        convert: FzImpl::Native(f),
    }
}

pub(crate) fn num(data: &Payload, key: &str) -> Option<f64> {
    data.get(key).and_then(Json::as_f64)
}

/// Reads a cached attribute value of the endpoint the message came from.
pub(crate) fn cached(meta: &Meta, msg: &ZclMessage, cluster: &str, attr: &str) -> Option<f64> {
    meta.device
        .endpoint(msg.endpoint)?
        .cached_attribute(cluster, attr)?
        .as_f64()
}

/// [`ZclAction::cluster_command`] as an action: `cluster_command(gen_on_off::Toggle)`.
pub fn cluster_command<C: ClusterCommand>(command: C) -> Action {
    Action::Zcl(ZclAction::cluster_command(&command))
}

pub fn command(cluster: &str, command: u8, payload: Vec<u8>) -> Action {
    Action::Zcl(ZclAction::command(cluster, command, payload))
}

pub fn read(cluster: &str, attributes: &[&str]) -> Action {
    Action::Zcl(ZclAction::read(cluster, attributes.iter().copied()))
}

/// A write of one attribute whose data type comes from the cluster definition.
pub fn write(cluster: &str, attribute: &str, value: Json) -> Action {
    Action::Zcl(ZclAction::write(
        cluster,
        vec![(attribute.into(), None, value)],
    ))
}

/// `utils.addActionGroup`: `action_group` for a command sent to a group, unless the definition
/// has `meta.disableActionGroup`.
pub(crate) fn with_action_group(msg: &ZclMessage, meta: &Meta, mut payload: Payload) -> Payload {
    if msg.group_id != 0 && !meta.flags.disable_action_group {
        payload.set("action_group", serde_json::json!(msg.group_id));
    }
    payload
}

/// `hasAlreadyProcessedMessage(msg, model)` for a native converter.
pub(crate) fn msg_processed(msg: &ZclMessage, meta: &Meta) -> bool {
    let key = TransactionKey::Endpoint(i64::from(msg.endpoint));
    msg_processed_as(meta, key, i64::from(msg.tsn))
}

/// `hasAlreadyProcessedMessage(msg, model, id, key)`: the transaction `id` under `key`.
pub(crate) fn msg_processed_as(meta: &Meta, key: TransactionKey, id: i64) -> bool {
    let publish_duplicates = meta.flags.publish_duplicate_transaction;
    (meta.store).already_processed(publish_duplicates, meta.device.ieee_addr, key, id)
}
