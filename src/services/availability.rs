//! Port of zigbee2mqtt's availability extension (`lib/extension/availability.ts`).
//!
//! * Active devices (routers / mains powered) are pinged (read of genBasic `zclVersion`) when
//!   they did not send anything for `availability.active.timeout` minutes (+ jitter, with
//!   backoff after failed pings); a failed ping marks them offline.
//! * Passive devices (battery) are offline after `availability.passive.timeout` minutes without
//!   a message.
//! * Every message resets the timer; `<friendly_name>/availability` is published retained as
//!   `{"state":"online"|"offline"}`.
//! * After a device reconnects (announce, or offline -> online) its state is read again.
//! * A group is online while one of its member devices is (`<group>/availability`), when
//!   availability is enabled for all its members.

use parking_lot::{Mutex, MutexGuard};
use std::collections::{HashMap, HashSet, VecDeque};
use std::sync::Arc;
use std::time::Duration;

use serde_json::{Value as Json, json};
use tokio::sync::Notify;
use tokio::task::AbortHandle;

use super::DeviceIo;
use crate::app::{App, GroupInfo};
use crate::bus::Bus;
use crate::core::{ControllerEvent, Events};
use crate::database::DeviceRecord;
use crate::devices::{Action, Fields, ZclAction};
use crate::tasks::Tasks;
use crate::types::{DeviceType, Ieee};
use crate::util::now_ms;

/// `setTimeout` upper bound used by zigbee2mqtt.
const MAX_TIMEOUT_MS: f64 = 2_147_483_647.0;
const MINUTE_MS: f64 = 60_000.0;

/// zigbee2mqtt `RETRIEVE_ON_RECONNECT`: keys read after a reconnect, the later ones only when on.
const RETRIEVE_ON_RECONNECT: [(&[&str], bool); 3] = [
    (&["state"], false),
    (&["brightness"], true),
    (&["color", "color_temp"], true),
];

#[derive(Default)]
struct State {
    /// per IEEE address: ping (active) / offline (passive) timer
    timers: HashMap<Ieee, AbortHandle>,
    last_published: HashMap<Ieee, bool>,
    /// per group ID
    group_published: HashMap<u16, bool>,
    ping_backoffs: HashMap<Ieee, f64>,
    /// waiting for a message to leave the "availability sleep"
    backoff_paused: HashSet<Ieee>,
    ping_queue: VecDeque<Ieee>,
    /// debounced state retrieval after a reconnect
    retrieve: HashMap<Ieee, AbortHandle>,
    started: bool,
}

pub struct Availability<C: DeviceIo = Arc<App>> {
    io: C,
    bus: Arc<Bus>,
    state: Mutex<State>,
    ping_wakeup: Notify,
    /// The service's tasks (its event loop, the ping queue, the timers), cancelled at shutdown
    tasks: Tasks,
}

/// Per device settings: `devices.<ieee>.availability` (false / true / object) over `availability`.
struct DeviceAvailability {
    enabled: bool,
    active: bool,
    timeout_ms: f64,
    max_jitter_ms: f64,
    backoff: bool,
    pause_on_backoff_gt: f64,
}

/// `isActiveDevice`
pub fn is_active(dev: &DeviceRecord) -> bool {
    let ps = dev.power_source.as_deref();
    (dev.device_type == DeviceType::Router && ps != Some("Battery"))
        || ps.is_some_and(|p| p != "Unknown" && p != "Battery")
}

/// `isAvailable`: a message within the timeout.
fn is_available(dev: &DeviceRecord, s: &DeviceAvailability) -> bool {
    ((now_ms() - dev.last_seen.unwrap_or(0)) as f64) < s.timeout_ms
}

/// `zh.Device.ping()`: read genBasic `zclVersion` from the endpoint with genBasic.
fn ping_action(dev: &DeviceRecord) -> Action {
    let endpoint = dev
        .endpoint_with_input_cluster(0x0000)
        .or_else(|| dev.first_endpoint());
    Action::Zcl(ZclAction::read("genBasic", ["zclVersion"]).endpoint(endpoint))
}

