//! MQTT transport: publishes the bus under `base_topic`, forwards requests.

mod options;
mod tls;

use std::sync::Arc;
use std::time::Duration;

use anyhow::Result;
use rumqttc::{AsyncClient, Event, MqttOptions, Packet, QoS};
use tokio::sync::{broadcast, mpsc};

use super::parse_payload;
use crate::bus::{Bus, Inbound, Scope, SubscriptionChange};
use crate::config::MqttSettings;

/// The MQTT connection of the settings, checked (and its TLS files read) at start.
pub struct Mqtt {
    settings: MqttSettings,
    options: MqttOptions,
}

impl Mqtt {
    pub fn new(settings: MqttSettings) -> Result<Self> {
        let options = options::mqtt_options(&settings)?;
        Ok(Self { settings, options })
    }

    pub async fn run(self, bus: Arc<Bus>, inbound: mpsc::Sender<Inbound>) -> Result<()> {
        run_mqtt(self.settings, self.options, bus, inbound).await
    }
}

async fn run_mqtt(
    settings: MqttSettings,
    options: MqttOptions,
    bus: Arc<Bus>,
    inbound: mpsc::Sender<Inbound>,
) -> Result<()> {
    let base = settings.base_topic.clone();
    // zigbee2mqtt `force_disable_retain`: nothing is published retained
    let retain = !settings.force_disable_retain;
    let (client, mut eventloop) = AsyncClient::new(options, 256);

    // bus -> broker
    let mut published = bus.subscribe();
    let publisher = client.clone();
    let base_out = base.clone();
    let stats_bus = bus.clone();
    tokio::spawn(async move {
        loop {
            match published.recv().await {
                Ok(p) if p.scope == Scope::Frontend => {}
                Ok(p) => {
                    let topic = if p.is_external() {
                        p.topic
                    } else {
                        format!("{base_out}/{}", p.topic)
                    };
                    match publisher
                        .publish(topic, qos(p.qos), p.retain && retain, p.payload)
                        .await
                    {
                        Ok(()) => stats_bus.mqtt_stats().count_published(),
                        Err(e) => tracing::debug!("MQTT publish failed: {e}"),
                    }
                }
                Err(broadcast::error::RecvError::Lagged(n)) => {
                    tracing::warn!("MQTT publisher lagged, {n} messages dropped");
                }
                Err(broadcast::error::RecvError::Closed) => break,
            }
        }
    });

    // external subscriptions (Home Assistant status / discovery topics)
    let mut changes = bus.subscription_changes();
    let subscriber = client.clone();
    tokio::spawn(async move {
        loop {
            let result = match changes.recv().await {
                Ok(SubscriptionChange::Subscribe(f)) => {
                    subscriber.subscribe(f, QoS::AtMostOnce).await
                }
                Ok(SubscriptionChange::Unsubscribe(f)) => subscriber.unsubscribe(f).await,
                Err(broadcast::error::RecvError::Lagged(_)) => continue,
                Err(broadcast::error::RecvError::Closed) => break,
            };
            if let Err(e) = result {
                tracing::debug!("MQTT (un)subscribe failed: {e}");
            }
        }
    });

    let prefix = format!("{base}/");
    loop {
        match eventloop.poll().await {
            Ok(Event::Incoming(Packet::ConnAck(_))) => {
                tracing::info!("Connected to MQTT server {}", settings.server);
                bus.mqtt_stats().set_connected(true);
                // try_* : awaiting here would block the event loop that drains the request queue
                client.try_subscribe(format!("{base}/#"), QoS::AtMostOnce)?;
                for filter in bus.external_filters() {
                    client.try_subscribe(filter, QoS::AtMostOnce)?;
                }
                // make sure the broker has our retained state after (re)connects
                for (topic, payload, q) in bus.retained_with_qos() {
                    if let Err(e) =
                        client.try_publish(format!("{base}/{topic}"), qos(q), retain, payload)
                    {
                        tracing::warn!("Failed to publish retained {topic}: {e}");
                    }
                }
            }
            Ok(Event::Incoming(Packet::Publish(p))) => {
                bus.mqtt_stats().count_received();
                let Some(topic) = p.topic.strip_prefix(&prefix) else {
                    if bus.is_external_subscribed(&p.topic) {
                        bus.receive_external(&p.topic, String::from_utf8_lossy(&p.payload).into());
                    }
                    continue;
                };
                let is_request = topic.starts_with("bridge/request/")
                    || topic.ends_with("/set")
                    || topic.ends_with("/get")
                    || topic.contains("/set/")
                    || topic.contains("/get/");
                if is_request {
                    let payload = parse_payload(&String::from_utf8_lossy(&p.payload));
                    let _ = inbound
                        .send(Inbound {
                            topic: topic.to_string(),
                            payload,
                        })
                        .await;
                }
            }
            Ok(_) => {}
            Err(e) => {
                bus.mqtt_stats().set_connected(false);
                tracing::error!("MQTT error: {e}, reconnecting in 5s");
                tokio::time::sleep(Duration::from_secs(5)).await;
            }
        }
    }
}

fn qos(q: u8) -> QoS {
    if q >= 1 {
        QoS::AtLeastOnce
    } else {
        QoS::AtMostOnce
    }
}
