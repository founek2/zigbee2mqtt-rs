//! Publishing (and clearing) discovery configs, renames.

use std::collections::HashSet;
use std::sync::Arc;

use serde_json::{Map, Value as Json, json};

use super::discovery::{self, Config};
use super::{Entity, HomeAssistant, hash};
use crate::services::DeviceIo;
use crate::util::js_truthy;

use super::mqtt::parse_discovery_topic;

impl<C: DeviceIo> HomeAssistant<C> {
    pub(super) fn on_renamed(self: &Arc<Self>, ieee: &str, homeassistant_rename: bool) {
        let entity = Entity::Device(ieee.to_string());
        tracing::debug!(
            "Refreshing Home Assistant discovery topic for '{}'",
            self.name(&entity)
        );
        if !homeassistant_rename {
            self.rediscover_renamed(ieee);
            return;
        }
        // clear first so Home Assistant uses the new friendly name, and give it time to delete
        // the old entities (otherwise it creates `_2` ones); no discovery meanwhile
        let topics: Vec<String> = {
            let mut all = self.lock();
            let d = all.entry(ieee.to_string()).or_default();
            d.renaming = true;
            d.messages.drain().map(|(t, _)| t).collect()
        };
        for topic in &topics {
            self.clear(topic);
        }
        let (this, ieee) = (self.clone(), ieee.to_string());
        tokio::spawn(async move {
            tokio::time::sleep(this.options.timings.clear_wait).await;
            if let Some(d) = this.lock().get_mut(&ieee) {
                d.renaming = false;
            }
            this.rediscover_renamed(&ieee);
        });
    }

    pub(super) fn rediscover_renamed(&self, ieee: &str) {
        self.discover(&Entity::Device(ieee.to_string()), true);
        let triggers: Vec<String> = self
            .lock()
            .get(ieee)
            .map(|d| d.triggers.iter().cloned().collect())
            .unwrap_or_default();
        for trigger in triggers {
            if let Some((key, value)) = trigger.split_once('_') {
                self.publish_device_trigger(ieee, key, value, true);
            }
        }
    }

    /// `getConfigs`
    pub(super) fn configs(&self, entity: &Entity, options: &Map<String, Json>) -> Vec<Config> {
        let mut configs = match entity {
            Entity::Bridge => {
                discovery::bridge_configs(&format!("{}/bridge", self.options.base_topic))
            }
            Entity::Device(ieee) => {
                let Some(dev) = self.io.device(ieee) else {
                    return vec![];
                };
                let Some(def) = self.io.definition_for(&dev) else {
                    return vec![];
                };
                let exposes: Vec<Json> = def
                    .exposes_with_linkquality(Some(&dev), options)
                    .iter()
                    .filter_map(|e| serde_json::to_value(e).ok())
                    .collect();
                let ctx = discovery::Context {
                    legacy_action_sensor: self.options.homeassistant.legacy_action_sensor,
                    experimental_event_entities: self
                        .options
                        .homeassistant
                        .experimental_event_entities,
                    model: &def.model,
                };
                let mut configs: Vec<Config> = exposes
                    .iter()
                    .flat_map(|e| discovery::expose_to_config(e, &exposes, &ctx))
                    .collect();
                if self.options.last_seen != "disable" {
                    configs.push(discovery::last_seen_config(&self.options.last_seen));
                }
                if def.ota.is_some() {
                    configs.push(discovery::update_config(&self.options.base_topic, ieee));
                }
                configs
            }
        };
        // per device overrides: `homeassistant: {<object_id>: null | {type, object_id, ...}}`
        if let Some(Json::Object(s)) = options.get("homeassistant") {
            configs.retain(|c| !s.get(&c.object_id).is_some_and(Json::is_null));
            for c in &mut configs {
                if let Some(Json::Object(o)) = s.get(&c.object_id) {
                    if let Some(id) = o.get("object_id").and_then(Json::as_str) {
                        c.object_id = id.to_string();
                    }
                    if let Some(t) = o.get("type").and_then(Json::as_str) {
                        if c.kind == "switch" && t == "light" {
                            tracing::warn!(
                                "Overriding the Home Assistant type of '{}' from switch to light is deprecated and will be removed in a future release, use 'Show as' in Home Assistant instead",
                                self.name(entity)
                            );
                        }
                        c.kind = t.to_string();
                    }
                }
            }
        }
        configs
    }

