//! The "herdsman" layer: device database, interview, configure, request/response correlation,
//! converter dispatch and device state.
//!
//! [`Controller`] owns all mutable state behind a private mutex. Other layers read through
//! [`Controller::read`] (a read-only [`View`]) and change things only through intent-level
//! methods, which keep the dirty flags right and emit [`ControllerEvent`]s. The controller
//! knows nothing about zigbee2mqtt topics or the availability / OTA services: they subscribe
//! to its events ([`Controller::subscribe`]).

mod backup;
mod binding;
mod cluster_commands;
mod configure;
mod error;
mod events;
mod execute;
mod groups;
mod ias;
mod incoming;
mod interview;
mod join_policy;
mod management;
mod network_scan;
mod persist;
mod raw;
mod read_request;
mod request;
mod scenes;
mod session;
pub mod state;
#[cfg(test)]
pub(crate) mod test_support;
mod time_service;
mod timers;

use parking_lot::{Mutex, MutexGuard};
use std::path::Path;
use std::sync::Arc;

use anyhow::{Result, anyhow};
use serde_json::{Map, Value as Json};
use tokio::sync::{mpsc, watch};

pub use configure::ConfigureTrigger;
pub use error::{CoreError, CoreResult, KeyError};
use events::EventHub;
pub use events::{ControllerEvent, InterviewStatus, OtaFrame};
pub use groups::GroupInfo;
pub use management::{EntityOptions, RemoveDevice};
pub use network_scan::Scan;
pub use raw::{RawDestination, RawZcl};
pub use request::ZclReply;

use request::Requests;
use session::Session;
use timers::Timers;

use crate::adapter::{Adapter, COORDINATOR_ENDPOINT, NetworkInfo};
use crate::config::{Config, DeviceSettings, Settings};
use crate::database::{Change, Database, DeviceRecord, InterviewState};
use crate::devices::{
    Action, ConvertError, ConvertTarget, Definition, DeviceStore, Fields, Meta, Payload, Registry,
    Routed,
};
use crate::types::{DeviceType, EntityId, Ieee, OnOff};
use crate::util::now_ms;
use state::StateCache;

struct Inner {
    config: Config,
    db: Database,
    states: StateCache,
    session: Session,
}

/// What a device's converters see besides the message (`Meta`): its options, its cached state
/// and the converters' store, read under one lock.
struct ConverterContext {
    settings: Arc<DeviceSettings>,
    state: Arc<Payload>,
    store: Arc<DeviceStore>,
}

impl ConverterContext {
    fn of(inner: &Inner, ieee: Ieee) -> Self {
        Self {
            settings: inner.config.device(ieee),
            state: inner.states.get(ieee).cloned().unwrap_or_default(),
            store: inner.states.store().clone(),
        }
    }

    fn meta<'a>(&'a self, def: &'a Definition, dev: &'a Arc<DeviceRecord>) -> Meta<'a> {
        Meta::new(def, dev, &self.store, &self.settings.options, &self.state)
    }
}

/// Read-only access to the controller's state, see [`Controller::read`].
pub struct View<'a> {
    pub config: &'a Config,
    pub db: &'a Database,
    pub states: &'a StateCache,
    /// End of the current permit join (epoch ms).
    pub permit_join_end: Option<i64>,
}

pub struct Controller {
    adapter: Option<Box<dyn Adapter>>,
    network: NetworkInfo,
    registry: Registry,
    inner: Mutex<Inner>,
    requests: Requests,
    events: EventHub,
    /// Pending [`Action::Timer`]s and polls.
    timers: Timers,
    /// The settings, also readable without the lock.
    settings: watch::Receiver<Arc<Settings>>,
    /// configuration.yaml, database.db, state-v2.json, coordinator_backup.json
    data_dir: std::path::PathBuf,
    /// Held while [`Controller::persist`] writes.
    persisting: tokio::sync::Mutex<()>,
    /// Woken by every configuration change, so it is written right away.
    config_changed: Arc<tokio::sync::Notify>,
    /// Woken by every structural change of the database, so it is written within a second.
    db_changed: Arc<tokio::sync::Notify>,
}

