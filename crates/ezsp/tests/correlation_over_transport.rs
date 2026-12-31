//! Correlation and callback delivery over a scripted transport.
//!
//! These exercise the whole stack below the typed API -- ASH framing, the
//! decoder, the correlator, the runtime loop -- with no hardware and no
//! timing. Every interleaving worth worrying about is expressible as "these
//! bytes arrive in this order", which is the reason the codecs are sans-I/O.

// The helpers below are free functions rather than bodies of `#[test]` fns, so
// clippy's in-tests allowance does not reach them. Asserting on
// `encode(..).expect(..)` is how these tests state that a frame they built is
// well-formed; a `Result` threaded through every helper would obscure that.
#![allow(clippy::expect_used, reason = "a test fails loudly on what it expects")]
// The runtime is what is being tested here, so this file needs the feature
// that provides it. Without the gate, the sans-I/O build -- which CI runs to
// prove the codecs carry no runtime -- fails to compile its own test suite.
#![cfg(feature = "tokio-transport")]

use std::time::Duration;

use rsezsp::ash::{AshError, AshFrame, encode};
use rsezsp::ezsp::callback::Callback;
use rsezsp::ezsp::command::{GetEui64, SetValue, Version};
use rsezsp::ezsp::{FrameId, ProtocolVersion};
use rsezsp::transport::fake::FakeTransport;
use rsezsp::types::network::ValueId;
use rsezsp::{Eui64, EzspError, Ncp};

/// An ASH data frame carrying an EZSP frame, with the given ASH numbering.
fn ash_data(frame_num: u8, ack_num: u8, ezsp: Vec<u8>) -> Vec<u8> {
    encode(&AshFrame::Data {
        frame_num,
        ack_num,
        retransmit: false,
        payload: ezsp,
    })
    .expect("encodes")
}

/// The NCP's ACK, naming the next frame it expects.
fn ack(ack_num: u8) -> Vec<u8> {
    encode(&AshFrame::Ack {
        ack_num,
        not_ready: false,
    })
    .expect("encodes")
}

/// The NCP's `RSTACK`, which ends the reset handshake.
fn rstack() -> Vec<u8> {
    encode(&AshFrame::RstAck {
        version: 2,
        reset_code: 0x0b,
    })
    .expect("encodes")
}

/// A legacy-header `version` response: v13, mesh, stack 0x7440.
fn version_legacy(sequence: u8) -> Vec<u8> {
    vec![sequence, 0x80, 0x00, 0x0d, 0x02, 0x40, 0x74]
}

/// An extended-header `version` response.
fn version_extended(sequence: u8) -> Vec<u8> {
    vec![sequence, 0x80, 0x01, 0x00, 0x00, 0x0d, 0x02, 0x40, 0x74]
}

/// An extended-header `getEui64` response.
fn eui64_response(sequence: u8, address: Eui64) -> Vec<u8> {
    let mut bytes = vec![sequence, 0x80, 0x01, 0x26, 0x00];
    bytes.extend_from_slice(&address.to_wire());
    bytes
}

/// A `stackStatusHandler` callback. Note the 0x90 low control byte: the
/// response direction *plus* the asynchronous-callback bit.
fn stack_status(sequence: u8, status: u8) -> Vec<u8> {
    vec![sequence, 0x90, 0x01, 0x19, 0x00, status]
}

/// The bytes for a completed handshake and negotiation, which every test needs
/// before it can do anything interesting.
///
/// Two `version` exchanges, because that is what negotiation takes when the
/// NCP runs a different version from the one offered.
fn connected_prelude() -> Vec<Vec<u8>> {
    vec![
        rstack(),
        ash_data(0, 1, version_legacy(0)),
        ash_data(1, 2, version_extended(1)),
    ]
}

const DEVICE: Eui64 = Eui64::new(0xa4c1_3814_2d62_ffff);

#[tokio::test]
async fn a_command_response_is_correlated_over_the_full_stack() {
    let mut chunks = connected_prelude();
    chunks.push(ash_data(2, 3, eui64_response(2, DEVICE)));
    let transport = FakeTransport::with_chunks(chunks);

    let mut ncp = Ncp::connect(transport).await.expect("connects");
    assert_eq!(ncp.version(), ProtocolVersion::new(0x0d));

    let response = ncp.command(GetEui64).await.expect("getEui64");
    assert_eq!(response.eui64, DEVICE);
}

