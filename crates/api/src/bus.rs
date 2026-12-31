//! Transport independent message bus: everything the bridge publishes goes through [`Bus`],
//! and MQTT / WebSocket subscribe to it. Topics never include `base_topic`, except for
//! *external* messages (Home Assistant discovery, ...), which are MQTT only and use the topic as is.

use parking_lot::Mutex;
use std::collections::BTreeSet;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

use indexmap::IndexMap;
use serde_json::{Value as Json, json};
use tokio::sync::mpsc::error::TrySendError;
use tokio::sync::{broadcast, mpsc};

use app::config::Delivery;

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
    /// to the reader of [`Self::external_messages`], if there is one
    external_tx: Mutex<Option<mpsc::Sender<ExternalMessage>>>,
    /// that reader is behind: messages are dropped
    external_full: AtomicBool,
    mqtt: MqttStats,
    /// how many messages `tx` keeps for slow subscribers
    capacity: usize,
    /// the last `bridge/logging` payload (zigbee2mqtt `lastBridgeLoggingPayload`)
    last_log: Mutex<String>,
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

/// How many external messages may wait for their reader: a broker sends the retained Home Assistant
/// configs (some ten per device) in one burst. The queue takes memory only for what is in it.
const EXTERNAL_CAPACITY: usize = 8192;

impl Bus {
    pub fn new() -> Self {
        Self::with_capacity(1024)
    }

    /// A bus keeping up to `capacity` published messages for slow subscribers.
    pub fn with_capacity(capacity: usize) -> Self {
        let (tx, _) = broadcast::channel(capacity);
        let (subscription_tx, _) = broadcast::channel(16);
        Self {
            retained: Mutex::new(IndexMap::new()),
            tx,
            external_filters: Mutex::default(),
            subscription_tx,
            external_tx: Mutex::default(),
            external_full: AtomicBool::default(),
            mqtt: MqttStats::default(),
            capacity,
            last_log: Mutex::default(),
        }
    }

    pub fn mqtt_stats(&self) -> &MqttStats {
        &self.mqtt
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
        let reader = self.external_tx.lock().clone();
        let Some(tx) = reader else {
            return;
        };
        let message = ExternalMessage {
            topic: topic.to_string(),
            payload,
        };
        let full = matches!(tx.try_send(message), Err(TrySendError::Full(_)));
        // once for all that are dropped in a row
        if full && !self.external_full.swap(full, Ordering::Relaxed) {
            tracing::warn!("Too many MQTT messages at once, they are dropped from '{topic}' on");
        } else if !full {
            self.external_full.store(false, Ordering::Relaxed);
        }
    }

