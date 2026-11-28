//! Home Assistant MQTT discovery: a port of zigbee2mqtt's `homeassistant` extension
//! (`lib/extension/homeassistant.ts`).
//!
//! * Every interviewed device with a definition gets retained discovery configs under
//!   `<discovery_topic>/<component>/<ieee>/<object_id>/config` (built from its exposes, see
//!   [`discovery`]), the bridge gets its own entities (connection state, permit join, ...).
//! * At startup the existing configs are read back for 5 s: unchanged ones are not published
//!   again, outdated ones are cleared.
//! * `action`s become MQTT device triggers (`device_automation`), published the first time a
//!   value is seen, and are republished raw on `<friendly_name>/action`.
//! * When Home Assistant comes online (`homeassistant/status`), the cached states are
//!   republished after 30 s.
//!
//! Only the hash of each published config is kept, not the payload. Groups and scenes are not
//! discovered (this program does not manage them).

pub mod discovery;

use std::collections::hash_map::DefaultHasher;
use std::collections::{HashMap, HashSet};
use std::hash::{Hash, Hasher};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Duration;

use serde_json::{Map, Value as Json, json};
use tokio::sync::{broadcast, mpsc};

use super::DeviceIo;
use crate::adapter::NetworkInfo;
use crate::bus::Bus;
use crate::config::{HomeAssistantSettings, Settings};
use crate::herdsman::{Controller, ControllerEvent, InterviewStatus};
use discovery::Config;

/// How long retained configs are read back at startup.
#[cfg(not(test))]
const DISCOVER_WAIT: Duration = Duration::from_secs(5);
#[cfg(test)]
const DISCOVER_WAIT: Duration = Duration::from_millis(100);
/// Delay before cached states are republished after Home Assistant came online.
#[cfg(not(test))]
const ONLINE_REPUBLISH_DELAY: Duration = Duration::from_secs(30);
#[cfg(test)]
const ONLINE_REPUBLISH_DELAY: Duration = Duration::from_millis(50);
/// Wait after clearing configs so Home Assistant deletes the old entities first.
#[cfg(not(test))]
const CLEAR_WAIT: Duration = Duration::from_secs(2);
#[cfg(test)]
const CLEAR_WAIT: Duration = Duration::from_millis(10);

/// What is known to be discovered of one entity (zigbee2mqtt `Discovered`).
#[derive(Default)]
struct Discovered {
    /// discovery topic (below `discovery_topic`) -> (payload hash, published)
    messages: HashMap<String, (u64, bool)>,
    /// device triggers, `<key>_<value>`
    triggers: HashSet<String>,
    discovered: bool,
    /// cleared for a rename, rediscovered after [`CLEAR_WAIT`]
    renaming: bool,
}

/// The bridge (`Bridge` class of the extension).
struct BridgeEntity {
    /// coordinator IEEE address, the bridge's id
    ieee: String,
    coordinator_type: String,
    firmware: String,
}

/// A discoverable entity.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Entity {
    Bridge,
    Device(String),
}

/// Settings the service needs, taken at startup.
pub struct Options {
    pub homeassistant: HomeAssistantSettings,
    pub base_topic: String,
    /// `advanced.last_seen`
    pub last_seen: String,
    /// `availability.enabled`
    pub availability: bool,
    /// `frontend.url`
    pub frontend_url: Option<String>,
    /// emulated zigbee2mqtt version
    pub version: &'static str,
}

impl Options {
    pub fn from_settings(s: &Settings, version: &'static str) -> Self {
        Self {
            homeassistant: s.homeassistant.clone(),
            base_topic: s.mqtt.base_topic.clone(),
            last_seen: s.advanced.last_seen.clone(),
            availability: s.availability.enabled,
            frontend_url: s.frontend.url.clone(),
            version,
        }
    }
}

pub struct HomeAssistant<C: DeviceIo = Arc<Controller>> {
    io: C,
    bus: Arc<Bus>,
    options: Options,
    bridge: BridgeEntity,
    discovered: Mutex<HashMap<String, Discovered>>,
}

