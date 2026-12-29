//! The transport against a broker that loses acknowledgements, as Mosquitto does for a client with
//! more than `max_queued_messages` waiting. The broker speaks just enough of MQTT 3.1.1 and 5.
//!
//! TCP takes real time, so a paused clock would jump ahead of it (see `tests.rs`). The clock is
//! paused, but moves on in small steps, ten times as fast as real time ([`fast_clock`]).

use std::collections::HashMap;
use std::ops::Range;
use std::sync::Arc;
use std::time::Duration;

use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;
use tokio::net::tcp::{OwnedReadHalf, OwnedWriteHalf};
use tokio::sync::{Mutex, mpsc};
use tokio::time::{Instant, sleep, timeout};

use super::*;
use api::bus::{Body, Scope};
use app::config::Delivery;

/// Publishes the broker takes before an acknowledgement (Mosquitto `max_inflight_messages`).
const RECEIVE_MAXIMUM: u8 = 20;

/// `mqtt.keepalive`: the shortest rumqttc takes, so that its own pings come between those of the
/// transport.
const KEEPALIVE: Duration = Duration::from_secs(5);

/// How long after the publish a late acknowledgement comes: after the answer to the transport's ping.
const LATE: Duration = Duration::from_secs(3);

/// What goes wrong on a connection.
#[derive(Clone, Default)]
struct Trouble {
    /// These acknowledgements (counted from 0) are never sent
    lost: Range<usize>,
    /// These come [`LATE`]; the broker does the rest meanwhile, and answers pings
    late: Range<usize>,
    /// The broker stops for this long before the acknowledgement with this number
    stops: Option<(usize, Duration)>,
    /// The connection breaks after this
    breaks: Option<Duration>,
    /// MQTT 5: the `CONNACK` has no receive maximum
    no_maximum: bool,
    /// So many pings get no answer, and rumqttc's keepalive doesn't ask again
    lost_pings: usize,
    /// Retained messages come during this time after the subscription
    retained: Option<Duration>,
}

/// A publish the broker got: on which connection, and its topic below `base_topic`.
type Got = (usize, String);

/// Lets the clock run ten times as fast.
fn fast_clock() {
    tokio::time::pause();
    let (tick, mut ticks) = mpsc::channel(1);
    // the paused clock doesn't jump while a blocking task runs
    tokio::task::spawn_blocking(move || {
        while tick.blocking_send(()).is_ok() {
            std::thread::sleep(Duration::from_millis(1));
        }
    });
    tokio::spawn(async move {
        while ticks.recv().await.is_some() {
            tokio::time::advance(Duration::from_millis(10)).await;
        }
    });
}

/// The transport connected to such a broker.
struct Client {
    bus: Arc<Bus>,
    got: mpsc::UnboundedReceiver<Got>,
    tasks: Tasks,
    _inbound: mpsc::Receiver<Inbound>,
}

impl Client {
    /// The first connections have these troubles, the ones after them none.
    async fn new(version: u8, troubles: Vec<Trouble>) -> Client {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let keepalive = match (troubles.iter().any(|t| t.lost_pings > 0), version) {
            (false, _) => KEEPALIVE,
            // off, which rumqttc only has for MQTT 3.1.1
            (true, 4) => Duration::ZERO,
            (true, _) => Duration::from_secs(3600),
        };
        let settings = MqttSettings {
            server: format!("mqtt://{}", listener.local_addr().unwrap()),
            version: Some(version),
            keepalive: keepalive.as_secs(),
            ..Default::default()
        };
        let (tx, got) = mpsc::unbounded_channel();
        tokio::spawn(async move {
            let (mut connection, mut troubles) = (0, troubles.into_iter());
            while let Ok((stream, _)) = listener.accept().await {
                stream.set_nodelay(true).unwrap();
                connection += 1;
                let trouble = troubles.next().unwrap_or_default();
                let breaks = trouble.breaks.unwrap_or(Duration::MAX);
                let (read, write) = stream.into_split();
                let session = Session {
                    version,
                    connection,
                    trouble,
                    acknowledged: 0,
                    held: HashMap::new(),
                    got: tx.clone(),
                    write: Arc::new(Mutex::new(write)),
                };
                tokio::spawn(timeout(breaks, session.run(read)));
            }
        });
        let bus = Arc::new(Bus::new());
        let (tx, inbound) = mpsc::channel(16);
        let tasks = Tasks::new();
        let mqtt = Mqtt::new(settings, bus.clone()).unwrap();
        tasks.spawn_to_end(mqtt.run(tx, tasks.clone()));
        while !bus.mqtt_stats().is_connected() {
            sleep(Duration::from_millis(5)).await;
        }
        Client {
            bus,
            got,
            tasks,
            _inbound: inbound,
        }
    }

