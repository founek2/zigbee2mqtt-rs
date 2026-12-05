//! SONOFF devices.

mod eink;
mod irrigation;
mod power;
mod remote_source;
mod sensors;
mod siren;
mod switch;
mod thermostat;
mod valves;

use serde_json::{Value as Json, json};

use super::*;

/// A device with its own IEEE address (the duplicate-message store is per device endpoint).
fn sonoff_device(model_id: &str, ieee: &str) -> DeviceRecord {
    DeviceRecord {
        ieee_addr: ieee.into(),
        ..device(model_id)
    }
}

/// The converter meta of `dev` with the cached `state`.
pub(super) fn meta<'a>(
    reg: &'a Registry,
    def: &'a Definition,
    dev: &'a DeviceRecord,
    state: &'a Payload,
) -> Meta<'a> {
    static EMPTY: std::sync::LazyLock<Payload> = std::sync::LazyLock::new(Payload::new);
    Meta {
        store: reg.store(),
        target: ConvertTarget::None,
        endpoint_name: None,
        endpoints: &def.endpoints,
        model: &def.model,
        device: dev,
        options: &EMPTY,
        state,
        message: &EMPTY,
    }
}

/// `convert` with the cached `state`.
pub(super) fn convert_in(
    reg: &Registry,
    def: &Definition,
    dev: &DeviceRecord,
    state: Json,
    m: ZclMessage,
) -> Json {
    let state = data(state);
    Json::Object(reg.convert_from_zigbee(def, &m, &meta(reg, def, dev, &state)))
}

/// A frame of the eWeLink cluster herdsman can't parse (`raw`).
pub(super) fn raw(frame: &[u8]) -> ZclMessage {
    ZclMessage {
        raw: frame.to_vec(),
        ..msg("customClusterEwelink", "raw", json!({}))
    }
}

/// An action as the node harness logs it: `["write", cluster, {attribute: value}]`,
/// `["command", cluster, id, data]`, `["read", cluster, attributes]`.
pub(super) fn logged(a: &Action) -> Json {
    match a {
        Action::Zcl(ZclAction::Write {
            cluster,
            attributes,
            ..
        }) => {
            let attributes: serde_json::Map<String, Json> = attributes
                .iter()
                .map(|(a, t, v)| match t {
                    Some(t) => (a.clone(), json!({"value": v, "type": t})),
                    None => (a.clone(), v.clone()),
                })
                .collect();
            json!(["write", cluster, attributes])
        }
        Action::Zcl(ZclAction::Command {
            cluster,
            command,
            payload,
            disable_response,
            ..
        }) => {
            assert!(
                disable_response,
                "herdsman sends {cluster} {command} without a default response"
            );
            json!(["command", cluster, command, payload])
        }
        Action::Zcl(ZclAction::Read {
            cluster,
            attributes,
            ..
        }) => json!(["read", cluster, attributes]),
        other => panic!("unexpected action {other:?}"),
    }
}

/// A raw message of `cluster` carrying the ZCL `frame`.
pub(super) fn frame(cluster: &str, frame: &[u8]) -> ZclMessage {
    ZclMessage {
        raw: frame.to_vec(),
        ..msg(cluster, "raw", json!({}))
    }
}
