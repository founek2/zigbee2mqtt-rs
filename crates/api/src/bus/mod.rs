//! Transport independent message bus: everything the bridge publishes goes through [`Bus`],
//! and MQTT / WebSocket subscribe to it. Topics never include `base_topic`, except for
//! *external* messages (Home Assistant discovery, ...), which are MQTT only and use the topic as is.

use parking_lot::Mutex;
use std::collections::BTreeSet;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

use indexmap::IndexMap;
use serde_json::{Value as Json, json};
use tokio::sync::{broadcast, watch};

use app::config::Delivery;

mod feed;

use feed::Backlog;
pub use feed::MqttFeed;

/// A message published by the bridge (topic without `base_topic`). Subscribers and the
/// retained cache share one copy (`Arc<Published>`).
#[derive(Debug)]
pub struct Published {
    pub topic: String,
    pub payload: Body,
    pub retain: bool,
    /// MQTT QoS (0, 1 or 2)
    pub qos: u8,
    /// MQTT 5 message expiry interval in seconds (zigbee2mqtt device / group `retention`)
    pub expiry: Option<u32>,
    pub scope: Scope,
}

/// Where a published message goes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Scope {
    /// under `base_topic`, to MQTT and the frontend
    All,
    /// under `base_topic`, MQTT only (zigbee2mqtt's `output: attribute` topics, which its
    /// frontend never receives)
    Mqtt,
    /// `topic` as is, not under `base_topic` (Home Assistant discovery, ...): MQTT only
    External,
    /// to the frontend only (the JSON entity state when `advanced.output` is `attribute`); not
    /// cached
    Frontend,
}

impl Published {
    pub fn is_external(&self) -> bool {
        self.scope == Scope::External
    }
}

/// The payload of a published message as it was published. Whether it is JSON is checked once,
/// on publishing, so the frontend embeds it without parsing it again (zigbee2mqtt's
/// `parseJSON(payload, payload)`: anything else is sent as a string).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Body {
    text: Arc<str>,
    json: bool,
    /// a JSON object or array whose keys are in the order it was built in ([`Body::verbatim`])
    unsorted: bool,
}

impl Body {
    /// A payload as zigbee2mqtt publishes almost all of them (its `stringify`): a JSON object or
    /// array is written again with its keys sorted ([`protocol::js::stable_stringify`]); any other
    /// payload (`ON`, `21.5`, `"text"`) is kept as it is.
    pub fn new(text: String) -> Self {
        let sorted = Self::is_document(&text)
            .then(|| protocol::js::stable_stringify_str(&text))
            .flatten();
        match sorted {
            Some(sorted) => Self {
                text: sorted.into(),
                json: true,
                unsorted: false,
            },
            None => Self::verbatim(text),
        }
    }

    /// A payload kept as it is, keys in the order they were written: what zigbee2mqtt publishes
    /// with `JSON.stringify` (`bridge/state`, `bridge/health`, `<name>/availability`).
    pub fn verbatim(text: String) -> Self {
        let json = serde_json::from_str::<serde::de::IgnoredAny>(&text).is_ok();
        let unsorted = json && Self::is_document(&text);
        Self {
            text: text.into(),
            json,
            unsorted,
        }
    }

    /// Whether the payload, if it is JSON, is an object or array (whose keys are sorted). Its
    /// keys are sorted from the text ([`protocol::js::stable_stringify_str`]): no tree of a
    /// large payload (`bridge/definitions`) is built.
    fn is_document(text: &str) -> bool {
        text.starts_with(['{', '['])
    }

    /// The payload as zigbee2mqtt's `stringify` writes it (its frontend writes every message
    /// with it): keys sorted.
    pub fn sorted(&self) -> std::borrow::Cow<'_, str> {
        match (self.unsorted)
            .then(|| protocol::js::stable_stringify_str(&self.text))
            .flatten()
        {
            Some(sorted) => sorted.into(),
            None => (*self.text).into(),
        }
    }

    pub fn as_str(&self) -> &str {
        &self.text
    }

    /// Whether the payload is a JSON document.
    pub fn is_json(&self) -> bool {
        self.json
    }
}

/// A JSON payload has its keys sorted ([`Body::new`]).
impl From<String> for Body {
    fn from(text: String) -> Self {
        Self::new(text)
    }
}

impl std::ops::Deref for Body {
    type Target = str;

    fn deref(&self) -> &str {
        &self.text
    }
}

impl PartialEq<str> for Body {
    fn eq(&self, other: &str) -> bool {
        *self.text == *other
    }
}

impl PartialEq<&str> for Body {
    fn eq(&self, other: &&str) -> bool {
        *self.text == **other
    }
}

/// A message received from MQTT on a topic outside `base_topic` (see [`Bus::subscribe_external`]).
#[derive(Debug, Clone)]
pub struct ExternalMessage {
    pub topic: String,
    pub payload: String,
}

/// A change of the external MQTT subscriptions, applied by the MQTT transport.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SubscriptionChange {
    Subscribe(String),
    Unsubscribe(String),
}