impl Controller {
    /// `data_dir` holds `state-v2.json` (or zigbee2mqtt's `state.json` to start from) and OTA files.
    pub fn new(
        adapter: Option<Box<dyn Adapter>>,
        network: NetworkInfo,
        registry: Registry,
        mut config: Config,
        mut db: Database,
        data_dir: &Path,
    ) -> Self {
        let config_changed = Arc::new(tokio::sync::Notify::new());
        config.notify_changes(config_changed.clone());
        let settings = config.subscribe();
        let db_changed = Arc::new(tokio::sync::Notify::new());
        db.notify_structural(db_changed.clone());
        if !db.devices().any(|d| d.is_coordinator()) {
            db.add(DeviceRecord {
                id: db.next_id(),
                device_type: DeviceType::Coordinator,
                ieee_addr: network.ieee,
                nwk_addr: 0,
                ep_list: vec![COORDINATOR_ENDPOINT],
                interview_completed: true,
                interview_state: Some(InterviewState::Successful),
                ..Default::default()
            });
        }
        // written once at startup, like zigbee2mqtt
        db.mark_dirty();
        let states = StateCache::load(&data_dir.join("state.json"), registry.shared_store());
        let mut inner = Inner {
            config,
            db,
            states,
            session: Session::default(),
        };
        Self::ensure_database_groups(&mut inner);
        Self {
            adapter,
            network,
            registry,
            inner: Mutex::new(inner),
            requests: Requests::default(),
            events: EventHub::default(),
            timers: Timers::default(),
            settings,
            data_dir: data_dir.to_path_buf(),
            persisting: tokio::sync::Mutex::new(()),
            config_changed,
            db_changed,
        }
    }

