//! The application of zigbee2mqtt-rs (zigbee2mqtt's part below its API): settings, names, options,
//! device and group state, persistence, and the extensions.
//!
//! <div class="warning">
//!
//! This crate is internal to [zigbee2mqtt-rs](https://github.com/founek2/zigbee2mqtt-rs) and
//! is published only as a part of it. Its API can have breaking changes in any release, and its
//! versions don't follow semantic versioning. Don't depend on it directly.
//!
//! </div>
//!
//! # Role in zigbee2mqtt-rs
//!
//! zigbee2mqtt-rs is built in layers, each a crate that depends only on the ones before it:
//! `protocol` → `model` → `adapter` → `devices` → `zigbee` → `app` → `api` → `transport`.
//!
//! [`App`] holds everything that would stay the same with a different API on top (a REST API
//! instead of zigbee2mqtt's topics). It owns the Zigbee core ([`App::zigbee`]) and implements
//! its [`zigbee::Host`].
//!
//! * [`config`]: `configuration.yaml` with zigbee2mqtt's validation and texts, the
//!   `ZIGBEE2MQTT_CONFIG_*` overrides, and the settings as a watched value, so a change applies
//!   right away.
//! * [`state`]: the cached device and group state (`state-v2.json`).
//! * The intents that span the application and the core: rename, remove, groups, `set` / `get`,
//!   the join policy.
//! * [`events`]: the core's and the application's events, delivered in order to every subscriber
//!   ([`App::subscribe`]) through its own bounded queue.
//! * [`Extension`]: the extensions it hosts, such as [`availability`] and [`ota`] (firmware
//!   updates).
//! * Persistence: `database.db`, the state and `configuration.yaml` are written when they change,
//!   outside the locks.
//!
//! [`App`] and the core each own their state behind a private mutex. The two locks are never
//! nested: the application never holds its lock while it calls the core, and the core asks the
//! application ([`zigbee::Host`]) only without holding its lock. It knows nothing about topics:
//! it emits events, and the `api` crate publishes them.

pub mod availability;
mod backup;
pub mod config;
mod device_icon;
pub mod events;
mod extension;
mod groups;
mod host;
mod join_policy;
mod management;
pub mod ota;
mod persist;
mod receive;
mod scenes;
mod set_get;
#[cfg(test)]
mod sim_tests;
pub mod state;
#[cfg(any(test, feature = "test-support"))]
pub mod test_support;
#[cfg(test)]
mod tests;

use std::path::Path;
use std::sync::{Arc, Weak};

use parking_lot::{Mutex, MutexGuard};
use tokio::sync::{Notify, watch};

pub use events::EventHub;
pub use events::{AppEvent, Event, Events};
pub use extension::{Extension, ExtensionCx, Extensions};
pub use groups::GroupInfo;
pub use management::{EntityOptions, RemoveDevice};
pub use persist::check_database;

use crate::config::{Config, DeviceSettings, Settings};
use adapter::{Adapter, NetworkInfo};
use devices::{Payload, Registry};
use model::database::{Database, DeviceRecord};
use model::tasks::Tasks;
use model::util::now_ms;
use protocol::types::{EntityId, Ieee};
use state::StateCache;
use zigbee::{ConverterContext, Host, Link, Zigbee};

struct Inner {
    config: Config,
    states: StateCache,
    /// What the devices' `debounce` and `throttle` options hold back ([`receive`])
    held: receive::Held,
}

/// Read-only access to the application's state, see [`App::read`].
pub struct View<'a> {
    pub config: &'a Config,
    pub states: &'a StateCache,
}

pub struct App {
    /// Itself, for the tasks it spawns
    me: Weak<App>,
    zigbee: Arc<Zigbee>,
    inner: Mutex<Inner>,
    /// The core's event hub: subscribers get the events of both in one stream.
    events: Arc<EventHub>,
    /// The settings, also readable without the lock.
    settings: watch::Receiver<Arc<Settings>>,
    /// configuration.yaml, state-v2.json
    /// Held while [`App::persist`] writes.
    persisting: Arc<tokio::sync::Mutex<()>>,
    /// Shared with the core: the persistence task ends with the core's tasks, after the
    /// coordinator backup.
    tasks: Tasks,
    /// Woken by every configuration change, so it is written right away.
    config_changed: Arc<Notify>,
    /// Woken by every structural change of the database, so it is written within a second.
    db_changed: Arc<Notify>,
}

