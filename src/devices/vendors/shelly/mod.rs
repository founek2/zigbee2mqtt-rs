//! Shelly Gen4: custom clusters on endpoint 239 (profile 0xC001), Wi-Fi setup and RPC
//! (`shellyModernExtend` of zigbee-herdsman-converters' shelly.ts).

mod inputs;
mod powerstrip;
mod rpc;
mod wifi;

pub use inputs::{
    fz_momentary_toggle_binding, fz_switch_input_type, fz_switch_inputs_events,
    fz_switch_inputs_scene_events, tz_momentary_toggle_binding, tz_switch_input_type,
};
pub use rpc::{rpc_send, rpc_setup};
pub use wifi::wifi_setup;

use serde_json::{Value as Json, json};

use crate::devices::{Action, CustomAttribute, CustomCluster, Extend, ZclAction};
use crate::protocol::zcl::dt;

/// `ZSpec.CUSTOM_SHELLY_PROFILE_ID`
pub const PROFILE: u16 = 0xc001;

/// `SHELLY_ENDPOINT_ID`
pub const ENDPOINT: u8 = 239;

/// `Zcl.ManufacturerCode.SHELLY`
pub const MANUFACTURER_CODE: u16 = 0x1490;

pub const RPC_CLUSTER: &str = "shellyRPCCluster";

pub const WIFI_CLUSTER: &str = "shellyWiFiSetupCluster";

/// RPC messages are written in chunks of this many characters
pub(crate) const RPC_CHUNK: usize = 40;

fn cluster(id: u16, name: &str, attributes: &[(u16, &str, u8)]) -> CustomCluster {
    CustomCluster {
        id,
        name: name.into(),
        attributes: attributes
            .iter()
            .map(|(id, name, data_type)| CustomAttribute {
                id: *id,
                name: (*name).into(),
                data_type: *data_type,
                manufacturer_code: Some(MANUFACTURER_CODE),
            })
            .collect(),
    }
}

/// `shellyModernExtend.shellyCustomClusters()`
pub fn custom_clusters() -> Extend {
    Extend {
        custom_clusters: vec![
            cluster(
                0xfc01,
                RPC_CLUSTER,
                &[
                    (0x0000, "data", dt::CHAR_STR),
                    (0x0001, "txCtl", dt::UINT32),
                    (0x0002, "rxCtl", dt::UINT32),
                ],
            ),
            cluster(
                0xfc02,
                WIFI_CLUSTER,
                &[
                    (0x0000, "status", dt::CHAR_STR),
                    (0x0001, "ip", dt::CHAR_STR),
                    (0x0002, "actionCode", dt::UINT8),
                    (0x0003, "dhcp", dt::BOOL),
                    (0x0004, "enabled", dt::BOOL),
                    (0x0005, "ssid", dt::CHAR_STR),
                    (0x0006, "password", dt::CHAR_STR),
                    (0x0007, "staticIp", dt::CHAR_STR),
                    (0x0008, "netMask", dt::CHAR_STR),
                    (0x0009, "gateway", dt::CHAR_STR),
                    (0x000a, "nameServer", dt::CHAR_STR),
                ],
            ),
        ],
        ..Default::default()
    }
}

/// An action on Shelly's endpoint with Shelly's profile (`SHELLY_OPTIONS`).
fn shelly(action: ZclAction) -> Action {
    Action::WithProfile {
        profile: PROFILE,
        action: Box::new(action),
    }
}

pub(super) fn write(cluster: &str, attributes: Vec<(&str, Json)>) -> Action {
    shelly(ZclAction::Write {
        endpoint: Some(ENDPOINT),
        cluster: cluster.into(),
        attributes: attributes
            .into_iter()
            .map(|(a, v)| (a.to_string(), None, v))
            .collect(),
        manufacturer_code: None,
        disable_response: false,
    })
}

fn read(cluster: &str, attributes: &[&str]) -> Action {
    shelly(ZclAction::Read {
        endpoint: Some(ENDPOINT),
        cluster: cluster.into(),
        attributes: attributes.iter().map(|a| (*a).to_string()).collect(),
        manufacturer_code: None,
    })
}

/// The Wi-Fi state read through the setup cluster (`refresh` without RPC reads): failures
/// leave the previous state unchanged.
pub(crate) fn refresh() -> Vec<Action> {
    [
        write(WIFI_CLUSTER, vec![("actionCode", json!(0))]),
        read(WIFI_CLUSTER, &["status", "ip", "enabled", "dhcp", "ssid"]),
        read(WIFI_CLUSTER, &["staticIp", "netMask"]),
        read(WIFI_CLUSTER, &["gateway", "nameServer"]),
    ]
    .into_iter()
    .map(|a| Action::Optional(Box::new(a)))
    .collect()
}

pub(crate) fn truthy(v: &Json) -> bool {
    v.as_bool().unwrap_or_else(|| v.as_f64() == Some(1.0))
}
