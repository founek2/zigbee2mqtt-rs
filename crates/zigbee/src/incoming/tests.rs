//! Incoming messages: linkquality of unconverted messages, global writes of the device, what
//! the host is asked for `advanced.elapsed`.

use std::sync::Arc;

use serde_json::{Value as Json, json};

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

/// zigbee-herdsman's `attributeKeyValue`: a temperature probe's non-value (0x8000) is `NaN`
/// (`null` in the message and the attribute cache), a calibration outside -25..25 is left out.
#[tokio::test]
async fn report_values_are_checked_like_herdsman() {
    let (c, _host) = core();
    let from = super::Source {
        nwk: REMOTE_NWK,
        endpoint: 1,
        lqi: 90,
        group: 0,
        broadcast: false,
    };
    // msTemperatureMeasurement report: measuredValue (int16) 0x8000
    c.handle_zcl(
        from,
        0x0402,
        &[0x18, 0x01, 0x0a, 0x00, 0x00, 0x29, 0x00, 0x80],
    );
    // hvacThermostat report: localTemp 2150, localTemperatureCalibration (int8) -30
    let thermostat = [
        0x18, 0x02, 0x0a, 0x00, 0x00, 0x29, 0x66, 0x08, 0x10, 0x00, 0x28, 0xe2,
    ];
    c.handle_zcl(from, 0x0201, &thermostat);
    let dev = c.device(REMOTE).expect("remote");
    let ep = dev.endpoint(1).expect("endpoint 1");
    let cached = |cluster, attribute| ep.cached_attribute(cluster, attribute).cloned();
    assert_eq!(
        cached("msTemperatureMeasurement", "measuredValue"),
        Some(Json::Null)
    );
    assert_eq!(cached("hvacThermostat", "localTemp"), Some(json!(2150)));
    assert_eq!(
        cached("hvacThermostat", "localTemperatureCalibration"),
        None
    );
}

/// zigbee-herdsman sends no default response to a broadcast (`!dataPayload.wasBroadcast`), a
/// group-addressed unicast still gets one (ember's `wasBroadcast` is only BROADCAST(_LOOPBACK)).
#[test]
fn no_default_response_to_a_broadcast() {
    use protocol::zcl::Header;
    // genOnOff toggle of a remote, default response enabled
    let toggle = Header {
        cluster_specific: true,
        reserved_frame_type: false,
        reserved_bits: 0,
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
        false
    ));
    assert!(!super::wants_default_response(
        &Clusters::default(),
        &toggle,
        0x0006,
        true
    ));
    let disabled = Header {
        disable_default_response: true,
        ..toggle.clone()
    };
    assert!(!super::wants_default_response(
        &Clusters::default(),
        &disabled,
        0x0006,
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
        reserved_frame_type: false,
        reserved_bits: 0,
        manufacturer_code: None,
        server_to_client: false,
        disable_default_response: false,
        seq: 7,
        command,
    };
    let wants = |h: &Header, cluster: u16| {
        super::wants_default_response(&Clusters::default(), h, cluster, false)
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
        reserved_frame_type: false,
        reserved_bits: 0,
        manufacturer_code: None,
        server_to_client: false,
        disable_default_response: false,
        seq: 7,
        command: 0,
    };
    let clusters = Clusters::new(&custom);
    assert!(!super::wants_default_response(
        &clusters, &start, 0xed00, false
    ));
    assert!(super::wants_default_response(
        &Clusters::default(),
        &start,
        0xed00,
        false
    ));
}

