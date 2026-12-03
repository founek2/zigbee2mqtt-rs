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
mod events;
mod execute;
mod groups;
mod incoming;
mod interview;
mod management;
mod network_scan;
mod read_request;
mod request;
pub mod state;
mod time_service;
mod timers;

use std::collections::HashSet;
use std::path::Path;
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Duration;

use anyhow::{Result, anyhow};
use serde_json::{Map, Value as Json};
use tokio::sync::mpsc;

use events::EventHub;
pub use events::{ControllerEvent, InterviewStatus, OtaFrame};
pub use groups::GroupInfo;
pub use network_scan::Scan;

use request::Requests;
use timers::Timers;

use crate::adapter::{Adapter, COORDINATOR_ENDPOINT, NetworkInfo};
use crate::config::{Config, DeviceSettings};
use crate::database::{Database, DeviceRecord, InterviewState};
use crate::devices::{Action, Definition, Meta, Payload, Registry, Routed};
use crate::types::DeviceType;
use crate::util::now_ms;
use state::StateStore;

struct Inner {
    config: Config,
    db: Database,
    states: StateStore,
    interviewing: HashSet<String>,
    permit_join_end: Option<i64>,
    last_joined: Option<String>,
    /// A changed setting takes effect only after a restart.
    restart_required: bool,
}

/// Read-only access to the controller's state, see [`Controller::read`].
pub struct View<'a> {
    pub config: &'a Config,
    pub db: &'a Database,
    pub states: &'a StateStore,
    /// End of the current permit join (epoch ms).
    pub permit_join_end: Option<i64>,
    /// Settings were changed that take effect only after a restart.
    pub restart_required: bool,
}

pub struct Controller {
    adapter: Option<Box<dyn Adapter>>,
    network: NetworkInfo,
    registry: Registry,
    inner: Mutex<Inner>,
    requests: Requests,
    events: EventHub,
    /// Pending [`Action::Timer`]s.
    timers: Timers,
    /// configuration.yaml, database.db, state.json, coordinator_backup.json
    data_dir: std::path::PathBuf,
}

impl Controller {
    /// `data_dir` holds `state.json` / `state-v2.json` and OTA files.
    pub fn new(
        adapter: Option<Box<dyn Adapter>>,
        network: NetworkInfo,
        registry: Registry,
        config: Config,
        mut db: Database,
        data_dir: &Path,
    ) -> Self {
        if !db.devices().iter().any(DeviceRecord::is_coordinator) {
            db.add(DeviceRecord {
                id: db.next_id(),
                device_type: DeviceType::Coordinator,
                ieee_addr: network.ieee.clone(),
                nwk_addr: 0,
                ep_list: vec![COORDINATOR_ENDPOINT],
                interview_completed: true,
                interview_state: Some(InterviewState::Successful),
                ..Default::default()
            });
        }
        // written once at startup, like zigbee2mqtt
        db.mark_dirty();
        let states = StateStore::load(&data_dir.join("state.json"));
        let mut inner = Inner {
            config,
            db,
            states,
            interviewing: HashSet::new(),
            permit_join_end: None,
            last_joined: None,
            restart_required: false,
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
            data_dir: data_dir.to_path_buf(),
        }
    }

    fn lock(&self) -> MutexGuard<'_, Inner> {
        self.inner.lock().expect("controller state poisoned")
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

