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
//! * Groups with members get configs under `<discovery_topic>/<component>/<encoded base
//!   topic>_<group id>/<object_id>/config`, built from the light, switch, lock and cover exposes
//!   of their members; `group` lists the members' entities.
//!
//! * The scenes of device endpoints and groups become `scene` entities recalling them; when
//!   they change, their configs are cleared and the entity is rediscovered.
//!
//! Only the hash of each published config is kept, not the payload.

pub mod discovery;
mod entity;
mod mqtt;
mod publish;
mod state;

pub use state::adjust_message;

use std::collections::hash_map::DefaultHasher;
use std::collections::{HashMap, HashSet};
use std::hash::{Hash, Hasher};
use std::sync::Arc;
use std::time::Duration;

use tokio::sync::{broadcast, mpsc};

use crate::bus::{Bus, ExternalMessage, Scope};
use adapter::NetworkInfo;
use app::ExtensionCx;
use app::config::{Delivery, LastSeen};
use app::config::{HomeAssistantSettings, Settings};
use app::{AppEvent, Event, Events, Extension};
use protocol::types::{EntityId, Ieee};
use zigbee::{Changed, CoreEvent, InterviewStatus};

/// Delays of the extension (zigbee2mqtt's values by default; tests use short ones).
#[derive(Debug, Clone, Copy)]
pub struct Timings {
    /// How long retained configs are read back at startup.
    pub discover_wait: Duration,
    /// Delay before cached states are republished after Home Assistant came online.
    pub online_republish_delay: Duration,
    /// Wait after clearing configs so Home Assistant deletes the old entities first.
    pub clear_wait: Duration,
}

impl Default for Timings {
    fn default() -> Self {
        Self {
            discover_wait: Duration::from_secs(5),
            online_republish_delay: Duration::from_secs(30),
            clear_wait: Duration::from_secs(2),
        }
    }
}

/// What is known to be discovered of one entity (zigbee2mqtt `Discovered`).
#[derive(Default)]
struct Discovered {
    /// discovery topic (below `discovery_topic`) -> (payload hash, published)
    messages: HashMap<String, (u64, bool)>,
    /// device triggers, `<key>_<value>`
    triggers: HashSet<String>,
    discovered: bool,
    /// cleared for a rename, rediscovered after [`Timings::clear_wait`]
    renaming: bool,
}

/// The bridge (`Bridge` class of the extension).
struct BridgeEntity {
    /// coordinator IEEE address, the bridge's id
    ieee: Ieee,
    coordinator_type: String,
    firmware: String,
}

/// A discoverable entity, the key of what is discovered of it (zigbee2mqtt's `entity.ID`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Entity {
    Bridge,
    Device(Ieee),
    Group(u16),
}

/// Settings the service needs, taken at startup.
pub struct Options {
    pub homeassistant: HomeAssistantSettings,
    pub base_topic: String,
    /// `advanced.last_seen`
    pub last_seen: LastSeen,
    /// `availability.enabled`
    pub availability: bool,
    /// `frontend.url`
    pub frontend_url: Option<String>,
    /// emulated zigbee2mqtt version
    pub version: &'static str,
    pub timings: Timings,
}

impl Options {
    pub fn from_settings(s: &Settings, version: &'static str) -> Self {
        Self {
            homeassistant: s.homeassistant.clone(),
            base_topic: s.mqtt.base_topic.clone(),
            last_seen: s.advanced.last_seen,
            availability: s.availability.enabled,
            frontend_url: s.frontend.url.clone(),
            version,
            timings: Timings::default(),
        }
    }
}

/// zigbee2mqtt's Home Assistant extension, before it runs (`Discovery` then).
pub struct HomeAssistant {
    bus: Arc<Bus>,
    options: Options,
    bridge: BridgeEntity,
    /// Subscribed when created: the retained configs are read back from the start
    mqtt: broadcast::Receiver<ExternalMessage>,
}

impl HomeAssistant {
    /// The extension, subscribed to Home Assistant's status and the retained discovery
    /// configs; `None` (with an error logged) when the settings do not allow it.
    pub fn new(bus: Arc<Bus>, options: Options, network: &NetworkInfo) -> Option<Self> {
        if options.homeassistant.discovery_topic == options.base_topic {
            tracing::error!(
                "'homeassistant.discovery_topic' cannot not be equal to the 'mqtt.base_topic' (got '{}'), Home Assistant integration disabled",
                options.base_topic
            );
            return None;
        }
        let mqtt = bus.external_messages();
        bus.subscribe_external(&options.homeassistant.status_topic);
        bus.subscribe_external(&discovery_filter(&options));
        Some(Self {
            bus,
            options,
            bridge: BridgeEntity {
                ieee: network.ieee,
                coordinator_type: network.coordinator_type.to_string(),
                firmware: network.firmware.clone(),
            },
            mqtt,
        })
    }
}