/// A message received from MQTT or the WebSocket (topic without `base_topic`).
#[derive(Debug, Clone)]
pub struct Inbound {
    pub topic: String,
    pub payload: Json,
}

pub struct Bus {
    /// (external, topic) -> the last retained message, republished to MQTT after a reconnect
    /// (zigbee2mqtt `retainedMessages`: every retained publish, attribute and external topics
    /// included)
    retained: Mutex<IndexMap<(bool, String), Arc<Published>>>,
    tx: broadcast::Sender<Arc<Published>>,
    /// active subscriptions to topics outside `base_topic`
    external_filters: Mutex<BTreeSet<String>>,
    subscription_tx: broadcast::Sender<SubscriptionChange>,
    external_tx: broadcast::Sender<ExternalMessage>,
    mqtt: MqttStats,
    /// how many messages `tx` keeps for slow subscribers
    capacity: usize,
    /// the last `bridge/logging` payload (zigbee2mqtt `lastBridgeLoggingPayload`)
    last_log: Mutex<String>,
    /// how far the MQTT publisher is behind
    backlog: Backlog,
    /// MQTT is connected and its subscriptions are made (once, at the first connect)
    mqtt_subscribed: watch::Sender<bool>,
}

/// MQTT connection figures for `bridge/health`, updated by the MQTT transport.
#[derive(Default)]
pub struct MqttStats {
    connected: AtomicBool,
    published: AtomicU64,
    received: AtomicU64,
}

impl MqttStats {
    pub fn set_connected(&self, connected: bool) {
        self.connected.store(connected, Ordering::Relaxed);
    }

    pub fn is_connected(&self) -> bool {
        self.connected.load(Ordering::Relaxed)
    }

    pub fn count_published(&self) {
        self.published.fetch_add(1, Ordering::Relaxed);
    }

    pub fn count_received(&self) {
        self.received.fetch_add(1, Ordering::Relaxed);
    }

    /// zigbee2mqtt `health.reset_on_check`: the counts start from 0.
    pub fn reset_counts(&self) {
        self.published.store(0, Ordering::Relaxed);
        self.received.store(0, Ordering::Relaxed);
    }

    /// `(connected, published, received)`
    pub fn snapshot(&self) -> (bool, u64, u64) {
        (
            self.connected.load(Ordering::Relaxed),
            self.published.load(Ordering::Relaxed),
            self.received.load(Ordering::Relaxed),
        )
    }
}

impl Default for Bus {
    fn default() -> Self {
        Self::new()
    }
}

impl Bus {
    pub fn new() -> Self {
        Self::with_capacity(1024)
    }

    /// A bus keeping up to `capacity` published messages for slow subscribers.
    pub fn with_capacity(capacity: usize) -> Self {
        let (tx, _) = broadcast::channel(capacity);
        let (subscription_tx, _) = broadcast::channel(16);
        let (external_tx, _) = broadcast::channel(256);
        Self {
            retained: Mutex::new(IndexMap::new()),
            tx,
            external_filters: Mutex::default(),
            subscription_tx,
            external_tx,
            mqtt: MqttStats::default(),
            capacity,
            last_log: Mutex::default(),
            backlog: Backlog::default(),
            mqtt_subscribed: watch::Sender::new(false),
        }
    }

    pub fn mqtt_stats(&self) -> &MqttStats {
        &self.mqtt
    }

    /// Set by the MQTT transport once it is connected and subscribed (zigbee2mqtt starts its
    /// extensions only then).
    pub fn set_mqtt_subscribed(&self) {
        self.mqtt_subscribed.send_replace(true);
    }

    /// Returns once MQTT is connected and subscribed ([`Self::set_mqtt_subscribed`]).
    pub async fn mqtt_subscribed(&self) {
        let mut subscribed = self.mqtt_subscribed.subscribe();
        // the sender lives as long as the bus
        let _ = subscribed.wait_for(|s| *s).await;
    }

    pub fn subscribe(&self) -> broadcast::Receiver<Arc<Published>> {
        self.tx.subscribe()
    }

    /// Publishes `payload` (JSON with its keys sorted) under `base_topic` to MQTT (QoS 0) and the
    /// frontend.
    pub fn publish(&self, topic: &str, payload: String, retain: bool) {
        let delivery = Delivery {
            retain,
            ..Delivery::default()
        };
        self.publish_with(topic, Body::new(payload), delivery, Scope::All);
    }

    /// Publishes `body` with `delivery` (retain, QoS, MQTT 5 expiry) to `scope`. Retained
    /// messages are cached for MQTT reconnects (an empty payload clears the topic), except those
    /// to the frontend only.
    pub fn publish_with(&self, topic: &str, body: Body, delivery: Delivery, scope: Scope) {
        let Delivery {
            retain,
            qos,
            expiry,
        } = delivery;
        let p = Arc::new(Published {
            topic: topic.to_string(),
            payload: body,
            retain,
            qos,
            expiry,
            scope,
        });
        if retain && scope != Scope::Frontend {
            let mut r = self.retained.lock();
            let key = (p.is_external(), p.topic.clone());
            if p.payload.is_empty() {
                r.shift_remove(&key);
            } else {
                r.insert(key, p.clone());
            }
        }
        self.backlog.sent();
        let _ = self.tx.send(p);
    }

