//! One client API over rumqttc's MQTT 3.1.1 (`rumqttc`) and MQTT 5 (`rumqttc::v5`) clients,
//! which have separate types: [`Client`] publishes / subscribes, [`EventLoop`] turns the
//! broker's packets into [`Incoming`].

use anyhow::Result;
use rumqttc::v5;
use rumqttc::v5::mqttbytes::v5::{
    Packet as Packet5, PubAckReason, PubRecReason, PublishProperties,
};

use super::options::Options;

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
    /// Our `DISCONNECT` was sent ([`Client::disconnect`]).
    Closed,
    Other,
}

#[derive(Clone)]
pub(super) enum Client {
    V4(rumqttc::AsyncClient),
    V5(v5::AsyncClient),
}

#[expect(
    clippy::large_enum_variant,
    reason = "one per connection, owned by the transport task"
)]
pub(super) enum EventLoop {
    V4(rumqttc::EventLoop),
    V5(v5::EventLoop),
}

/// A client and its event loop with room for `cap` queued requests.
pub(super) fn connect(options: Options, cap: usize) -> (Client, EventLoop) {
    match options {
        Options::V4(o) => {
            let (c, e) = rumqttc::AsyncClient::new(o, cap);
            (Client::V4(c), EventLoop::V4(e))
        }
        Options::V5(o) => {
            let (c, e) = v5::AsyncClient::new(o, cap);
            (Client::V5(c), EventLoop::V5(e))
        }
    }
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
        Ok(match self {
            Self::V4(e) => match e.poll().await? {
                rumqttc::Event::Incoming(rumqttc::Packet::ConnAck(_)) => Incoming::ConnAck,
                rumqttc::Event::Incoming(rumqttc::Packet::Publish(p)) => Incoming::Publish {
                    topic: p.topic,
                    payload: String::from_utf8_lossy(&p.payload).into(),
                },
                rumqttc::Event::Outgoing(rumqttc::Outgoing::Disconnect) => Incoming::Closed,
                _ => Incoming::Other,
            },
            Self::V5(e) => match e.poll().await? {
                v5::Event::Incoming(Packet5::ConnAck(_)) => Incoming::ConnAck,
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
                    None => Incoming::Other,
                },
                v5::Event::Incoming(Packet5::PubRec(r)) => match pubrec_failure(&r.reason) {
                    Some(code) => Incoming::Rejected {
                        code,
                        reason: r.properties.and_then(|p| p.reason_string),
                    },
                    None => Incoming::Other,
                },
                v5::Event::Outgoing(rumqttc::Outgoing::Disconnect) => Incoming::Closed,
                _ => Incoming::Other,
            },
        })
    }
}

/// A packet over a size limit, which rumqttc reports as an error of the connection: it closes
/// the connection (an incoming one isn't read to its end), and the packet is lost.
#[derive(Debug, PartialEq, Eq)]
pub(super) struct TooLarge {
    /// From the broker (`true`) or to it.
    incoming: bool,
    /// MQTT 5 (`maximum_packet_size` is the incoming limit, the broker's the outgoing one).
    v5: bool,
    size: usize,
    max: usize,
}

impl TooLarge {
    /// The size error in `e`, an error of [`EventLoop::poll`].
    pub(super) fn of(e: &anyhow::Error) -> Option<Self> {
        use rumqttc::v5::mqttbytes::Error as E5;
        use rumqttc::v5::{ConnectionError as C5, StateError as S5};
        use rumqttc::{ConnectionError as C4, Error as E4, StateError as S4};
        let (incoming, v5, size, max) = if let Some(C4::MqttState(s)) = e.downcast_ref() {
            match s {
                S4::Deserialization(E4::PayloadSizeLimitExceeded(size)) => {
                    (true, false, *size, MAX_PACKET_V4)
                }
                S4::Deserialization(E4::OutgoingPacketTooLarge { pkt_size, max }) => {
                    (false, false, *pkt_size, *max)
                }
                _ => return None,
            }
        } else if let Some(C5::MqttState(s)) = e.downcast_ref() {
            match s {
                S5::Deserialization(E5::PayloadSizeLimitExceeded { pkt_size, max }) => {
                    (true, true, *pkt_size, usize::try_from(*max).ok()?)
                }
                S5::IncomingPacketTooLarge { pkt_size, max } => (true, true, *pkt_size, *max),
                S5::OutgoingPacketTooLarge { pkt_size, max } => (
                    false,
                    true,
                    usize::try_from(*pkt_size).ok()?,
                    usize::try_from(*max).ok()?,
                ),
                _ => return None,
            }
        } else {
            return None;
        };
        Some(Self {
            incoming,
            v5,
            size,
            max,
        })
    }

