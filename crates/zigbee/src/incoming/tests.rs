//! Incoming messages: linkquality of unconverted messages, global writes of the device, what
//! the host is asked for `advanced.elapsed`.

use std::sync::Arc;

use serde_json::json;

use crate::test_support::{TestHost, test_core};
use crate::{Host, Zigbee};
use devices::{MessageType, Payload, ZclMessage};
use protocol::types::{EntityId, Ieee};
use protocol::zcl::Clusters;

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
    assert!(super::wants_default_response(
        &Clusters::default(),
        &toggle,
        0x0006,
        false,
        false
    ));
    assert!(!super::wants_default_response(
        &Clusters::default(),
        &toggle,
        0x0006,
        true,
        false
    ));
    let disabled = Header {
        disable_default_response: true,
        ..toggle.clone()
    };
    assert!(!super::wants_default_response(
        &Clusters::default(),
        &disabled,
        0x0006,
        false,
        false
    ));
    // the poll control check-in is answered with `checkinRsp`
    let check_in = Header {
        server_to_client: true,
        command: 0x00,
        ..toggle.clone()
    };
    assert!(!super::wants_default_response(
        &Clusters::default(),
        &check_in,
        0x0020,
        false,
        false
    ));
}

/// zigbee-herdsman sends no default response to a command that has a response in its table
/// (`command.response === undefined` in `Device.onZclData`): a keypad's IAS ACE `arm` (answered
/// with `armRsp`), `getPanelStatus`, an OTA `queryDeviceSpecificFileRequest`; `emergency` has
/// none and gets one, and so does a response command (server to client) of the same ID.
#[test]
fn no_default_response_to_a_command_with_a_response() {
    use protocol::zcl::Header;
    const IAS_ACE: u16 = 0x0501;
    let command = |command: u8| Header {
        cluster_specific: true,
        manufacturer_code: None,
        server_to_client: false,
        disable_default_response: false,
        seq: 7,
        command,
    };
    let wants = |h: &Header, cluster: u16| {
        super::wants_default_response(&Clusters::default(), h, cluster, false, false)
    };
    // arm, getPanelStatus
    assert!(!wants(&command(0x00), IAS_ACE));
    assert!(!wants(&command(0x07), IAS_ACE));
    // emergency
    assert!(wants(&command(0x02), IAS_ACE));
    // queryNextImageRequest, queryDeviceSpecificFileRequest
    assert!(!wants(&command(0x01), protocol::ota::CLUSTER));
    assert!(!wants(&command(0x08), protocol::ota::CLUSTER));
    let response = Header {
        server_to_client: true,
        ..command(0x00)
    };
    assert!(wants(&response, IAS_ACE));
}

/// herdsman `implicitCheckin`: a write that a sleeping device (genPollCtrl, so its requests wait
/// a day) couldn't take waits for it, and goes out when the device sends something: not a
/// genPollCtrl frame (its check-in has its own answer, see `poll_control`), but any other.
#[tokio::test(start_paused = true)]
async fn a_sleeping_device_gets_its_requests_when_heard_from() {
    use crate::request::ZclRequest;
    use crate::test_support::{Sleepy, test_core_on};
    use protocol::zcl::cmd;

    const SENSOR: Ieee = Ieee(0x0015_8d00_0aaa_bbbb);
    let record = json!({
        "id": 2, "type": "EndDevice", "ieeeAddr": SENSOR, "nwkAddr": 0x1234,
        "modelId": "RemoteControl", "epList": [1], "interviewCompleted": true, "meta": {},
        "endpoints": {"1": {"epId": 1, "inClusterList": [0, 32], "outClusterList": []}}
    });
    let sleepy = Sleepy::default();
    let (c, _host) = test_core_on("sleepy", &[record], Some(sleepy.link()));
    assert_eq!(c.lock().pending.timeout(SENSOR), 86_400_000);
    let settle = || async {
        for _ in 0..20 {
            tokio::task::yield_now().await;
        }
    };
    // genOnOff write `onTime` (0x4001, uint16 10), no response waited for
    let payload = vec![0x01, 0x40, 0x21, 0x0a, 0x00];
    let write = ZclRequest::global(0x1234, 1, 0x0006, cmd::WRITE, payload).wait(false);
    let request = tokio::spawn({
        let c = c.clone();
        async move { c.zcl_exchange(write).await }
    });
    settle().await;
    assert!(c.lock().pending.has_pending(SENSOR));
    sleepy.wake(true);
    let from = super::Source {
        nwk: 0x1234,
        endpoint: 1,
        lqi: 100,
        group: 0,
        broadcast: false,
    };
    // genPollCtrl report: checkinInterval (uint32) 14400
    c.handle_zcl(
        from,
        0x0020,
        &[0x18, 0x05, 0x0a, 0x00, 0x00, 0x23, 0x40, 0x38, 0x00, 0x00],
    );
    settle().await;
    assert!(sleepy.take_delivered().is_empty());
    assert!(!request.is_finished());
    // genBasic report: appVersion (uint8) 3
    c.handle_zcl(from, 0x0000, &[0x18, 0x06, 0x0a, 0x01, 0x00, 0x20, 0x03]);
    settle().await;
    let delivered = sleepy.take_delivered();
    assert_eq!(delivered.len(), 1);
    assert_eq!(
        delivered[0][2..],
        [cmd::WRITE, 0x01, 0x40, 0x21, 0x0a, 0x00]
    );
    assert!(matches!(request.await.unwrap(), Ok(None)));
    assert!(!c.lock().pending.has_pending(SENSOR));
}