impl App {
    /// The application over a new Zigbee core. `data_dir` holds `state-v2.json` (or
    /// zigbee2mqtt's `state.json` to start from) and OTA files.
    pub fn new(
        adapter: Option<Box<dyn Adapter>>,
        network: NetworkInfo,
        registry: Registry,
        mut config: Config,
        db: Database,
        data_dir: &Path,
        tasks: Tasks,
    ) -> Arc<Self> {
        // `advanced.adapter_concurrent` requires a restart: read once
        let concurrent = config.settings().advanced.adapter_concurrent;
        let link = adapter.map(|adapter| Link::new(adapter, concurrent));
        let zigbee = Arc::new(Zigbee::new(
            link,
            network,
            registry,
            db,
            data_dir,
            tasks.clone(),
        ));
        let config_changed = Arc::new(Notify::new());
        config.notify_changes(config_changed.clone());
        let settings = config.subscribe();
        let db_changed = Arc::new(Notify::new());
        zigbee.notify_structural(db_changed.clone());
        // zigbee2mqtt creates a database group for every configured one at startup
        for id in config
            .settings()
            .groups
            .keys()
            .filter_map(|id| id.parse().ok())
        {
            zigbee.add_group(id);
        }
        // zigbee2mqtt `ensureInSettings`: a device or group of the database missing from
        // configuration.yaml is added to it when first resolved, which happens to all of them
        // at startup
        let (devices, groups): (Vec<Ieee>, Vec<u16>) = zigbee.read(|v| {
            let devices = v.db.devices().filter(|d| !d.is_coordinator());
            let groups = v.db.groups().iter().map(|g| g.group_id);
            (devices.map(|d| d.ieee_addr).collect(), groups.collect())
        });
        for ieee in devices {
            if let Err(e) = config.ensure_device(ieee) {
                tracing::error!("Failed to add {ieee} to configuration.yaml: {e}");
            }
        }
        for id in groups {
            if let Err(e) = config.ensure_group(id) {
                tracing::error!("Failed to add group {id} to configuration.yaml: {e}");
            }
        }
        let states = StateCache::load(
            &data_dir.join("state.json"),
            zigbee.registry().shared_store(),
        );
        let app = Arc::new_cyclic(|me| Self {
            me: me.clone(),
            events: Arc::default(),
            zigbee,
            inner: Mutex::new(Inner {
                config,
                states,
                held: receive::Held::default(),
            }),
            settings,
            persisting: Arc::default(),
            tasks,
            config_changed,
            db_changed,
        });
        let host: Weak<dyn Host> = Arc::downgrade(&app) as Weak<Self>;
        app.zigbee.set_host(host);
        app
    }

    /// The Zigbee core, for Zigbee operations (bind, raw ZCL, network scan, interview, ...).
    pub fn zigbee(&self) -> &Arc<Zigbee> {
        &self.zigbee
    }

