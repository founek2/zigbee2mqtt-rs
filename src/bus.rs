//! Transport independent message bus: everything the bridge publishes goes through [`Bus`],
//! and MQTT / WebSocket subscribe to it. Topics never include `base_topic`.

use std::sync::Mutex;

use indexmap::IndexMap;
use serde_json::{Value as Json, json};
use tokio::sync::broadcast;

/// A message published by the bridge (topic without `base_topic`).
#[derive(Debug, Clone)]
pub struct Published {
    pub topic: String,
    pub payload: String,
    pub retain: bool,
    /// MQTT QoS (0 or 1)
    pub qos: u8,
}

/// A message received from MQTT or the WebSocket (topic without `base_topic`).
#[derive(Debug, Clone)]
pub struct Inbound {
    pub topic: String,
    pub payload: Json,
}

pub struct Bus {
    /// topic -> (payload, QoS)
    retained: Mutex<IndexMap<String, (String, u8)>>,
    tx: broadcast::Sender<Published>,
}

impl Default for Bus {
    fn default() -> Self {
        Self::new()
    }
}

impl Bus {
    pub fn new() -> Self {
        let (tx, _) = broadcast::channel(1024);
        Self {
            retained: Mutex::new(IndexMap::new()),
            tx,
        }
    }

    pub fn subscribe(&self) -> broadcast::Receiver<Published> {
        self.tx.subscribe()
    }

    pub fn publish(&self, topic: &str, payload: String, retain: bool) {
        self.publish_qos(topic, payload, retain, 0);
    }

    /// Like [`Self::publish`] with an MQTT QoS (zigbee2mqtt uses QoS 1 for availability).
    pub fn publish_qos(&self, topic: &str, payload: String, retain: bool, qos: u8) {
        {
            let mut r = self.retained.lock().expect("poisoned");
            if retain && !payload.is_empty() {
                r.insert(topic.to_string(), (payload.clone(), qos));
            } else if retain {
                r.shift_remove(topic);
            }
        }
        let _ = self.tx.send(Published {
            topic: topic.to_string(),
            payload,
            retain,
            qos,
        });
    }

    pub fn retained(&self) -> Vec<(String, String)> {
        self.retained
            .lock()
            .expect("poisoned")
            .iter()
            .map(|(k, (v, _))| (k.clone(), v.clone()))
            .collect()
    }

    /// Retained messages with their QoS (republished to MQTT after a reconnect).
    pub fn retained_with_qos(&self) -> Vec<(String, String, u8)> {
        self.retained
            .lock()
            .expect("poisoned")
            .iter()
            .map(|(k, (v, q))| (k.clone(), v.clone(), *q))
            .collect()
    }

    /// `bridge/event`
    pub fn event(&self, kind: &str, data: Json) {
        self.publish(
            "bridge/event",
            json!({"type": kind, "data": data}).to_string(),
            false,
        );
    }

    /// `bridge/logging`
    pub fn log(&self, level: &str, message: &str) {
        self.publish(
            "bridge/logging",
            json!({"level": level, "message": message, "namespace": "z2m"}).to_string(),
            false,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn qos_is_kept_for_live_and_retained_messages() {
        let bus = Bus::new();
        let mut rx = bus.subscribe();
        bus.publish_qos("door/availability", r#"{"state":"online"}"#.into(), true, 1);
        bus.publish("door", "{}".into(), true);
        assert_eq!(rx.try_recv().unwrap().qos, 1);
        assert_eq!(rx.try_recv().unwrap().qos, 0);
        assert_eq!(
            bus.retained_with_qos(),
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

    #[test]
    fn retained_messages_are_cached_and_cleared() {
        let bus = Bus::new();
        bus.publish("bridge/state", "{}".into(), true);
        bus.publish("dev", "{\"a\":1}".into(), true);
        bus.publish("dev", String::new(), true);
        bus.publish("transient", "x".into(), false);
        assert_eq!(
            bus.retained(),
            vec![("bridge/state".to_string(), "{}".to_string())]
        );
    }
}
