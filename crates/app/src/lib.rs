//! The application (zigbee2mqtt's part above zigbee-herdsman): names, options and settings
//! (`configuration.yaml`), the cached state, persistence, and the intents that span the
//! application and the Zigbee core (rename, remove, forget, groups, set / get).
//!
//! [`App`] owns its state behind a private mutex, the core ([`Zigbee`]) has its own. The two
//! locks are never nested: the application never holds its lock while it calls the core, and
//! the core asks the application ([`zigbee::Host`]) only without holding its lock.

pub mod availability;
mod backup;
pub mod config;
pub mod events;
mod extension;
mod groups;
mod host;
mod join_policy;
mod management;
pub mod ota;
mod persist;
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
}

/// Read-only access to the application's state, see [`App::read`].
pub struct View<'a> {
    pub config: &'a Config,
    pub states: &'a StateCache,
}

pub struct App {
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
        let app = Arc::new(Self {
            events: Arc::default(),
            zigbee,
            inner: Mutex::new(Inner { config, states }),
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

    /// [`Self::publish_state`] without updating the device's groups (the update comes from one).
    fn publish_member_state(&self, ieee: Ieee, update: Payload) {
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
        self.lock().states.forget(ieee);
        self.zigbee.forget(ieee);
    }
}