/// The retained discovery configs, read back for [`Timings::discover_wait`] at startup.
fn discovery_filter(options: &Options) -> String {
    format!("{}/#", options.homeassistant.discovery_topic)
}

impl Extension for HomeAssistant {
    const NAME: &'static str = "homeassistant";

    async fn run(self, cx: ExtensionCx, events: Events) {
        let (later, delayed) = mpsc::channel(16);
        let mut discovery = Discovery {
            cx,
            bus: self.bus,
            options: self.options,
            bridge: self.bridge,
            discovered: HashMap::new(),
            group_members: HashMap::new(),
            later,
        };
        discovery.start();
        discovery.run(events, self.mqtt, delayed).await;
    }
}

/// Work that waits for a delay, done by the task afterwards.
enum Later {
    /// The retained configs are read back: discover everything
    DiscoverAll,
    /// The scene configs of an entity were cleared: discover it again
    Rediscover(Entity),
    /// The configs of a renamed entity were cleared: discover it under its new name
    Renamed(Entity),
}

/// The running extension: one task owning what is discovered.
struct Discovery {
    cx: ExtensionCx,
    bus: Arc<Bus>,
    options: Options,
    bridge: BridgeEntity,
    discovered: HashMap<Entity, Discovered>,
    /// `groupMemberLookup`: `<ieee>_<endpoint>_<component>` -> unique_id of the device entity
    group_members: HashMap<String, String>,
    later: mpsc::Sender<Later>,
}

fn hash(s: &str) -> u64 {
    let mut h = DefaultHasher::new();
    s.hash(&mut h);
    h.finish()
}

impl Discovery {
    /// Learns what is already discovered without publishing; everything is discovered once
    /// the retained configs are read back.
    fn start(&mut self) {
        self.discover(&Entity::Bridge, false);
        // devices before groups: group configs list the members' entities
        for ieee in self.device_ids() {
            self.discover(&Entity::Device(ieee), false);
        }
        for id in self.group_ids() {
            self.discover(&Entity::Group(id), false);
        }
        tracing::debug!(
            "Discovering entities to Home Assistant in {}s",
            self.options.timings.discover_wait.as_secs()
        );
        let wait = self.options.timings.discover_wait;
        if !self.cx.settings().mqtt.enabled {
            return self.after(wait, Later::DiscoverAll);
        }
        // zigbee2mqtt starts the timer after subscribing, and only once MQTT is connected
        let (bus, later) = (self.bus.clone(), self.later.clone());
        self.cx.spawn(async move {
            bus.mqtt_subscribed().await;
            tokio::time::sleep(wait).await;
            let _ = later.send(Later::DiscoverAll).await;
        });
    }

    async fn run(
        mut self,
        mut events: Events,
        mut mqtt: broadcast::Receiver<ExternalMessage>,
        mut delayed: mpsc::Receiver<Later>,
    ) {
        loop {
            tokio::select! {
                event = events.recv() => match event {
                    Some(event) => self.on_event(event),
                    None => return,
                },
                message = mqtt.recv() => match message {
                    Ok(m) => self.on_mqtt_message(&m.topic, &m.payload),
                    Err(broadcast::error::RecvError::Lagged(n)) => {
                        tracing::warn!("Home Assistant: {n} MQTT messages dropped");
                    }
                    Err(broadcast::error::RecvError::Closed) => return,
                },
                Some(later) = delayed.recv() => self.on_later(later).await,
            }
        }
    }

    /// `later` after `delay`.
    fn after(&self, delay: Duration, later: Later) {
        let tx = self.later.clone();
        self.cx.after(delay.as_secs_f64() * 1000.0, async move {
            let _ = tx.send(later).await;
        });
    }

