//! Tuya devices.

mod base;
mod breakers;
mod buttons;
mod converters;
mod covers;
mod dp_extends;
mod legacy;
mod lights;
mod local;
mod local_batch;
mod matching;
mod ported_functions;
mod rcbo;
mod script_ports;
mod script_values;
mod sensors;
mod thermostat_values;

use serde_json::{Value as Json, json};

use super::*;

/// A `commandDataReport` of the datapoints `dps`.
fn report(dps: Json) -> ZclMessage {
    msg(
        "manuSpecificTuya",
        "commandDataReport",
        json!({"seq": 1, "dpValues": dps}),
    )
}

/// A value (type 2) datapoint.
fn value_dp(dp: u8, value: u32) -> Json {
    json!({"dp": dp, "datatype": 2, "data": value.to_be_bytes()})
}

/// The datapoint frame after the sequence number: `[dp, type, len_hi, len_lo, data..]`.
fn frames(actions: &[Action]) -> Vec<Vec<u8>> {
    actions
        .iter()
        .map(|a| {
            let (cluster, id, payload) = command_of(a);
            assert_eq!((cluster, id), ("manuSpecificTuya", 0x00));
            payload[2..].to_vec()
        })
        .collect()
}

fn tuya_meta<'a>(
    reg: &'a Registry,
    def: &'a Definition,
    dev: &'a Arc<DeviceRecord>,
    message: &'a Payload,
    endpoint: Option<&'a str>,
) -> SetMeta<'a> {
    Meta::new(def, dev, reg.store(), message, message)
        .for_set(message)
        .with_endpoint(endpoint)
}