    fn publish(&self, topic: &str, qos: u8, retain: bool) {
        let delivery = Delivery {
            retain,
            qos,
            ..Delivery::default()
        };
        self.bus
            .publish_with(topic, Body::new("{}".into()), delivery, Scope::All);
    }

    /// The next publish the broker gets.
    async fn next(&mut self) -> Got {
        let next = timeout(Duration::from_secs(15), self.got.recv()).await;
        next.expect("the publishes go on").unwrap()
    }

    /// `count` publishes at once all arrive, once and on this connection. They keep their order, but
    /// for those of QoS 2, which count at their release.
    async fn all_arrive(&mut self, qos: u8, count: usize, connection: usize) {
        for i in 0..count {
            self.publish(&format!("lamp{i}"), qos, false);
        }
        let mut got = vec![];
        while got.len() < count {
            got.push(self.next().await);
        }
        let mut all: Vec<_> = (0..count)
            .map(|i| (connection, format!("lamp{i}")))
            .collect();
        if qos == 2 {
            all.sort();
            got.sort();
        }
        assert_eq!(got, all);
    }
}

#[derive(Clone)]
struct Session {
    version: u8,
    connection: usize,
    trouble: Trouble,
    acknowledged: usize,
    /// QoS 2 publishes until their release, by packet id
    held: HashMap<[u8; 2], String>,
    got: mpsc::UnboundedSender<Got>,
    write: Arc<Mutex<OwnedWriteHalf>>,
}

impl Session {
    async fn run(mut self, mut read: OwnedReadHalf) {
        while let Some((header, body)) = packet(&mut read).await {
            let id = |at: usize| [body[at], body[at + 1]];
            match (header >> 4, self.version) {
                (1, 5) if self.trouble.no_maximum => self.send(&[0x20, 3, 0, 0, 0]).await,
                // CONNACK; MQTT 5 with the receive maximum
                (1, 5) => {
                    self.send(&[0x20, 6, 0, 0, 3, 0x21, 0, RECEIVE_MAXIMUM])
                        .await;
                }
                (1, _) => self.send(&[0x20, 2, 0, 0]).await,
                (3, _) => {
                    let end = 2 + usize::from(u16::from_be_bytes(id(0)));
                    let topic = String::from_utf8(body[2..end].to_vec()).unwrap();
                    match (header >> 1) & 3 {
                        0 => self.tell(&topic),
                        1 => {
                            self.tell(&topic);
                            self.acknowledge(0x40, id(end)).await;
                        }
                        _ => {
                            let before = self.held.insert(id(end), topic);
                            assert_eq!(before, None, "packet id in use");
                            self.acknowledge(0x50, id(end)).await;
                        }
                    }
                }
                // PUBREL: PUBCOMP
                (6, _) => {
                    if let Some(topic) = self.held.remove(&id(0)) {
                        self.tell(&topic);
                    }
                    self.acknowledge(0x70, id(0)).await;
                }
                (8, version) => {
                    let [high, low] = id(0);
                    match version {
                        5 => self.send(&[0x90, 4, high, low, 0, 0]).await,
                        _ => self.send(&[0x90, 3, high, low, 0]).await,
                    }
                    if let Some(time) = self.trouble.retained.take() {
                        tokio::spawn(self.clone().send_retained(time));
                    }
                }
                (12, _) if self.trouble.lost_pings > 0 => self.trouble.lost_pings -= 1,
                (12, _) => self.send(&[0xd0, 0]).await,
                _ => {}
            }
        }
    }

