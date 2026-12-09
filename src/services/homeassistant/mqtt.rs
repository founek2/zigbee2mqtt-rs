//! Messages from MQTT: Home Assistant status and the retained discovery configs.

use std::sync::Arc;

use serde_json::{Map, Value as Json, json};

use super::{Entity, HomeAssistant, hash};
use crate::devices::Fields;
use crate::js;
use crate::services::DeviceIo;
use crate::types::Ieee;

impl<C: DeviceIo> HomeAssistant<C> {
    /// `onMQTTMessage`: retained discovery configs (at startup) and Home Assistant's status.
    pub(super) fn on_mqtt_message(self: &Arc<Self>, topic: &str, payload: &str) {
        let ha = &self.options.homeassistant;
        if topic == ha.status_topic {
            if payload.eq_ignore_ascii_case("online") {
                let this = self.clone();
                self.tasks.spawn(async move {
                    tokio::time::sleep(this.options.timings.online_republish_delay).await;
                    this.bus.publish_qos(
                        "bridge/state",
                        json!({"state": "online"}).to_string(),
                        true,
                        1,
                    );
                    for ieee in this.device_ids() {
                        if !this.io.state(ieee).is_empty() {
                            this.io.publish_state(ieee, Map::new());
                        }
                    }
                    for id in this.group_ids() {
                        if !this.io.group_state(id).is_empty() {
                            this.io.publish_group_state(id, Map::new());
                        }
                    }
                });
            }
            return;
        }
        let Some(relative) = topic
            .strip_prefix(&ha.discovery_topic)
            .and_then(|t| t.strip_prefix('/'))
        else {
            return;
        };
        let Some((component, id, object_id)) = parse_discovery_topic(relative) else {
            return;
        };
        let is_automation = component == "device_automation";
        let Ok(message) = serde_json::from_str::<Json>(payload) else {
            return;
        };
        let base = format!("{}/", self.options.base_topic);
        let ours = if is_automation {
            message
                .get_str("topic")
                .is_some_and(|t| t.starts_with(&base))
        } else {
            message
                .get("availability")
                .and_then(|a| a.get(0))
                .and_then(|a| a.get("topic"))
                .and_then(Json::as_str)
                .is_some_and(|t| t.starts_with(&base))
        };
        if !ours {
            return;
        }
        // groups use "<encoded base topic>_<id>", the bridge "<encoded base topic>_<ieee>"
        let id = match id.split_once('_') {
            Some((_, rest)) => rest.split('_').next().unwrap_or(rest),
            None => id,
        };
        let ieee = Ieee::parse_exact(id);
        let entity = if ieee == Some(self.bridge.ieee) {
            Some(Entity::Bridge)
        } else {
            ieee.and_then(|ieee| self.io.device(ieee))
                .filter(|d| !d.is_coordinator())
                .map(|d| Entity::Device(d.ieee_addr))
                .or_else(|| {
                    let id: u16 = id.parse().ok()?;
                    self.group(id).map(|_| Entity::Group(id))
                })
        };
        let mut clear = match &entity {
            None => true,
            Some(Entity::Device(ieee)) => self
                .io
                .device(*ieee)
                .is_none_or(|d| self.io.definition_for(&d).is_none()),
            Some(Entity::Bridge | Entity::Group(_)) => false,
        };
        if let Some(entity) = &entity
            && is_automation
        {
            let key = object_id.split_once('_').map_or("", |(k, _)| k);
            let trigger_topic = format!("{}/{}/{key}", self.options.base_topic, self.name(entity));
            if message.get_str("topic") == Some(trigger_topic.as_str()) {
                self.lock()
                    .entry(*entity)
                    .or_default()
                    .triggers
                    .insert(object_id.to_string());
            }
        }
        if let Some(entity) = &entity {
            let known = self
                .lock()
                .get(entity)
                .is_some_and(|d| d.messages.contains_key(relative));
            if !clear && !is_automation && !known {
                clear = true;
            }
            // devices excluded with `homeassistant: false`
            if self
                .entity_options(entity)
                .get("homeassistant")
                .is_some_and(|h| !js::truthy(h))
            {
                clear = true;
            }
        }
        if clear {
            tracing::debug!("Clearing outdated Home Assistant config '{topic}'");
            self.clear(relative);
        } else if let Some(entity) = entity {
            self.lock()
                .entry(entity)
                .or_default()
                .messages
                .insert(relative.to_string(), (hash(&message.to_string()), true));
        }
    }
}

/// `<component>/<id>/<object_id>/config` -> (component, id, object_id)
pub(super) fn parse_discovery_topic(topic: &str) -> Option<(&str, &str, &str)> {
    let rest = topic.strip_suffix("/config")?;
    let mut parts = rest.rsplitn(3, '/');
    let object_id = parts.next()?;
    let id = parts.next()?;
    let component = parts.next()?;
    Some((component, id, object_id))
}
