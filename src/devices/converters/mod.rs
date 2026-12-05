//! Ports of herdsman-converters `fz.*` / `tz.*` converters and the action builders they use.

mod fz;
mod generic;
mod ias;
mod legacy;
mod occupancy;
pub mod thermostat;
mod tz;

pub(crate) use fz::pressure;
pub use fz::{
    VoltageToPercentage, battery_voltage_to_percentage, fz_battery,
    fz_command_status_change_notification_action, fz_command_toggle, fz_device_temperature,
    fz_electrical_measurement, fz_ewelink_action, fz_humidity, fz_linkquality_from_basic,
    fz_metering, fz_on_off, fz_on_off_skip_duplicate_transaction, fz_power_on_behavior,
    fz_pressure, fz_temperature,
};
pub use generic::generic_to_zigbee;
pub use ias::{
    LEGACY_IAS, fz_ias_alarm_1, fz_ias_alarm_1_report, fz_ias_enroll, fz_ias_zone,
    ias_ace_occupancy_with_timeout, ias_occupancy_alarm_1_with_timeout,
    ias_vibration_alarm_1_with_timeout,
};
pub use legacy::{fz_command_move_to_color_temp, fz_ias_smoke_alarm_1, fz_identify};
pub(crate) use occupancy::{clear_after, occupancy_timers, option_number, publish_after};
pub use occupancy::{fz_occupancy, occupancy_with_timeout};
pub use tz::{
    on_off_set, tz_electrical_measurement_power, tz_on_off, tz_power_on_behavior, tz_read,
};

use serde_json::Value as Json;

use crate::devices::MessageType;
use crate::devices::exposes::Expose;
use crate::devices::{Action, FromZigbee, FzImpl, Meta, NativeFz, Payload, ZclAction, ZclMessage};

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

/// [`ZclAction::named`] as an action: `named_command("genLevelCtrl", "moveToLevel",
/// json!({"level": 254, "transtime": 0}))`.
pub fn named_command(cluster: &str, command: &str, parameters: Json) -> anyhow::Result<Action> {
    ZclAction::named(cluster, command, parameters).map(Action::Zcl)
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

/// `utils.addActionGroup`: `action_group` for a command sent to a group.
pub(crate) fn with_action_group(msg: &ZclMessage, mut payload: Payload) -> Payload {
    if msg.group_id != 0 {
        payload.insert("action_group".into(), serde_json::json!(msg.group_id));
    }
    payload
}

/// `hasAlreadyProcessedMessage(msg, model)` for a native converter.
pub(crate) fn msg_processed(msg: &ZclMessage, meta: &Meta) -> bool {
    meta.store.already_processed(
        &meta.device.ieee_addr,
        i64::from(msg.endpoint),
        i64::from(msg.tsn),
    )
}