    fn tell(&self, topic: &str) {
        let topic = topic.trim_start_matches("zigbee2mqtt/").to_string();
        let _ = self.got.send((self.connection, topic));
    }

    async fn acknowledge(&mut self, kind: u8, [high, low]: [u8; 2]) {
        let number = self.acknowledged;
        self.acknowledged += 1;
        if let Some((_, time)) = self.trouble.stops.filter(|(at, _)| *at == number) {
            sleep(time).await;
        }
        if self.trouble.lost.contains(&number) {
            return;
        }
        let answer = [kind, 2, high, low];
        if self.trouble.late.contains(&number) {
            let session = self.clone();
            tokio::spawn(async move {
                sleep(LATE).await;
                session.send(&answer).await;
            });
        } else {
            self.send(&answer).await;
        }
    }

    /// Sends retained messages for `time` (the broker goes on reading), then tells the end.
    async fn send_retained(self, time: Duration) {
        let mut message = vec![0x31, 0, 0, 5];
        message.extend(b"other");
        if self.version == 5 {
            message.push(0);
        }
        message.extend(b"{}");
        message[1] = u8::try_from(message.len() - 2).unwrap();
        let end = Instant::now() + time;
        while Instant::now() < end {
            self.send(&message.repeat(20)).await;
            sleep(Duration::from_millis(20)).await;
        }
        self.tell("the last retained message");
    }

    async fn send(&self, bytes: &[u8]) {
        let _ = self.write.lock().await.write_all(bytes).await;
    }
}

/// The next packet: its first byte, and what follows the length.
async fn packet(read: &mut OwnedReadHalf) -> Option<(u8, Vec<u8>)> {
    let header = read.read_u8().await.ok()?;
    let (mut length, mut shift) = (0, 0);
    loop {
        let byte = read.read_u8().await.ok()?;
        length |= usize::from(byte & 127) << shift;
        shift += 7;
        if byte < 128 {
            break;
        }
    }
    let mut body = vec![0; length];
    read.read_exact(&mut body).await.ok()?;
    Some((header, body))
}

/// `count` publishes at once all arrive, and what is published later too, over one connection.
async fn all_arrive(version: u8, qos: u8, count: usize, trouble: Trouble) {
    let mut client = Client::new(version, vec![trouble]).await;
    client.all_arrive(qos, count, 1).await;
    sleep(LATE).await;
    client.all_arrive(qos, 1, 1).await;
}

fn losing(lost: Range<usize>) -> Trouble {
    Trouble {
        lost,
        ..Trouble::default()
    }
}

/// The packet ids are used in turn, so one that is never acknowledged is soon in the way.
#[tokio::test]
async fn a_lost_acknowledgement_does_not_stop_the_publishes() {
    fast_clock();
    tokio::join!(
        all_arrive(4, 1, 300, losing(4..5)),
        all_arrive(5, 1, 300, losing(4..5)),
    );
}

/// As recorded with Mosquitto: two acknowledgements, then its queue was full. Without any on the
/// way, only a ping shows that they are lost.
#[tokio::test]
async fn lost_acknowledgements_of_all_publishes_do_not_stop_them() {
    fast_clock();
    tokio::join!(
        all_arrive(4, 1, 300, losing(2..102)),
        all_arrive(5, 1, 300, losing(2..22)),
        all_arrive(5, 1, 50, losing(0..usize::MAX)),
    );
}

/// The answer to the ping can be lost with the acknowledgements.
#[tokio::test]
async fn a_lost_answer_to_the_ping_does_not_stop_the_publishes() {
    fast_clock();
    let trouble = |lost| Trouble {
        lost_pings: 1,
        ..losing(lost)
    };
    tokio::join!(
        all_arrive(4, 1, 300, trouble(4..5)),
        all_arrive(5, 1, 300, trouble(4..5)),
        all_arrive(5, 1, 300, trouble(2..22)),
    );
}