    /// Subscribes to an MQTT topic filter outside `base_topic`; matching messages arrive on
    /// [`Self::external_messages`].
    pub fn subscribe_external(&self, filter: &str) {
        if self.external_filters.lock().insert(filter.to_string()) {
            let _ = self
                .subscription_tx
                .send(SubscriptionChange::Subscribe(filter.to_string()));
        }
    }

    pub fn unsubscribe_external(&self, filter: &str) {
        if self.external_filters.lock().remove(filter) {
            let _ = self
                .subscription_tx
                .send(SubscriptionChange::Unsubscribe(filter.to_string()));
        }
    }

    /// The active external subscriptions (the MQTT transport subscribes them after connecting).
    pub fn external_filters(&self) -> Vec<String> {
        self.external_filters.lock().iter().cloned().collect()
    }

    /// Whether `topic` matches one of the active external subscriptions.
    pub fn is_external_subscribed(&self, topic: &str) -> bool {
        self.external_filters
            .lock()
            .iter()
            .any(|f| topic_matches(f, topic))
    }

    pub fn subscription_changes(&self) -> broadcast::Receiver<SubscriptionChange> {
        self.subscription_tx.subscribe()
    }

    /// Delivers a message received on an external subscription.
    pub fn receive_external(&self, topic: &str, payload: String) {
        let _ = self.external_tx.send(ExternalMessage {
            topic: topic.to_string(),
            payload,
        });
    }

    pub fn external_messages(&self) -> broadcast::Receiver<ExternalMessage> {
        self.external_tx.subscribe()
    }

    /// The retained messages under `base_topic` that the frontend gets too.
    pub fn retained(&self) -> Vec<Arc<Published>> {
        self.retained
            .lock()
            .values()
            .filter(|p| p.scope == Scope::All)
            .cloned()
            .collect()
    }

    /// The retained messages as published, QoS and expiry included (republished to MQTT
    /// after a reconnect).
    pub fn retained_messages(&self) -> Vec<Arc<Published>> {
        self.retained.lock().values().cloned().collect()
    }

    /// `bridge/event`: `{"type": .., "data": ..}`.
    pub fn event(&self, event: &impl serde::Serialize) {
        match serde_json::to_string(event) {
            Ok(payload) => self.publish("bridge/event", payload, false),
            Err(e) => tracing::error!("Failed to serialize a bridge event: {e}"),
        }
    }

    /// `bridge/logging`. Like zigbee2mqtt, a payload equal to the previous one isn't published
    /// again. A line is dropped while the bus is more than half full, so a flood of log lines
    /// (`log_debug_to_mqtt_frontend`) can't make slow subscribers lose device messages.
    pub fn log(&self, level: &str, message: &str) {
        // zigbee2mqtt's `{message, level, namespace}` with `namespace` undefined (winston
        // records carry it only in the message), so JSON.stringify drops it
        let payload = json!({"message": message, "level": level}).to_string();
        if self.tx.len() > self.capacity / 2 {
            return;
        }
        {
            let mut last = self.last_log.lock();
            if *last == payload {
                return;
            }
            last.clone_from(&payload);
        }
        self.publish("bridge/logging", payload, false);
    }
}

/// MQTT topic filter matching (`+` one level, `#` the rest).
pub fn topic_matches(filter: &str, topic: &str) -> bool {
    let mut t = topic.split('/');
    for f in filter.split('/') {
        match f {
            "#" => return true,
            "+" => {
                if t.next().is_none() {
                    return false;
                }
            }
            level => {
                if t.next() != Some(level) {
                    return false;
                }
            }
        }
    }
    t.next().is_none()
}

/// A payload as JSON, or as a JSON string when it is not JSON.
pub fn parse_payload(payload: &str) -> Json {
    serde_json::from_str(payload).unwrap_or_else(|_| Json::String(payload.to_string()))
}

/// A published message as zigbee2mqtt's frontend sends it, `stringify({topic, payload})` (so
/// `{"payload":..,"topic":..}`): a JSON payload with its keys sorted (`parseJSON(payload,
/// payload)`), anything else as a string. A payload published sorted is embedded without
/// parsing it again.
pub fn frame(topic: &str, payload: &Body) -> String {
    let topic = Json::from(topic);
    if payload.is_json() {
        format!(r#"{{"payload":{},"topic":{topic}}}"#, payload.sorted())
    } else {
        let text = Json::from(payload.as_str());
        format!(r#"{{"payload":{text},"topic":{topic}}}"#)
    }
}

#[cfg(test)]
pub(crate) mod tests;
