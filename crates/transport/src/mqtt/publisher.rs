//! The bus to the broker, in one task, so that the broker ends up with the latest message of every
//! topic: what is published, and after each (re)connect the subscriptions and retained messages.

use std::collections::BTreeMap;
use std::sync::Arc;
use std::time::Duration;

use anyhow::Result;
use tokio::sync::broadcast::error::{RecvError, TryRecvError};
use tokio::sync::{Notify, broadcast};

use super::client::{Client, Message};
use api::bus::{Bus, Published, Scope};
use app::config::MqttSettings;
use model::tasks::Tasks;

/// How many messages may wait until the broker has sent its retained ones: as many as the bus keeps.
const MOST_WAITING: usize = 1024;

pub(super) struct Publisher {
    client: Client,
    bus: Arc<Bus>,
    published: broadcast::Receiver<Arc<Published>>,
    /// Notified on each (re)connect
    connected: Arc<Notify>,
    base: String,
    /// zigbee2mqtt `force_disable_retain`: nothing is published retained
    retain: bool,
    /// Until the first connection: the last message of each topic. zigbee2mqtt connects before
    /// it starts anything (and doesn't start without a broker).
    held: Option<BTreeMap<String, Arc<Published>>>,
}

impl Publisher {
    pub(super) fn new(
        settings: &MqttSettings,
        client: Client,
        bus: &Arc<Bus>,
        published: broadcast::Receiver<Arc<Published>>,
        connected: Arc<Notify>,
    ) -> Self {
        Self {
            client,
            bus: bus.clone(),
            published,
            connected,
            base: settings.base_topic.clone(),
            retain: !settings.force_disable_retain,
            held: Some(BTreeMap::new()),
        }
    }

    /// Runs until `stop` is cancelled; then sends what is on the bus, and DISCONNECT.
    pub(super) async fn run(mut self, stop: Tasks) {
        loop {
            tokio::select! {
                biased;
                () = stop.cancelled() => break,
                () = self.connected.notified() => self.on_connected(&stop).await,
                received = self.published.recv() => match received {
                    Ok(p) => self.forward(p).await,
                    Err(RecvError::Lagged(n)) => lagged(n),
                    Err(RecvError::Closed) => return,
                },
            }
        }
        loop {
            match self.published.try_recv() {
                Ok(p) => self.forward(p).await,
                Err(TryRecvError::Lagged(n)) => lagged(n),
                Err(TryRecvError::Empty | TryRecvError::Closed) => break,
            }
        }
        tracing::info!("Disconnecting from MQTT server");
        if let Err(e) = self.client.disconnect().await {
            tracing::debug!("MQTT disconnect failed: {e}");
        }
    }

    /// Subscribes, and makes sure the broker has the retained messages (with their expiry, like
    /// zigbee2mqtt's `retainedMessages`): it may have lost them. What is published in the meantime
    /// follows them.
    async fn on_connected(&mut self, stop: &Tasks) {
        if let Err(e) = self.subscribe().await {
            tracing::error!("MQTT subscribe failed: {e}");
        }
        let (retained, mut published) = as_of_now(&self.bus, &mut self.published);
        self.receive_retained(&mut published, stop).await;
        self.publish_retained(retained).await;
        for p in published {
            self.forward(p).await;
        }
    }

    /// Waits for the retained messages of the subscriptions: until none has come for a moment, at
    /// most 5 s. Mosquitto drops what is too much for its queue (`max_queued_messages`, 1000), the
    /// acknowledgements of what is published meanwhile included. zigbee2mqtt doesn't wait.
    ///
    /// What the bus publishes meanwhile is added to `published`; [`MOST_WAITING`] end the wait.
    async fn receive_retained(&mut self, published: &mut Vec<Arc<Published>>, stop: &Tasks) {
        let mut before = None;
        for _ in 0..25 {
            let (connected, _, received) = self.bus.mqtt_stats().snapshot();
            if !connected || before == Some(received) {
                return;
            }
            before = Some(received);
            let moment = tokio::time::sleep(Duration::from_millis(200));
            tokio::pin!(moment);
            loop {
                tokio::select! {
                    biased;
                    () = stop.cancelled() => return,
                    () = &mut moment => break,
                    p = self.published.recv() => match p {
                        Ok(p) => published.push(p),
                        Err(RecvError::Lagged(n)) => lagged(n),
                        Err(RecvError::Closed) => return,
                    },
                }
                if published.len() >= MOST_WAITING {
                    return;
                }
            }
        }
    }

    /// Publishes the retained messages of the bus, then what was held until the first connection.
    async fn publish_retained(&mut self, retained: Vec<Arc<Published>>) {
        for p in retained {
            // lost again: all of them follow the next connect
            if !self.bus.mqtt_stats().is_connected() {
                return;
            }
            let message = self.message(&p);
            let topic = message.topic.clone();
            if let Err(e) = self.client.publish(message).await {
                tracing::warn!("Failed to publish retained {topic}: {e}");
            }
        }
        for p in self.held.take().unwrap_or_default().into_values() {
            self.send(&p).await;
        }
    }

    async fn subscribe(&self) -> Result<()> {
        self.client.subscribe(format!("{}/#", self.base)).await?;
        for filter in self.bus.external_filters() {
            self.client.subscribe(filter).await?;
        }
        Ok(())
    }

    /// A message of the bus: sent, or held until the first connection.
    async fn forward(&mut self, p: Arc<Published>) {
        if p.scope == Scope::Frontend {
            return;
        }
        let Some(held) = &mut self.held else {
            return self.send(&p).await;
        };
        let topic = topic(&self.base, &p);
        if p.retain && !p.payload.is_empty() {
            // the bus has it; what was published there before (a clear) must not follow it
            held.remove(&topic);
        } else if p.topic != LOGGING {
            held.insert(topic, p);
        }
    }