    /// What was scheduled with [`Self::after`]. Discovering everything publishes many configs:
    /// each entity waits until MQTT has taken what came before ([`Bus::room`]).
    async fn on_later(&mut self, later: Later) {
        match later {
            Later::DiscoverAll => {
                self.bus
                    .unsubscribe_external(&discovery_filter(&self.options));
                tracing::debug!("Discovering entities to Home Assistant");
                self.discover(&Entity::Bridge, true);
                for ieee in self.device_ids() {
                    self.bus.room().await;
                    self.discover(&Entity::Device(ieee), true);
                }
                for id in self.group_ids() {
                    self.bus.room().await;
                    self.discover(&Entity::Group(id), true);
                }
            }
            Later::Rediscover(entity) => self.discover(&entity, true),
            Later::Renamed(entity) => {
                if let Some(d) = self.discovered.get_mut(&entity) {
                    d.renaming = false;
                }
                self.rediscover_renamed(&entity);
            }
        }
    }

    fn on_event(&mut self, event: Event) {
        match event {
            Event::App(AppEvent::DeviceRemoved {
                ieee,
                friendly_name,
            }) => {
                tracing::debug!("Clearing Home Assistant discovery for '{friendly_name}'");
                if let Some(d) = self.discovered.remove(&Entity::Device(ieee)) {
                    for topic in d.messages.keys() {
                        self.clear(topic);
                    }
                }
            }
            Event::App(AppEvent::DeviceRenamed {
                ieee,
                homeassistant_rename,
                ..
            }) => self.on_renamed(&Entity::Device(ieee), homeassistant_rename),
            Event::App(AppEvent::GroupRemoved { id, friendly_name }) => {
                tracing::debug!("Clearing Home Assistant discovery for '{friendly_name}'");
                if let Some(d) = self.discovered.remove(&Entity::Group(id)) {
                    for topic in d.messages.keys() {
                        self.clear(topic);
                    }
                }
            }
            Event::App(AppEvent::GroupRenamed {
                id,
                homeassistant_rename,
                ..
            }) => self.on_renamed(&Entity::Group(id), homeassistant_rename),
            Event::Changed(Changed::Scenes(owner)) => self.on_scenes_changed(match owner {
                EntityId::Device(ieee) => Entity::Device(ieee),
                EntityId::Group(id) => Entity::Group(id),
            }),
            // members or options changed: unchanged configs are not republished
            Event::Changed(Changed::Groups) => self.discover_groups(),
            Event::App(AppEvent::StateChanged { ieee, state }) => {
                self.on_publish_entity_state(ieee, &state);
            }
            Event::Core(CoreEvent::DeviceJoined { ieee })
            | Event::Core(CoreEvent::DeviceAnnounced { ieee, .. })
            | Event::Core(CoreEvent::DeviceSeen { ieee })
            | Event::Core(CoreEvent::Interview {
                ieee,
                status: InterviewStatus::Successful,
            }) => {
                let entity = Entity::Device(ieee);
                let discovered = self.discovered.get(&entity).is_some_and(|d| d.discovered);
                if !discovered {
                    self.discover(&entity, true);
                    // the groups it is a member of may get entities now
                    let now = self.discovered.get(&entity).is_some_and(|d| d.discovered);
                    if now {
                        self.discover_groups();
                    }
                }
            }
            // device options or exposes may have changed: unchanged configs are not republished
            Event::Changed(Changed::Devices) => {
                for ieee in self.device_ids() {
                    self.discover(&Entity::Device(ieee), true);
                }
                self.discover_groups();
            }
            _ => {}
        }
    }

    /// `onScenesChanged`: the scene configs are cleared, and once Home Assistant deleted the
    /// entities (otherwise it creates `_2` ones), the entity is discovered with its scenes.
    fn on_scenes_changed(&mut self, entity: Entity) {
        tracing::debug!(
            "Clearing Home Assistant scene discovery for '{}'",
            self.name(&entity)
        );
        let topics: Vec<String> = {
            let Some(d) = self.discovered.get_mut(&entity) else {
                return;
            };
            let topics: Vec<String> = d
                .messages
                .keys()
                .filter(|t| t.starts_with("scene"))
                .cloned()
                .collect();
            for t in &topics {
                d.messages.remove(t);
            }
            topics
        };
        for topic in &topics {
            self.clear(topic);
        }
        self.after(self.options.timings.clear_wait, Later::Rediscover(entity));
    }

    fn discover_groups(&mut self) {
        for id in self.group_ids() {
            self.discover(&Entity::Group(id), true);
        }
    }

    fn publish(&self, relative: &str, payload: String) {
        let topic = format!("{}/{relative}", self.options.homeassistant.discovery_topic);
        (self.bus).publish_with(
            &topic,
            payload.into(),
            Delivery::retained(1),
            Scope::External,
        );
    }

    fn clear(&self, relative: &str) {
        self.publish(relative, String::new());
    }
}

#[cfg(test)]
mod tests;
