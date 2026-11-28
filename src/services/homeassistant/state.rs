//! Device states seen by Home Assistant: message adjustments and device triggers.

use serde_json::{Map, Value as Json, json};

use super::{Entity, HomeAssistant};
use crate::services::DeviceIo;
use crate::util::js_truthy;

use super::mqtt::parse_discovery_topic;

impl<C: DeviceIo> HomeAssistant<C> {
    /// `onPublishEntityState`
    pub(super) fn on_publish_entity_state(&self, ieee: &str, message: &Map<String, Json>) {
        let name = self.io.friendly_name(ieee);
        // endpoint lights / covers: republish `<attr>_<endpoint>` as `<attr>` on `<name>/<endpoint>`
        let endpoints: Vec<String> = self
            .lock()
            .get(ieee)
            .map(|d| {
                d.messages
                    .keys()
                    .filter_map(|t| {
                        let (component, _, object_id) = parse_discovery_topic(t)?;
                        match component {
                            "light" => object_id.strip_prefix("light_"),
                            "cover" => object_id.strip_prefix("cover_"),
                            _ => None,
                        }
                        .map(str::to_string)
                    })
                    .collect()
            })
            .unwrap_or_default();
        for endpoint in endpoints {
            let suffix = format!("_{endpoint}");
            let payload: Map<String, Json> = message
                .iter()
                .filter_map(|(k, v)| {
                    k.strip_suffix(&suffix)
                        .filter(|base| !base.is_empty())
                        .map(|base| (base.to_string(), v.clone()))
                })
                .collect();
            if !payload.is_empty() {
                self.bus.publish(
                    &format!("{name}/{endpoint}"),
                    Json::Object(payload).to_string(),
                    false,
                );
            }
        }
        let Some(action) = message.get("action").filter(|a| js_truthy(a)) else {
            return;
        };
        // an empty action afterwards lets Home Assistant automations use the legacy sensor
        if self.options.homeassistant.legacy_action_sensor {
            self.io
                .publish_state(ieee, Map::from_iter([("action".into(), json!(""))]));
        }
        let has_definition = self
            .io
            .device(ieee)
            .is_some_and(|d| self.io.definition_for(&d).is_some());
        if has_definition {
            let value = match action {
                Json::String(s) => s.clone(),
                other => other.to_string(),
            };
            self.publish_device_trigger(ieee, "action", &value, false);
            self.bus.publish(&format!("{name}/action"), value, false);
        }
    }

    /// `publishDeviceTriggerDiscover`
    pub(super) fn publish_device_trigger(&self, ieee: &str, key: &str, value: &str, force: bool) {
        let entity = Entity::Device(ieee.to_string());
        let options = self.entity_options(&entity);
        if let Some(ha) = options.get("homeassistant") {
            let disabled = ha.is_null()
                || ha
                    .as_object()
                    .is_some_and(|o| o.get("device_automation").is_some_and(Json::is_null));
            if disabled {
                return;
            }
        }
        let trigger = format!("{key}_{value}");
        if !force
            && self
                .lock()
                .get(ieee)
                .is_some_and(|d| d.triggers.contains(&trigger))
        {
            return;
        }
        let Some(device) = self.device_payload(&entity, &options) else {
            return;
        };
        let topic = format!("device_automation/{ieee}/{trigger}/config");
        let payload = json!({
            "automation_type": "trigger",
            "type": key,
            "subtype": value,
            "payload": value,
            "topic": format!("{}/{}/{key}", self.options.base_topic, self.name(&entity)),
            "device": device,
            "origin": self.origin(),
        });
        self.publish(&topic, payload.to_string());
        self.lock()
            .entry(ieee.to_string())
            .or_default()
            .triggers
            .insert(trigger);
    }
}

/// zigbee2mqtt `adjustMessageBeforePublish`: copies `color.hue` / `color.saturation` to `h` / `s`
/// and gives OTA capable devices an `update` with versions -1 until one is known.
pub fn adjust_message(message: &mut Map<String, Json>, supports_ota: bool) {
    if let Some(Json::Object(color)) = message.get_mut("color") {
        if let Some(h) = color.get("hue").cloned() {
            color.insert("h".into(), h);
        }
        if let Some(s) = color.get("saturation").cloned() {
            color.insert("s".into(), s);
        }
    }
    if supports_ota
        && message
            .get("update")
            .and_then(|u| u.get("latest_version"))
            .is_none_or(Json::is_null)
    {
        let mut update = match message.get("update") {
            Some(Json::Object(u)) => u.clone(),
            _ => Map::new(),
        };
        update.insert("installed_version".into(), json!(-1));
        update.insert("latest_version".into(), json!(-1));
        message.insert("update".into(), Json::Object(update));
    }
}