    fn lock(&self) -> MutexGuard<'_, Inner> {
        self.inner.lock()
    }

    fn emit(&self, event: impl Into<Event>) {
        self.events.emit(event);
    }

    // --- read access -----------------------------------------------------------------------

    /// Events of the application and the core from now on; every subscriber gets all of them,
    /// in order.
    pub fn subscribe(&self, name: &'static str) -> Events {
        self.events.subscribe(name)
    }

    /// The settings now and after every change (`bridge/request/options`, renames, ...).
    pub fn settings(&self) -> watch::Receiver<Arc<Settings>> {
        self.settings.clone()
    }

    /// Runs `f` with read-only access to configuration and state (under the lock: do not call
    /// back into the application from `f`).
    pub fn read<R>(&self, f: impl FnOnce(&View) -> R) -> R {
        let inner = self.lock();
        f(&View {
            config: &inner.config,
            states: &inner.states,
        })
    }

    pub fn friendly_name(&self, ieee: Ieee) -> String {
        self.lock().config.friendly_name(ieee)
    }

    /// See [`Zigbee::display_name`].
    pub fn display_name(&self, dev: &DeviceRecord) -> String {
        self.zigbee.display_name(dev)
    }

    /// `devices.<ieee>` of configuration.yaml.
    pub fn device_settings(&self, ieee: Ieee) -> Arc<DeviceSettings> {
        self.lock().config.device(ieee)
    }

    /// Cached state of a device or group.
    pub fn state(&self, id: impl Into<EntityId>) -> Arc<Payload> {
        self.lock().states.get(id).cloned().unwrap_or_default()
    }

    /// Resolves a friendly name or IEEE address to the IEEE address of a known device.
    pub fn resolve_device(&self, id: &str) -> Option<Ieee> {
        let ieee = self.lock().config.resolve(id);
        ieee.or_else(|| Ieee::parse_exact(id))
            .filter(|ieee| self.zigbee.device(*ieee).is_some())
    }

    /// What the converters of a device see besides the message, read under one lock.
    fn converter_context(&self, ieee: Ieee) -> ConverterContext {
        let inner = self.lock();
        ConverterContext {
            options: inner.config.device(ieee),
            state: inner.states.get(ieee).cloned().unwrap_or_default(),
            store: inner.states.store().clone(),
        }
    }

    /// What a member's converters see when they build a group's requests: the group's options
    /// and state (zigbee2mqtt `meta.options` / `meta.state` of a group `/set`).
    fn group_converter_context(&self, id: u16) -> ConverterContext {
        let inner = self.lock();
        ConverterContext {
            options: Arc::new(inner.config.group(id)),
            state: inner
                .states
                .get(EntityId::Group(id))
                .cloned()
                .unwrap_or_default(),
            store: inner.states.store().clone(),
        }
    }

    // --- changes ---------------------------------------------------------------------------

    /// Changes the cached state of every device in place, without publishing it.
    pub fn edit_states(&self, f: impl FnMut(&mut Payload)) {
        self.lock().states.edit_all(f);
    }

    /// Changes the cached state of one device in place, without publishing it.
    pub fn edit_state(&self, ieee: Ieee, f: impl FnOnce(&mut Payload)) {
        self.lock().states.edit(ieee, f);
    }

    /// Merges `update` into the cached state and publishes the full state (zigbee2mqtt
    /// `cache_state`). Optimistic groups of the device follow (zigbee2mqtt groups extension).
    pub fn publish_state(&self, ieee: Ieee, update: Payload) {
        self.publish_member_state(ieee, update.clone());
        self.sync_groups_from_member(ieee, &update);
    }

    /// zigbee2mqtt `publishEntityState(entity, state, "publishCached")` for every device
    /// (the coordinator aside) and group with a cached state: the state goes out as a change
    /// of it, to the bridge and every extension; groups don't follow their members.
    pub fn publish_cached_states(&self) {
        let records = self.zigbee.devices();
        let (devices, groups) = {
            let inner = self.lock();
            let devices: Vec<(Ieee, Payload)> = (records.iter())
                .filter(|d| !d.is_coordinator())
                .filter_map(|d| Some((d.ieee_addr, Payload::clone(inner.states.get(d.ieee_addr)?))))
                .collect();
            let groups: Vec<(u16, Payload)> = (inner.config.settings().groups.keys())
                .filter_map(|id| {
                    let id = id.parse::<u16>().ok()?;
                    Some((id, Payload::clone(inner.states.get(EntityId::Group(id))?)))
                })
                .collect();
            (devices, groups)
        };
        for (ieee, state) in devices {
            self.emit(AppEvent::StateChanged { ieee, state });
        }
        for (id, state) in groups {
            self.emit(AppEvent::GroupStateChanged { id, state });
        }
    }

    /// zigbee2mqtt `advanced.cache_state_send_on_startup` (with `cache_state`): the cached
    /// states, once the extensions are started.
    pub fn publish_cached_states_at_start(&self) {
        let send = {
            let inner = self.lock();
            let a = &inner.config.settings().advanced;
            a.cache_state && a.cache_state_send_on_startup
        };
        if send {
            self.publish_cached_states();
        }
    }

    /// [`Self::publish_state`] without updating the device's groups (the update comes from one).
    fn publish_member_state(&self, ieee: Ieee, update: Payload) {
        self.lock().held.published(ieee, &update);
        let state = self.cache_state(ieee, update);
        self.emit(AppEvent::StateChanged { ieee, state });
    }

    /// zigbee2mqtt `publishEntityState`: `update` is merged into the cached state of `key` (a
    /// device's IEEE address or a group ID), and the message is the merged state with
    /// `advanced.cache_state`, otherwise `update` alone.
    fn cache_state(&self, key: impl Into<EntityId>, update: Payload) -> Payload {
        let mut inner = self.lock();
        if inner.config.settings().advanced.cache_state {
            inner.states.merge(key, update, now_ms())
        } else {
            inner.states.merge(key, update.clone(), now_ms());
            update
        }
    }

    /// Forgets a device that left or was removed: its cached state, converter state and
    /// `elapsed` time here, then everything the core keeps ([`Zigbee::forget`]). Its settings
    /// stay (a removal drops them unless asked not to).
    pub fn forget(&self, ieee: Ieee) {
        {
            let mut inner = self.lock();
            inner.states.forget(ieee);
            inner.held.forget(ieee);
        }
        self.zigbee.forget(ieee);
    }
}

zigbee2mqtt_rs_derive::log_modules!();
