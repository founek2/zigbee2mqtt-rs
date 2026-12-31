//! The transport against a broker in this process, which can be out of reach for a while.
//!
//! Only the outages run on a paused clock: it jumps ahead while TCP delivers (which takes real
//! time, also on one machine), so what comes over the connection would time out.

use std::sync::Arc;
use std::time::Duration;

use rumqttc::{ConnAck, ConnectReturnCode, Packet, PubAck, QoS, SubAck, SubscribeReasonCode};
use serde_json::json;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::{mpsc, watch};

use super::*;

/// More than the request queue takes.
const MANY: usize = 2 * REQUESTS_QUEUED;

/// A broker that keeps what it gets, and sends what it is told to.
struct Broker {
    port: u16,
    /// Out of reach: clients are dropped, and turned away when they come back
    online: watch::Sender<bool>,
    packets: mpsc::UnboundedReceiver<Packet>,
    to_client: broadcast::Sender<rumqttc::Publish>,
}

impl Broker {
    async fn new(online: bool) -> Broker {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let port = listener.local_addr().unwrap().port();
        let (online, reachable) = watch::channel(online);
        let (got, packets) = mpsc::unbounded_channel();
        let (to_client, _) = broadcast::channel(16);
        let sender = to_client.clone();
        tokio::spawn(async move {
            while let Ok((stream, _)) = listener.accept().await {
                let mut reachable = reachable.clone();
                if !*reachable.borrow_and_update() {
                    continue;
                }
                let (got, send) = (got.clone(), sender.subscribe());
                tokio::spawn(async move {
                    tokio::select! {
                        () = session(stream, got, send) => {}
                        _ = reachable.changed() => {}
                    }
                });
            }
        });
        Broker {
            port,
            online,
            packets,
            to_client,
        }
    }

    /// The next packet but pings.
    async fn next(&mut self) -> Packet {
        let next = async {
            loop {
                match self.packets.recv().await.unwrap() {
                    Packet::PingReq => {}
                    packet => return packet,
                }
            }
        };
        let next = tokio::time::timeout(Duration::from_secs(30), next).await;
        next.expect("the client sends something")
    }

    /// The topics published up to `last`.
    async fn published_until(&mut self, last: &str) -> Vec<String> {
        let mut topics = vec![];
        loop {
            match self.next().await {
                Packet::Publish(p) if p.topic == last => return topics,
                Packet::Publish(p) => topics.push(p.topic),
                other => panic!("{other:?} before {last}, after {topics:?}"),
            }
        }
    }

    /// A client connects and subscribes to these filters.
    async fn connected(&mut self, filters: &[&str]) {
        assert!(matches!(self.next().await, Packet::Connect(_)));
        for filter in filters {
            match self.next().await {
                Packet::Subscribe(s) => assert_eq!(s.filters[0].path, *filter),
                other => panic!("{other:?} instead of the subscription to {filter}"),
            }
        }
    }

    fn send(&self, topic: &str, payload: &str) {
        let publish = rumqttc::Publish::new(topic, QoS::AtMostOnce, payload);
        self.to_client.send(publish).unwrap();
    }
}

/// One client, until it disconnects.
async fn session(
    mut stream: TcpStream,
    got: mpsc::UnboundedSender<Packet>,
    mut send: broadcast::Receiver<rumqttc::Publish>,
) {
    let mut input = Default::default();
    loop {
        while let Ok(packet) = Packet::read(&mut input, usize::MAX) {
            let answer = match &packet {
                Packet::Connect(_) => Some(Packet::ConnAck(ConnAck::new(
                    ConnectReturnCode::Success,
                    false,
                ))),
                Packet::Subscribe(s) => Some(Packet::SubAck(SubAck::new(
                    s.pkid,
                    vec![SubscribeReasonCode::Success(QoS::AtMostOnce)],
                ))),
                Packet::Publish(p) if p.qos == QoS::AtLeastOnce => {
                    Some(Packet::PubAck(PubAck::new(p.pkid)))
                }
                Packet::PingReq => Some(Packet::PingResp),
                _ => None,
            };
            if got.send(packet).is_err() {
                return;
            }
            if let Some(answer) = answer {
                write(&mut stream, &answer).await;
            }
        }
        tokio::select! {
            read = stream.read_buf(&mut input) => {
                if read.is_ok_and(|n| n > 0) { continue } else { return }
            }
            Ok(publish) = send.recv() => write(&mut stream, &Packet::Publish(publish)).await,
        }
    }
}

