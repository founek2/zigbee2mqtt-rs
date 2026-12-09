use parking_lot::Mutex;
use tokio::time::Instant;

use super::*;

/// What happened while a frame was sent: `send` at ms, or a recovery step at ms.
#[derive(Debug, PartialEq)]
enum Event {
    Send(u128),
    Step(Step, u128),
}

/// Sends whose confirms come back as `statuses` in turn (`None`: no confirm in time); the
/// result and what happened when.
async fn send(statuses: &[Option<u8>], disable_recovery: bool) -> (Result<()>, Vec<Event>) {
    let start = Instant::now();
    let events = Mutex::new(vec![]);
    let mut next = statuses.iter().copied();
    let ms = || start.elapsed().as_millis();
    let result = with_recovery(
        0x1234,
        disable_recovery,
        || {
            events.lock().push(Event::Send(ms()));
            let status = next.next().expect("an attempt too many");
            async move { Ok(status) }
        },
        |step| {
            events.lock().push(Event::Step(step, ms()));
            async { Ok(()) }
        },
    )
    .await;
    (result, events.into_inner())
}

#[tokio::test(start_paused = true)]
async fn a_confirmed_frame_is_sent_once() {
    let (r, events) = send(&[Some(SUCCESS)], false).await;
    r.unwrap();
    assert_eq!(events, [Event::Send(0)]);
}

/// herdsman `sendZclFrameToEndpointInternal` on MAC_NO_ACK: wait 2 s, discover the route,
/// check the network address, wait 2 s, then give up after the fifth attempt.
#[tokio::test(start_paused = true)]
async fn an_unacknowledged_frame_is_recovered_four_times() {
    let (r, events) = send(&[Some(MAC_NO_ACK); 5], false).await;
    assert_eq!(
        r.unwrap_err().to_string(),
        "Data request failed with error: 'MAC_NO_ACK' (0xe9)"
    );
    assert_eq!(
        events,
        [
            Event::Send(0),
            Event::Send(2000),
            Event::Step(Step::DiscoverRoute, 2000),
            Event::Send(2000),
            Event::Step(Step::CheckNetworkAddress, 2000),
            Event::Send(2000),
            Event::Send(4000),
        ]
    );
}

/// A busy channel, full buffers or no MAC resources: 2 s pauses only.
#[tokio::test(start_paused = true)]
async fn a_busy_channel_is_waited_out() {
    let statuses = [
        Some(MAC_CHANNEL_ACCESS_FAILURE),
        Some(BUFFER_FULL),
        Some(MAC_NO_RESOURCES),
        Some(SUCCESS),
    ];
    let (r, events) = send(&statuses, false).await;
    r.unwrap();
    let sends = [0, 2000, 4000, 6000].map(Event::Send);
    assert_eq!(events, sends);
}

#[tokio::test(start_paused = true)]
async fn other_failures_timeouts_and_disable_recovery_give_up_at_once() {
    // MAC_INVALID_PARAMETER
    let (r, events) = send(&[Some(0xe8)], false).await;
    assert_eq!(
        r.unwrap_err().to_string(),
        "Data request failed with error: 'MAC_INVALID_PARAMETER' (0xe8)"
    );
    assert_eq!(events, [Event::Send(0)]);
    let (r, _) = send(&[None], false).await;
    assert_eq!(
        r.unwrap_err().to_string(),
        "Data request failed with error: 'TIMEOUT'"
    );
    let (r, events) = send(&[Some(MAC_NO_ACK)], true).await;
    assert!(r.is_err());
    assert_eq!(events, [Event::Send(0)]);
}

/// A route discovered once is not discovered again on later failures.
#[test]
fn each_recovery_step_is_taken_once() {
    let mut r = Recovery::default();
    let steps: Vec<_> = (0..5).map(|_| r.next(Some(NWK_NO_ROUTE), false)).collect();
    assert_eq!(
        steps,
        [
            Some(Step::Wait(RETRY_WAIT)),
            Some(Step::DiscoverRoute),
            Some(Step::CheckNetworkAddress),
            Some(Step::Wait(RETRY_WAIT)),
            None,
        ]
    );
}

#[tokio::test]
async fn a_confirm_goes_to_its_request_and_a_dropped_one_is_forgotten() {
    let confirms = Confirms::default();
    let first = confirms.expect(1);
    let second = confirms.expect(2);
    assert!(!confirms.resolve(3, SUCCESS), "nobody waits for 3");
    assert!(confirms.resolve(2, MAC_NO_ACK));
    assert_eq!(second.wait(Duration::from_secs(1)).await, Some(MAC_NO_ACK));
    drop(first);
    assert!(!confirms.resolve(1, SUCCESS), "forgotten");
    assert!(confirms.0.lock().is_empty());
}
