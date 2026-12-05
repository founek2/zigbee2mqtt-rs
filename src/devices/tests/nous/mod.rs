//! Nous devices.

use serde_json::{Value as Json, json};

use super::*;

mod datapoints;
mod dz;
mod sensors;
mod switches;

// Tuya datapoint devices. Expected states and frames were produced by running
// zigbee-herdsman-converters 26.125.0's `tuya.fz.datapoints` / `tuya.tz.datapoints`.

pub(super) fn tuya_report(tsn: u8, dps: &[(u8, u8, &[u8])]) -> ZclMessage {
    let dps: Vec<Json> = dps
        .iter()
        .map(|(dp, datatype, data)| json!({"dp": dp, "datatype": datatype, "data": data}))
        .collect();
    cmd(
        "manuSpecificTuya",
        "commandDataReport",
        1,
        tsn,
        json!({"seq": 1, "dpValues": dps}),
    )
}

pub(super) fn nous_tuya(
    model: &str,
    manufacturer: &str,
    ieee: &str,
) -> (Registry, Arc<Definition>, DeviceRecord) {
    let reg = registry();
    let def = reg.find(Some("TS0601"), Some(manufacturer)).expect(model);
    assert_eq!(def.model, model);
    let dev = DeviceRecord {
        ieee_addr: ieee.into(),
        ..tuya_device("TS0601", manufacturer)
    };
    (reg, def, dev)
}

pub(super) fn convert_with(
    reg: &Registry,
    def: &Definition,
    dev: &DeviceRecord,
    state: Json,
    m: ZclMessage,
) -> Json {
    let state = data(state);
    let meta = Meta {
        store: reg.store(),
        target: ConvertTarget::None,
        endpoint_name: None,
        endpoints: &def.endpoints,
        model: &def.model,
        device: dev,
        options: &Payload::new(),
        state: &state,
        message: &Payload::new(),
    };
    Json::Object(reg.convert_from_zigbee(def, &m, &meta))
}

/// `(dp, datatype, data)` of the `dataRequest`s, all sent with sequence 1.
pub(super) fn datapoint_requests(actions: &[Action]) -> Vec<(u8, u8, Vec<u8>)> {
    actions
        .iter()
        .map(|a| {
            let (cluster, command, p) = command_of(a);
            assert_eq!(
                (cluster, command, &p[..2]),
                ("manuSpecificTuya", 0, &[1, 0][..])
            );
            (p[2], p[3], p[6..].to_vec())
        })
        .collect()
}
