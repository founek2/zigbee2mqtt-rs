//! Lumi core (`vendors/lumi`): expected values from herdsman-converters 26.125.0's
//! `lumi.fromZigbee.*`, run in node on the same messages.

mod detectors;
mod lights;
mod sensors;
mod settings;
mod switches;

use serde_json::Value as Json;

use super::*;

fn meta<'a>(
    reg: &'a Registry,
    def: &'a Definition,
    dev: &'a DeviceRecord,
    options: &'a Payload,
    state: &'a Payload,
) -> Meta<'a> {
    Meta {
        store: reg.store(),
        target: ConvertTarget::None,
        endpoint_name: None,
        endpoints: &def.endpoints,
        model: &def.model,
        device: dev,
        options,
        state,
        message: state,
    }
}

fn lumi(reg: &Registry, model_id: &str) -> (Arc<Definition>, DeviceRecord) {
    let def = reg.find(Some(model_id), Some("LUMI")).expect("definition");
    (def, device(model_id))
}

fn timer_ms(actions: &[Action], key: &str) -> Vec<u64> {
    actions
        .iter()
        .filter_map(|a| match a {
            Action::Timer { key: k, ms, .. } if k == key => Some(*ms),
            _ => None,
        })
        .collect()
}

fn lumi_write(attr: &str, data_type: u8, value: Json) -> Action {
    Action::Zcl(ZclAction::Write {
        endpoint: None,
        cluster: "manuSpecificLumi".into(),
        attributes: vec![(attr.into(), Some(data_type), value)],
        manufacturer_code: Some(0x115f),
        disable_response: false,
    })
}
