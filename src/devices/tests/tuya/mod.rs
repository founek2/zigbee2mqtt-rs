//! Tuya devices.

mod base;
mod converters;
mod covers;
mod lights;
mod matching;
mod sensors;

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
    dev: &'a DeviceRecord,
    message: &'a Payload,
    endpoint: Option<&'a str>,
) -> Meta<'a> {
    Meta {
        store: reg.store(),
        target: ConvertTarget::None,
        endpoint_name: endpoint,
        endpoints: &def.endpoints,
        model: &def.model,
        device: dev,
        options: message,
        state: message,
        message,
    }
}