fn hash(s: &str) -> u64 {
    let mut h = DefaultHasher::new();
    s.hash(&mut h);
    h.finish()
}

/// JavaScript truthiness.
fn truthy(v: &Json) -> bool {
    match v {
        Json::Null => false,
        Json::Bool(b) => *b,
        Json::Number(n) => n.as_f64().is_some_and(|f| f != 0.0),
        Json::String(s) => !s.is_empty(),
        _ => true,
    }
}

/// `<component>/<id>/<object_id>/config` -> (component, id, object_id)
fn parse_discovery_topic(topic: &str) -> Option<(&str, &str, &str)> {
    let rest = topic.strip_suffix("/config")?;
    let mut parts = rest.rsplitn(3, '/');
    let object_id = parts.next()?;
    let id = parts.next()?;
    let component = parts.next()?;
    Some((component, id, object_id))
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

impl<C: DeviceIo> HomeAssistant<C> {
    /// Starts the service; `None` (with an error logged) when the settings do not allow it.
    pub fn spawn(
        io: C,
        bus: Arc<Bus>,
        options: Options,
        network: &NetworkInfo,
        events: mpsc::UnboundedReceiver<ControllerEvent>,
    ) -> Option<Arc<Self>> {
        if options.homeassistant.discovery_topic == options.base_topic {
            tracing::error!(
                "'homeassistant.discovery_topic' cannot not be equal to the 'mqtt.base_topic' (got '{}'), Home Assistant integration disabled",
                options.base_topic
            );
            return None;
        }
        let this = Arc::new(Self {
            io,
            bus,
            options,
            bridge: BridgeEntity {
                ieee: network.ieee.clone(),
                coordinator_type: network.coordinator_type.to_string(),
                firmware: network.firmware.clone(),
            },
            discovered: Mutex::default(),
        });
        this.clone().start(events);
        Some(this)
    }

    fn start(self: Arc<Self>, mut events: mpsc::UnboundedReceiver<ControllerEvent>) {
        let ha = &self.options.homeassistant;
        let mut mqtt = self.bus.external_messages();
        self.bus.subscribe_external(&ha.status_topic);
        // learn what is already discovered without publishing, then read the retained configs
        self.discover(&Entity::Bridge, false);
        for ieee in self.device_ids() {
            self.discover(&Entity::Device(ieee), false);
        }
        tracing::debug!(
            "Discovering entities to Home Assistant in {}s",
            DISCOVER_WAIT.as_secs()
        );
        let filter = format!("{}/#", ha.discovery_topic);
        self.bus.subscribe_external(&filter);

        let this = self.clone();
        tokio::spawn(async move {
            loop {
                match mqtt.recv().await {
                    Ok(m) => this.on_mqtt_message(&m.topic, &m.payload),
                    Err(broadcast::error::RecvError::Lagged(n)) => {
                        tracing::warn!("Home Assistant: {n} MQTT messages dropped")
                    }
                    Err(broadcast::error::RecvError::Closed) => break,
                }
            }
        });
        let this = self.clone();
        tokio::spawn(async move {
            while let Some(event) = events.recv().await {
                this.on_event(event);
            }
        });
        let this = self.clone();
        tokio::spawn(async move {
            tokio::time::sleep(DISCOVER_WAIT).await;
            this.bus.unsubscribe_external(&filter);
            tracing::debug!("Discovering entities to Home Assistant");
            this.discover(&Entity::Bridge, true);
            for ieee in this.device_ids() {
                this.discover(&Entity::Device(ieee), true);
            }
        });
    }

    fn lock(&self) -> MutexGuard<'_, HashMap<String, Discovered>> {
        self.discovered.lock().expect("poisoned")
    }

    fn device_ids(&self) -> Vec<String> {
        self.io
            .devices()
            .into_iter()
            .filter(|d| !d.is_coordinator())
            .map(|d| d.ieee_addr)
            .collect()
    }

    fn id(&self, entity: &Entity) -> String {
        match entity {
            Entity::Bridge => self.bridge.ieee.clone(),
            Entity::Device(ieee) => ieee.clone(),
        }
    }

    fn name(&self, entity: &Entity) -> String {
        match entity {
            Entity::Bridge => "bridge".into(),
            Entity::Device(ieee) => self.io.friendly_name(ieee),
        }
    }

    /// `entity.options` (device options from configuration.yaml, the bridge's fixed ones).
    fn entity_options(&self, entity: &Entity) -> Map<String, Json> {
        match entity {
            Entity::Bridge => {
                let mut o = Map::new();
                o.insert("ID".into(), json!(format!("bridge_{}", self.bridge.ieee)));
                o.insert(
                    "homeassistant".into(),
                    json!({"name": "Zigbee2MQTT Bridge"}),
                );
                o
            }
            Entity::Device(ieee) => {
                let s = self.io.device_settings(ieee);
                let mut o = s.options;
                o.insert("ID".into(), json!(ieee));
                if let Some(d) = s.disabled {
                    o.insert("disabled".into(), json!(d));
                }
                o
            }
        }
    }

    fn on_event(self: &Arc<Self>, event: ControllerEvent) {
        match event {
            ControllerEvent::DeviceRemoved {
                ieee,
                friendly_name,
            } => {
                tracing::debug!("Clearing Home Assistant discovery for '{friendly_name}'");
                if let Some(d) = self.lock().remove(&ieee) {
                    for topic in d.messages.keys() {
                        self.clear(topic);
                    }
                }
            }
            ControllerEvent::DeviceRenamed {
                ieee,
                homeassistant_rename,
                ..
            } => self.on_renamed(&ieee, homeassistant_rename),
            ControllerEvent::StateChanged { ieee, state } => {
                self.on_publish_entity_state(&ieee, &state)
            }
            ControllerEvent::DeviceJoined { ieee }
            | ControllerEvent::DeviceAnnounced { ieee, .. }
            | ControllerEvent::DeviceSeen { ieee }
            | ControllerEvent::Interview {
                ieee,
                status: InterviewStatus::Successful,
            } => {
                let entity = Entity::Device(ieee);
                let discovered = self
                    .lock()
                    .get(&self.id(&entity))
                    .is_some_and(|d| d.discovered);
                if !discovered {
                    self.discover(&entity, true);
                }
            }
            // device options or exposes may have changed: unchanged configs are not republished
            ControllerEvent::DevicesChanged => {
                for ieee in self.device_ids() {
                    self.discover(&Entity::Device(ieee), true);
                }
            }
            _ => {}
        }
    }

    fn on_renamed(self: &Arc<Self>, ieee: &str, homeassistant_rename: bool) {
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
            tokio::time::sleep(CLEAR_WAIT).await;
            if let Some(d) = this.lock().get_mut(&ieee) {
                d.renaming = false;
            }
            this.rediscover_renamed(&ieee);
        });
    }

    fn rediscover_renamed(&self, ieee: &str) {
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

    /// `onPublishEntityState`
    fn on_publish_entity_state(&self, ieee: &str, message: &Map<String, Json>) {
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
        let Some(action) = message.get("action").filter(|a| truthy(a)) else {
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
    fn publish_device_trigger(&self, ieee: &str, key: &str, value: &str, force: bool) {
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

    /// `onMQTTMessage`: retained discovery configs (at startup) and Home Assistant's status.
    fn on_mqtt_message(self: &Arc<Self>, topic: &str, payload: &str) {
        let ha = &self.options.homeassistant;
        if topic == ha.status_topic {
            if payload.eq_ignore_ascii_case("online") {
                let this = self.clone();
                tokio::spawn(async move {
                    tokio::time::sleep(ONLINE_REPUBLISH_DELAY).await;
                    this.bus.publish_qos(
                        "bridge/state",
                        json!({"state": "online"}).to_string(),
                        true,
                        1,
                    );
                    for ieee in this.device_ids() {
                        if !this.io.state(&ieee).is_empty() {
                            this.io.publish_state(&ieee, Map::new());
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
                .get("topic")
                .and_then(Json::as_str)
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
        let entity = if id == self.bridge.ieee {
            Some(Entity::Bridge)
        } else {
            self.io
                .device(id)
                .filter(|d| !d.is_coordinator())
                .map(|d| Entity::Device(d.ieee_addr))
        };
        let mut clear = match &entity {
            None => true,
            Some(Entity::Device(ieee)) => self
                .io
                .device(ieee)
                .is_none_or(|d| self.io.definition_for(&d).is_none()),
            Some(Entity::Bridge) => false,
        };
        if let Some(entity) = &entity
            && is_automation
        {
            let key = object_id.split_once('_').map_or("", |(k, _)| k);
            let trigger_topic = format!("{}/{}/{key}", self.options.base_topic, self.name(entity));
            if message.get("topic").and_then(Json::as_str) == Some(trigger_topic.as_str()) {
                self.lock()
                    .entry(self.id(entity))
                    .or_default()
                    .triggers
                    .insert(object_id.to_string());
            }
        }
        if let Some(entity) = &entity {
            let known = self
                .lock()
                .get(&self.id(entity))
                .is_some_and(|d| d.messages.contains_key(relative));
            if !clear && !is_automation && !known {
                clear = true;
            }
            // devices excluded with `homeassistant: false`
            if self
                .entity_options(entity)
                .get("homeassistant")
                .is_some_and(|h| !truthy(h))
            {
                clear = true;
            }
        }
        if clear {
            tracing::debug!("Clearing outdated Home Assistant config '{topic}'");
            self.clear(relative);
        } else if let Some(entity) = entity {
            self.lock()
                .entry(self.id(&entity))
                .or_default()
                .messages
                .insert(relative.to_string(), (hash(&message.to_string()), true));
        }
    }

    fn publish(&self, relative: &str, payload: String) {
        let topic = format!("{}/{relative}", self.options.homeassistant.discovery_topic);
        self.bus.publish_external(&topic, payload, true, 1);
    }

    fn clear(&self, relative: &str) {
        self.publish(relative, String::new());
    }

    fn origin(&self) -> Json {
        json!({"name": "Zigbee2MQTT", "sw": self.options.version, "url": "https://www.zigbee2mqtt.io"})
    }

    fn bridge_identifier(&self) -> String {
        format!("zigbee2mqtt_bridge_{}", self.bridge.ieee)
    }

    /// `getDevicePayload`; `None` for a device without definition.
    fn device_payload(&self, entity: &Entity, options: &Map<String, Json>) -> Option<Json> {
        let mut name = self.name(entity);
        if let Some(n) = options
            .get("homeassistant")
            .and_then(|h| h.get("name"))
            .and_then(Json::as_str)
        {
            name = n.to_string();
        }
        let id = options.get("ID").and_then(Json::as_str).unwrap_or_default();
        let mut p = Map::new();
        p.insert("identifiers".into(), json!([format!("zigbee2mqtt_{id}")]));
        p.insert("name".into(), json!(name));
        p.insert(
            "sw_version".into(),
            json!(format!("Zigbee2MQTT {}", self.options.version)),
        );
        let url = self.options.frontend_url.clone().unwrap_or_default();
        match entity {
            Entity::Device(ieee) => {
                let dev = self.io.device(ieee)?;
                let def = self.io.definition_for(&dev)?;
                p.insert("model".into(), json!(def.description));
                p.insert("model_id".into(), json!(def.model));
                p.insert("manufacturer".into(), json!(def.vendor));
                if let Some(sw) = &dev.sw_build_id {
                    p.insert("sw_version".into(), json!(sw));
                }
                if let Some(hw) = dev.hw_version {
                    p.insert("hw_version".into(), json!(hw.to_string()));
                }
                // windfront (the default frontend) URLs contain the instance id
                p.insert(
                    "configuration_url".into(),
                    json!(format!("{url}/#/device/0/{ieee}/info")),
                );
            }
            Entity::Bridge => {
                p.insert("model".into(), json!("Bridge"));
                p.insert("manufacturer".into(), json!("Zigbee2MQTT"));
                p.insert(
                    "hw_version".into(),
                    json!(format!(
                        "{} {}",
                        self.bridge.coordinator_type, self.bridge.firmware
                    )),
                );
                p.insert("sw_version".into(), json!(self.options.version));
                p.insert(
                    "configuration_url".into(),
                    json!(format!("{url}/#/settings")),
                );
            }
        }
        if url.is_empty() {
            p.shift_remove("configuration_url");
        }
        if *entity != Entity::Bridge {
            p.insert("via_device".into(), json!(self.bridge_identifier()));
        }
        Some(Json::Object(p))
    }

    /// `getConfigs`
    fn configs(&self, entity: &Entity, options: &Map<String, Json>) -> Vec<Config> {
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
                    .exposes_with_linkquality(Some(&dev))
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

    fn availability_enabled(&self, options: &Map<String, Json>) -> bool {
        if options.get("disabled").is_some_and(truthy) {
            return false;
        }
        match options.get("availability") {
            Some(a) if !a.is_null() => truthy(a),
            _ => self.options.availability,
        }
    }

    /// `discover`: publishes the entity's configs (`publish`) or only records them, and clears
    /// configs it no longer has.
    fn discover(&self, entity: &Entity, publish: bool) {
        let options = self.entity_options(entity);
        if let Entity::Device(ieee) = entity {
            let Some(dev) = self.io.device(ieee) else {
                return;
            };
            if self.io.definition_for(&dev).is_none() || !dev.interview_completed {
                return;
            }
            if options.get("homeassistant").is_some_and(|h| !truthy(h)) {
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
                        tracing::debug!("Skipping discovery of '{topic}', already discovered")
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

    /// The `<id>` part of discovery topics: the IEEE address, `<encoded base topic>_<ieee>` for
    /// the bridge.
    fn discovery_key(&self, entity: &Entity) -> String {
        match entity {
            Entity::Device(ieee) => ieee.clone(),
            Entity::Bridge => format!("{}_{}", self.encoded_base_topic(), self.bridge.ieee),
        }
    }

    /// `getEncodedBaseTopic`: the char codes of `base_topic`, concatenated.
    fn encoded_base_topic(&self) -> String {
        self.options
            .base_topic
            .encode_utf16()
            .map(|c| c.to_string())
            .collect()
    }

    /// The discovery payload of one config (the topic handling of `discover`).
    fn config_payload(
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
            && truthy(&postfix)
        {
            state_topic = format!("{state_topic}/{}", js(&postfix));
        }
        match p.get("state_topic") {
            None => {
                p.insert("state_topic".into(), json!(state_topic));
            }
            Some(v) if truthy(v) => {
                p.insert("state_topic".into(), json!(state_topic));
            }
            Some(_) => {
                p.shift_remove("state_topic");
            }
        }
        for key in ["position_topic", "tilt_status_topic"] {
            if p.get(key).is_some_and(truthy) {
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

        if p.get("availability").is_none_or(truthy) {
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
            let disabled =
                matches!(entity, Entity::Device(_)) && options.get("disabled").is_some_and(truthy);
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
            .filter(truthy)
            .map_or(String::new(), |v| format!("{}/", js(&v)));
        let postfix = p
            .shift_remove("command_topic_postfix")
            .filter(truthy)
            .map_or(String::new(), |v| format!("/{}", js(&v)));
        let command_topic = format!("{base_topic}/{prefix}set{postfix}");
        let set_topic = |name: &str| format!("{base_topic}/{prefix}set/{name}");
        if p.get("command_topic")
            .is_some_and(|v| truthy(v) && !v.is_string())
        {
            p.insert("command_topic".into(), json!(command_topic));
        }
        let mut replace = |key: &str, value: String| {
            if p.get(key).is_some_and(truthy) {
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
            if let Some(v) = p.get(key).filter(|v| truthy(v)) {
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
fn whitespace_to_underscore(s: &str) -> String {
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
fn js(v: &Json) -> String {
    match v {
        Json::String(s) => s.clone(),
        other => other.to_string(),
    }
}

/// The `add` helper of `discover`: scalar and array values replace, `null` removes, `device`
/// merges into the device payload.
fn override_payload(p: &mut Map<String, Json>, overrides: &Json, ignore_name: bool) {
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

#[cfg(test)]
mod tests;