    fn lock(&self) -> MutexGuard<'_, Inner> {
        self.inner.lock()
    }

    fn require_adapter(&self) -> Result<&dyn Adapter> {
        self.adapter
            .as_deref()
            .ok_or_else(|| anyhow!("no coordinator adapter connected"))
    }

    fn emit(&self, event: ControllerEvent) {
        self.events.emit(event);
    }

    // --- read access -----------------------------------------------------------------------

    /// Events from now on; every subscriber gets all of them, in order.
    pub fn subscribe(&self) -> mpsc::UnboundedReceiver<ControllerEvent> {
        self.events.subscribe()
    }

    /// The settings now and after every change (`bridge/request/options`, renames, ...).
    pub fn settings(&self) -> watch::Receiver<Arc<Settings>> {
        self.settings.clone()
    }

    /// Runs `f` with read-only access to configuration, database and state (under the lock: do
    /// not call back into the controller from `f`).
    pub fn read<R>(&self, f: impl FnOnce(&View) -> R) -> R {
        let inner = self.lock();
        f(&View {
            config: &inner.config,
            db: &inner.db,
            states: &inner.states,
            permit_join_end: inner.session.permit_join_end(),
        })
    }

    pub fn adapter(&self) -> Option<&dyn Adapter> {
        self.adapter.as_deref()
    }

    pub fn network(&self) -> &NetworkInfo {
        &self.network
    }

    pub fn registry(&self) -> &Registry {
        &self.registry
    }

    /// A snapshot of a device's record: later changes don't reach it.
    pub fn device(&self, ieee: Ieee) -> Option<Arc<DeviceRecord>> {
        self.lock().db.by_ieee(ieee).cloned()
    }

    pub fn devices(&self) -> Vec<Arc<DeviceRecord>> {
        self.lock().db.devices().cloned().collect()
    }

    pub fn friendly_name(&self, ieee: Ieee) -> String {
        self.lock().config.friendly_name(ieee)
    }

    /// The name a device is shown with: "Coordinator" for the coordinator (zigbee2mqtt's
    /// coordinator entity), else its friendly name.
    pub fn display_name(&self, dev: &DeviceRecord) -> String {
        if dev.is_coordinator() {
            "Coordinator".to_string()
        } else {
            self.friendly_name(dev.ieee_addr)
        }
    }

    /// `devices.<ieee>` of configuration.yaml.
    pub fn device_settings(&self, ieee: Ieee) -> Arc<DeviceSettings> {
        self.lock().config.device(ieee)
    }

    /// Cached state of a device.
    pub fn state(&self, ieee: Ieee) -> Arc<Payload> {
        self.lock().states.get(ieee).cloned().unwrap_or_default()
    }

    pub fn last_joined(&self) -> Option<Ieee> {
        self.lock().session.last_joined()
    }

    /// Resolves a friendly name or IEEE address to the IEEE address of a known device.
    pub fn resolve_device(&self, id: &str) -> Option<Ieee> {
        let inner = self.lock();
        inner
            .config
            .resolve(id)
            .or_else(|| Ieee::parse_exact(id))
            .filter(|ieee| inner.db.by_ieee(*ieee).is_some())
    }

    pub fn definition_for(&self, dev: &DeviceRecord) -> Option<Arc<Definition>> {
        if dev.is_coordinator() || !dev.has_definition() {
            return None;
        }
        self.registry.find_or_generate(dev)
    }

    fn device_snapshot(&self, ieee: Ieee) -> CoreResult<Arc<DeviceRecord>> {
        self.device(ieee).ok_or(CoreError::DeviceNotFound(ieee))
    }

    /// What the converters of a device see besides the message.
    fn converter_context(&self, ieee: Ieee) -> ConverterContext {
        ConverterContext::of(&self.lock(), ieee)
    }

    /// The converters' store (herdsman-converters `globalStore`).
    fn converter_store(&self) -> Arc<DeviceStore> {
        self.lock().states.store().clone()
    }

    // --- changes ---------------------------------------------------------------------------

    /// Changes a device in the database, which the persistence task writes as soon as `change`
    /// asks for.
    pub fn update_device<R>(
        &self,
        ieee: Ieee,
        change: Change,
        f: impl FnOnce(&mut DeviceRecord) -> R,
    ) -> Option<R> {
        self.lock().db.update(ieee, change, f)
    }

    /// Announces changed device records (bindings, reportings, ...): `bridge/devices` is
    /// published again.
    pub fn notify_devices_changed(&self) {
        self.emit(ControllerEvent::DevicesChanged);
    }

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
        self.emit(ControllerEvent::StateChanged { ieee, state });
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

    /// Drops everything kept about a device that left or was removed: database record, cached
    /// state, converter state and pending timers.
    fn forget_device(&self, inner: &mut Inner, ieee: Ieee) {
        if !inner.db.groups_of(ieee, None).is_empty() {
            self.emit(ControllerEvent::GroupsChanged);
        }
        inner.db.remove(ieee);
        inner.states.forget(ieee);
        inner.session.forget(ieee);
        self.timers.clear(EntityId::Device(ieee));
    }

    // --- set / get -------------------------------------------------------------------------

    /// zigbee2mqtt `publish.ts` for `/set`: the whole message is given to the converters as
    /// `meta.message`, state / brightness go first (last when turning off), a converter handling
    /// several keys (e.g. `light_onoff_brightness`) runs once per endpoint, failures of one key
    /// are reported without stopping the others and the optimistic state is published once at
    /// the end.
    ///
    /// `endpoint` is the one of `<device>/<endpoint>/set`. A key with an endpoint name
    /// (`state_l1`) is sent to that endpoint, and the optimistic state gets the endpoint name back.
    pub async fn set_on(
        self: &Arc<Self>,
        ieee: Ieee,
        endpoint: Option<&str>,
        values: Map<String, Json>,
    ) -> CoreResult<()> {
        let dev = self.device_snapshot(ieee)?;
        let def = self
            .definition_for(&dev)
            .ok_or(CoreError::Unsupported(ieee))?;
        // zigbee2mqtt: `Device '<name>' has no endpoint '<endpoint>'`
        self.registry.route(&def, &dev, endpoint, "")?;
        let cx = self.converter_context(ieee);
        let off = values.get_on_off("state") == Some(OnOff::Off);
        let is_state = |k: &str| ["state", "brightness", "brightness_percent"].contains(&k);
        let mut entries: Vec<(&String, &Json)> = values.iter().collect();
        entries.sort_by_key(|(k, _)| is_state(k) == off);
        // (endpoint, converter) already used
        let mut used: Vec<(u8, usize)> = vec![];
        let mut to_publish = Payload::new();
        let mut errors = vec![];
        for (raw_key, value) in entries {
            let routed = match self.registry.route(&def, &dev, endpoint, raw_key) {
                Ok(r) => r,
                Err(e) => {
                    errors.push(KeyError::new(raw_key, value, e));
                    continue;
                }
            };
            let key = routed.key.as_str();
            let Some(index) = routed.converter else {
                errors.push(KeyError::new(key, value, ConvertError::NoConverter));
                continue;
            };
            if used.contains(&(routed.target, index)) {
                continue;
            }
            used.push((routed.target, index));
            let message = Registry::strip_endpoint(&values, routed.endpoint_name.as_deref());
            let meta = cx
                .meta(&def, &dev)
                .for_set(&message)
                .with_endpoint(routed.endpoint_name.as_deref())
                .with_target(ConvertTarget::Endpoint(Some(routed.target)));
            let result = match self.registry.run_set(&def, index, key, value, &meta) {
                Ok(r) => r,
                Err(e) => {
                    errors.push(KeyError::new(key, value, e));
                    continue;
                }
            };
            let mut failed = false;
            for action in result.actions {
                let action = match routed.endpoint {
                    Some(ep) => action.with_default_endpoint(ep),
                    None => action,
                };
                if let Err(e) = self.execute(ieee, &action).await {
                    errors.push(KeyError::new(key, value, anyhow::Error::from(e)));
                    failed = true;
                    break;
                }
            }
            if !failed && cx.settings.options.get_bool("optimistic").unwrap_or(true) {
                match &routed.endpoint_name {
                    Some(name) => to_publish.extend(
                        result
                            .state
                            .into_iter()
                            .map(|(k, v)| (format!("{k}_{name}"), v)),
                    ),
                    None => to_publish.extend(result.state),
                }
            }
        }
        if !to_publish.is_empty() {
            self.publish_state(ieee, to_publish);
        }
        KeyError::result(errors)
    }

    /// zigbee2mqtt `publish.ts` for `/get`; `endpoint` is the one of `<device>/<endpoint>/get`
    /// (keys may carry an endpoint name too). Like `set`, a key that fails doesn't stop the
    /// others.
    pub async fn get_on(
        self: &Arc<Self>,
        ieee: Ieee,
        endpoint: Option<&str>,
        keys: Vec<String>,
    ) -> CoreResult<()> {
        let dev = self.device_snapshot(ieee)?;
        let def = self
            .definition_for(&dev)
            .ok_or(CoreError::Unsupported(ieee))?;
        self.registry.route(&def, &dev, endpoint, "")?;
        let empty = Json::String(String::new());
        let message: Payload = keys.iter().map(|k| (k.clone(), empty.clone())).collect();
        let mut used = vec![];
        let mut errors = vec![];
        for key in &keys {
            let routed = match self.registry.route(&def, &dev, endpoint, key) {
                Ok(r) => r,
                Err(e) => {
                    errors.push(KeyError::new(key, &empty, e));
                    continue;
                }
            };
            if let Some(index) = routed.converter {
                if used.contains(&(routed.target, index)) {
                    continue;
                }
                used.push((routed.target, index));
            }
            let message = Registry::strip_endpoint(&message, routed.endpoint_name.as_deref());
            let actions = match self.get_actions_with(&dev, &def, &routed, &message) {
                Ok(a) => a,
                Err(e) => {
                    errors.push(KeyError::new(&routed.key, &empty, e));
                    continue;
                }
            };
            for action in actions {
                if let Err(e) = self.execute(ieee, &action).await {
                    errors.push(KeyError::new(&routed.key, &empty, anyhow::Error::from(e)));
                    break;
                }
            }
        }
        KeyError::result(errors)
    }

    /// `convertGet` of the converter handling `key`: the actions that read it from the device.
    pub fn get_actions(&self, ieee: Ieee, key: &str) -> CoreResult<Vec<Action>> {
        let dev = self.device_snapshot(ieee)?;
        let def = self
            .definition_for(&dev)
            .ok_or(CoreError::Unsupported(ieee))?;
        let state = self.state(ieee);
        let routed = self.registry.route(&def, &dev, None, key)?;
        Ok(self.get_actions_with(&dev, &def, &routed, &state)?)
    }

    fn get_actions_with(
        &self,
        dev: &Arc<DeviceRecord>,
        def: &Definition,
        routed: &Routed,
        message: &Payload,
    ) -> Result<Vec<Action>, ConvertError> {
        let cx = self.converter_context(dev.ieee_addr);
        let meta = cx
            .meta(def, dev)
            .for_set(message)
            .with_endpoint(routed.endpoint_name.as_deref());
        let actions = self.registry.convert_get(def, &routed.key, &meta)?;
        Ok(match routed.endpoint {
            Some(ep) => actions
                .into_iter()
                .map(|a| a.with_default_endpoint(ep))
                .collect(),
            None => actions,
        })
    }
}
