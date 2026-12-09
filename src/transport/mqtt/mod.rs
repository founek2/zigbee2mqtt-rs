//! MQTT transport (MQTT 3.1.1 or 5): publishes the bus under `base_topic`, forwards requests.

mod client;
mod options;
mod tls;

use std::sync::Arc;
use std::time::Duration;

use anyhow::Result;
use tokio::sync::{broadcast, mpsc};

use self::client::{Incoming, Message};
use self::options::Options;
use super::parse_payload;
use crate::bus::{Bus, Inbound, Published, Scope, SubscriptionChange};
use crate::config::MqttSettings;
use model::tasks::Tasks;

/// The MQTT connection of the settings, checked (and its TLS files read) at start.
pub struct Mqtt {
    settings: MqttSettings,
    options: Options,
}

impl Mqtt {
    pub fn new(settings: MqttSettings) -> Result<Self> {
        let options = options::mqtt_options(&settings)?;
        Ok(Self { settings, options })
    }

    /// Carries the bus to the broker and requests back until `tasks` is cancelled; then sends
    /// what is on the bus (`bridge/state` offline), disconnects (zigbee2mqtt `mqtt.disconnect`)
    /// and returns.
    pub async fn run(
        self,
        bus: Arc<Bus>,
        inbound: mpsc::Sender<Inbound>,
        tasks: Tasks,
    ) -> Result<()> {
        run_mqtt(self.settings, self.options, bus, inbound, tasks).await
    }
}

async fn run_mqtt(
    settings: MqttSettings,
    options: Options,
    bus: Arc<Bus>,
    inbound: mpsc::Sender<Inbound>,
    tasks: Tasks,
) -> Result<()> {
    let base = settings.base_topic.clone();
    // zigbee2mqtt `force_disable_retain`: nothing is published retained
    let retain = !settings.force_disable_retain;
    let (client, mut eventloop) = client::connect(options, 256);
    // the message of a bus publish (topic under `base_topic` unless external)
    let message = move |base: &str, p: Arc<Published>| Message {
        topic: if p.is_external() {
            p.topic.clone()
        } else {
            format!("{base}/{}", p.topic)
        },
        payload: p.payload.as_bytes().to_vec(),
        qos: p.qos,
        retain: p.retain && retain,
        expiry: p.expiry,
    };

    // bus -> broker; at shutdown what is on the bus, then DISCONNECT
    let mut published = bus.subscribe();
    let publisher = client.clone();
    let base_out = base.clone();
    let stats_bus = bus.clone();
    let stop = tasks.clone();
    let forward = move |p: Arc<Published>| {
        let (publisher, stats_bus, message) = (
            publisher.clone(),
            stats_bus.clone(),
            message(&base_out, p.clone()),
        );
        async move {
            if p.scope == Scope::Frontend {
                return;
            }
            // a failed `bridge/logging` isn't logged: with `log_debug_to_mqtt_frontend` that
            // line would be published again
            let logging = p.topic == "bridge/logging";
            match publisher.publish(message).await {
                Ok(()) => stats_bus.mqtt_stats().count_published(),
                Err(_) if logging => {}
                Err(e) => tracing::debug!("MQTT publish failed: {e}"),
            }
        }
    };
    let disconnector = client.clone();
    tasks.spawn_to_end(async move {
        loop {
            tokio::select! {
                biased;
                () = stop.cancelled() => {
                    while let Ok(p) = published.try_recv() {
                        forward(p).await;
                    }
                    tracing::info!("Disconnecting from MQTT server");
                    if let Err(e) = disconnector.disconnect().await {
                        tracing::debug!("MQTT disconnect failed: {e}");
                    }
                    break;
                }
                received = published.recv() => match received {
                    Ok(p) => forward(p).await,
                    Err(broadcast::error::RecvError::Lagged(n)) => {
                        tracing::warn!("MQTT publisher lagged, {n} messages dropped");
                    }
                    Err(broadcast::error::RecvError::Closed) => break,
                },
            }
        }
    });

    // external subscriptions (Home Assistant status / discovery topics)
    let mut changes = bus.subscription_changes();
    let subscriber = client.clone();
    tasks.spawn(async move {
        loop {
            let result = match changes.recv().await {
                Ok(SubscriptionChange::Subscribe(f)) => subscriber.subscribe(f).await,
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
            Ok(Incoming::ConnAck) => {
                tracing::info!("Connected to MQTT server {}", settings.server);
                bus.mqtt_stats().set_connected(true);
                // try_* : awaiting here would block the event loop that drains the request queue
                client.try_subscribe(format!("{base}/#"))?;
                for filter in bus.external_filters() {
                    client.try_subscribe(filter)?;
                }
                // make sure the broker has our retained state after (re)connects (with its
                // expiry, like zigbee2mqtt's `retainedMessages`)
                for p in bus.retained_messages() {
                    let topic = p.topic.clone();
                    if let Err(e) = client.try_publish(message(&base, p)) {
                        tracing::warn!("Failed to publish retained {topic}: {e}");
                    }
                }
            }
            Ok(Incoming::Publish { topic, payload }) => {
                bus.mqtt_stats().count_received();
                let Some(topic) = topic.strip_prefix(&prefix) else {
                    if bus.is_external_subscribed(&topic) {
                        bus.receive_external(&topic, payload);
                    }
                    continue;
                };
                let is_request = topic.starts_with("bridge/request/")
                    || topic.ends_with("/set")
                    || topic.ends_with("/get")
                    || topic.contains("/set/")
                    || topic.contains("/get/");
                if is_request {
                    let payload = parse_payload(&payload);
                    let _ = inbound
                        .send(Inbound {
                            topic: topic.to_string(),
                            payload,
                        })
                        .await;
                }
            }
            // zigbee2mqtt logs the broker's MQTT 5 DISCONNECT
            Ok(Incoming::Disconnect { code, reason }) => {
                let reason = reason.as_deref().unwrap_or("undefined");
                tracing::error!("MQTT disconnect: reason {code} ({reason})");
            }
            Ok(Incoming::Closed) => {
                bus.mqtt_stats().set_connected(false);
                return Ok(());
            }
            Ok(Incoming::Other) => {}
            Err(_) if tasks.is_cancelled() => return Ok(()),
            Err(e) => {
                bus.mqtt_stats().set_connected(false);
                tracing::error!("MQTT error: {e}, reconnecting in 5s");
                tokio::select! {
                    () = tokio::time::sleep(Duration::from_secs(5)) => {}
                    () = tasks.cancelled() => return Ok(()),
                }
            }
        }
    }
}
