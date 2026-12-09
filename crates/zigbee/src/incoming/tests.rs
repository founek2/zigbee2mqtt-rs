//! Incoming messages: linkquality of unconverted messages, global writes of the device, what
//! the host is asked for `advanced.elapsed`.

use std::sync::Arc;

use serde_json::json;

use crate::test_support::{TestHost, test_core};
use crate::{Host, Zigbee};
use devices::{MessageType, Payload, ZclMessage};
use protocol::types::{EntityId, Ieee};

/// A Nous E8 smoke sensor (Tuya TS0601)
const IEEE: Ieee = Ieee(0xc4d8_c8ff_fe12_1215);

/// A Paulmann 500.67 remote
const REMOTE: Ieee = Ieee(0x0017_8801_00c0_ffee);
const REMOTE_NWK: u16 = 0x2b2b;

fn core() -> (Arc<Zigbee>, Arc<TestHost>) {
    let record = json!({
        "id": 2, "type": "EndDevice", "ieeeAddr": IEEE, "nwkAddr": 59453,
        "manufName": "_TZE284_0zaf1cr8", "modelId": "TS0601", "epList": [1],
        "endpoints": {}, "interviewCompleted": true, "meta": {}
    });
    let remote = json!({
        "id": 3, "type": "EndDevice", "ieeeAddr": REMOTE, "nwkAddr": REMOTE_NWK,
        "modelId": "RemoteControl", "epList": [1],
        "endpoints": {}, "interviewCompleted": true, "meta": {}
    });
    test_core("incoming", &[record, remote])
}

/// The updates the core published for `ieee`.
fn published(host: &TestHost, ieee: Ieee) -> Vec<Payload> {
    (host.take_published().into_iter())
        .filter_map(|(id, state)| (id == EntityId::Device(ieee)).then_some(state))
        .collect()
}

/// The genBasic heartbeat the E8 sends every ~4 hours: no converter handles it.
fn heartbeat(linkquality: u8) -> ZclMessage {
    ZclMessage {
        cluster: "genBasic".into(),
        msg_type: MessageType::AttributeReport,
        endpoint: 1,
        data: Payload::from_iter([
            ("appVersion".to_string(), json!(67)),
            ("65506".to_string(), json!(31)),
            ("65508".to_string(), json!(0)),
        ]),
        linkquality,
        tsn: 1,
        raw: vec![],
        group_id: 0,
    }
}

#[tokio::test]
async fn message_without_converted_payload_still_records_linkquality() {
    let (c, host) = core();
    let state = || host.state(EntityId::Device(IEEE));
    c.process_message(IEEE, heartbeat(216));
    assert_eq!(state()["linkquality"], 216);
    assert_eq!(published(&host, IEEE)[0]["linkquality"], 216);
    // a later message updates it
    c.process_message(IEEE, heartbeat(120));
    assert_eq!(state()["linkquality"], 120);
}

/// zigbee2mqtt receive.ts publishes `elapsed` only for a message it publishes: the heartbeat
/// converts to nothing (not `converted`) but has a cluster zigbee2mqtt handles, so the host
/// decides with `last_seen`.
#[tokio::test]
async fn the_host_is_asked_for_elapsed_with_what_was_converted() {
    let (c, host) = core();
    c.process_message(IEEE, heartbeat(216));
    assert_eq!(host.elapsed_asked(), [(IEEE, false, true)]);
}

/// A global write command of the device (the scene buttons of Paulmann remotes write genBasic
/// attribute 0x4005) is zigbee-herdsman's `write` message, its records decoded like a report.
#[tokio::test]
async fn write_command_is_a_write_message() {
    let (c, host) = core();
    let from = super::Source {
        nwk: REMOTE_NWK,
        endpoint: 1,
        lqi: 90,
        group: 0,
        broadcast: false,
    };
    // global, client to server, no default response; write: attribute 0x4005, uint8, 3
    c.handle_zcl(from, 0x0000, &[0x10, 0x01, 0x02, 0x05, 0x40, 0x20, 0x03]);
    assert_eq!(published(&host, REMOTE)[0]["action"], "scene_3");
}

/// zigbee-herdsman sends no default response to a broadcast (`!dataPayload.wasBroadcast`), a
/// group-addressed unicast still gets one (ember's `wasBroadcast` is only BROADCAST(_LOOPBACK)).
#[test]
fn no_default_response_to_a_broadcast() {
    use protocol::zcl::Header;
    // genOnOff toggle of a remote, default response enabled
    let toggle = Header {
        cluster_specific: true,
        manufacturer_code: None,
        server_to_client: false,
        disable_default_response: false,
        seq: 7,
        command: 0x02,
    };
    assert!(super::wants_default_response(&toggle, 0x0006, false, false));
    assert!(!super::wants_default_response(&toggle, 0x0006, true, false));
    let disabled = Header {
        disable_default_response: true,
        ..toggle.clone()
    };
    assert!(!super::wants_default_response(
        &disabled, 0x0006, false, false
    ));
}