    /// Runs `f` with read-only access to configuration, database and state (under the lock: do
    /// not call back into the controller from `f`).
    pub fn read<R>(&self, f: impl FnOnce(&View) -> R) -> R {
        let inner = self.lock();
        f(&View {
            config: &inner.config,
            db: &inner.db,
            states: &inner.states,
            permit_join_end: inner.permit_join_end,
            restart_required: inner.restart_required,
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

    pub fn device(&self, ieee: &str) -> Option<DeviceRecord> {
        self.lock().db.by_ieee(ieee).cloned()
    }

    pub fn devices(&self) -> Vec<DeviceRecord> {
        self.lock().db.devices().to_vec()
    }

    pub fn friendly_name(&self, ieee: &str) -> String {
        self.lock().config.friendly_name(ieee)
    }

    /// The name a device is shown with: "Coordinator" for the coordinator (zigbee2mqtt's
    /// coordinator entity), else its friendly name.
    pub fn display_name(&self, dev: &DeviceRecord) -> String {
        if dev.is_coordinator() {
            "Coordinator".to_string()
        } else {
            self.friendly_name(&dev.ieee_addr)
        }
    }

    /// `devices.<ieee>` of configuration.yaml.
    pub fn device_settings(&self, ieee: &str) -> DeviceSettings {
        self.lock().config.device(ieee)
    }

    /// Cached state of a device.
    pub fn state(&self, ieee: &str) -> Payload {
        self.lock().states.get(ieee).cloned().unwrap_or_default()
    }

    pub fn last_joined(&self) -> Option<String> {
        self.lock().last_joined.clone()
    }

    /// Resolves a friendly name or IEEE address to the IEEE address of a known device.
    pub fn resolve_device(&self, id: &str) -> Result<String> {
        let inner = self.lock();
        inner
            .config
            .resolve(id)
            .or_else(|| inner.db.by_ieee(id).map(|d| d.ieee_addr.clone()))
            .filter(|ieee| inner.db.by_ieee(ieee).is_some())
            .ok_or_else(|| anyhow!("Device '{id}' does not exist"))
    }

    pub fn definition_for(&self, dev: &DeviceRecord) -> Option<Arc<Definition>> {
        if dev.is_coordinator() || !dev.is_interviewed() {
            return None;
        }
        self.registry.find_or_generate(dev)
    }

    fn device_snapshot(&self, ieee: &str) -> Result<DeviceRecord> {
        self.device(ieee)
            .ok_or_else(|| anyhow!("device {ieee} not found"))
    }

    /// Device options and cached state, the context of converters.
    fn options_and_state(&self, ieee: &str) -> (Payload, Payload) {
        let inner = self.lock();
        (
            inner.config.device(ieee).options,
            inner.states.get(ieee).cloned().unwrap_or_default(),
        )
    }

    // --- changes ---------------------------------------------------------------------------

    /// Changes a device in the database (which is then saved by the persistence task).
    pub fn update_device<R>(
        &self,
        ieee: &str,
        f: impl FnOnce(&mut DeviceRecord) -> R,
    ) -> Option<R> {
        self.lock().db.by_ieee_mut(ieee).map(f)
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
    pub fn edit_state(&self, ieee: &str, f: impl FnOnce(&mut Payload)) {
        self.lock().states.edit(ieee, f);
    }

    /// Merges `update` into the cached state and publishes the full state (zigbee2mqtt
    /// `cache_state`). Optimistic groups of the device follow (zigbee2mqtt groups extension).
    pub fn publish_state(&self, ieee: &str, update: Payload) {
        self.publish_member_state(ieee, update.clone());
        self.sync_groups_from_member(ieee, &update);
    }

    /// [`Self::publish_state`] without updating the device's groups (the update comes from one).
    fn publish_member_state(&self, ieee: &str, update: Payload) {
        let state = self.lock().states.merge(ieee, update, now_ms());
        self.emit(ControllerEvent::StateChanged {
            ieee: ieee.to_string(),
            state,
        });
    }

    /// Drops everything kept about a device that left or was removed: database record, cached
    /// state, converter state and pending timers.
    fn forget_device(&self, inner: &mut Inner, ieee: &str) {
        if !inner.db.groups_of(ieee, None).is_empty() {
            self.emit(ControllerEvent::GroupsChanged);
        }
        inner.db.remove(ieee);
        inner.states.remove(ieee);
        self.registry.store().clear(ieee);
        self.timers.clear(ieee);
    }

    // --- persistence -----------------------------------------------------------------------

    /// Persists state and database periodically.
    pub fn spawn_persistence(self: &Arc<Self>) {
        let this = self.clone();
        tokio::spawn(async move {
            let mut tick = tokio::time::interval(Duration::from_secs(10));
            loop {
                tick.tick().await;
                this.persist();
            }
        });
    }

    pub fn persist(&self) {
        let mut inner = self.lock();
        if let Err(e) = inner.states.save_if_dirty() {
            tracing::error!("Failed to write state: {e:#}");
        }
        if let Err(e) = inner.db.save_if_dirty() {
            tracing::error!("Failed to write database: {e:#}");
        }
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
        ieee: &str,
        endpoint: Option<&str>,
        values: Map<String, Json>,
    ) -> Result<()> {
        let dev = self.device_snapshot(ieee)?;
        let def = self
            .definition_for(&dev)
            .ok_or_else(|| anyhow!("device '{ieee}' is not supported"))?;
        // `Device '<name>' has no endpoint '<endpoint>'`
        self.registry.route(&def, &dev, endpoint, "")?;
        let (options, state) = self.options_and_state(ieee);
        let off = values
            .get("state")
            .and_then(Json::as_str)
            .is_some_and(|s| s.eq_ignore_ascii_case("off"));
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
                    let e = format!("Publish 'set' '{raw_key}' failed: '{e:#}'");
                    tracing::error!("{e}");
                    errors.push(e);
                    continue;
                }
            };
            let key = routed.key.as_str();
            let Some(index) = routed.converter else {
                let e = format!("No converter available for '{key}' ({value})");
                tracing::error!("{e}");
                errors.push(e);
                continue;
            };
            if used.contains(&(routed.target, index)) {
                continue;
            }
            used.push((routed.target, index));
            let message = Registry::strip_endpoint(&values, routed.endpoint_name.as_deref());
            let meta = Meta {
                store: self.registry.store(),
                endpoint_name: routed.endpoint_name.as_deref(),
                endpoints: &def.endpoints,
                model: &def.model,
                device: &dev,
                options: &options,
                state: &state,
                message: &message,
            };
            let result = match self.registry.run_set(&def, index, key, value, &meta) {
                Ok(r) => r,
                Err(e) => {
                    let e = format!("Publish 'set' '{key}' failed: '{e:#}'");
                    tracing::error!("{e}");
                    errors.push(e);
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
                    let e = format!("Publish 'set' '{key}' failed: '{e:#}'");
                    tracing::error!("{e}");
                    errors.push(e);
                    failed = true;
                    break;
                }
            }
            if !failed
                && options
                    .get("optimistic")
                    .and_then(Json::as_bool)
                    .unwrap_or(true)
            {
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
        if errors.is_empty() {
            Ok(())
        } else {
            anyhow::bail!("{}", errors.join("; "))
        }
    }

    /// zigbee2mqtt `publish.ts` for `/get`; `endpoint` is the one of `<device>/<endpoint>/get`
    /// (keys may carry an endpoint name too).
    pub async fn get_on(
        self: &Arc<Self>,
        ieee: &str,
        endpoint: Option<&str>,
        keys: Vec<String>,
    ) -> Result<()> {
        let dev = self.device_snapshot(ieee)?;
        let def = self
            .definition_for(&dev)
            .ok_or_else(|| anyhow!("device '{ieee}' is not supported"))?;
        self.registry.route(&def, &dev, endpoint, "")?;
        let message: Payload = keys
            .iter()
            .map(|k| (k.clone(), Json::String(String::new())))
            .collect();
        let mut used = vec![];
        for key in &keys {
            let routed = self.registry.route(&def, &dev, endpoint, key)?;
            if let Some(index) = routed.converter {
                if used.contains(&(routed.target, index)) {
                    continue;
                }
                used.push((routed.target, index));
            }
            let message = Registry::strip_endpoint(&message, routed.endpoint_name.as_deref());
            for action in self.get_actions_with(&dev, &def, &routed, &message)? {
                self.execute(ieee, &action).await?;
            }
        }
        Ok(())
    }

    /// `convertGet` of the converter handling `key`: the actions that read it from the device.
    pub fn get_actions(&self, ieee: &str, key: &str) -> Result<Vec<Action>> {
        let dev = self.device_snapshot(ieee)?;
        let def = self
            .definition_for(&dev)
            .ok_or_else(|| anyhow!("device '{ieee}' is not supported"))?;
        let (_, state) = self.options_and_state(ieee);
        let routed = self.registry.route(&def, &dev, None, key)?;
        self.get_actions_with(&dev, &def, &routed, &state)
    }

    fn get_actions_with(
        &self,
        dev: &DeviceRecord,
        def: &Definition,
        routed: &Routed,
        message: &Payload,
    ) -> Result<Vec<Action>> {
        let (options, state) = self.options_and_state(&dev.ieee_addr);
        let meta = Meta {
            store: self.registry.store(),
            endpoint_name: routed.endpoint_name.as_deref(),
            endpoints: &def.endpoints,
            model: &def.model,
            device: dev,
            options: &options,
            state: &state,
            message,
        };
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
