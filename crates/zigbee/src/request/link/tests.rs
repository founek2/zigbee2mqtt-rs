use std::sync::Arc;
use std::time::Duration;

use futures::future::join_all;
use parking_lot::Mutex;
use tokio::time::Instant;

use super::*;
use adapter::{AdapterResult, BoxFuture, Delivery, NetworkInfo, StartResult};

/// When each send to a device started, from the adapter's start.
type Sends = Arc<Mutex<Vec<(u16, Duration)>>>;

/// An adapter whose sends take `send_ms`; it records when each send to a device started.
struct Recorder {
    info: NetworkInfo,
    send_ms: u64,
    /// the family's default concurrency
    default: u8,
    sends: Sends,
    start: Instant,
    in_flight: Arc<Mutex<(usize, usize)>>,
    /// what [`Adapter::recover_unanswered`] answers
    recovers: bool,
    /// the frames `recover_unanswered` was called with (their network addresses)
    recovered: Arc<Mutex<Vec<u16>>>,
    /// how long after a send its delivery is reported as failed, in ms
    undelivered_ms: Option<u64>,
}

impl Recorder {
    fn new(send_ms: u64, default: u8) -> Self {
        Self {
            info: NetworkInfo {
                pan_id: 0,
                extended_pan_id: String::new(),
                channel: 11,
                ieee: Ieee::default(),
                firmware: String::new(),
                coordinator_type: "test",
            },
            send_ms,
            default,
            sends: Arc::default(),
            start: Instant::now(),
            in_flight: Arc::default(),
            recovers: false,
            recovered: Arc::default(),
            undelivered_ms: None,
        }
    }
}

impl Adapter for Recorder {
    fn info(&self) -> &NetworkInfo {
        &self.info
    }
    fn start_result(&self) -> StartResult {
        StartResult::Resumed
    }
    fn send_unicast<'a>(&'a self, frame: Unicast<'a>) -> BoxFuture<'a, AdapterResult<Delivery>> {
        Box::pin(async move {
            self.sends.lock().push((frame.nwk, self.start.elapsed()));
            {
                let mut n = self.in_flight.lock();
                n.0 += 1;
                n.1 = n.1.max(n.0);
            }
            tokio::time::sleep(Duration::from_millis(self.send_ms)).await;
            self.in_flight.lock().0 -= 1;
            let (failed, delivery) = Delivery::pending();
            if let Some(ms) = self.undelivered_ms {
                tokio::spawn(async move {
                    tokio::time::sleep(Duration::from_millis(ms)).await;
                    let _ = failed.send(anyhow::anyhow!("Delivery failed for '1'.").into());
                });
            }
            Ok(delivery)
        })
    }
    fn recover_unanswered<'a>(&'a self, frame: Unicast<'a>) -> BoxFuture<'a, AdapterResult<bool>> {
        self.recovered.lock().push(frame.nwk);
        let recovers = self.recovers;
        Box::pin(async move { Ok(recovers) })
    }
    fn permit_join(&self, _: u8, _: JoinScope) -> BoxFuture<'_, AdapterResult<()>> {
        Box::pin(async { Ok(()) })
    }
    fn add_install_code(&self, _: Ieee, _: Vec<u8>, _: bool) -> BoxFuture<'_, AdapterResult<()>> {
        Box::pin(async { Ok(()) })
    }
    fn backup(&self, _: Vec<Ieee>) -> BoxFuture<'_, AdapterResult<CoordinatorBackup>> {
        Box::pin(async { Err(anyhow::anyhow!("no backup").into()) })
    }
    fn default_concurrent(&self) -> u8 {
        self.default
    }
}

/// A link over a [`Recorder`], with the recorder's log of sends.
fn link(concurrent: Option<u8>, send_ms: u64) -> (Link, Sends) {
    let recorder = Recorder::new(send_ms, 3);
    let sends = recorder.sends.clone();
    (Link::new(Box::new(recorder), concurrent), sends)
}

