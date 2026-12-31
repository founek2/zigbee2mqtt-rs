//! `Ncp::wait_readable`: a cancel-safe wait for the NCP, processed by the next
//! `poll` / `command`.
//!
//! These need a transport the test can still feed after `Ncp::connect` has
//! taken it, so that "nothing has arrived yet" and "now it has" happen in that
//! order, and one whose writes can be inspected, so that "the wait wrote
//! nothing" can be checked.

#![allow(clippy::expect_used, reason = "a test fails loudly on what it expects")]

use std::time::Duration;

use rsezsp::ezsp::callback::Callback;
use rsezsp::ezsp::command::GetEui64;

mod support;
use support::{DEVICE, Harness, ash_data, eui64_response};

fn stack_status(sequence: u8, status: u8) -> Vec<u8> {
    vec![sequence, 0x90, 0x01, 0x19, 0x00, status]
}

fn status(code: u8) -> Callback {
    Callback::StackStatus {
        status: rsezsp::SlStatus(code.into()),
    }
}

#[tokio::test]
async fn a_cancelled_wait_loses_nothing() {
    let mut h = Harness::connected().await;
    // Nothing has arrived: the wait pends, and is abandoned like a `select!`
    // abandons the losing branch.
    let waited = tokio::time::timeout(Duration::from_millis(20), h.ncp.wait_readable()).await;
    assert!(waited.is_err(), "an idle wait must pend, not return");

    h.arrive(ash_data(2, 2, stack_status(0x40, 0x90)));
    h.ncp.wait_readable().await.expect("reads");
    let callbacks = h.ncp.poll(Duration::ZERO).await.expect("polls");
    assert_eq!(callbacks, vec![status(0x90)]);
}

#[tokio::test]
async fn the_wait_writes_nothing_and_the_poll_acknowledges() {
    let mut h = Harness::connected().await;
    h.arrive(ash_data(2, 2, stack_status(0x40, 0x90)));
    let before = h.written_len();

    h.ncp.wait_readable().await.expect("reads");
    assert_eq!(
        h.written_len(),
        before,
        "waiting must not write: a write is what cannot be cancelled"
    );

    let callbacks = h.ncp.poll(Duration::ZERO).await.expect("polls");
    assert_eq!(callbacks, vec![status(0x90)]);
    assert!(h.written_len() > before, "the frame must be acknowledged");
}

#[tokio::test]
async fn a_wait_returns_at_once_while_bytes_are_unprocessed() {
    let mut h = Harness::connected().await;
    h.arrive(ash_data(2, 2, stack_status(0x40, 0x90)));
    h.ncp.wait_readable().await.expect("reads");
    // Nothing more will arrive, so this only returns if it does not read.
    tokio::time::timeout(Duration::from_millis(20), h.ncp.wait_readable())
        .await
        .expect("returns without reading")
        .expect("ok");
    let callbacks = h.ncp.poll(Duration::ZERO).await.expect("polls");
    assert_eq!(callbacks, vec![status(0x90)]);
}

#[tokio::test]
async fn a_frame_split_across_waits_is_reassembled() {
    let mut h = Harness::connected().await;
    let frame = ash_data(2, 2, stack_status(0x40, 0x90));
    let (first, second) = frame.split_at(frame.len() / 2);

    h.arrive(first.to_vec());
    h.ncp.wait_readable().await.expect("reads");
    let callbacks = h.ncp.poll(Duration::ZERO).await.expect("polls");
    assert!(callbacks.is_empty(), "half a frame is not a callback yet");

    h.arrive(second.to_vec());
    h.ncp.wait_readable().await.expect("reads");
    let callbacks = h.ncp.poll(Duration::ZERO).await.expect("polls");
    assert_eq!(callbacks, vec![status(0x90)]);
}

#[tokio::test]
async fn a_command_processes_bytes_the_wait_read_first() {
    let mut h = Harness::connected().await;
    // A callback read by the wait but not yet processed, then a command.
    h.arrive(ash_data(2, 2, stack_status(0x40, 0x90)));
    h.ncp.wait_readable().await.expect("reads");
    h.arrive(ash_data(3, 3, eui64_response(2, DEVICE)));

    let response = h.ncp.command(GetEui64).await.expect("getEui64");
    assert_eq!(response.eui64, DEVICE);
    assert_eq!(
        h.ncp.take_callbacks(),
        vec![status(0x90)],
        "the callback read before the command must not be lost"
    );
}

#[tokio::test]
async fn poll_zero_with_nothing_read_returns_empty() {
    let mut h = Harness::connected().await;
    let callbacks = tokio::time::timeout(Duration::from_millis(20), h.ncp.poll(Duration::ZERO))
        .await
        .expect("does not wait")
        .expect("polls");
    assert_eq!(callbacks, [] as [Callback; 0]);
}
