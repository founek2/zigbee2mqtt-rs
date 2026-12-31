//! One client API over rumqttc's MQTT 3.1.1 (`rumqttc`) and MQTT 5 (`rumqttc::v5`) clients,
//! which have separate types: [`Client`] publishes / subscribes, [`EventLoop`] turns the
//! broker's packets into [`Incoming`].

use std::time::Duration;

use anyhow::Result;
use rumqttc::v5;
use rumqttc::v5::mqttbytes::v5::{
    Packet as Packet5, PubAckReason, PubRecReason, PublishProperties,
};
use tokio::time::{Instant, sleep_until};

use super::options::Options;

/// How long publishes wait for an acknowledgement before the broker is asked for it, and after its
/// answer before they go on without it.
const ACK_WAIT: Duration = Duration::from_secs(2);

/// How long the answer to that ping may take before the broker is asked again.
const ANSWER_WAIT: Duration = Duration::from_secs(5);

/// What the transport needs from the broker's packets.
#[derive(Debug)]
pub(super) enum Incoming {
    ConnAck,
    Publish {
        topic: String,
        payload: String,
    },
    /// MQTT 5 `DISCONNECT` from the broker: reason code and reason string
    Disconnect {
        code: u8,
        reason: Option<String>,
    },
    /// MQTT 5 `PUBACK` / `PUBREC` refusing one of our publishes: reason code and reason string
    Rejected {
        code: u8,
        reason: Option<String>,
    },
    /// The broker acknowledged one of our publishes.
    Acknowledged,
    /// A ping was sent
    Pinged,
    /// The answer to a ping
    Pong,
    /// Our `DISCONNECT` was sent ([`Client::disconnect`]).
    Closed,
    Other,
}

#[derive(Clone)]
pub(super) enum Client {
    V4(rumqttc::AsyncClient),
    V5(v5::AsyncClient),
}

/// The event loop, which goes on after a lost acknowledgement.
///
/// rumqttc gives its publishes a limited number of packet ids in turn (100 with MQTT 3.1.1, the
/// broker's receive maximum with MQTT 5: 20 with Mosquitto), and sends nothing while all are in use
/// or the next one is. For an acknowledgement that is lost it would wait forever, also on the next
/// connection. Brokers do lose them: Mosquitto drops whatever it has for a client with
/// `max_queued_messages` (1000) waiting, which the retained messages of the subscriptions alone can
/// be.
///
/// So after [`ACK_WAIT`] the broker gets a ping, and when no acknowledgement has come [`ACK_WAIT`]
/// after its answer either, the missing ones are taken as lost and their publishes as arrived. The
/// answer can be lost in the same way, so without one it gets another ping after [`ANSWER_WAIT`].
/// That a broker answers in the order of our packets is an assumption: Mosquitto does, but MQTT
/// orders the acknowledgements only among themselves. One that comes later still is taken for that
/// of a newer publish, or makes rumqttc connect again.
pub(super) struct EventLoop {
    connection: Connection,
    /// While nothing can be sent without an acknowledgement
    missing: Option<Missing>,
    /// Our ping is still to be sent
    ping_queued: bool,
}

/// What is known of the acknowledgements that the publishes wait for.
#[derive(Clone, Copy)]
enum Missing {
    /// None has come since
    Since(Instant),
    /// The broker was pinged then, and hasn't answered
    Asked(Instant),
    /// It answered the ping then, and none has come since
    Answered(Instant),
}

/// rumqttc's event loop of one protocol version.
#[expect(
    clippy::large_enum_variant,
    reason = "one per connection, owned by the transport task"
)]
enum Connection {
    V4(rumqttc::EventLoop),
    V5 {
        event_loop: v5::EventLoop,
        /// Unacknowledged publishes the broker takes (the last `CONNACK` that said it)
        receive_maximum: u16,
    },
}

