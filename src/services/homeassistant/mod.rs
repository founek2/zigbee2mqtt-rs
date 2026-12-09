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

use parking_lot::{Mutex, MutexGuard};
use std::collections::hash_map::DefaultHasher;
use std::collections::{HashMap, HashSet};
use std::hash::{Hash, Hasher};
use std::sync::Arc;
use std::time::Duration;

use tokio::sync::broadcast;

use super::DeviceIo;
use crate::adapter::NetworkInfo;
use crate::app::App;
use crate::bus::Bus;
use crate::config::LastSeen;
use crate::config::{HomeAssistantSettings, Settings};
use crate::core::{ControllerEvent, Events, InterviewStatus};
use crate::tasks::Tasks;
use crate::types::{EntityId, Ieee};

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

pub struct HomeAssistant<C: DeviceIo = Arc<App>> {
    io: C,
    bus: Arc<Bus>,
    options: Options,
    bridge: BridgeEntity,
    discovered: Mutex<HashMap<Entity, Discovered>>,
    /// `groupMemberLookup`: `<ieee>_<endpoint>_<component>` -> unique_id of the device entity
    group_members: Mutex<HashMap<String, String>>,
    /// The service's tasks, cancelled at shutdown
    tasks: Tasks,
}

fn hash(s: &str) -> u64 {
    let mut h = DefaultHasher::new();
    s.hash(&mut h);
    h.finish()
}

impl<C: DeviceIo> HomeAssistant<C> {
    /// Starts the service; `None` (with an error logged) when the settings do not allow it.
    pub fn spawn(
        io: C,
        bus: Arc<Bus>,
        options: Options,
        network: &NetworkInfo,
        events: Events,
        tasks: Tasks,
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
                ieee: network.ieee,
                coordinator_type: network.coordinator_type.to_string(),
                firmware: network.firmware.clone(),
            },
            discovered: Mutex::default(),
            group_members: Mutex::default(),
            tasks,
        });
        this.clone().start(events);
        Some(this)
    }

    fn start(self: Arc<Self>, mut events: Events) {
        let ha = &self.options.homeassistant;
        let mut mqtt = self.bus.external_messages();
        self.bus.subscribe_external(&ha.status_topic);
        // learn what is already discovered without publishing, then read the retained configs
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
        let filter = format!("{}/#", ha.discovery_topic);
        self.bus.subscribe_external(&filter);

        let this = self.clone();
        self.tasks.spawn(async move {
            loop {
                match mqtt.recv().await {
                    Ok(m) => this.on_mqtt_message(&m.topic, &m.payload),
                    Err(broadcast::error::RecvError::Lagged(n)) => {
                        tracing::warn!("Home Assistant: {n} MQTT messages dropped");
                    }
                    Err(broadcast::error::RecvError::Closed) => break,
                }
            }
        });
        let this = self.clone();
        self.tasks.spawn(async move {
            while let Some(event) = events.recv().await {
                this.on_event(event);
            }
        });
        let this = self.clone();
        self.tasks.spawn(async move {
            tokio::time::sleep(this.options.timings.discover_wait).await;
            this.bus.unsubscribe_external(&filter);
            tracing::debug!("Discovering entities to Home Assistant");
            this.discover(&Entity::Bridge, true);
            for ieee in this.device_ids() {
                this.discover(&Entity::Device(ieee), true);
            }
            for id in this.group_ids() {
                this.discover(&Entity::Group(id), true);
            }
        });
    }

    fn lock(&self) -> MutexGuard<'_, HashMap<Entity, Discovered>> {
        self.discovered.lock()
    }

    fn on_event(self: &Arc<Self>, event: ControllerEvent) {
        match event {
            ControllerEvent::DeviceRemoved {
                ieee,
                friendly_name,
            } => {
                tracing::debug!("Clearing Home Assistant discovery for '{friendly_name}'");
                if let Some(d) = self.lock().remove(&Entity::Device(ieee)) {
                    for topic in d.messages.keys() {
                        self.clear(topic);
                    }
                }
            }
            ControllerEvent::DeviceRenamed {
                ieee,
                homeassistant_rename,
                ..
            } => self.on_renamed(&Entity::Device(ieee), homeassistant_rename),
            ControllerEvent::GroupRemoved { id, friendly_name } => {
                tracing::debug!("Clearing Home Assistant discovery for '{friendly_name}'");
                if let Some(d) = self.lock().remove(&Entity::Group(id)) {
                    for topic in d.messages.keys() {
                        self.clear(topic);
                    }
                }
            }
            ControllerEvent::GroupRenamed {
                id,
                homeassistant_rename,
                ..
            } => self.on_renamed(&Entity::Group(id), homeassistant_rename),
            ControllerEvent::ScenesChanged(owner) => self.on_scenes_changed(match owner {
                EntityId::Device(ieee) => Entity::Device(ieee),
                EntityId::Group(id) => Entity::Group(id),
            }),
            // members or options changed: unchanged configs are not republished
            ControllerEvent::GroupsChanged => self.discover_groups(),
            ControllerEvent::StateChanged { ieee, state } => {
                self.on_publish_entity_state(ieee, &state);
            }
            ControllerEvent::DeviceJoined { ieee }
            | ControllerEvent::DeviceAnnounced { ieee, .. }
            | ControllerEvent::DeviceSeen { ieee }
            | ControllerEvent::Interview {
                ieee,
                status: InterviewStatus::Successful,
            } => {
                let entity = Entity::Device(ieee);
                let discovered = self.lock().get(&entity).is_some_and(|d| d.discovered);
                if !discovered {
                    self.discover(&entity, true);
                    // the groups it is a member of may get entities now
                    let now = self.lock().get(&entity).is_some_and(|d| d.discovered);
                    if now {
                        self.discover_groups();
                    }
                }
            }
            // device options or exposes may have changed: unchanged configs are not republished
            ControllerEvent::DevicesChanged => {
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
    fn on_scenes_changed(self: &Arc<Self>, entity: Entity) {
        tracing::debug!(
            "Clearing Home Assistant scene discovery for '{}'",
            self.name(&entity)
        );
        let topics: Vec<String> = {
            let mut all = self.lock();
            let Some(d) = all.get_mut(&entity) else {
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
        let this = self.clone();
        self.tasks.spawn(async move {
            tokio::time::sleep(this.options.timings.clear_wait).await;
            this.discover(&entity, true);
        });
    }

    fn discover_groups(&self) {
        for id in self.group_ids() {
            self.discover(&Entity::Group(id), true);
        }
    }

    fn publish(&self, relative: &str, payload: String) {
        let topic = format!("{}/{relative}", self.options.homeassistant.discovery_topic);
        self.bus.publish_external(&topic, payload, true, 1);
    }

    fn clear(&self, relative: &str) {
        self.publish(relative, String::new());
    }
}

#[cfg(test)]
mod tests;
