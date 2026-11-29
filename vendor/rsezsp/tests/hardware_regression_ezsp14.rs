//! Regression tests built from captured EZSP 14 hardware behaviour.
//!
//! The companion of `hardware_regression.rs` for newer firmware: each capture
//! is a frame that rsezsp 0.1.1 decoded wrongly or refused on this NCP.
//!
//! Hardware: `EmberZNet` 8.0.2, EZSP 14, stack version 0x8020 (captured with
//! `RUST_LOG=debug` by zigbee2mqtt-rs; the dongle model was not recorded).

// the shared `callback` helper is not a #[test], where `expect` is allowed anyway
#![allow(clippy::expect_used)]

use rsezsp::ezsp::callback::Callback;
use rsezsp::ezsp::codec::{EzspDecode, Reader};
use rsezsp::ezsp::command::{SetManufacturerCodeResponse, VersionResponse};
use rsezsp::ezsp::frame::{HeaderFormat, parse};
use rsezsp::ezsp::{FrameId, ProtocolVersion};
use rsezsp::types::status::SlStatus;

const V14: ProtocolVersion = ProtocolVersion::new(0x0e);

fn callback(received: &[u8]) -> Callback {
    let frame = parse(received, HeaderFormat::Extended).expect("parses");
    assert!(frame.control.is_callback);
    Callback::decode(frame.frame_id, frame.parameters, V14).expect("decodes")
}

#[test]
fn the_ncp_negotiates_ezsp_fourteen() {
    // Received: [1, 128, 1, 0, 0, 14, 2, 32, 128]  extended header, v14, 0x8020
    let received = [1, 128, 1, 0, 0, 14, 2, 32, 128];
    let frame = parse(&received, HeaderFormat::Extended).expect("parses");
    let mut reader = Reader::new(frame.parameters, V14);
    let response = VersionResponse::decode(&mut reader).expect("decodes");
    assert_eq!(response.protocol_version, V14);
    assert_eq!(response.stack_version, 0x8020);
}

#[test]
fn set_manufacturer_code_answers_with_a_status() {
    // rsezsp 0.1.1 expected no parameters and failed with
    // "4 bytes left after decoding the response to frame 0x0015".
    let received = [9, 128, 1, 21, 0, 0, 0, 0, 0];
    let frame = parse(&received, HeaderFormat::Extended).expect("parses");
    assert_eq!(frame.frame_id, FrameId::SET_MANUFACTURER_CODE);
    let mut reader = Reader::new(frame.parameters, V14);
    let response = SetManufacturerCodeResponse::decode(&mut reader).expect("decodes");
    assert_eq!(response.status, Some(SlStatus::OK));
    assert!(reader.is_empty());
}

#[test]
fn network_up_is_sl_status_0x0015() {
    // stackStatusHandler right after networkInit on a stored network. rsezsp
    // 0.1.1 named 0x0b13 as NETWORK_UP, so the network never came up.
    let Callback::StackStatus { status } = callback(&[20, 144, 1, 25, 0, 21, 0, 0, 0]) else {
        panic!("expected a stack status");
    };
    assert_eq!(status, SlStatus::NETWORK_UP);
    assert!(status.is_network_up());
}

#[test]
fn an_incoming_message_carries_the_rx_packet_info() {
    // A genBasic read-attributes response (zclVersion = 3) from 0x5c0e. The
    // EZSP 13 layout read the sender as 0x0000 and the payload as empty.
    let received = [
        27, 144, 1, 69, 0, 0, 4, 1, 0, 0, 1, 1, 64, 1, 0, 0, 65, 14, 92, 0, 0, 0, 0, 0, 0, 0, 0,
        255, 255, 92, 179, 159, 68, 22, 0, 8, 8, 1, 1, 0, 0, 0, 32, 3,
    ];
    let Callback::IncomingMessage {
        aps_frame,
        last_hop_lqi,
        last_hop_rssi,
        sender,
        binding_index,
        address_index,
        payload,
        ..
    } = callback(&received)
    else {
        panic!("expected an incoming message");
    };
    assert_eq!(sender.0, 0x5c0e);
    assert_eq!(
        (aps_frame.profile_id, aps_frame.cluster_id),
        (0x0104, 0x0000)
    );
    assert_eq!((last_hop_lqi, last_hop_rssi), (92, -77));
    assert_eq!((binding_index, address_index), (0xff, 0xff));
    assert_eq!(payload, [8, 1, 1, 0, 0, 0, 32, 3]);
}

#[test]
fn a_message_sent_report_leads_with_its_status() {
    let sent = |received: &[u8]| {
        let Callback::MessageSent {
            index_or_destination,
            message_tag,
            status,
            payload,
            ..
        } = callback(received)
        else {
            panic!("expected a message-sent report");
        };
        assert!(payload.is_empty(), "message-tag-only policy");
        (index_or_destination, message_tag, status)
    };
    // delivered to 0x5c0e, tag 1
    let delivered = [
        27, 144, 1, 63, 0, 0, 0, 0, 0, 0, 14, 92, 4, 1, 0, 0, 1, 1, 64, 16, 0, 0, 123, 1, 0, 0,
    ];
    assert_eq!(sent(&delivered), (0x5c0e, 1, SlStatus::OK));
    // not delivered to 0x7275 (SL_STATUS_ZIGBEE_DELIVERY_FAILED), tag 4
    let failed = [
        30, 144, 1, 63, 0, 2, 12, 0, 0, 0, 117, 114, 4, 1, 0, 0, 1, 1, 64, 16, 0, 0, 126, 4, 0, 0,
    ];
    assert_eq!(sent(&failed), (0x7275, 4, SlStatus(0x0c02)));
}