/// herdsman answers a frame it can't parse with a default response of the reason, also when the
/// device asks for none (that is for a success): a command it doesn't know, or one whose
/// payload it can't read. Not a broadcast, and it drops a Green Power frame. A global frame
/// whose payload fails to read without a ZCL status (an odd read) is a success, sent only
/// when asked for.
#[test]
fn unparsed_frames_get_a_default_response() {
    use protocol::zcl::Header;
    use protocol::zcl::status::{INVALID_FIELD, SUCCESS, UNSUP_COMMAND};
    let status = |cluster_specific: bool, command: u8, cluster: u16, broadcast: bool| {
        let header = Header {
            cluster_specific,
            reserved_frame_type: false,
            reserved_bits: 0,
            manufacturer_code: None,
            server_to_client: false,
            disable_default_response: true,
            seq: 7,
            command,
        };
        super::unparsed_status(&Clusters::default(), &header, cluster, broadcast, false)
    };
    // a global command, one of genOnOff's, and genLevelCtrl `move` cut short
    assert_eq!(status(false, 0x8a, 0x0406, false), Some(UNSUP_COMMAND));
    assert_eq!(status(true, 0xe7, 0x0006, false), Some(UNSUP_COMMAND));
    assert_eq!(status(true, 0x01, 0x0008, false), Some(INVALID_FIELD));
    assert_eq!(status(true, 0x01, 0x0008, true), None);
    assert_eq!(status(true, 0x00, 0x0021, false), None);

    // Livolo: a reserved frame type is no command herdsman knows; an odd read
    let mut livolo = protocol::zcl::Frame::parse(&[0x7a, 0xd1, 0xc7, 0x93])
        .unwrap()
        .header;
    let unparsed = |h: &Header, malformed| {
        super::unparsed_status(&Clusters::default(), h, 0x0001, false, malformed)
    };
    assert_eq!(unparsed(&livolo, false), Some(UNSUP_COMMAND));
    let read =
        protocol::zcl::Frame::parse(&[0x7c, 0xd2, 0x15, 0xd8, 0x00, 0x12, 0x0f, 0x05]).unwrap();
    assert!(super::malformed_global(&read.header, &read.payload));
    assert!(!super::malformed_global(&read.header, &read.payload[1..]));
    assert_eq!(unparsed(&read.header, true), None);
    livolo.reserved_frame_type = false;
    livolo.disable_default_response = false;
    assert_eq!(unparsed(&livolo, true), Some(SUCCESS));
}

const LUMI: Ieee = Ieee(0x54ef_4410_0065_4321);
const LUMI_NWK: u16 = 0x5e1f;

/// A Lumi device that is awake, with this `device.meta`, its coordinator and its host.
fn lumi_device(
    model: &str,
    meta: &Json,
) -> (Arc<Zigbee>, Arc<TestHost>, crate::test_support::Sleepy) {
    let record = json!({
        "id": 2, "type": "EndDevice", "ieeeAddr": LUMI, "nwkAddr": LUMI_NWK, "modelId": model,
        "epList": [1], "interviewCompleted": true, "meta": meta,
        "endpoints": {"1": {"epId": 1, "inClusterList": [0, 1030, 64704], "outClusterList": []}}
    });
    let sleepy = crate::test_support::Sleepy::default();
    sleepy.wake(true);
    let link = Some(sleepy.link());
    let (c, host) = crate::test_support::test_core_on("lumi", &[record], link);
    (c, host, sleepy)
}

const FROM_LUMI: super::Source = super::Source {
    nwk: LUMI_NWK,
    endpoint: 1,
    lqi: 90,
    group: 0,
    broadcast: false,
};

/// Lets what was spawned run (the clock is paused).
async fn settle() {
    tokio::time::sleep(std::time::Duration::from_millis(500)).await;
}

/// The FP400 syncs its attributes with the global command 0x8A, which herdsman doesn't know: the
/// converters get the frame as `raw`. Its definition has `skipDefaultResponse`, another device
/// gets UNSUP_COMMAND.
#[tokio::test(start_paused = true)]
async fn an_unknown_global_command_is_a_raw_message() {
    use protocol::zcl::cmd::DEFAULT_RSP;
    // manufacturer specific, server to client, no default response; a bitmap8 occupancy of 1
    let frame = [0x1c, 0x5f, 0x11, 7, 0x8a, 0, 0, 0x18, 1];
    let answers = async |model: &str| {
        let (c, host, sleepy) = lumi_device(model, &json!({}));
        c.handle_zcl(FROM_LUMI, 0x0406, &frame);
        settle().await;
        let answers: Vec<Vec<u8>> = (sleepy.take_delivered().into_iter())
            .filter(|f| f[4] == DEFAULT_RSP)
            .map(|f| f[3..].to_vec())
            .collect();
        (published(&host, LUMI), answers)
    };
    let (state, sent) = answers("lumi.models.4447_8295").await;
    assert_eq!(state[0]["occupancy_1"], true);
    assert!(sent.is_empty(), "{sent:?}");
    let (_, sent) = answers("lumi.sensor_ht.agl001").await;
    assert_eq!(sent, [[7, DEFAULT_RSP, 0x8a, 0x81]]);
}