    /// What happened, and what to do about it.
    pub(super) fn explain(&self) -> String {
        let Self {
            size,
            max,
            incoming,
            v5,
        } = self;
        match (incoming, v5) {
            (true, false) => format!(
                "MQTT: the broker sent a message of {size} bytes, more than MQTT 3.1.1 allows \
                 ({max}). It is ignored and the connection is closed. MQTT 3.1.1 can't tell the \
                 broker the largest message to send: use `mqtt.version: 5` and set \
                 `mqtt.maximum_packet_size` to limit it"
            ),
            (true, true) => format!(
                "MQTT: the broker sent a message of {size} bytes, more than \
                 `mqtt.maximum_packet_size` ({max}), which it should have left out. It is \
                 ignored and the connection is closed"
            ),
            (false, false) => format!(
                "MQTT: a message of {size} bytes is more than MQTT 3.1.1 allows ({max}). It \
                 isn't sent and the connection is closed"
            ),
            (false, true) => format!(
                "MQTT: a message of {size} bytes is more than the broker accepts ({max}). It \
                 isn't sent and the connection is closed"
            ),
        }
    }
}

/// The largest packet of MQTT 3.1.1 (its remaining length), the limit of incoming and outgoing
/// packets there: it can't tell the broker a limit of its own (MQTT 5's `maximumPacketSize`).
/// rumqttc reserves the memory of a packet only when one arrives.
pub(super) const MAX_PACKET_V4: usize = 268_435_455;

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

    /// rumqttc's size errors, as `poll` returns them, are explained; MQTT 3.1.1's suggests
    /// MQTT 5, whose `maximumPacketSize` the broker follows.
    #[test]
    fn size_errors_are_explained() {
        use rumqttc::v5::mqttbytes::Error as E5;
        let v4 = |e| anyhow::Error::from(rumqttc::ConnectionError::MqttState(e));
        let v5 = |e| anyhow::Error::from(v5::ConnectionError::MqttState(e));
        let t = TooLarge::of(&v4(rumqttc::StateError::Deserialization(
            rumqttc::Error::PayloadSizeLimitExceeded(300_000_000),
        )))
        .expect("incoming, MQTT 3.1.1");
        let text = t.explain();
        assert!(text.contains("300000000 bytes"), "{text}");
        assert!(text.contains("(268435455)"), "{text}");
        assert!(text.contains("`mqtt.version: 5`"), "{text}");
        let t = TooLarge::of(&v5(v5::StateError::Deserialization(
            E5::PayloadSizeLimitExceeded {
                pkt_size: 2000,
                max: 1024,
            },
        )))
        .expect("incoming, MQTT 5");
        let text = t.explain();
        assert!(text.contains("`mqtt.maximum_packet_size` (1024)"), "{text}");
        assert!(!text.contains("mqtt.version"), "{text}");
        let t = TooLarge::of(&v5(v5::StateError::OutgoingPacketTooLarge {
            pkt_size: 5000,
            max: 4096,
        }))
        .expect("outgoing, MQTT 5");
        assert!(!t.incoming && t.v5 && (t.size, t.max) == (5000, 4096));
        let other = v4(rumqttc::StateError::ConnectionAborted);
        assert_eq!(TooLarge::of(&other), None);
        assert_eq!(TooLarge::of(&anyhow::anyhow!("x")), None);
    }
}