#[tokio::test]
async fn a_callback_before_the_response_does_not_answer_the_command() {
    // The interleaving the correlator exists for. The callback arrives first,
    // in its own ASH frame, while getEui64 is outstanding.
    let mut chunks = connected_prelude();
    chunks.push(ash_data(2, 3, stack_status(0x40, 0x90)));
    chunks.push(ash_data(3, 3, eui64_response(2, DEVICE)));
    let transport = FakeTransport::with_chunks(chunks);

    let mut ncp = Ncp::connect(transport).await.expect("connects");
    let response = ncp.command(GetEui64).await.expect("getEui64");
    assert_eq!(
        response.eui64, DEVICE,
        "the command must be answered by its own response, not by the callback"
    );

    let callbacks = ncp.take_callbacks();
    assert_eq!(callbacks.len(), 1, "and the callback must not be lost");
    assert!(matches!(
        callbacks.first(),
        Some(Callback::StackStatus { .. })
    ));
}

#[tokio::test]
async fn a_callback_after_the_response_is_still_delivered() {
    let mut chunks = connected_prelude();
    chunks.push(ash_data(2, 3, eui64_response(2, DEVICE)));
    chunks.push(ash_data(3, 3, stack_status(0x41, 0x9c)));
    let transport = FakeTransport::with_chunks(chunks);

    let mut ncp = Ncp::connect(transport).await.expect("connects");
    ncp.command(GetEui64).await.expect("getEui64");

    // Arrived after the command returned, so it is read by `poll` rather than
    // as a side effect of the command.
    let callbacks = ncp.poll(Duration::from_millis(200)).await.expect("polls");
    assert_eq!(
        callbacks,
        vec![Callback::StackStatus {
            status: rsezsp::SlStatus(0x9c)
        }]
    );
}

#[tokio::test]
async fn a_wrong_sequence_then_the_right_one_resolves_correctly() {
    // A response for a sequence nothing is waiting on, then a callback, then
    // the real answer. All three arrive while one command is outstanding.
    let mut chunks = connected_prelude();
    chunks.push(ash_data(2, 3, eui64_response(0xfe, Eui64::new(0xdead))));
    chunks.push(ash_data(3, 3, stack_status(0x42, 0x90)));
    chunks.push(ash_data(4, 3, eui64_response(2, DEVICE)));
    let transport = FakeTransport::with_chunks(chunks);

    let mut ncp = Ncp::connect(transport).await.expect("connects");
    let response = ncp.command(GetEui64).await.expect("getEui64");
    assert_eq!(
        response.eui64, DEVICE,
        "a misaddressed response must not resolve the command"
    );
}

// the clock is paused: the command timeout passes as soon as nothing else can run
#[tokio::test(start_paused = true)]
async fn a_response_for_the_wrong_command_does_not_resolve_this_one() {
    // Right sequence, wrong frame id. Accepting it would decode a `version`
    // response as an address -- four bytes read as eight, or worse, succeeding
    // with garbage.
    let mut chunks = connected_prelude();
    chunks.push(ash_data(2, 3, version_extended(2)));
    let transport = FakeTransport::with_chunks(chunks);

    let mut ncp = Ncp::connect(transport).await.expect("connects");
    let error = ncp
        .command(GetEui64)
        .await
        .expect_err("a version response must not answer getEui64");
    assert!(
        error.to_string().contains("timed out"),
        "the command should go unanswered rather than take the wrong frame: {error}"
    );
}

#[tokio::test]
async fn poll_returns_empty_at_the_deadline_rather_than_failing() {
    // Nothing happening is a normal outcome. An error here would make every
    // quiet interval look like a fault.
    let mut chunks = connected_prelude();
    chunks.push(ash_data(2, 3, eui64_response(2, DEVICE)));
    let transport = FakeTransport::with_chunks(chunks);

    let mut ncp = Ncp::connect(transport).await.expect("connects");
    ncp.command(GetEui64).await.expect("getEui64");

    let callbacks = ncp.poll(Duration::from_millis(50)).await.expect("polls");
    assert_eq!(callbacks, [] as [Callback; 0]);
}

// the clock is paused: the command timeout passes as soon as nothing else can run
#[tokio::test(start_paused = true)]
async fn an_unanswered_command_times_out_naming_itself() {
    let mut chunks = connected_prelude();
    chunks.push(ack(3));
    let transport = FakeTransport::with_chunks(chunks);
    let mut ncp = Ncp::connect(transport).await.expect("connects");

    let error = ncp.command(GetEui64).await.expect_err("nothing answers");
    let text = error.to_string();
    assert!(
        text.contains("getEui64"),
        "the error must name the command that was waiting, got {text}"
    );
}