/// A client and its event loop with room for `cap` queued requests.
pub(super) fn connect(options: Options, cap: usize) -> (Client, EventLoop) {
    let (client, connection) = match options {
        Options::V4(o) => {
            let (c, e) = rumqttc::AsyncClient::new(o, cap);
            (Client::V4(c), Connection::V4(e))
        }
        Options::V5(o) => {
            let (c, event_loop) = v5::AsyncClient::new(o, cap);
            let connection = Connection::V5 {
                event_loop,
                receive_maximum: u16::MAX,
            };
            (Client::V5(c), connection)
        }
    };
    let event_loop = EventLoop {
        connection,
        missing: None,
        ping_queued: false,
    };
    (client, event_loop)
}

fn qos4(q: u8) -> rumqttc::QoS {
    match q {
        0 => rumqttc::QoS::AtMostOnce,
        1 => rumqttc::QoS::AtLeastOnce,
        _ => rumqttc::QoS::ExactlyOnce,
    }
}

fn qos5(q: u8) -> v5::mqttbytes::QoS {
    match q {
        0 => v5::mqttbytes::QoS::AtMostOnce,
        1 => v5::mqttbytes::QoS::AtLeastOnce,
        _ => v5::mqttbytes::QoS::ExactlyOnce,
    }
}

/// zigbee2mqtt `retention`: `messageExpiryInterval` (MQTT 5 only).
fn properties(expiry: u32) -> PublishProperties {
    PublishProperties {
        message_expiry_interval: Some(expiry),
        ..Default::default()
    }
}

/// A publish request; `expiry` is dropped on MQTT 3.1.1.
pub(super) struct Message {
    pub topic: String,
    pub payload: Vec<u8>,
    pub qos: u8,
    pub retain: bool,
    pub expiry: Option<u32>,
}

impl Client {
    pub(super) async fn publish(&self, m: Message) -> Result<()> {
        match self {
            Self::V4(c) => c.publish(m.topic, qos4(m.qos), m.retain, m.payload).await?,
            Self::V5(c) => match m.expiry {
                Some(e) => {
                    let (q, p) = (qos5(m.qos), properties(e));
                    c.publish_with_properties(m.topic, q, m.retain, m.payload, p)
                        .await?;
                }
                None => c.publish(m.topic, qos5(m.qos), m.retain, m.payload).await?,
            },
        }
        Ok(())
    }

    /// Subscribes with QoS 0.
    pub(super) async fn subscribe(&self, filter: String) -> Result<()> {
        match self {
            Self::V4(c) => c.subscribe(filter, qos4(0)).await?,
            Self::V5(c) => c.subscribe(filter, qos5(0)).await?,
        }
        Ok(())
    }

    /// Sends `DISCONNECT` after the requests queued before it.
    pub(super) async fn disconnect(&self) -> Result<()> {
        match self {
            Self::V4(c) => c.disconnect().await?,
            Self::V5(c) => c.disconnect().await?,
        }
        Ok(())
    }

    pub(super) async fn unsubscribe(&self, filter: String) -> Result<()> {
        match self {
            Self::V4(c) => c.unsubscribe(filter).await?,
            Self::V5(c) => c.unsubscribe(filter).await?,
        }
        Ok(())
    }
}

impl EventLoop {
    /// The next packet from the broker (reconnects after an error on the next call).
    pub(super) async fn poll(&mut self) -> Result<Incoming> {
        let incoming = self.next().await;
        match &incoming {
            Ok(Incoming::Acknowledged | Incoming::Rejected { .. }) => self.missing = None,
            Ok(Incoming::Pinged) if self.ping_queued => {
                self.ping_queued = false;
                self.connection.ping_sent();
                self.missing = Some(Missing::Asked(Instant::now()));
            }
            Ok(Incoming::Pong) if matches!(self.missing, Some(Missing::Asked(_))) => {
                self.missing = Some(Missing::Answered(Instant::now()));
            }
            Err(_) => {
                self.missing = None;
                self.ping_queued = false;
                // rumqttc would keep the publish that waits for its id, and wait on
                self.connection.give_up_waiting();
            }
            Ok(_) => {}
        }
        incoming
    }