impl<C: DeviceIo> Availability<C> {
    /// Creates the service and follows the controller `events`; nothing is tracked before
    /// [`Self::start`].
    pub fn spawn(io: C, bus: Arc<Bus>, mut events: Events, tasks: Tasks) -> Arc<Self> {
        let this = Arc::new(Self {
            io,
            bus,
            state: Mutex::default(),
            ping_wakeup: Notify::new(),
            tasks,
        });
        let service = this.clone();
        this.tasks.spawn(async move {
            while let Some(event) = events.recv().await {
                service.on_event(event);
            }
        });
        this
    }

    fn lock(&self) -> MutexGuard<'_, State> {
        self.state.lock()
    }

    /// `setTimeout`
    #[expect(
        clippy::cast_possible_truncation,
        reason = "the delay is clamped to the setTimeout maximum first"
    )]
    fn spawn_after(&self, ms: f64, f: impl Future<Output = ()> + Send + 'static) -> AbortHandle {
        let ms = ms.clamp(0.0, MAX_TIMEOUT_MS) as u64;
        (self.tasks)
            .spawn(async move {
                tokio::time::sleep(Duration::from_millis(ms)).await;
                f.await;
            })
            .abort_handle()
    }

    fn on_event(self: &Arc<Self>, event: ControllerEvent) {
        match event {
            ControllerEvent::DeviceSeen { ieee } => self.on_last_seen(ieee),
            ControllerEvent::DeviceAnnounced { ieee, .. } => self.on_announce(ieee),
            ControllerEvent::DeviceRenamed { ieee, from, .. } => self.on_renamed(&from, ieee),
            ControllerEvent::DeviceLeft { ieee, .. }
            | ControllerEvent::DeviceRemoved { ieee, .. } => self.clear_timer(ieee),
            ControllerEvent::GroupRenamed { id, from, .. } => self.on_group_renamed(id, &from),
            // `onGroupMembersChanged`
            ControllerEvent::GroupsChanged if self.lock().started => {
                for g in self.io.groups() {
                    if self.group_enabled(&g) {
                        self.publish_group(&g, false);
                    }
                }
            }
            _ => {}
        }
    }

    fn device_settings(&self, dev: &DeviceRecord) -> DeviceAvailability {
        // read here, like zigbee2mqtt's `settings.get()`: a change applies to the next check
        let settings = self.io.settings();
        let global = &settings.availability;
        let device = self.io.device_settings(dev.ieee_addr);
        let opt = device.options.defined("availability");
        // isAvailabilityEnabledForEntity
        let enabled = if device.disabled == Some(true) {
            false
        } else {
            match opt {
                Some(Json::Bool(b)) => *b,
                Some(Json::Object(_)) => true,
                Some(other) => {
                    other.as_f64().is_some_and(|v| v != 0.0)
                        || other.as_str().is_some_and(|s| !s.is_empty())
                }
                None => global.enabled,
            }
        };
        let get = |k: &str| opt.and_then(|o| o.get(k)).filter(|v| !v.is_null());
        let active = is_active(dev);
        let default_timeout = if active {
            global.active.timeout
        } else {
            global.passive.timeout
        };
        DeviceAvailability {
            enabled,
            active,
            timeout_ms: get("timeout")
                .and_then(Json::as_f64)
                .unwrap_or(default_timeout)
                * MINUTE_MS,
            max_jitter_ms: get("max_jitter")
                .and_then(Json::as_f64)
                .unwrap_or(global.active.max_jitter),
            backoff: get("backoff")
                .and_then(Json::as_bool)
                .unwrap_or(global.active.backoff),
            pause_on_backoff_gt: get("pause_on_backoff_gt")
                .and_then(Json::as_f64)
                .unwrap_or(global.active.pause_on_backoff_gt),
        }
    }

    fn device(&self, ieee: Ieee) -> Option<Arc<DeviceRecord>> {
        self.io.device(ieee).filter(|d| !d.is_coordinator())
    }

    /// The availability last published for a device.
    pub fn last_published(&self, ieee: Ieee) -> Option<bool> {
        self.lock().last_published.get(&ieee).copied()
    }

    /// Publishes the initial availability of all devices and starts the timers and the ping queue.
    pub fn start(self: &Arc<Self>) {
        self.lock().started = true;
        let devices: Vec<Arc<DeviceRecord>> = self
            .io
            .devices()
            .into_iter()
            .filter(|d| !d.is_coordinator())
            .collect();
        for dev in &devices {
            if self.device_settings(dev).enabled {
                self.publish_device(dev.ieee_addr, true, true, true);
            }
        }
        for g in self.io.groups() {
            if self.group_enabled(&g) {
                self.publish_group(&g, true);
            }
        }
        let worker = self.clone();
        self.tasks
            .spawn(async move { worker.ping_queue_worker().await });
        for dev in &devices {
            let s = self.device_settings(dev);
            if s.enabled {
                self.reset_timer(dev.ieee_addr, false);
                // an active device that is unavailable on start is pinged immediately
                if s.active && !is_available(dev, &s) {
                    self.add_to_ping_queue(dev.ieee_addr);
                }
            }
        }
    }

    fn reset_timer(self: &Arc<Self>, ieee: Ieee, reset_backoff: bool) {
        let Some(dev) = self.device(ieee) else { return };
        let s = self.device_settings(&dev);
        let mut st = self.lock();
        if let Some(t) = st.timers.remove(&ieee) {
            t.abort();
        }
        st.ping_queue.retain(|i| *i != ieee);
        if s.active {
            let jitter = rand::random::<f64>() * s.max_jitter_ms;
            let mut backoff = 1.0;
            if reset_backoff {
                st.backoff_paused.remove(&ieee);
                st.ping_backoffs.remove(&ieee);
            } else if s.backoff {
                backoff = st.ping_backoffs.get(&ieee).copied().unwrap_or(1.0);
            }
            if !s.backoff || reset_backoff || !st.backoff_paused.contains(&ieee) {
                let (this, id) = (self.clone(), ieee);
                let delay = (s.timeout_ms + 1000.0 + jitter) * backoff;
                st.timers.insert(
                    ieee,
                    self.spawn_after(delay, async move { this.add_to_ping_queue(id) }),
                );
            }
        } else {
            let (this, id) = (self.clone(), ieee);
            st.timers.insert(
                ieee,
                self.spawn_after(s.timeout_ms + 1000.0, async move {
                    this.publish(id, false, true);
                }),
            );
        }
    }

    /// Stops tracking a device (left / removed).
    fn clear_timer(&self, ieee: Ieee) {
        let mut st = self.lock();
        if let Some(t) = st.timers.remove(&ieee) {
            t.abort();
        }
        st.ping_queue.retain(|i| *i != ieee);
    }

    fn add_to_ping_queue(&self, ieee: Ieee) {
        self.lock().ping_queue.push_back(ieee);
        self.ping_wakeup.notify_one();
    }

    /// `pingQueueExecuteNext`: one ping at a time, 2 s between pings.
    async fn ping_queue_worker(self: Arc<Self>) {
        loop {
            let next = self.lock().ping_queue.front().cloned();
            let Some(ieee) = next else {
                self.ping_wakeup.notified().await;
                continue;
            };
            let Some(dev) = self.device(ieee) else {
                self.lock().ping_queue.retain(|i| *i != ieee);
                continue;
            };
            let s = self.device_settings(&dev);
            let name = self.io.friendly_name(ieee);
            let available = self.last_published(ieee).unwrap_or(false) || is_available(&dev, &s);
            let attempts = if available { 2 } else { 1 };
            let mut success = false;
            for i in 1..=attempts {
                match self.io.execute(ieee, &ping_action(&dev)).await {
                    Ok(()) => {
                        success = true;
                        tracing::debug!("Successfully pinged '{name}' (attempt {i}/{attempts})");
                        break;
                    }
                    Err(e) => {
                        tracing::warn!("Failed to ping '{name}' (attempt {i}/{attempts}, {e:#})");
                        if i != attempts {
                            tokio::time::sleep(Duration::from_secs(3)).await;
                        }
                    }
                }
            }
            if !success && s.backoff {
                let mut st = self.lock();
                let current = st.ping_backoffs.get(&ieee).copied().unwrap_or(1.0);
                if s.pause_on_backoff_gt > 0.0 && current >= s.pause_on_backoff_gt {
                    st.backoff_paused.insert(ieee);
                } else {
                    // backoffs *1.5, *3, *6, *12... (default timeout: 10, 15, 30, 60, 120 minutes)
                    st.ping_backoffs
                        .insert(ieee, current * if available { 1.5 } else { 2.0 });
                }
            }
            self.publish(ieee, !success, false);
            self.reset_timer(ieee, success);
            self.lock().ping_queue.retain(|i| *i != ieee);
            tokio::time::sleep(Duration::from_secs(2)).await;
        }
    }

    /// `publishAvailability`: `<friendly_name>/availability`, only on changes unless `force`.
    fn publish(self: &Arc<Self>, ieee: Ieee, log_last_seen: bool, force: bool) {
        self.publish_device(ieee, log_last_seen, force, false);
    }

    /// `publishAvailability` of a device; the groups it is a member of follow unless
    /// `skip_groups`.
    fn publish_device(
        self: &Arc<Self>,
        ieee: Ieee,
        log_last_seen: bool,
        force: bool,
        skip_groups: bool,
    ) {
        let Some(dev) = self.device(ieee) else { return };
        let s = self.device_settings(&dev);
        let name = self.io.friendly_name(ieee);
        if log_last_seen {
            let ago = (now_ms() - dev.last_seen.unwrap_or(0)) as f64;
            if s.active {
                tracing::debug!(
                    "Active device '{name}' was last seen '{:.2}' minutes ago.",
                    ago / MINUTE_MS
                );
            } else {
                tracing::debug!(
                    "Passive device '{name}' was last seen '{:.2}' hours ago.",
                    ago / (60.0 * MINUTE_MS)
                );
            }
        }
        let available = is_available(&dev, &s);
        let previous = self.last_published(ieee);
        if !force && previous == Some(available) {
            return;
        }
        if available && previous == Some(false) {
            tracing::debug!("Device '{name}' reconnected");
            self.retrieve_state(ieee);
        }
        self.lock().last_published.insert(ieee, available);
        let payload = json!({"state": if available { "online" } else { "offline" }});
        self.bus.publish_qos(
            &format!("{name}/availability"),
            payload.to_string(),
            true,
            1,
        );
        if !skip_groups {
            for g in self.io.groups() {
                if g.members.iter().any(|m| m.device_ieee_addr == ieee) && self.group_enabled(&g) {
                    self.publish_group(&g, force);
                }
            }
        }
    }

    /// `isAvailabilityEnabledForEntity` of a group: enabled for all its member devices.
    fn group_enabled(&self, group: &GroupInfo) -> bool {
        group
            .members
            .iter()
            .filter_map(|m| self.device(m.device_ieee_addr))
            .all(|dev| self.device_settings(&dev).enabled)
    }

    /// `publishAvailability` of a group: online while a member device was last published online.
    fn publish_group(&self, group: &GroupInfo, force: bool) {
        let available = {
            let st = self.lock();
            group
                .members
                .iter()
                .any(|m| st.last_published.get(&m.device_ieee_addr) == Some(&true))
        };
        if !force && self.lock().group_published.get(&group.id) == Some(&available) {
            return;
        }
        self.lock().group_published.insert(group.id, available);
        let name = group
            .settings
            .friendly_name
            .clone()
            .unwrap_or_else(|| group.id.to_string());
        let payload = json!({"state": if available { "online" } else { "offline" }});
        self.bus.publish_qos(
            &format!("{name}/availability"),
            payload.to_string(),
            true,
            1,
        );
    }

    /// `onEntityRenamed` of a group.
    fn on_group_renamed(&self, id: u16, from: &str) {
        let Some(g) = self.io.groups().into_iter().find(|g| g.id == id) else {
            return;
        };
        if self.group_enabled(&g) {
            self.bus
                .publish_qos(&format!("{from}/availability"), String::new(), true, 1);
            self.publish_group(&g, true);
        }
    }

    /// `onLastSeenChanged`: any message from the device.
    fn on_last_seen(self: &Arc<Self>, ieee: Ieee) {
        if !self.lock().started {
            return;
        }
        let Some(dev) = self.device(ieee) else { return };
        if self.device_settings(&dev).enabled {
            self.lock().ping_queue.retain(|i| *i != ieee);
            self.reset_timer(ieee, true);
            self.publish(ieee, false, false);
        }
    }

    /// `onEntityRenamed`: clear the old topic, publish under the new name.
    fn on_renamed(self: &Arc<Self>, from: &str, ieee: Ieee) {
        let Some(dev) = self.device(ieee) else { return };
        if self.device_settings(&dev).enabled {
            self.bus
                .publish_qos(&format!("{from}/availability"), String::new(), true, 1);
            self.publish(ieee, false, true);
        }
    }

    /// `onDeviceAnnounce`
    fn on_announce(self: &Arc<Self>, ieee: Ieee) {
        if self.lock().started {
            self.retrieve_state(ieee);
        }
    }

    /// `retrieveState`: debounced (2 s) read of state / brightness / color after a reconnect.
    fn retrieve_state(self: &Arc<Self>, ieee: Ieee) {
        let Some(dev) = self.device(ieee) else { return };
        if self.io.definition_for(&dev).is_none() {
            return;
        }
        let (this, id) = (self.clone(), ieee);
        let task = self.spawn_after(2000.0, async move { this.read_state(id).await });
        if let Some(old) = self.lock().retrieve.insert(ieee, task) {
            old.abort();
        }
    }

    async fn read_state(&self, ieee: Ieee) {
        self.lock().retrieve.remove(&ieee);
        let Some(dev) = self.device(ieee) else { return };
        let Some(def) = self.io.definition_for(&dev) else {
            return;
        };
        let name = self.io.friendly_name(ieee);
        tracing::debug!("Retrieving state of '{name}' after reconnect");
        for (keys, only_when_on) in RETRIEVE_ON_RECONNECT {
            if only_when_on && self.io.state(ieee).get_str("state") != Some("ON") {
                continue;
            }
            // the first converter handling one of the keys, `convertGet` with the first key
            if !def
                .to_zigbee
                .iter()
                .any(|t| t.keys.iter().any(|k| keys.contains(&k.as_str())))
            {
                continue;
            }
            let Ok(actions) = self.io.get_actions(ieee, keys[0]) else {
                continue;
            };
            for a in &actions {
                if let Err(e) = self.io.execute(ieee, a).await {
                    tracing::error!("Failed to read state of '{name}' after reconnect ({e:#})");
                    break;
                }
            }
            tokio::time::sleep(Duration::from_millis(500)).await;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dev(device_type: DeviceType, power_source: Option<&str>) -> DeviceRecord {
        DeviceRecord {
            device_type,
            power_source: power_source.map(String::from),
            ..Default::default()
        }
    }

    #[test]
    fn active_devices_like_zigbee2mqtt() {
        assert!(is_active(&dev(DeviceType::Router, None)));
        assert!(is_active(&dev(
            DeviceType::Router,
            Some("Mains (single phase)")
        )));
        assert!(!is_active(&dev(DeviceType::Router, Some("Battery"))));
        assert!(is_active(&dev(
            DeviceType::EndDevice,
            Some("Mains (single phase)")
        )));
        assert!(!is_active(&dev(DeviceType::EndDevice, Some("Battery"))));
        assert!(!is_active(&dev(DeviceType::EndDevice, Some("Unknown"))));
        assert!(!is_active(&dev(DeviceType::EndDevice, None)));
    }
}
