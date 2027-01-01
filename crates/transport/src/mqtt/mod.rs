//! MQTT transport (MQTT 3.1.1 or 5): publishes the bus under `base_topic`, forwards requests.

mod client;
mod options;
mod publisher;
mod tls;

use std::sync::Arc;
use std::time::Duration;

use anyhow::Result;
use tokio::sync::{Notify, broadcast, mpsc};

use self::client::Incoming;
use self::options::Options;
use self::publisher::Publisher;
use api::bus::{Bus, Inbound, MqttFeed, SubscriptionChange, parse_payload};
use app::config::MqttSettings;
use model::tasks::Tasks;

/// Requests (publishes, subscriptions) the client keeps until they are sent.
const REQUESTS_QUEUED: usize = 256;

/// The MQTT connection of the settings, checked (and its TLS files read) at start.
pub struct Mqtt {
    settings: MqttSettings,
    options: Options,
    bus: Arc<Bus>,
    /// Subscribed at creation: the bridge publishes the cached states before [`Self::run`]
    published: MqttFeed,
}

impl Mqtt {
    pub fn new(settings: MqttSettings, bus: Arc<Bus>) -> Result<Self> {
        let options = options::mqtt_options(&settings)?;
        Ok(Self {
            settings,
            options,
            published: bus.subscribe_mqtt(),
            bus,
        })
    }

    /// Carries the bus to the broker and requests back until `tasks` is cancelled; then sends
    /// what is on the bus (`bridge/state` offline), disconnects (zigbee2mqtt `mqtt.disconnect`)
    /// and returns.
    pub async fn run(self, inbound: mpsc::Sender<Inbound>, tasks: Tasks) {
        run_mqtt(self, inbound, tasks).await;
    }
}

async fn run_mqtt(mqtt: Mqtt, inbound: mpsc::Sender<Inbound>, tasks: Tasks) {
    let Mqtt {
        settings,
        options,
        bus,
        published,
    } = mqtt;
    let base = settings.base_topic.clone();
    let (client, mut eventloop) = client::connect(options, REQUESTS_QUEUED);
    let connected = Arc::new(Notify::new());
    let publisher = Publisher::new(
        &settings,
        client.clone(),
        &bus,
        published,
        connected.clone(),
    );
    tasks.spawn_to_end(publisher.run(tasks.clone()));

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
                // the publisher's task subscribes and publishes the retained messages: waiting
                // here for room in the request queue would block the event loop that drains it
                connected.notify_one();
            }
            Ok(Incoming::Publish { topic, payload }) => {
                bus.mqtt_stats().count_received();
                let Some(topic) = topic.strip_prefix(&prefix) else {
                    if bus.is_external_subscribed(&topic) {
                        bus.receive_external(&topic, payload);
                        // the broker sends the retained ones in a burst (Home Assistant's
                        // discovery configs): their subscriber takes each before the next
                        tokio::task::yield_now().await;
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
            // an MQTT 5 broker refusing a publish (its PUBACK / PUBREC names only the packet)
            Ok(Incoming::Rejected { code, reason }) => {
                let reason = reason.map(|r| format!(": {r}")).unwrap_or_default();
                tracing::error!("MQTT publish rejected by the broker: reason {code}{reason}");
            }
            Ok(Incoming::Closed) => {
                bus.mqtt_stats().set_connected(false);
                return;
            }
            Ok(Incoming::Other) => {}
            Err(_) if tasks.is_cancelled() => return,
            Err(e) => {
                bus.mqtt_stats().set_connected(false);
                match client::TooLarge::of(&e) {
                    Some(t) => tracing::error!("{}, reconnecting in 5s", t.explain()),
                    None => tracing::error!("MQTT error: {e}, reconnecting in 5s"),
                }
                tokio::select! {
                    () = tokio::time::sleep(Duration::from_secs(5)) => {}
                    () = tasks.cancelled() => return,
                }
            }
        }
    }
}

#[cfg(test)]
mod tests;