    /// zigbee2mqtt `Mqtt.publish`: without a connection the message is dropped, so an outage
    /// doesn't end with old messages (a button pressed an hour ago).
    async fn send(&self, p: &Published) {
        let message = self.message(p);
        let topic = message.topic.clone();
        let stats = self.bus.mqtt_stats();
        if !stats.is_connected() {
            if logged(p) {
                let payload = p.payload.as_str();
                tracing::error!("Not connected to MQTT server!");
                tracing::error!("Cannot send message: topic: '{topic}', payload: '{payload}");
            }
            return;
        }
        if logged(p) {
            let payload = p.payload.as_str();
            tracing::info!("MQTT publish: topic '{topic}', payload '{payload}'");
        }
        match self.client.publish(message).await {
            Ok(()) => stats.count_published(),
            // a failed `bridge/logging` isn't logged: that line would be published again
            Err(_) if p.topic == LOGGING => {}
            Err(e) => tracing::error!("MQTT publish failed: topic '{topic}': {e}"),
        }
    }

    fn message(&self, p: &Published) -> Message {
        Message {
            topic: topic(&self.base, p),
            payload: p.payload.as_bytes().to_vec(),
            qos: p.qos,
            retain: p.retain && self.retain,
            expiry: p.expiry,
        }
    }
}

/// The retained messages of the bus as of now, and what is published but not read yet, which follows
/// them. A message is in one of the two.
fn as_of_now(
    bus: &Bus,
    published: &mut broadcast::Receiver<Arc<Published>>,
) -> (Vec<Arc<Published>>, Vec<Arc<Published>>) {
    let mut unread = vec![];
    loop {
        match published.try_recv() {
            Ok(p) => unread.push(p),
            Err(TryRecvError::Lagged(n)) => lagged(n),
            Err(TryRecvError::Empty | TryRecvError::Closed) => break,
        }
    }
    let mut retained = bus.retained_messages();
    retained.retain(|r| !unread.iter().any(|p| Arc::ptr_eq(p, r)));
    (retained, unread)
}

/// The MQTT topic of a message: under `base_topic` unless external.
fn topic(base: &str, p: &Published) -> String {
    if p.is_external() {
        p.topic.clone()
    } else {
        format!("{base}/{}", p.topic)
    }
}

fn lagged(messages: u64) {
    tracing::warn!("MQTT publisher lagged, {messages} messages dropped");
}

const LOGGING: &str = "bridge/logging";

/// The topics zigbee2mqtt publishes with `skipLog` (its `bridge/logging`, and the large retained
/// bridge payloads); every other publish is logged as `MQTT publish: ..`.
const UNLOGGED: [&str; 7] = [
    LOGGING,
    "bridge/info",
    "bridge/devices",
    "bridge/groups",
    "bridge/definitions",
    "bridge/converters",
    "bridge/extensions",
];

/// Whether zigbee2mqtt logs the publish of `p` (`Mqtt.publish` without `skipLog`).
fn logged(p: &Published) -> bool {
    p.is_external() || !UNLOGGED.contains(&p.topic.as_str())
}

#[cfg(test)]
mod tests {
    use api::bus::Body;

    use super::*;

    fn published(topic: &str, scope: Scope) -> Published {
        Published {
            topic: topic.into(),
            payload: Body::new("{}".into()),
            retain: false,
            qos: 0,
            expiry: None,
            scope,
        }
    }

    /// A retained message is on the bus twice until it is read, and must not be sent twice.
    #[test]
    fn a_message_is_either_retained_or_still_to_be_read() {
        let bus = Bus::new();
        bus.publish("lamp", "1".into(), true);
        let mut rx = bus.subscribe();
        assert_eq!(payloads(as_of_now(&bus, &mut rx)), ("1".into(), "".into()));
        for payload in ["2", "3"] {
            bus.publish("lamp", payload.into(), true);
        }
        bus.publish("button", "4".into(), false);
        assert_eq!(
            payloads(as_of_now(&bus, &mut rx)),
            ("".into(), "234".into())
        );
        assert_eq!(payloads(as_of_now(&bus, &mut rx)), ("3".into(), "".into()));
    }

    fn payloads(
        (retained, unread): (Vec<Arc<Published>>, Vec<Arc<Published>>),
    ) -> (String, String) {
        let of = |list: Vec<Arc<Published>>| list.iter().map(|p| p.payload.as_str()).collect();
        (of(retained), of(unread))
    }

    /// zigbee2mqtt's `skipLog` publishes: extension/bridge.ts (`bridge/logging`, `bridge/info`,
    /// `bridge/devices`, `bridge/groups`, `bridge/definitions`), extension/externalJS.ts.
    #[test]
    fn publishes_logged_like_zigbee2mqtt() {
        for topic in UNLOGGED {
            assert!(!logged(&published(topic, Scope::All)), "{topic}");
        }
        for topic in [
            "kitchen_light",
            "kitchen_light/availability",
            "bridge/state",
        ] {
            assert!(logged(&published(topic, Scope::All)), "{topic}");
        }
        assert!(logged(&published(
            "bridge/response/permit_join",
            Scope::All
        )));
        assert!(logged(&published("kitchen_light/state", Scope::Mqtt)));
        // Home Assistant discovery, outside `base_topic`
        let discovery = "homeassistant/light/0x00158d0001234567/light/config";
        assert!(logged(&published(discovery, Scope::External)));
    }
}