/// A Tuya TS0043 button press is genOnOff `tuyaAction` (0xfd), a command of the genOnOff its
/// definition extends (`tuyaBase()` adds `addTuyaGenOnOffCluster()`): decoded with the device's
/// custom clusters. A device whose definition lacks the cluster gets it as `raw`, as
/// zigbee-herdsman can't parse it.
#[tokio::test]
async fn custom_cluster_commands_are_decoded_with_the_devices_clusters() {
    const BUTTONS: Ieee = Ieee(0xa4c1_3800_0000_0043);
    let record = |ieee: Ieee, nwk: u16, model: &str| {
        json!({
            "id": nwk, "type": "EndDevice", "ieeeAddr": ieee, "nwkAddr": nwk,
            "manufName": "_TZ3000_bi6lpsew", "modelId": model, "epList": [1, 2, 3],
            "endpoints": {}, "interviewCompleted": true, "meta": {}
        })
    };
    let (c, host) = test_core("tuya-action", &[record(BUTTONS, 0x4343, "TS0043")]);
    let from = |endpoint| super::Source {
        nwk: 0x4343,
        endpoint,
        lqi: 90,
        group: 0,
        broadcast: false,
    };
    // cluster specific, client to server, no default response; tuyaAction value 1 (double)
    c.handle_zcl(from(2), 0x0006, &[0x11, 0x05, 0xfd, 0x01, 0x00]);
    assert_eq!(published(&host, BUTTONS)[0]["action"], "2_double");

    let without = super::super::cluster_commands::parse_cluster_command(
        &Clusters::default(),
        0x0006,
        &protocol::zcl::Frame::parse(&[0x11, 0x05, 0xfd, 0x01, 0x00])
            .unwrap()
            .header,
        &[0x01, 0x00],
    );
    assert!(without.is_none(), "raw without the custom cluster");
}

/// A command of a custom cluster with a `response` gets that response, no default response.
#[test]
fn no_default_response_to_a_custom_command_with_a_response() {
    use protocol::zcl::{CustomCluster, Header};
    let custom = [
        CustomCluster::new(0xed00, "zosungIRTransmit", &[], None).with_commands(
            json!({"zosungSendIRCode00": {"name": "zosungSendIRCode00", "ID": 0, "response": 1,
                                          "parameters": []}}),
            json!({}),
        ),
    ];
    let start = Header {
        cluster_specific: true,
        manufacturer_code: None,
        server_to_client: false,
        disable_default_response: false,
        seq: 7,
        command: 0,
    };
    let clusters = Clusters::new(&custom);
    assert!(!super::wants_default_response(
        &clusters, &start, 0xed00, false, false
    ));
    assert!(super::wants_default_response(
        &Clusters::default(),
        &start,
        0xed00,
        false,
        false
    ));
}