    async fn next(&mut self) -> Result<Incoming> {
        while self.connection.is_full() {
            let since = Missing::Since(Instant::now());
            let missing = *self.missing.get_or_insert(since);
            let until = match missing {
                Missing::Since(start) | Missing::Answered(start) => start + ACK_WAIT,
                // whether a broker that doesn't answer is still there, rumqttc's keepalive finds out
                Missing::Asked(start) => start + ANSWER_WAIT,
            };
            // `poll` first: an acknowledgement that is in counts. It can be cancelled: until one
            // comes there is nothing to send but our ping, and what rumqttc sends or reports after
            // it stays queued for the next call.
            tokio::select! {
                biased;
                incoming = self.connection.poll() => return incoming,
                () = sleep_until(until) => {}
            }
            self.missing = None;
            if !matches!(missing, Missing::Answered(_)) {
                self.ping_queued |= self.connection.queue_ping();
                continue;
            }
            match self.connection.give_up_waiting() {
                // rumqttc also waits after a refused publish (MQTT 5), for nothing
                0 => tracing::debug!("No MQTT acknowledgement is missing, publishing goes on"),
                n => tracing::warn!("The MQTT broker lost the acknowledgements of {n} messages"),
            }
        }
        self.missing = None;
        self.connection.poll().await
    }
}

impl Connection {
    /// Whether nothing can be sent before the broker acknowledges a publish.
    fn is_full(&self) -> bool {
        match self {
            Self::V4(e) => {
                e.state.collision.is_some() || e.state.inflight() >= e.mqtt_options.inflight()
            }
            Self::V5 {
                event_loop: e,
                receive_maximum,
            } => e.state.collision.is_some() || e.state.inflight() >= *receive_maximum,
        }
    }

    /// Queues a ping, unless ours is still queued or rumqttc's own (its keepalive) is unanswered:
    /// rumqttc disconnects when it has to send a second one.
    fn queue_ping(&mut self) -> bool {
        match self {
            Self::V4(e) if !e.state.await_pingresp && e.pending.is_empty() => {
                // the pings while a publish waits for its id: at the second it disconnects too
                e.state.collision_ping_count = 0;
                let ping = rumqttc::Request::PingReq(rumqttc::PingReq);
                e.pending.push_front(ping);
                true
            }
            Self::V5 { event_loop: e, .. } if !e.state.await_pingresp && e.pending.is_empty() => {
                e.state.collision_ping_count = 0;
                e.pending.push_front(v5::Request::PingReq);
                true
            }
            _ => false,
        }
    }

    /// A ping was sent while ours was queued. If it was ours, rumqttc has to forget it, or it would
    /// disconnect when its own is due before the answer: it gives a slow broker a whole keepalive
    /// interval for that. If it was its own, ours isn't needed.
    fn ping_sent(&mut self) {
        match self {
            Self::V4(e) => {
                if e.pending.pop_front().is_none() {
                    e.state.await_pingresp = false;
                    e.state.collision_ping_count = 0;
                }
            }
            Self::V5 { event_loop: e, .. } => {
                if e.pending.pop_front().is_none() {
                    e.state.await_pingresp = false;
                    e.state.collision_ping_count = 0;
                }
            }
        }
    }

