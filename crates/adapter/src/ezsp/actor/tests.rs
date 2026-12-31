use parking_lot::Mutex;
use std::sync::Arc;
use std::sync::atomic::AtomicUsize;

use rsezsp::ash::{AshFrame, encode};
use rsezsp::transport::TransportError;

use super::*;

/// Reads from a channel the test feeds; counts reads and records writes.
struct ChannelTransport {
    incoming: mpsc::UnboundedReceiver<Vec<u8>>,
    reads: Arc<AtomicUsize>,
    written: Arc<Mutex<Vec<u8>>>,
}

impl Transport for ChannelTransport {
    async fn write(&mut self, data: &[u8]) -> Result<(), TransportError> {
        self.written.lock().extend_from_slice(data);
        Ok(())
    }

    async fn read(&mut self) -> Result<Vec<u8>, TransportError> {
        self.reads.fetch_add(1, Ordering::Relaxed);
        self.incoming.recv().await.ok_or(TransportError::Closed)
    }
}

fn ash_data(frame_num: u8, ack_num: u8, ezsp: Vec<u8>) -> Vec<u8> {
    encode(&AshFrame::Data {
        frame_num,
        ack_num,
        retransmit: false,
        payload: ezsp,
    })
    .unwrap()
}

struct Running {
    to_ncp: mpsc::UnboundedSender<Vec<u8>>,
    events: mpsc::Receiver<AdapterEvent>,
    reads: Arc<AtomicUsize>,
    written: Arc<Mutex<Vec<u8>>>,
    requests: mpsc::Sender<Request>,
}

/// An actor on an NCP that went through reset and EZSP v13 negotiation.
async fn running() -> Running {
    let (to_ncp, incoming) = mpsc::unbounded_channel();
    let rstack = AshFrame::RstAck {
        version: 2,
        reset_code: 0x0b,
    };
    to_ncp.send(encode(&rstack).unwrap()).unwrap();
    to_ncp
        .send(ash_data(0, 1, vec![0, 0x80, 0x00, 0x0d, 0x02, 0x40, 0x74]))
        .unwrap();
    let version = vec![1, 0x80, 0x01, 0x00, 0x00, 0x0d, 0x02, 0x40, 0x74];
    to_ncp.send(ash_data(1, 2, version)).unwrap();
    let (reads, written) = (Arc::default(), Arc::default());
    let transport = ChannelTransport {
        incoming,
        reads: Arc::clone(&reads),
        written: Arc::clone(&written),
    };
    let ncp = Ncp::connect(transport).await.unwrap();
    let (requests_tx, requests_rx) = mpsc::channel(8);
    let (events_tx, events) = mpsc::channel(8);
    tokio::spawn(actor(ncp, vec![], requests_rx, events_tx));
    Running {
        to_ncp,
        events,
        reads,
        written,
        requests: requests_tx,
    }
}

#[tokio::test]
async fn an_idle_actor_does_not_wake_up() {
    let r = running().await;
    tokio::time::sleep(Duration::from_millis(50)).await;
    let before = r.reads.load(Ordering::Relaxed);
    // a 20 ms poll loop would read ~10 times here
    tokio::time::sleep(Duration::from_millis(200)).await;
    let idle_reads = r.reads.load(Ordering::Relaxed) - before;
    assert!(idle_reads <= 1, "{idle_reads} reads while idle");
}

#[tokio::test]
async fn a_callback_wakes_the_idle_actor_and_is_acknowledged() {
    let mut r = running().await;
    tokio::time::sleep(Duration::from_millis(50)).await;
    let before = r.written.lock().len();
    // stackStatusHandler(EMBER_NETWORK_DOWN)
    r.to_ncp
        .send(ash_data(2, 2, vec![0x40, 0x90, 0x01, 0x19, 0x00, 0x91]))
        .unwrap();
    let event = tokio::time::timeout(Duration::from_secs(1), r.events.recv())
        .await
        .expect("forwarded")
        .expect("open");
    assert!(matches!(event, AdapterEvent::NetworkDown), "{event:?}");
    assert!(
        r.written.lock().len() > before,
        "the frame must be acknowledged"
    );
}

#[tokio::test]
async fn a_closed_port_is_reported_once_and_stops_the_actor() {
    let Running {
        to_ncp,
        mut events,
        requests: _requests,
        ..
    } = running().await;
    tokio::time::sleep(Duration::from_millis(50)).await;
    // the serial device / TCP connection goes away
    drop(to_ncp);
    let event = tokio::time::timeout(Duration::from_secs(1), events.recv())
        .await
        .expect("reported")
        .expect("open");
    assert!(
        matches!(&event, AdapterEvent::Disconnected { reason } if reason.contains("closed")),
        "{event:?}"
    );
    let after = tokio::time::timeout(Duration::from_secs(2), events.recv())
        .await
        .expect("the actor stopped");
    assert!(after.is_none(), "nothing after the disconnect: {after:?}");
}

/// The actor's next event, and that it stopped after it.
async fn last_event(events: &mut mpsc::Receiver<AdapterEvent>) -> AdapterEvent {
    let event = tokio::time::timeout(Duration::from_secs(20), events.recv())
        .await
        .expect("reported")
        .expect("open");
    let after = tokio::time::timeout(Duration::from_secs(2), events.recv())
        .await
        .expect("the actor stopped");
    assert!(after.is_none(), "nothing after the disconnect: {after:?}");
    event
}