fn frame(nwk: u16) -> Unicast<'static> {
    Unicast {
        nwk,
        profile: 0x0104,
        cluster: 6,
        src_endpoint: 1,
        dst_endpoint: 1,
        payload: &[],
        expects_response: true,
        disable_recovery: false,
    }
}

/// A response that comes `ms` after the request was sent.
async fn response_after(ms: u64) -> Result<()> {
    tokio::time::sleep(Duration::from_millis(ms)).await;
    Ok(())
}

/// When the device's sends started, in ms.
fn sent(sends: &Mutex<Vec<(u16, Duration)>>) -> Vec<(u16, u128)> {
    let sends = sends.lock();
    sends.iter().map(|(nwk, t)| (*nwk, t.as_millis())).collect()
}

/// The most sends in flight at once when 10 go to 10 devices with `concurrent` on an adapter
/// whose default is 3.
async fn most_in_flight(concurrent: Option<u8>) -> usize {
    let recorder = Recorder::new(10, 3);
    let in_flight = recorder.in_flight.clone();
    let link = Link::new(Box::new(recorder), concurrent);
    for r in join_all((0..10).map(|nwk| link.send(frame(nwk)))).await {
        r.unwrap();
    }
    in_flight.lock().1
}

/// herdsman `new Queue(concurrent || <default>)`: the setting, else (also for 0) the adapter
/// family's default.
#[tokio::test(start_paused = true)]
async fn concurrent_falls_back_to_the_adapters_default() {
    assert_eq!(most_in_flight(Some(2)).await, 2);
    assert_eq!(most_in_flight(None).await, 3);
    assert_eq!(most_in_flight(Some(0)).await, 3);
}

/// herdsman's adapters key a request by the device's network address and hold the place
/// through the response wait: the next frame to that device goes out after the response.
#[tokio::test(start_paused = true)]
async fn a_request_holds_the_devices_place_until_its_response() {
    let (link, sends) = link(None, 1);
    let (read, answer) = tokio::join!(
        link.request(frame(1), || response_after(50)),
        link.send(frame(1)),
    );
    read.unwrap();
    answer.unwrap();
    assert_eq!(sent(&sends), [(1, 0), (1, 51)]);
}

#[tokio::test(start_paused = true)]
async fn requests_to_other_devices_go_out_meanwhile() {
    let (link, sends) = link(None, 1);
    let (a, b) = tokio::join!(
        link.request(frame(1), || response_after(50)),
        link.request(frame(2), || response_after(50)),
    );
    a.unwrap();
    b.unwrap();
    assert_eq!(sent(&sends), [(1, 0), (2, 0)]);
}

/// A request waiting for its response counts against `concurrent` (Z-Stack before 3.x.0 has
/// 2 places), not only while its frame is handed to the coordinator.
#[tokio::test(start_paused = true)]
async fn the_response_wait_takes_a_place() {
    let (link, sends) = link(Some(1), 1);
    let (a, b) = tokio::join!(
        link.request(frame(1), || response_after(50)),
        link.send(frame(2)),
    );
    a.unwrap();
    b.unwrap();
    assert_eq!(sent(&sends), [(1, 0), (2, 51)]);
}

/// A failed send ends the request: the response isn't waited for, and the device's next frame
/// goes out right away.
#[tokio::test(start_paused = true)]
async fn a_failed_request_frees_the_device() {
    let (link, sends) = link(None, 1);
    let failed = || async { anyhow::bail!("no response") };
    let (a, b) = tokio::join!(link.request::<(), _>(frame(1), failed), link.send(frame(1)));
    assert!(a.is_err());
    b.unwrap();
    assert_eq!(sent(&sends), [(1, 0), (1, 1)]);
}

/// A response wait that times out after `ms`, as [`Requests::wait`] does.
async fn timeout_after(ms: u64) -> Result<()> {
    tokio::time::sleep(Duration::from_millis(ms)).await;
    Err(ResponseTimeout {
        what: "ZCL genOnOff to 0x0001".into(),
        timeout: Duration::from_millis(ms),
    }
    .into())
}