    /// No longer waits for the acknowledgements still missing (returns how many). The broker has
    /// those publishes, but of QoS 2 it holds them until their release; that is sent (again).
    fn give_up_waiting(&mut self) -> usize {
        match self {
            Self::V4(e) => {
                use rumqttc::{PubRel, QoS, Request};
                let missing = e.state.clean();
                let count = missing.len();
                let release = missing.into_iter().filter_map(|request| match request {
                    Request::Publish(p) if p.qos != QoS::ExactlyOnce => None,
                    Request::Publish(p) => Some(Request::PubRel(PubRel::new(p.pkid))),
                    release => Some(release),
                });
                // the publish that waited for its packet id gets the next one
                let next = e.state.collision.take().map(|mut p| {
                    p.pkid = 0;
                    Request::Publish(p)
                });
                let pending = std::mem::take(&mut e.pending);
                e.pending = release.chain(next).chain(pending).collect();
                count
            }
            Self::V5 { event_loop: e, .. } => {
                use rumqttc::v5::Request;
                use rumqttc::v5::mqttbytes::{QoS, v5::PubRel};
                let missing = e.state.clean();
                let count = missing.len();
                let release = missing.into_iter().filter_map(|request| match request {
                    Request::Publish(p) if p.qos != QoS::ExactlyOnce => None,
                    Request::Publish(p) => Some(Request::PubRel(PubRel::new(p.pkid, None))),
                    release => Some(release),
                });
                let next = e.state.collision.take().map(|mut p| {
                    p.pkid = 0;
                    Request::Publish(p)
                });
                let pending = std::mem::take(&mut e.pending);
                e.pending = release.chain(next).chain(pending).collect();
                count
            }
        }
    }

    async fn poll(&mut self) -> Result<Incoming> {
        Ok(match self {
            Self::V4(e) => match e.poll().await? {
                rumqttc::Event::Incoming(rumqttc::Packet::ConnAck(_)) => Incoming::ConnAck,
                rumqttc::Event::Incoming(rumqttc::Packet::Publish(p)) => Incoming::Publish {
                    topic: p.topic,
                    payload: String::from_utf8_lossy(&p.payload).into(),
                },
                rumqttc::Event::Incoming(
                    rumqttc::Packet::PubAck(_)
                    | rumqttc::Packet::PubRec(_)
                    | rumqttc::Packet::PubComp(_),
                ) => Incoming::Acknowledged,
                rumqttc::Event::Outgoing(rumqttc::Outgoing::PingReq) => Incoming::Pinged,
                rumqttc::Event::Incoming(rumqttc::Packet::PingResp) => Incoming::Pong,
                rumqttc::Event::Outgoing(rumqttc::Outgoing::Disconnect) => Incoming::Closed,
                _ => Incoming::Other,
            },
            Self::V5 {
                event_loop: e,
                receive_maximum,
            } => match e.poll().await? {
                v5::Event::Incoming(Packet5::ConnAck(c)) => {
                    // without one rumqttc keeps that of the connection before
                    if let Some(maximum) = c.properties.and_then(|p| p.receive_max) {
                        *receive_maximum = maximum;
                    }
                    Incoming::ConnAck
                }
                v5::Event::Incoming(Packet5::Publish(p)) => Incoming::Publish {
                    topic: String::from_utf8_lossy(&p.topic).into(),
                    payload: String::from_utf8_lossy(&p.payload).into(),
                },
                v5::Event::Incoming(Packet5::Disconnect(d)) => Incoming::Disconnect {
                    code: d.reason_code as u8,
                    reason: d.properties.and_then(|p| p.reason_string),
                },
                v5::Event::Incoming(Packet5::PubAck(a)) => match puback_failure(&a.reason) {
                    Some(code) => Incoming::Rejected {
                        code,
                        reason: a.properties.and_then(|p| p.reason_string),
                    },
                    None => Incoming::Acknowledged,
                },
                v5::Event::Incoming(Packet5::PubRec(r)) => match pubrec_failure(&r.reason) {
                    Some(code) => Incoming::Rejected {
                        code,
                        reason: r.properties.and_then(|p| p.reason_string),
                    },
                    None => Incoming::Acknowledged,
                },
                v5::Event::Incoming(Packet5::PubComp(_)) => Incoming::Acknowledged,
                v5::Event::Outgoing(rumqttc::Outgoing::PingReq) => Incoming::Pinged,
                v5::Event::Incoming(Packet5::PingResp(_)) => Incoming::Pong,
                v5::Event::Outgoing(rumqttc::Outgoing::Disconnect) => Incoming::Closed,
                _ => Incoming::Other,
            },
        })
    }
}