    /// `discover`: publishes the entity's configs (`publish`) or only records them, and clears
    /// configs it no longer has.
    pub(super) fn discover(&self, entity: &Entity, publish: bool) {
        let options = self.entity_options(entity);
        if let Entity::Device(ieee) = entity {
            let Some(dev) = self.io.device(ieee) else {
                return;
            };
            if self.io.definition_for(&dev).is_none() || !dev.interview_completed {
                return;
            }
            if options.get("homeassistant").is_some_and(|h| !js_truthy(h)) {
                return;
            }
            if self.lock().get(ieee).is_some_and(|d| d.renaming) {
                return;
            }
        }
        let Some(device_payload) = self.device_payload(entity, &options) else {
            return;
        };
        let id = self.id(entity);
        let mut payloads: Vec<(String, String)> = vec![];
        for config in self.configs(entity, &options) {
            let topic = format!(
                "{}/{}/{}/config",
                config.kind,
                self.discovery_key(entity),
                config.object_id
            );
            let payload = self.config_payload(entity, &options, &config, &device_payload);
            payloads.push((topic, payload));
        }

        let mut to_publish = vec![];
        let mut to_clear = vec![];
        {
            let mut all = self.lock();
            let d = all.entry(id).or_default();
            d.discovered = true;
            let new: HashSet<&str> = payloads.iter().map(|(t, _)| t.as_str()).collect();
            let stale: Vec<String> = d
                .messages
                .keys()
                .filter(|t| {
                    !new.contains(t.as_str())
                        && parse_discovery_topic(t).map(|(c, ..)| c) != Some("device_automation")
                })
                .cloned()
                .collect();
            for (topic, payload) in &payloads {
                let h = hash(payload);
                match d.messages.get(topic) {
                    Some(&(known, true)) if known == h => {
                        tracing::debug!("Skipping discovery of '{topic}', already discovered");
                    }
                    _ => {
                        d.messages.insert(topic.clone(), (h, publish));
                        if publish {
                            to_publish.push((topic.clone(), payload.clone()));
                        }
                    }
                }
            }
            for topic in stale {
                d.messages.remove(&topic);
                to_clear.push(topic);
            }
        }
        for (topic, payload) in to_publish {
            self.publish(&topic, payload);
        }
        for topic in to_clear {
            self.clear(&topic);
        }
    }