/// A recorder that recovers or not, with its log of sends and recoveries.
fn recovering(recovers: bool) -> (Link, Sends, Arc<Mutex<Vec<u16>>>) {
    let mut recorder = Recorder::new(1, 3);
    recorder.recovers = recovers;
    let (sends, recovered) = (recorder.sends.clone(), recorder.recovered.clone());
    (Link::new(Box::new(recorder), None), sends, recovered)
}

/// herdsman zstack's `responseAttempt`: after a response timeout the adapter recovers and
/// the frame is sent and waited for once more, still in the device's place in the queue.
#[tokio::test(start_paused = true)]
async fn an_unanswered_request_is_sent_again_once_the_adapter_recovered() {
    let (link, sends, recovered) = recovering(true);
    let mut waits = 0;
    let response = || {
        waits += 1;
        let first = waits == 1;
        async move {
            if first {
                timeout_after(50).await
            } else {
                response_after(20).await
            }
        }
    };
    let (read, next) = tokio::join!(link.request(frame(1), response), link.send(frame(1)));
    read.unwrap();
    next.unwrap();
    assert_eq!(*recovered.lock(), [1]);
    assert_eq!(sent(&sends), [(1, 0), (1, 51), (1, 72)]);
}

/// One recovery at most; without one (EmberZNet, a ZDO frame) or with `disable_recovery`
/// the timeout is the request's error.
#[tokio::test(start_paused = true)]
async fn a_request_is_recovered_once_at_most() {
    let (link, sends, recovered) = recovering(true);
    let r = link.request(frame(1), || timeout_after(50)).await;
    assert!(r.unwrap_err().is::<ResponseTimeout>());
    assert_eq!(*recovered.lock(), [1]);
    assert_eq!(sent(&sends), [(1, 0), (1, 51)]);

    let (link, sends, recovered) = recovering(false);
    let r = link.request(frame(1), || timeout_after(50)).await;
    assert!(r.is_err());
    assert_eq!(*recovered.lock(), [1]);
    assert_eq!(sent(&sends).len(), 1);

    let (link, sends, recovered) = recovering(true);
    let no_recovery = Unicast {
        disable_recovery: true,
        ..frame(1)
    };
    let r = link.request(no_recovery, || timeout_after(50)).await;
    assert!(r.is_err());
    assert!(recovered.lock().is_empty());
    assert_eq!(sent(&sends).len(), 1);
}

/// Only a timeout is recovered from, not another failure of the wait.
#[tokio::test(start_paused = true)]
async fn other_failures_are_not_recovered() {
    let (link, _, recovered) = recovering(true);
    let r = link
        .request::<(), _>(frame(1), || async { anyhow::bail!("cancelled") })
        .await;
    assert!(r.is_err());
    assert!(recovered.lock().is_empty());
}

/// herdsman's `oneWaitress.deliveryFailedFor` (EmberZNet): a delivery reported as failed ends
/// the request without waiting for the response timeout, and it isn't recovered from.
#[tokio::test(start_paused = true)]
async fn a_failed_delivery_ends_the_wait_for_the_response() {
    let mut recorder = Recorder::new(1, 3);
    recorder.undelivered_ms = Some(20);
    recorder.recovers = true;
    let (sends, recovered) = (recorder.sends.clone(), recorder.recovered.clone());
    let link = Link::new(Box::new(recorder), None);

    let (read, next) = tokio::join!(
        link.request(frame(1), || timeout_after(10_000)),
        link.send(frame(1)),
    );
    assert_eq!(read.unwrap_err().to_string(), "Delivery failed for '1'.");
    next.unwrap();
    assert_eq!(sent(&sends), [(1, 0), (1, 21)]);
    assert!(recovered.lock().is_empty());

    // the response came first: the failure that follows is nobody's
    let read = link.request(frame(1), || response_after(10)).await;
    read.unwrap();
}
