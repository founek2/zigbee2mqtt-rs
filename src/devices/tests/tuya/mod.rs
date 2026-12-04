//! Tuya devices.

mod base;
mod converters;
mod covers;
mod lights;
mod matching;
mod sensors;

use super::*;

fn tuya_meta<'a>(
    reg: &'a Registry,
    def: &'a Definition,
    dev: &'a DeviceRecord,
    message: &'a Payload,
    endpoint: Option<&'a str>,
) -> Meta<'a> {
    Meta {
        store: reg.store(),
        endpoint_name: endpoint,
        endpoints: &def.endpoints,
        model: &def.model,
        device: dev,
        options: message,
        state: message,
        message,
    }
}