    /// The messages of the external subscriptions from now on. They have one reader (Home Assistant
    /// discovery): the queue of the one before ends.
    pub fn external_messages(&self) -> mpsc::Receiver<ExternalMessage> {
        let (tx, rx) = mpsc::channel(EXTERNAL_CAPACITY);
        *self.external_tx.lock() = Some(tx);
        rx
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
pub(crate) mod tests {
    use super::*;

    /// zigbee2mqtt's frontend message: `stringify({topic, payload: parseJSON(payload,
    /// payload)})`.
    pub(crate) fn reference_frame(topic: &str, payload: &str) -> String {
        protocol::js::stable_stringify(&json!({"topic": topic, "payload": parse_payload(payload)}))
    }

    #[test]
    fn frames_embed_the_payload_byte_for_byte() {
        let payloads = [
            r#"{"state":"ON","brightness":254,"color":{"x":0.3127,"y":0.329},"linkquality":96}"#,
            r#"{"temperature":21.37,"humidity":48.1,"battery":100,"voltage":3005}"#,
            r#"{"message":"z2m: \"quoted\" \\ back\nslash","level":"info"}"#,
            r#"{"type":"device_joined","data":{"friendly_name":"Kuchyň ☀","ieee_address":"0x00124b0022334455"}}"#,
            r#"{"data":{},"status":"error","error":"Device 'x' does not exist","transaction":"a1"}"#,
            r#"[{"id":1,"members":[],"scenes":[]}]"#,
            r#"{"state":"online"}"#,
            r#"{"value":-1.5e-7,"big":18446744073709551615,"neg":-9007199254740993}"#,
            "online",
            "",
            "ON",
            "21.5",
            "true",
            "null",
            r#""quoted""#,
            "not {json",
        ];
        for payload in payloads {
            // published sorted or as it is (`JSON.stringify` topics): the frontend sorts both
            for body in [Body::new(payload.into()), Body::verbatim(payload.into())] {
                assert_eq!(
                    frame("dev/a\"b", &body),
                    reference_frame("dev/a\"b", payload),
                    "{payload}"
                );
            }
        }
    }

    #[test]
    fn topic_filters() {
        assert!(topic_matches(
            "homeassistant/#",
            "homeassistant/light/x/light/config"
        ));
        assert!(topic_matches(
            "homeassistant/status",
            "homeassistant/status"
        ));
        assert!(!topic_matches(
            "homeassistant/status",
            "homeassistant/status/x"
        ));
        assert!(topic_matches("a/+/c", "a/b/c"));
        assert!(!topic_matches("a/+/c", "a/b/d"));
        assert!(!topic_matches(
            "homeassistant/#",
            "zigbee2mqtt/bridge/state"
        ));
    }

    /// zigbee2mqtt `retainedMessages` hold every retained publish: external (Home Assistant
    /// discovery) and attribute topics are republished after a reconnect too, but the frontend
    /// only gets the topics under `base_topic` it receives live.
    #[test]
    fn external_and_attribute_messages_are_retained_for_mqtt() {
        let bus = Bus::new();
        let mut rx = bus.subscribe();
        bus.publish_with(
            "homeassistant/sensor/x/config",
            "{}".to_string().into(),
            Delivery::retained(1),
            Scope::External,
        );
        let p = rx.try_recv().unwrap();
        assert!(p.is_external() && p.retain && p.qos == 1);
        let d = Delivery {
            retain: true,
            ..Default::default()
        };
        bus.publish_with("lamp/state", "ON".to_string().into(), d, Scope::Mqtt);
        // an external topic and one under `base_topic` with the same name are kept apart
        bus.publish("homeassistant/sensor/x/config", "base".into(), true);
        assert_eq!(
            topics(bus.retained()),
            vec![(
                "homeassistant/sensor/x/config".to_string(),
                "base".to_string()
            )]
        );
        let mqtt: Vec<_> = (bus.retained_messages().into_iter())
            .map(|p| (p.scope, p.topic.clone(), p.payload.to_string()))
            .collect();
        assert_eq!(
            mqtt,
            [
                (
                    Scope::External,
                    "homeassistant/sensor/x/config".to_string(),
                    "{}".to_string()
                ),
                (Scope::Mqtt, "lamp/state".to_string(), "ON".to_string()),
                (
                    Scope::All,
                    "homeassistant/sensor/x/config".to_string(),
                    "base".to_string()
                ),
            ]
        );
        bus.publish_with(
            "homeassistant/sensor/x/config",
            String::new().into(),
            Delivery::retained(1),
            Scope::External,
        );
        assert_eq!(
            bus.retained_messages().len(),
            2,
            "an empty payload clears it"
        );
    }

    /// zigbee2mqtt `bridge.ts` skips a `bridge/logging` payload equal to the previous one;
    /// log lines give way to other messages when the bus fills up.
    #[test]
    fn repeated_and_overflowing_log_lines_are_dropped() {
        let bus = Bus::with_capacity(8);
        let mut rx = bus.subscribe();
        bus.log("debug", "z2m: a");
        bus.log("debug", "z2m: a");
        bus.log("info", "z2m: a");
        let logged = |rx: &mut broadcast::Receiver<Arc<Published>>| {
            std::iter::from_fn(|| rx.try_recv().ok())
                .map(|p| p.payload.to_string())
                .collect::<Vec<_>>()
        };
        assert_eq!(
            logged(&mut rx),
            [
                r#"{"level":"debug","message":"z2m: a"}"#,
                r#"{"level":"info","message":"z2m: a"}"#
            ]
        );
        for i in 0..5 {
            bus.publish(&format!("lamp{i}"), "{}".into(), false);
        }
        bus.log("info", "z2m: b");
        assert_eq!(logged(&mut rx).len(), 5, "the log line was dropped");
        bus.log("info", "z2m: b");
        assert_eq!(logged(&mut rx).len(), 1, "room again");
    }

    #[test]
    fn external_subscriptions() {
        let bus = Bus::new();
        let mut changes = bus.subscription_changes();
        bus.subscribe_external("homeassistant/status");
        bus.subscribe_external("homeassistant/status");
        assert_eq!(
            changes.try_recv().unwrap(),
            SubscriptionChange::Subscribe("homeassistant/status".into())
        );
        assert!(changes.try_recv().is_err(), "subscribed once");
        assert!(bus.is_external_subscribed("homeassistant/status"));
        bus.unsubscribe_external("homeassistant/status");
        assert!(!bus.is_external_subscribed("homeassistant/status"));
    }

    #[test]
    fn qos_is_kept_for_live_and_retained_messages() {
        let bus = Bus::new();
        let mut rx = bus.subscribe();
        let online = r#"{"state":"online"}"#.to_string().into();
        bus.publish_with(
            "door/availability",
            online,
            Delivery::retained(1),
            Scope::All,
        );
        bus.publish("door", "{}".into(), true);
        assert_eq!(rx.try_recv().unwrap().qos, 1);
        assert_eq!(rx.try_recv().unwrap().qos, 0);
        let retained: Vec<_> = (bus.retained_messages().into_iter())
            .map(|p| (p.topic.clone(), p.payload.to_string(), p.qos))
            .collect();
        assert_eq!(
            retained,
            vec![
                (
                    "door/availability".to_string(),
                    r#"{"state":"online"}"#.to_string(),
                    1
                ),
                ("door".to_string(), "{}".to_string(), 0)
            ]
        );
    }

    /// zigbee2mqtt `retainedMessages` keep the publish options: the expiry (`retention`) is
    /// sent again with the retained state after a reconnect.
    #[test]
    fn retained_state_keeps_its_expiry() {
        let bus = Bus::new();
        let mut rx = bus.subscribe();
        let d = Delivery {
            retain: true,
            qos: 2,
            expiry: Some(37),
        };
        bus.publish_with("door", "{}".to_string().into(), d, Scope::All);
        let p = rx.try_recv().unwrap();
        assert_eq!((p.qos, p.expiry), (2, Some(37)));
        let p = &bus.retained_messages()[0];
        assert_eq!((p.qos, p.expiry), (2, Some(37)));
        bus.publish_with("door", String::new().into(), d, Scope::All);
        assert!(bus.retained_messages().is_empty());
    }

    #[test]
    fn retained_messages_are_cached_and_cleared() {
        let bus = Bus::new();
        bus.publish("bridge/state", "{}".into(), true);
        bus.publish("dev", "{\"a\":1}".into(), true);
        bus.publish("dev", String::new(), true);
        bus.publish("transient", "x".into(), false);
        assert_eq!(
            topics(bus.retained()),
            vec![("bridge/state".to_string(), "{}".to_string())]
        );
    }

    fn topics(messages: Vec<Arc<Published>>) -> Vec<(String, String)> {
        (messages.iter())
            .map(|p| (p.topic.clone(), p.payload.to_string()))
            .collect()
    }

    /// zigbee2mqtt's frontend sends a payload that parses as JSON as JSON, anything else (an
    /// empty payload clearing a topic, `output: attribute` values) as a string.
    #[test]
    fn payloads_know_whether_they_are_json() {
        for json in [
            r#"{"state":"ON"}"#,
            "[1,2]",
            "12.5",
            "true",
            "null",
            r#""ON""#,
        ] {
            assert!(Body::new(json.into()).is_json(), "{json}");
        }
        for text in ["", "ON", "online", "{", "1 2"] {
            assert!(!Body::new(text.into()).is_json(), "{text}");
        }
    }

    /// zigbee2mqtt publishes with `stringify` (keys sorted, numbers as JavaScript writes them),
    /// except the topics it writes with `JSON.stringify`; scalars are published as they are.
    #[test]
    fn json_payloads_are_published_sorted_unless_verbatim() {
        let sorted =
            Body::new(r#"{"state":"ON","brightness":254.0,"color":{"y":0.3,"x":0.1}}"#.into());
        assert_eq!(
            sorted,
            r#"{"brightness":254,"color":{"x":0.1,"y":0.3},"state":"ON"}"#
        );
        assert_eq!(
            Body::new("[{\"b\":1,\"a\":2}]".into()),
            r#"[{"a":2,"b":1}]"#
        );
        for scalar in ["21.50", "1e3", r#""ON""#, "ON", ""] {
            assert_eq!(Body::new(scalar.into()), scalar);
        }
        let verbatim = Body::verbatim(r#"{"state":"online","since":1}"#.into());
        assert_eq!(verbatim, r#"{"state":"online","since":1}"#);
        assert_eq!(verbatim.sorted(), r#"{"since":1,"state":"online"}"#);
    }
}