    /// The discovery payload of one config (the topic handling of `discover`).
    pub(super) fn config_payload(
        &self,
        entity: &Entity,
        options: &Map<String, Json>,
        config: &Config,
        device_payload: &Json,
    ) -> String {
        let mut p = config.payload.clone();
        let base_topic = format!("{}/{}", self.options.base_topic, self.name(entity));
        let mut state_topic = base_topic.clone();
        if let Some(postfix) = p.shift_remove("state_topic_postfix")
            && js_truthy(&postfix)
        {
            state_topic = format!("{state_topic}/{}", js(&postfix));
        }
        match p.get("state_topic") {
            None => {
                p.insert("state_topic".into(), json!(state_topic));
            }
            Some(v) if js_truthy(v) => {
                p.insert("state_topic".into(), json!(state_topic));
            }
            Some(_) => {
                p.shift_remove("state_topic");
            }
        }
        for key in ["position_topic", "tilt_status_topic"] {
            if p.get(key).is_some_and(js_truthy) {
                p.insert(key.into(), json!(state_topic));
            }
        }

        let device_name = device_payload["name"].as_str().unwrap_or_default();
        let mut object_id = whitespace_to_underscore(device_name).to_lowercase();
        if config.object_id.starts_with(&config.kind) && config.object_id.contains('_') {
            let rest = config
                .object_id
                .split_once('_')
                .map_or("", |(_, rest)| rest);
            object_id = format!("{object_id}_{rest}");
        } else if !config.object_id.starts_with(&config.kind) {
            object_id = format!("{object_id}_{}", config.object_id);
        }
        if let Some(postfix) = p.shift_remove("object_id_postfix") {
            object_id.push_str(&js(&postfix));
        }
        p.insert("object_id".into(), json!(object_id));
        p.insert(
            "default_entity_id".into(),
            json!(format!("{}.{object_id}", config.kind)),
        );
        let id = options.get("ID").and_then(Json::as_str).unwrap_or_default();
        p.insert(
            "unique_id".into(),
            json!(format!(
                "{id}_{}_{}",
                config.object_id, self.options.base_topic
            )),
        );
        p.insert("device".into(), device_payload.clone());
        p.insert("origin".into(), self.origin());

        if p.get("availability").is_none_or(js_truthy) {
            let mut availability =
                vec![json!({"topic": format!("{}/bridge/state", self.options.base_topic)})];
            match entity {
                Entity::Device(_) => {
                    if self.availability_enabled(options) {
                        p.insert("availability_mode".into(), json!("all"));
                        availability.push(json!({"topic": format!("{base_topic}/availability")}));
                    }
                }
                Entity::Bridge => {
                    p.insert("availability_mode".into(), json!("all"));
                }
            }
            let disabled = matches!(entity, Entity::Device(_))
                && options.get("disabled").is_some_and(js_truthy);
            let template = if disabled {
                "{{ \"offline\" }}"
            } else {
                "{{ value_json.state }}"
            };
            for a in &mut availability {
                a["value_template"] = json!(template);
            }
            p.insert("availability".into(), Json::Array(availability));
        } else {
            p.shift_remove("availability");
        }

        let prefix = p
            .shift_remove("command_topic_prefix")
            .filter(js_truthy)
            .map_or(String::new(), |v| format!("{}/", js(&v)));
        let postfix = p
            .shift_remove("command_topic_postfix")
            .filter(js_truthy)
            .map_or(String::new(), |v| format!("/{}", js(&v)));
        let command_topic = format!("{base_topic}/{prefix}set{postfix}");
        let set_topic = |name: &str| format!("{base_topic}/{prefix}set/{name}");
        if p.get("command_topic")
            .is_some_and(|v| js_truthy(v) && !v.is_string())
        {
            p.insert("command_topic".into(), json!(command_topic));
        }
        let mut replace = |key: &str, value: String| {
            if p.get(key).is_some_and(js_truthy) {
                p.insert(key.into(), json!(value));
            }
        };
        replace("set_position_topic", command_topic.clone());
        replace("tilt_command_topic", set_topic("tilt"));
        replace("mode_state_topic", state_topic.clone());
        replace("mode_command_topic", set_topic("system_mode"));
        for key in [
            "current_temperature_topic",
            "temperature_state_topic",
            "temperature_low_state_topic",
            "temperature_high_state_topic",
            "fan_mode_state_topic",
            "swing_mode_state_topic",
            "percentage_state_topic",
            "preset_mode_state_topic",
            "action_topic",
            "current_humidity_topic",
        ] {
            replace(key, state_topic.clone());
        }
        replace("fan_mode_command_topic", set_topic("fan_mode"));
        replace("swing_mode_command_topic", set_topic("swing_mode"));
        for key in [
            "temperature_command_topic",
            "temperature_low_command_topic",
            "temperature_high_command_topic",
            "percentage_command_topic",
            "preset_mode_command_topic",
        ] {
            if let Some(v) = p.get(key).filter(|v| js_truthy(v)) {
                let topic = set_topic(&js(v));
                p.insert(key.into(), json!(topic));
            }
        }

        // user overrides from configuration.yaml come last
        if let Some(ha) = options.get("homeassistant").filter(|h| !h.is_null()) {
            override_payload(&mut p, ha, true);
            if let Some(o) = ha.get(&config.object_id).filter(|o| !o.is_null()) {
                override_payload(&mut p, o, false);
            }
        }
        Json::Object(p).to_string()
    }
}

/// `s.replace(/\s+/g, "_")`
pub(super) fn whitespace_to_underscore(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut in_space = false;
    for c in s.chars() {
        if c.is_whitespace() {
            if !in_space {
                out.push('_');
            }
            in_space = true;
        } else {
            out.push(c);
            in_space = false;
        }
    }
    out
}

/// JavaScript template literal interpolation of a JSON value.
pub(super) fn js(v: &Json) -> String {
    match v {
        Json::String(s) => s.clone(),
        other => other.to_string(),
    }
}

/// The `add` helper of `discover`: scalar and array values replace, `null` removes, `device`
/// merges into the device payload.
pub(super) fn override_payload(p: &mut Map<String, Json>, overrides: &Json, ignore_name: bool) {
    let Some(o) = overrides.as_object() else {
        return;
    };
    for (key, value) in o {
        if key == "type" || key == "object_id" || (ignore_name && key == "name") {
            continue;
        }
        match value {
            Json::Number(_) | Json::String(_) | Json::Bool(_) | Json::Array(_) => {
                p.insert(key.clone(), value.clone());
            }
            Json::Null => {
                p.shift_remove(key);
            }
            Json::Object(device) if key == "device" => {
                if let Some(Json::Object(d)) = p.get_mut("device") {
                    for (k, v) in device {
                        d.insert(k.clone(), v.clone());
                    }
                }
            }
            Json::Object(_) => {}
        }
    }
}