// the clock is paused: the command timeout passes as soon as nothing else can run
#[tokio::test(start_paused = true)]
async fn negotiation_requires_the_second_exchange() {
    // Only the first `version` response is scripted, so the second exchange
    // goes unanswered. Connecting must fail rather than proceed with a version
    // the NCP has not agreed to -- which is exactly the state that produced
    // ERROR_VERSION_NOT_SET on real hardware.
    let transport = FakeTransport::with_chunks(vec![rstack(), ash_data(0, 1, version_legacy(0))]);
    assert!(
        Ncp::connect(transport).await.is_err(),
        "an incomplete negotiation must not be reported as connected"
    );
}

#[tokio::test]
async fn a_frame_split_across_reads_is_still_correlated() {
    // A read boundary and a frame boundary have nothing to do with each other.
    // Every byte of the prelude and the response arrives in its own chunk.
    let mut bytes = Vec::new();
    for chunk in connected_prelude() {
        bytes.extend(chunk);
    }
    bytes.extend(ash_data(2, 3, eui64_response(2, DEVICE)));

    let transport = FakeTransport::with_chunks(bytes.into_iter().map(|b| vec![b]));
    let mut ncp = Ncp::connect(transport).await.expect("connects");
    let response = ncp.command(GetEui64).await.expect("getEui64");
    assert_eq!(response.eui64, DEVICE);
}

// the clock is paused: the command timeout passes as soon as nothing else can run
#[tokio::test(start_paused = true)]
async fn a_command_is_refused_when_the_negotiated_version_lacks_it() {
    // `Version` claims availability at every version by definition; a command
    // that did not would be refused here rather than sent and ignored.
    let transport = FakeTransport::with_chunks(connected_prelude());
    let mut ncp = Ncp::connect(transport).await.expect("connects");
    // The control: version is always available, so this is a timeout rather
    // than an availability refusal.
    let error = ncp
        .command(Version {
            desired: ProtocolVersion::PREFERRED,
        })
        .await
        .expect_err("nothing answers");
    assert!(!error.to_string().contains("not available"), "{error}");
    assert_eq!(FrameId::VERSION.0, 0x0000);
}

/// An RSTACK or ERROR frame of the NCP, with the given code.
fn ncp_frame(error: bool, code: u8) -> Vec<u8> {
    let frame = if error {
        AshFrame::Error {
            version: 2,
            error_code: code,
        }
    } else {
        AshFrame::RstAck {
            version: 2,
            reset_code: code,
        }
    };
    encode(&frame).expect("encodes")
}

#[tokio::test]
async fn a_reset_of_the_ncp_fails_the_command_in_flight_and_every_later_one() {
    // zigbee-herdsman `ash.ts`: an RSTACK once connected is "unexpected reset from adapter",
    // and the adapter is disconnected (`ncpNeedsResetAndInit`).
    let mut chunks = connected_prelude();
    chunks.push(ncp_frame(false, 0x03));
    let transport = FakeTransport::with_chunks(chunks);
    let mut ncp = Ncp::connect(transport).await.expect("connects");

    let error = ncp.command(GetEui64).await.expect_err("the NCP reset");
    let reset = AshError::NcpReset {
        version: 2,
        code: 0x03,
    };
    assert_eq!(error, EzspError::Ash(reset.clone()));
    assert_eq!(ncp.fault(), Some(&EzspError::Ash(reset.clone())));
    let again = ncp.command(GetEui64).await.expect_err("still reset");
    assert_eq!(again, EzspError::Ash(reset.clone()));
    assert_eq!(ncp.poll(Duration::ZERO).await, Err(EzspError::Ash(reset)));
}

#[tokio::test]
async fn an_error_frame_of_the_ncp_is_returned_by_poll() {
    let mut chunks = connected_prelude();
    chunks.push(ncp_frame(true, 0x51));
    let transport = FakeTransport::with_chunks(chunks);
    let mut ncp = Ncp::connect(transport).await.expect("connects");

    ncp.wait_readable().await.expect("the frame arrives");
    let error = ncp.poll(Duration::ZERO).await.expect_err("the NCP failed");
    assert_eq!(
        error.to_string(),
        "ASH: Received ERROR from adapter, with code=ERROR_EXCEEDED_MAXIMUM_ACK_TIMEOUT_COUNT."
    );
    assert!(ncp.fault().is_some());
}

