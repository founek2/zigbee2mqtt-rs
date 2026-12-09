//! One client API over rumqttc's MQTT 3.1.1 (`rumqttc`) and MQTT 5 (`rumqttc::v5`) clients,
//! which have separate types: [`Client`] publishes / subscribes, [`EventLoop`] turns the
//! broker's packets into [`Incoming`].

use anyhow::Result;
use rumqttc::v5;
use rumqttc::v5::mqttbytes::v5::{Packet as Packet5, PublishProperties};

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

    /// [`Self::publish`] without waiting for room in the request queue (for the event loop's
    /// own task, which drains that queue).
    pub(super) fn try_publish(&self, m: Message) -> Result<()> {
        match self {
            Self::V4(c) => c.try_publish(m.topic, qos4(m.qos), m.retain, m.payload)?,
            Self::V5(c) => match m.expiry {
                Some(e) => {
                    let (q, p) = (qos5(m.qos), properties(e));
                    c.try_publish_with_properties(m.topic, q, m.retain, m.payload, p)?;
                }
                None => c.try_publish(m.topic, qos5(m.qos), m.retain, m.payload)?,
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

    /// [`Self::subscribe`] without waiting for room in the request queue.
    pub(super) fn try_subscribe(&self, filter: String) -> Result<()> {
        match self {
            Self::V4(c) => c.try_subscribe(filter, qos4(0))?,
            Self::V5(c) => c.try_subscribe(filter, qos5(0))?,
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
                v5::Event::Outgoing(rumqttc::Outgoing::Disconnect) => Incoming::Closed,
                _ => Incoming::Other,
            },
        })
    }
}
