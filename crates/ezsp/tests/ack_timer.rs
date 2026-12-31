//! zigbee-herdsman's ASH acknowledgement timer, over a transport: a frame the NCP didn't
//! acknowledge is resent when the timer expires, as `ash.ts` `sendExec` does.

#![allow(clippy::expect_used, reason = "a test fails loudly on what it expects")]

use std::time::Duration;

use rsezsp::ash::{AshFrame, encode};
use rsezsp::ezsp::command::GetEui64;

mod support;
use support::{DEVICE, Harness, ash_data, eui64_response};

/// The host's `getEui64`, its third frame, as sent first and as resent.
fn get_eui64(retransmit: bool) -> Vec<u8> {
    encode(&AshFrame::Data {
        frame_num: 2,
        ack_num: 2,
        retransmit,
        payload: vec![2, 0x00, 0x01, 0x26, 0x00],
    })
    .expect("encodes")
}

/// Where `needle` occurs in `haystack`.
fn positions(haystack: &[u8], needle: &[u8]) -> Vec<usize> {
    haystack
        .windows(needle.len())
        .enumerate()
        .filter_map(|(at, window)| (window == needle).then_some(at))
        .collect()
}

// the clock is paused: the timer expires as soon as nothing else can run
#[tokio::test(start_paused = true)]
async fn a_frame_the_ncp_lost_is_resent_and_then_answered() {
    let mut h = Harness::connected().await;
    let ncp = h.remote();
    let start = tokio::time::Instant::now();
    let script = async {
        // CONFIG_ACK_TIME_INIT: nothing is resent before 800 ms
        tokio::time::sleep(Duration::from_millis(799)).await;
        let written = ncp.written();
        assert_eq!(positions(&written, &get_eui64(false)).len(), 1);
        assert!(positions(&written, &get_eui64(true)).is_empty());

        tokio::time::sleep(Duration::from_millis(1)).await;
        let written = ncp.written();
        assert_eq!(positions(&written, &get_eui64(true)).len(), 1, "resent");
        ncp.arrive(ash_data(2, 3, eui64_response(2, DEVICE)));
    };
    let (response, ()) = tokio::join!(h.ncp.command(GetEui64), script);
    assert_eq!(response.expect("answered").eui64, DEVICE);
    assert_eq!(start.elapsed(), Duration::from_millis(800));
    assert_eq!(h.ncp.fault(), None);
}