/// A broker that is only slow (its machine is swapping) is no reason for anything, also when
/// rumqttc's keepalive is due before it answers the transport's ping.
#[tokio::test]
async fn a_slow_broker_is_waited_for() {
    fast_clock();
    let slow = Trouble {
        stops: Some((10, KEEPALIVE + Duration::from_secs(1))),
        ..Trouble::default()
    };
    tokio::join!(
        all_arrive(4, 1, 300, slow.clone()),
        all_arrive(5, 1, 300, slow.clone()),
        all_arrive(5, 2, 300, slow),
    );
}

/// MQTT doesn't order the answer to a ping and the acknowledgements: a broker can answer the ping
/// while it still stores the messages.
#[tokio::test]
async fn acknowledgements_can_come_after_the_answer_to_a_ping() {
    fast_clock();
    let late = |late| Trouble {
        late,
        ..Trouble::default()
    };
    tokio::join!(
        all_arrive(4, 1, 300, late(0..100)),
        all_arrive(5, 1, 300, late(0..20)),
    );
}

/// What waited for the lost acknowledgement must not stay in the way after a new connection. That
/// one can lose them too, also when it doesn't repeat how many publishes the broker takes.
#[tokio::test]
async fn an_outage_ends_the_wait_for_lost_acknowledgements() {
    async fn goes_on(version: u8, lost: Range<usize>, next: Trouble) {
        let breaks = Trouble {
            breaks: Some(Duration::from_secs(1)),
            ..losing(lost)
        };
        let mut client = Client::new(version, vec![breaks, next]).await;
        for i in 0..300 {
            client.publish(&format!("before{i}"), 1, false);
        }
        // the transport connects again after 5 s
        sleep(Duration::from_secs(7)).await;
        assert!(client.bus.mqtt_stats().is_connected(), "MQTT {version}");
        while client.got.try_recv().is_ok() {}
        client.all_arrive(1, 300, 2).await;
    }
    fast_clock();
    let no_maximum = Trouble {
        no_maximum: true,
        ..losing(2..22)
    };
    tokio::join!(
        goes_on(4, 4..5, Trouble::default()),
        goes_on(5, 4..5, Trouble::default()),
        goes_on(5, 2..22, Trouble::default()),
        goes_on(5, 0..0, no_maximum),
    );
}

/// QoS 2: the broker holds the messages until their release, which follows its (lost) answer.
#[tokio::test]
async fn lost_answers_to_qos_2_do_not_stop_the_publishes() {
    fast_clock();
    tokio::join!(
        all_arrive(4, 2, 300, losing(4..5)),
        all_arrive(5, 2, 300, losing(4..5)),
        all_arrive(5, 2, 300, losing(2..60)),
    );
}

/// The retained messages of the subscriptions can be more than Mosquitto keeps for a client; it
/// drops the acknowledgements of what is published meanwhile.
#[tokio::test]
async fn publishes_wait_for_the_retained_messages_of_the_subscriptions() {
    async fn waits(version: u8) {
        let trouble = Trouble {
            retained: Some(Duration::from_millis(600)),
            ..Trouble::default()
        };
        let mut client = Client::new(version, vec![trouble]).await;
        client.publish("lamp", 1, false);
        let first = client.next().await.1;
        assert_eq!(first, "the last retained message", "MQTT {version}");
        assert_eq!(client.next().await.1, "lamp", "MQTT {version}");
    }
    fast_clock();
    tokio::join!(waits(4), waits(5));
}

/// The transport tasks get 3 s to end (`runtime.rs`); the wait for the retained messages can be
/// longer.
#[tokio::test]
async fn a_stop_ends_the_wait_for_the_retained_messages() {
    fast_clock();
    let trouble = Trouble {
        retained: Some(Duration::from_secs(10)),
        ..Trouble::default()
    };
    let mut client = Client::new(4, vec![trouble]).await;
    sleep(Duration::from_secs(1)).await;
    client.publish("bridge/state", 1, true);
    client.tasks.cancel();
    assert_eq!(client.tasks.wait(Duration::from_secs(3)).await, 0);
    assert_eq!(client.next().await.1, "bridge/state");
}