/// The MQTT 5 reason code of a `PUBACK` that refuses the publish (0x80 and above); `None` for
/// success, "no matching subscribers" included.
fn puback_failure(reason: &PubAckReason) -> Option<u8> {
    Some(match reason {
        PubAckReason::Success | PubAckReason::NoMatchingSubscribers => return None,
        PubAckReason::UnspecifiedError => 0x80,
        PubAckReason::ImplementationSpecificError => 0x83,
        PubAckReason::NotAuthorized => 0x87,
        PubAckReason::TopicNameInvalid => 0x90,
        PubAckReason::PacketIdentifierInUse => 0x91,
        PubAckReason::QuotaExceeded => 0x97,
        PubAckReason::PayloadFormatInvalid => 0x99,
    })
}

/// [`puback_failure`] of a `PUBREC` (QoS 2), which has the same reason codes.
fn pubrec_failure(reason: &PubRecReason) -> Option<u8> {
    Some(match reason {
        PubRecReason::Success | PubRecReason::NoMatchingSubscribers => return None,
        PubRecReason::UnspecifiedError => 0x80,
        PubRecReason::ImplementationSpecificError => 0x83,
        PubRecReason::NotAuthorized => 0x87,
        PubRecReason::TopicNameInvalid => 0x90,
        PubRecReason::PacketIdentifierInUse => 0x91,
        PubRecReason::QuotaExceeded => 0x97,
        PubRecReason::PayloadFormatInvalid => 0x99,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// MQTT 5.0 section 3.4.2.1: below 0x80 the publish was accepted.
    #[test]
    fn refusals_are_reason_codes_from_0x80() {
        assert_eq!(puback_failure(&PubAckReason::Success), None);
        assert_eq!(puback_failure(&PubAckReason::NoMatchingSubscribers), None);
        assert_eq!(puback_failure(&PubAckReason::NotAuthorized), Some(0x87));
        assert_eq!(puback_failure(&PubAckReason::QuotaExceeded), Some(0x97));
        assert_eq!(pubrec_failure(&PubRecReason::NoMatchingSubscribers), None);
        assert_eq!(
            pubrec_failure(&PubRecReason::PayloadFormatInvalid),
            Some(0x99)
        );
    }

    /// rumqttc's keepalive can be due while our ping is queued or unanswered; it disconnects when it
    /// finds another ping on the way.
    #[test]
    fn our_ping_does_not_get_in_the_way_of_the_keepalive() {
        fn v4(connection: &mut Connection) -> &mut rumqttc::EventLoop {
            match connection {
                Connection::V4(e) => e,
                Connection::V5 { .. } => panic!("MQTT 3.1.1 options"),
            }
        }
        let keepalive = rumqttc::Request::PingReq(rumqttc::PingReq);
        let options = rumqttc::MqttOptions::new("test", "localhost", 1883);
        let (_client, mut event_loop) = connect(Options::V4(options), 1);
        let c = &mut event_loop.connection;

        // the keepalive's is sent first: ours is dropped
        assert!(c.queue_ping());
        let sent = v4(c).state.handle_outgoing_packet(keepalive.clone());
        sent.unwrap();
        c.ping_sent();
        assert!(!c.queue_ping(), "that one is unanswered");
        let answered = v4(c)
            .state
            .handle_incoming_packet(rumqttc::Packet::PingResp);
        answered.unwrap();

        // ours is sent first: the keepalive's still goes out
        assert!(c.queue_ping());
        let ours = v4(c).pending.pop_front().unwrap();
        v4(c).state.handle_outgoing_packet(ours).unwrap();
        c.ping_sent();
        v4(c).state.handle_outgoing_packet(keepalive).unwrap();
    }
}