/// zigbee-herdsman `ash.ts`: an RSTACK (the NCP rebooted) or an ERROR frame once connected
/// disconnects the adapter (`ncpNeedsResetAndInit` → `disconnected`).
#[tokio::test]
async fn a_reset_or_an_error_of_the_ncp_disconnects_once() {
    for (frame, reason) in [
        (
            AshFrame::RstAck {
                version: 2,
                reset_code: 0x03,
            },
            "ASH: Received unexpected reset from adapter, with reason=RESET_WATCHDOG.",
        ),
        (
            AshFrame::Error {
                version: 2,
                error_code: 0x51,
            },
            "ASH: Received ERROR from adapter, with code=ERROR_EXCEEDED_MAXIMUM_ACK_TIMEOUT_COUNT.",
        ),
    ] {
        let mut r = running().await;
        r.to_ncp.send(encode(&frame).unwrap()).unwrap();
        let event = last_event(&mut r.events).await;
        assert!(
            matches!(&event, AdapterEvent::Disconnected { reason: r } if r == reason),
            "{event:?}"
        );
    }
}

/// herdsman `ezsp.ts`: a command without an answer within `ash.responseTimeout` (14.4 s) goes
/// to `ezspErrorHandler` (`ASH_ERROR_TIMEOUTS`), which resets the NCP: the adapter disconnects,
/// after the requester got its error. The NCP acknowledges the frame (host frame 2), so the
/// ASH timer stops.
#[tokio::test(start_paused = true)]
async fn a_command_the_ncp_leaves_unanswered_disconnects() {
    let mut r = running().await;
    let (reply, answer) = tokio::sync::oneshot::channel();
    let start = tokio::time::Instant::now();
    r.requests
        .send(Request::SetRadioPower { dbm: 5, reply })
        .await
        .unwrap();
    tokio::time::sleep(Duration::from_millis(100)).await;
    let ack = AshFrame::Ack {
        ack_num: 3,
        not_ready: false,
    };
    r.to_ncp.send(encode(&ack).unwrap()).unwrap();
    let error = answer.await.expect("answered").expect_err("no answer");
    assert_eq!(start.elapsed(), Duration::from_millis(14_400));
    assert_eq!(
        error.to_string(),
        "set radio power: setRadioPower (0x0099) timed out"
    );
    let event = last_event(&mut r.events).await;
    assert!(
        matches!(&event, AdapterEvent::Disconnected { reason } if reason == "setRadioPower (0x0099) timed out"),
        "{event:?}"
    );
}

/// herdsman `ash.ts` `sendExec`: an NCP that acknowledges nothing ends the link at the sixth
/// expiry of the ACK timer (`hostDisconnect(ASH_ERROR_TIMEOUTS)`), before the response timeout.
/// The connect's two frames were acknowledged at once, so the period is down to 612 ms:
/// 612 + 1224 + 4 x 2400 ms.
#[tokio::test(start_paused = true)]
async fn an_ncp_that_acknowledges_nothing_disconnects() {
    let mut r = running().await;
    let (reply, answer) = tokio::sync::oneshot::channel();
    let start = tokio::time::Instant::now();
    r.requests
        .send(Request::SetRadioPower { dbm: 5, reply })
        .await
        .unwrap();
    let error = answer.await.expect("answered").expect_err("no answer");
    assert_eq!(start.elapsed(), Duration::from_millis(11_436));
    let reason = "ASH: ASH disconnected: ASH_ERROR_TIMEOUTS | Adapter status: NO_ERROR";
    assert_eq!(error.to_string(), format!("set radio power: {reason}"));
    let event = last_event(&mut r.events).await;
    assert!(
        matches!(&event, AdapterEvent::Disconnected { reason: r } if r == reason),
        "{event:?}"
    );
}

/// herdsman `onTrustCenterJoin`: `DENY_JOIN` (2) is no join, only a warning; any other
/// decision is one, and `DEVICE_LEFT` is a leave whatever the decision.
#[test]
fn a_join_the_trust_center_denied_is_no_join() {
    let ieee = Ieee(0xa4c1_3814_2d62_ffff);
    let join = |device_update, decision| TrustCenterJoin {
        nwk: 0x62c7,
        ieee,
        device_update: DeviceUpdate(device_update),
        decision: JoinDecision(decision),
        parent: 0x1a2b,
    };
    let joined = |e: Option<AdapterEvent>| matches!(e, Some(AdapterEvent::DeviceJoined { nwk: 0x62c7, ieee: i }) if i == ieee);
    // STANDARD_SECURITY_UNSECURED_JOIN with USE_PRECONFIGURED_KEY, a rejoin with NO_ACTION
    assert!(joined(join(1, 0).event()));
    assert!(joined(join(0, 3).event()));
    assert!(join(1, 2).event().is_none());
    let left = join(2, 3).event();
    assert!(matches!(left, Some(AdapterEvent::DeviceLeft { ieee: i }) if i == ieee));
    assert_eq!(
        join(1, 2).denied(),
        "[TRUST CENTER] Device 25287:0xa4c138142d62ffff was denied joining via 6699."
    );
}
