//! herdsman `sendRaw` (`bridge/request/action` `raw`) against a simulated device.

use serde_json::{Value as Json, json};

use super::*;
use crate::core::{RawDestination, RawZcl};
use crate::protocol::zcl;

fn raw(nwk: u16, cluster_specific: bool, cluster: &str, command: Json, payload: Json) -> RawZcl {
    RawZcl {
        destination: RawDestination::Endpoint { nwk, endpoint: 1 },
        src_endpoint: 1,
        profile: 0x0104,
        cluster: json!(cluster),
        cluster_specific,
        server_to_client: false,
        disable_default_response: false,
        manufacturer_code: None,
        tsn: None,
        command,
        payload,
        disable_response: false,
    }
}

/// A global read is answered with its readRsp, a cluster specific command with the default
/// response; both come back as they arrived.
#[tokio::test]
async fn raw_frames_return_the_response() {
    let dir = temp_dir("znp-raw");
    let sim = simulator(vec![SimDevice::plug(SimIeee(PLUG))]);
    let (adapter, events) = start(&sim, network(), &dir.join("coordinator_backup.json")).await;
    let c = on_adapter(Box::new(adapter), events, &dir);
    c.zigbee().permit_join(60, None).await.unwrap();
    let nwk = interviewed(&c, Ieee(PLUG)).await.nwk_addr;

    // genBasic modelId (0x0005)
    let read = raw(
        nwk,
        false,
        "genBasic",
        json!("read"),
        json!([{"attrId": 5}]),
    );
    let reply = c
        .zigbee()
        .send_raw_zcl(&read)
        .await
        .unwrap()
        .expect("readRsp");
    assert_eq!(
        (reply.cluster, reply.nwk, reply.frame.header.command),
        (0, nwk, 0x01)
    );
    let values = zcl::parse_read_response(&reply.frame.payload);
    assert_eq!(values[0].0, 5);
    assert_eq!(values[0].1.as_ref().unwrap(), &json!("SIM-PLUG1"));

    let toggle = raw(nwk, true, "genOnOff", json!("toggle"), json!({}));
    let reply = c
        .zigbee()
        .send_raw_zcl(&toggle)
        .await
        .unwrap()
        .expect("defaultRsp");
    assert!(!reply.frame.header.cluster_specific);
    assert_eq!(reply.frame.header.command, 0x0b);
    assert_eq!(reply.frame.payload, [0x02, 0x00], "toggle, SUCCESS");

    let mut quiet = toggle.clone();
    quiet.disable_default_response = true;
    assert!(c.zigbee().send_raw_zcl(&quiet).await.unwrap().is_none());
    let _ = std::fs::remove_dir_all(dir);
}
