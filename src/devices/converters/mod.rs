//! Ports of herdsman-converters `fz.*` / `tz.*` converters and the action builders they use.

mod fz;
mod occupancy;
mod tz;

pub(crate) use fz::pressure;
pub use fz::{
    VoltageToPercentage, battery_voltage_to_percentage, fz_battery,
    fz_command_status_change_notification_action, fz_command_toggle, fz_device_temperature,
    fz_electrical_measurement, fz_ewelink_action, fz_humidity, fz_ias_alarm_1,
    fz_ias_alarm_1_report, fz_linkquality_from_basic, fz_metering, fz_on_off,
    fz_on_off_skip_duplicate_transaction, fz_power_on_behavior, fz_pressure, fz_temperature,
};
pub use occupancy::occupancy_with_timeout;
pub(crate) use occupancy::{occupancy_timers, option_number};
pub use tz::{on_off_set, tz_electrical_measurement_power, tz_on_off, tz_power_on_behavior};

use anyhow::Result;
use serde_json::{Value as Json, json};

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

pub fn command(cluster: &str, command: u8, payload: Vec<u8>) -> Action {
    Action::Zcl(ZclAction::Command {
        endpoint: None,
        cluster: cluster.into(),
        command,
        cluster_specific: true,
        payload,
        manufacturer_code: None,
        disable_response: false,
    })
}

pub fn read(cluster: &str, attributes: &[&str]) -> Action {
    Action::Zcl(ZclAction::Read {
        endpoint: None,
        cluster: cluster.into(),
        attributes: attributes.iter().map(|a| (*a).to_string()).collect(),
        manufacturer_code: None,
    })
}

/// herdsman `utils.getFromLookup` (key as given, lower case or upper case).
pub fn lookup<'a>(value: &Json, table: &'a [(String, Json)]) -> Result<&'a Json> {
    let find = |k: &str| table.iter().find(|(n, _)| n == k).map(|(_, v)| v);
    let found = match value {
        Json::String(s) => find(s)
            .or_else(|| find(&s.to_lowercase()))
            .or_else(|| find(&s.to_uppercase())),
        Json::Number(n) => find(&n.to_string()),
        Json::Bool(b) => find(&b.to_string()),
        _ => None,
    };
    found.ok_or_else(|| {
        let keys: Vec<&str> = table.iter().map(|(k, _)| k.as_str()).collect();
        anyhow::anyhow!(
            "Value '{value}' is not allowed, expected one of {}",
            keys.join(", ")
        )
    })
}

pub(crate) fn table(pairs: &[(&str, i64)]) -> Vec<(String, Json)> {
    pairs
        .iter()
        .map(|(k, v)| ((*k).to_string(), json!(v)))
        .collect()
}

/// A write of one attribute whose data type comes from the cluster definition.
pub fn write(cluster: &str, attribute: &str, value: Json) -> Action {
    Action::Zcl(ZclAction::Write {
        endpoint: None,
        cluster: cluster.into(),
        attributes: vec![(attribute.into(), None, value)],
        manufacturer_code: None,
        disable_response: false,
    })
}

/// `hasAlreadyProcessedMessage(msg, model)` for a native converter.
pub(crate) fn msg_processed(msg: &ZclMessage, meta: &Meta) -> bool {
    meta.store.already_processed(
        &meta.device.ieee_addr,
        i64::from(msg.endpoint),
        i64::from(msg.tsn),
    )
}