async fn write(stream: &mut TcpStream, packet: &Packet) {
    let mut bytes = Default::default();
    packet.write(&mut bytes, usize::MAX).unwrap();
    let _ = stream.write_all(&bytes).await;
}

struct Client {
    bus: Arc<Bus>,
    inbound: mpsc::Receiver<Inbound>,
    tasks: Tasks,
}

/// The transport running on `bus` with a connection to `broker`.
fn run(broker: &Broker, bus: Arc<Bus>) -> Client {
    let settings = MqttSettings {
        server: format!("mqtt://127.0.0.1:{}", broker.port),
        ..Default::default()
    };
    let (tx, inbound) = mpsc::channel(16);
    let tasks = Tasks::new();
    let mqtt = Mqtt::new(settings, bus.clone()).unwrap();
    tasks.spawn_to_end(mqtt.run(tx, tasks.clone()));
    Client {
        bus,
        inbound,
        tasks,
    }
}

impl Client {
    async fn is_connected(&self, connected: bool) {
        for _ in 0..3000 {
            if self.bus.mqtt_stats().is_connected() == connected {
                return;
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
        panic!("not {connected} after 30 s");
    }

    /// The connection is complete: publishes arrive (they wait for the retained messages of the
    /// subscriptions).
    async fn is_ready(&self, broker: &mut Broker) {
        self.is_connected(true).await;
        self.publish("ready", false);
        broker.published_until("zigbee2mqtt/ready").await;
    }

    fn publish(&self, topic: &str, retain: bool) {
        self.bus.publish(topic, "{}".into(), retain);
    }
}

#[tokio::test]
async fn requests_come_in_and_publishes_go_out() {
    let mut broker = Broker::new(true).await;
    let bus = Arc::new(Bus::new());
    bus.subscribe_external("homeassistant/status");
    let mut client = run(&broker, bus);
    broker
        .connected(&["zigbee2mqtt/#", "homeassistant/status"])
        .await;
    let mut external = client.bus.external_messages();

    client
        .bus
        .publish("bridge/state", r#"{"state":"online"}"#.into(), true);
    match broker.next().await {
        Packet::Publish(p) => {
            assert_eq!(
                (p.topic.as_str(), p.retain),
                ("zigbee2mqtt/bridge/state", true)
            );
            assert_eq!(&p.payload[..], br#"{"state":"online"}"#);
        }
        other => panic!("{other:?}"),
    }

    // a state (the program's own publishes come back) is no request
    broker.send("zigbee2mqtt/lamp", r#"{"state":"OFF"}"#);
    broker.send("homeassistant/status", "online");
    broker.send("zigbee2mqtt/lamp/set", r#"{"state":"ON"}"#);
    let request = client.inbound.recv().await.unwrap();
    assert_eq!(
        (request.topic.as_str(), request.payload),
        ("lamp/set", json!({"state": "ON"}))
    );
    let message = external.recv().await.unwrap();
    assert_eq!(
        (message.topic.as_str(), message.payload.as_str()),
        ("homeassistant/status", "online")
    );
}

/// zigbee2mqtt `Mqtt.publish` / `onConnect`: what is published during an outage is dropped,
/// however much it is; then the retained messages are published as they are by now.
#[tokio::test]
async fn after_an_outage_the_broker_gets_the_retained_messages() {
    let mut broker = Broker::new(true).await;
    let client = run(&broker, Arc::new(Bus::new()));
    broker.connected(&["zigbee2mqtt/#"]).await;
    client.is_ready(&mut broker).await;

    broker.online.send(false).unwrap();
    client.is_connected(false).await;
    tokio::time::pause();
    for i in 0..MANY {
        client.publish(&format!("button{i}"), false);
        // as they come: the bus keeps only some for a slow subscriber
        tokio::task::yield_now().await;
    }
    client.publish("bridge/info", true);
    tokio::time::sleep(Duration::from_secs(60)).await;

    broker.online.send(true).unwrap();
    client.is_connected(true).await;
    tokio::time::resume();
    broker.connected(&["zigbee2mqtt/#"]).await;
    client.publish("lamp", false);
    let published = broker.published_until("zigbee2mqtt/lamp").await;
    assert_eq!(published, ["zigbee2mqtt/bridge/info"]);
}

/// Home Assistant's discovery alone retains more messages than fit the request queue.
#[tokio::test]
async fn every_retained_message_is_published_on_connect() {
    let mut broker = Broker::new(true).await;
    let bus = Arc::new(Bus::new());
    for i in 0..MANY {
        bus.publish(&format!("lamp{i}"), "{}".into(), true);
    }
    let client = run(&broker, bus);
    broker.connected(&["zigbee2mqtt/#"]).await;
    client.publish("last", false);
    let published = broker.published_until("zigbee2mqtt/last").await;
    assert_eq!(published.len(), MANY);
}

/// What is published while the retained messages of the subscriptions come in is sent after those
/// of the bus: each once, in order, and however much it is.
#[tokio::test]
async fn publishes_right_after_the_connect_keep_their_order() {
    let mut broker = Broker::new(true).await;
    let bus = Arc::new(Bus::new());
    bus.publish("door/availability", "online".into(), true);
    let client = run(&broker, bus);
    broker.connected(&["zigbee2mqtt/#"]).await;
    let mut published = vec![
        ("door/availability".to_string(), "offline", true),
        ("door/availability".to_string(), "online", true),
        ("remote/action".to_string(), "single", false),
        ("remote/action".to_string(), "double", false),
        ("old_name/availability".to_string(), "", true),
    ];
    // more than the bus keeps for a slow subscriber
    published.extend((0..3 * MANY).map(|i| (format!("lamp{i}"), "{}", i % 2 == 0)));
    for (topic, payload, retain) in &published {
        client.bus.publish(topic, payload.to_string(), *retain);
        tokio::task::yield_now().await;
    }

    published.insert(0, ("door/availability".to_string(), "online", true));
    for (topic, payload, retain) in published {
        match broker.next().await {
            Packet::Publish(p) => assert_eq!(
                (p.topic, &p.payload[..], p.retain),
                (format!("zigbee2mqtt/{topic}"), payload.as_bytes(), retain)
            ),
            other => panic!("{other:?} instead of {topic}"),
        }
    }
}

/// A broker that starts after this program (the same machine booting) still gets the states
/// published at the start: the last one of each topic.
#[tokio::test]
async fn a_broker_that_starts_later_gets_the_states_of_the_start() {
    let mut broker = Broker::new(false).await;
    tokio::time::pause();
    let client = run(&broker, Arc::new(Bus::new()));
    for payload in ["1", "2"] {
        client.bus.publish("lamp", payload.into(), false);
    }
    for i in 0..MANY {
        client.publish(&format!("sensor{i}"), false);
    }
    // cleared, then published again: the clear must not come after it
    client.bus.publish("config", String::new(), true);
    client.publish("config", true);
    tokio::time::sleep(Duration::from_secs(60)).await;

    broker.online.send(true).unwrap();
    client.is_connected(true).await;
    tokio::time::resume();
    broker.connected(&["zigbee2mqtt/#"]).await;
    let retained = broker.published_until("zigbee2mqtt/config").await;
    assert!(retained.is_empty(), "{retained:?}");
    match broker.next().await {
        Packet::Publish(p) => assert_eq!(
            (p.topic.as_str(), &p.payload[..]),
            ("zigbee2mqtt/lamp", &b"2"[..])
        ),
        other => panic!("{other:?}"),
    }
    client.publish("zz", false);
    let published = broker.published_until("zigbee2mqtt/zz").await;
    assert_eq!(published.len(), MANY);
}

/// zigbee2mqtt `Mqtt.disconnect`: `bridge/state` offline is the last message, then DISCONNECT.
#[tokio::test]
async fn the_stop_sends_what_is_on_the_bus_then_disconnects() {
    let mut broker = Broker::new(true).await;
    let client = run(&broker, Arc::new(Bus::new()));
    broker.connected(&["zigbee2mqtt/#"]).await;
    client.is_ready(&mut broker).await;
    client.publish("lamp", false);
    client.publish("bridge/state", true);
    client
        .tasks
        .stop("MQTT tasks", Duration::from_secs(3))
        .await;
    let published = broker.published_until("zigbee2mqtt/bridge/state").await;
    assert_eq!(published, ["zigbee2mqtt/lamp"]);
    assert!(matches!(broker.next().await, Packet::Disconnect));
}
