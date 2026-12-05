//! Shelly devices: BLU sensors and buttons, the RPC cluster and multi-endpoint devices.

mod blu;
mod endpoints;
mod power;
mod presence;
mod rpc;
mod ws90;

use serde_json::Value as Json;

use super::*;

fn plain_meta<'a>(reg: &'a Registry, def: &'a Definition, dev: &'a DeviceRecord) -> Meta<'a> {
    static EMPTY: std::sync::LazyLock<Payload> = std::sync::LazyLock::new(Payload::new);
    Meta {
        store: reg.store(),
        target: ConvertTarget::None,
        endpoint_name: None,
        endpoints: &def.endpoints,
        model: &def.model,
        device: dev,
        options: &EMPTY,
        state: &EMPTY,
        message: &EMPTY,
    }
}

/// The Shelly 2PM Gen4 in switch mode (second fingerprint: inputs wired).
fn shelly_2pm(ieee: &str) -> DeviceRecord {
    let mut dev = with_endpoints(
        shelly_device("2PM", ieee),
        &[
            (1, &[0, 3, 4, 5, 6, 2820, 1794], &[25]),
            (2, &[4, 5, 6, 2820, 1794], &[]),
            (3, &[7], &[3, 4, 5, 6]),
            (4, &[7], &[3, 4, 5, 6]),
            (5, &[], &[3, 4, 6, 8, 258]),
            (239, &[64513, 64514], &[]),
            (242, &[], &[33]),
        ],
    );
    let profiles = [
        (1, 260, 266),
        (2, 260, 266),
        (239, 49153, 8193),
        (242, 41440, 97),
    ];
    for (id, profile, device_id) in profiles {
        let ep = dev.endpoint_mut(id);
        ep.prof_id = Some(profile);
        ep.dev_id = Some(device_id);
    }
    dev
}

/// The RPC message written by `actions` (`txCtl` then `data` chunks).
fn rpc_message(actions: &[Action]) -> Json {
    let data: String = actions
        .iter()
        .filter_map(|a| match shelly_zcl(a) {
            ZclAction::Write { attributes, .. } if attributes[0].0 == "data" => {
                attributes[0].2.as_str().map(String::from)
            }
            _ => None,
        })
        .collect();
    serde_json::from_str(&data).unwrap()
}

fn zcl_endpoint(a: &Action) -> Option<u8> {
    match a {
        Action::Zcl(z) => z.target().1,
        Action::ExpectRead { action, .. } | Action::WithProfile { action, .. } => action.target().1,
        Action::Optional(a) => zcl_endpoint(a),
        other => panic!("{other:?}"),
    }
}
