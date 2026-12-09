use std::sync::Arc;
use std::time::Duration;

use futures::future::join_all;
use parking_lot::Mutex;
use tokio::time::Instant;

use super::*;
use adapter::{BoxFuture, NetworkInfo, StartResult};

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
    fn send_unicast<'a>(
        &'a self,
        nwk: u16,
        _: u16,
        _: u16,
        _: u8,
        _: u8,
        _: &'a [u8],
    ) -> BoxFuture<'a, Result<()>> {
        Box::pin(async move {
            self.sends.lock().push((nwk, self.start.elapsed()));
            {
                let mut n = self.in_flight.lock();
                n.0 += 1;
                n.1 = n.1.max(n.0);
            }
            tokio::time::sleep(Duration::from_millis(self.send_ms)).await;
            self.in_flight.lock().0 -= 1;
            Ok(())
        })
    }
    fn permit_join(&self, _: u8, _: JoinScope) -> BoxFuture<'_, Result<()>> {
        Box::pin(async { Ok(()) })
    }
    fn add_install_code(&self, _: Ieee, _: Vec<u8>, _: bool) -> BoxFuture<'_, Result<()>> {
        Box::pin(async { Ok(()) })
    }
    fn backup(&self) -> BoxFuture<'_, Result<CoordinatorBackup>> {
        Box::pin(async { anyhow::bail!("no backup") })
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
        link.request(frame(1), response_after(50)),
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
        link.request(frame(1), response_after(50)),
        link.request(frame(2), response_after(50)),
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
        link.request(frame(1), response_after(50)),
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
    let failed = async { anyhow::bail!("no response") };
    let (a, b) = tokio::join!(link.request::<()>(frame(1), failed), link.send(frame(1)));
    assert!(a.is_err());
    b.unwrap();
    assert_eq!(sent(&sends), [(1, 0), (1, 1)]);
}