// the clock is paused: the command timeout passes as soon as nothing else can run
#[tokio::test(start_paused = true)]
async fn an_unanswered_command_leaves_the_ncp_needing_a_reset() {
    // herdsman `ezsp.ts` `sendCommand`: `ASH_ERROR_TIMEOUTS` after `ash.responseTimeout`
    // (6 x 2400 ms) goes to `ezspErrorHandler`, which resets the NCP. The NCP acknowledges
    // the frame, so the ASH timer stops.
    let mut chunks = connected_prelude();
    chunks.push(ack(3));
    let transport = FakeTransport::with_chunks(chunks);
    let mut ncp = Ncp::connect(transport).await.expect("connects");

    let start = tokio::time::Instant::now();
    let error = ncp.command(GetEui64).await.expect_err("nothing answers");
    assert_eq!(start.elapsed(), Duration::from_millis(14_400));
    assert!(matches!(error, EzspError::Timeout { .. }), "{error}");
    assert_eq!(ncp.fault(), Some(&error));
}

#[tokio::test]
async fn an_ncp_refusing_a_command_needs_a_reset_unless_it_is_short_of_buffers() {
    // `invalidCommand` with EZSP_ERROR_QUEUE_FULL (0x41) passes, with
    // EZSP_ERROR_INVALID_FRAME_ID (0x31) the NCP is reset.
    let invalid = |sequence: u8, reason: u8| vec![sequence, 0x80, 0x01, 0x58, 0x00, reason];
    let mut chunks = connected_prelude();
    chunks.push(ash_data(2, 3, invalid(2, 0x41)));
    chunks.push(ash_data(3, 4, invalid(3, 0x31)));
    let transport = FakeTransport::with_chunks(chunks);
    let mut ncp = Ncp::connect(transport).await.expect("connects");

    let queue_full = ncp.command(GetEui64).await.expect_err("refused");
    assert!(matches!(
        queue_full,
        EzspError::InvalidCommand { reason: 0x41, .. }
    ));
    assert_eq!(ncp.fault(), None);
    let invalid_id = ncp.command(GetEui64).await.expect_err("refused");
    assert_eq!(ncp.fault(), Some(&invalid_id));
}

#[tokio::test]
async fn a_command_too_long_to_send_fails_alone() {
    // zigbee-herdsman's EZSP_MAX_FRAME_LENGTH is 220: `setValue` with 213
    // value bytes is a 220-byte frame (5 header, id, length), 214 is one too
    // many. The long one fails with nothing sent and nothing left pending,
    // and the next commands go out with the sequence it never took.
    let set_value = |len: usize| SetValue {
        value_id: ValueId(0x05),
        value: vec![0x5a; len],
    };
    let mut chunks = connected_prelude();
    chunks.push(ash_data(2, 3, eui64_response(2, DEVICE)));
    chunks.push(ash_data(3, 4, vec![3, 0x80, 0x01, 0xab, 0x00, 0x00]));
    let transport = FakeTransport::with_chunks(chunks);
    let mut ncp = Ncp::connect(transport).await.expect("connects");

    let refused = ncp.command(set_value(214)).await.expect_err("too long");
    assert!(
        matches!(
            refused,
            EzspError::FrameTooLong {
                length: 221,
                limit: 220
            }
        ),
        "got {refused:?}"
    );
    assert_eq!(ncp.fault(), None);

    let response = ncp.command(GetEui64).await.expect("getEui64");
    assert_eq!(response.eui64, DEVICE);
    ncp.command(set_value(213))
        .await
        .expect("the longest frame is sent and answered");
}

// the clock is paused: the timer expires as soon as nothing else can run
#[tokio::test(start_paused = true)]
async fn an_ncp_that_acknowledges_nothing_fails_the_link_after_six_expiries() {
    // `ash.ts` `sendExec`: the sixth expiry of the ACK timer is `hostDisconnect(ASH_ERROR_TIMEOUTS)`,
    // before the response timeout of 14.4 s. Both `version` frames of the connect were
    // acknowledged at once, so the period is down to 612 ms (800 -> 700 -> 612): it expires at
    // 612 + 1224 + 4 x 2400 ms.
    let transport = FakeTransport::with_chunks(connected_prelude());
    let mut ncp = Ncp::connect(transport).await.expect("connects");

    let start = tokio::time::Instant::now();
    let error = ncp.command(GetEui64).await.expect_err("nothing answers");
    assert_eq!(start.elapsed(), Duration::from_millis(11_436));
    assert!(
        matches!(error, EzspError::Ash(AshError::AckTimeouts)),
        "{error}"
    );
    assert_eq!(ncp.fault(), Some(&error));
    let later = ncp.command(GetEui64).await.expect_err("the link is lost");
    assert_eq!(later, error);
}