/// The W100's definition hears about its options that changed, and of a new network address
/// (`deviceNetworkAddressChanged`, before the announce). The read of 0x0175 on an announce tells
/// it the firmware: refused with UNSUPPORTED_ATTRIBUTE, `w100HaMode` is undefined again.
#[tokio::test(start_paused = true)]
async fn the_definition_hears_about_addresses_and_options() {
    const READ: u8 = 0x00;
    let meta = json!({"w100HaMode": "ON", "w100PmtsdCleared": true});
    let (c, _host, sleepy) = lumi_device("lumi.sensor_ht.agl001", &meta);
    // the Lumi frames delivered, without the header of 5 bytes but for the command
    let sent = || -> Vec<(u8, Vec<u8>)> {
        (sleepy.take_delivered().into_iter())
            .map(|f| (f[3], f[4..].to_vec()))
            .collect()
    };
    c.device_options_changed(LUMI, &option_set("retain"));
    settle().await;
    assert_eq!(sent(), []);
    c.device_options_changed(LUMI, &option_set("setpoint_step"));
    settle().await;
    // a Write of 0x0175 (uint16): steps of 0.5 degrees
    let write = vec![protocol::zcl::cmd::WRITE, 0x75, 0x01, 0x21, 50, 0];
    assert_eq!(sent()[0].1, write);

    // once that timed out, it announces itself: the firmware is looked for
    tokio::time::sleep(std::time::Duration::from_mins(5)).await;
    sent();
    c.on_device_announce(LUMI_NWK, LUMI);
    settle().await;
    let announced = sent();
    let (seq, read) = &announced[0];
    assert_eq!(*read, [READ, 0x75, 0x01]);
    let refused = [0x1c, 0x5f, 0x11, *seq, 0x01, 0x75, 0x01, 0x86];
    c.handle_zcl(FROM_LUMI, 0xfcc0, &refused);
    settle().await;
    assert!(!c.device(LUMI).unwrap().meta.contains_key("w100HaMode"));

    // a new address: restored before that
    let (c, _host, sleepy) = lumi_device("lumi.sensor_ht.agl001", &json!({}));
    c.on_device_announce(LUMI_NWK + 1, LUMI);
    settle().await;
    assert_eq!(sleepy.take_delivered()[0][4..], [READ, 0x72, 0x01]);
}

/// The change that sets the option `key`, unset before.
fn option_set(key: &str) -> devices::OptionsChange {
    let to = serde_json::Map::from_iter([(key.to_string(), serde_json::Value::Bool(true))]);
    devices::OptionsChange {
        from: serde_json::Map::new(),
        to,
    }
}

/// Livolo's reports reach the converters as `raw` messages, as herdsman can't parse them: a
/// frame of the reserved frame type 2 (the TI0001-socket's state) and an old switch's read
/// whose attribute list has an odd length (the TI0001's two channels).
#[tokio::test]
async fn livolo_frames_are_raw_messages() {
    const SOCKET: Ieee = Ieee(0x0012_4b00_1803_93c7);
    const SWITCH: Ieee = Ieee(0x0012_4b00_1805_0f12);
    let record = |ieee: Ieee, nwk: u16, model: &str| {
        json!({
            "id": nwk, "type": "Router", "ieeeAddr": ieee, "nwkAddr": nwk, "modelId": model,
            "epList": [6], "interviewCompleted": true, "meta": {},
            "endpoints": {"6": {"epId": 6, "inClusterList": [0, 1, 6, 8], "outClusterList": []}}
        })
    };
    let (c, host) = test_core(
        "livolo",
        &[
            record(SOCKET, 0x4b01, "TI0001-socket"),
            record(SWITCH, 0x4b02, "TI0001          "),
        ],
    );
    let from = |nwk| super::Source {
        nwk,
        endpoint: 6,
        lqi: 90,
        group: 0,
        broadcast: false,
    };
    let on = [122, 209, 199, 147, 3, 24, 0, 75, 18, 0, 7, 1, 6, 1, 1, 11];
    c.handle_zcl(from(0x4b01), 0x0001, &on);
    assert_eq!(published(&host, SOCKET)[0]["state"], "ON");
    let both = [124, 210, 21, 216, 0, 18, 15, 5, 24, 0, 75, 18, 0, 34, 0, 3];
    c.handle_zcl(from(0x4b02), 0x0001, &both);
    let state = &published(&host, SWITCH)[0];
    assert_eq!(
        (&state["state_left"], &state["state_right"]),
        (&json!("ON"), &json!("ON"))
    );
}

/// zigbee-herdsman answers a device's read request and emits it as a `read` message too
/// (`Controller.onZclPayload`), so the device was seen.
#[tokio::test(start_paused = true)]
async fn a_read_request_is_a_read_message() {
    let (c, host) = core();
    let from = super::Source {
        nwk: 59453,
        endpoint: 1,
        lqi: 90,
        group: 0,
        broadcast: false,
    };
    // global, client to server; read genTime localTime (0x0007) and 0x7777
    c.handle_zcl(from, 0x000a, &[0x00, 0x07, 0x00, 0x07, 0x00, 0x77, 0x77]);
    settle().await;
    assert!(c.device(IEEE).unwrap().last_seen.is_some());
    let events = host.take_events();
    assert!(
        events
            .iter()
            .any(|e| matches!(e, crate::CoreEvent::DeviceSeen { ieee } if *ieee == IEEE)),
        "{events:?}"
    );
}
