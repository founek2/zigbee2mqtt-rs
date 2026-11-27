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

use std::collections::{HashMap, HashSet, VecDeque};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use serde_json::{Value as Json, json};
use tokio::sync::Notify;
use tokio::task::AbortHandle;

use crate::controller::{Controller, now_ms};
use crate::database::DeviceRecord;
use crate::devices::{Action, Meta};

/// `setTimeout` upper bound used by zigbee2mqtt.
const MAX_TIMEOUT_MS: f64 = 2_147_483_647.0;
const MINUTE_MS: f64 = 60_000.0;

/// zigbee2mqtt `RETRIEVE_ON_RECONNECT`: keys read after a reconnect, the later ones only when on.
const RETRIEVE_ON_RECONNECT: [(&[&str], bool); 3] = [(&["state"], false), (&["brightness"], true), (&["color", "color_temp"], true)];

#[derive(Default)]
struct State {
    /// per IEEE address: ping (active) / offline (passive) timer
    timers: HashMap<String, AbortHandle>,
    last_published: HashMap<String, bool>,
    ping_backoffs: HashMap<String, f64>,
    /// waiting for a message to leave the "availability sleep"
    backoff_paused: HashSet<String>,
    ping_queue: VecDeque<String>,
    /// debounced state retrieval after a reconnect
    retrieve: HashMap<String, AbortHandle>,
    started: bool,
}

#[derive(Default)]
pub struct Availability {
    state: Mutex<State>,
    ping_wakeup: Notify,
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
    (dev.device_type == "Router" && ps != Some("Battery")) || ps.is_some_and(|p| p != "Unknown" && p != "Battery")
}

fn settings(c: &Controller, dev: &DeviceRecord) -> DeviceAvailability {
    let inner = c.lock();
    let global = &inner.config.settings.availability;
    let device = inner.config.device(&dev.ieee_addr);
    let opt = device.options.get("availability").filter(|v| !v.is_null());
    // isAvailabilityEnabledForEntity
    let enabled = if device.disabled == Some(true) {
        false
    } else {
        match opt {
            Some(Json::Bool(b)) => *b,
            Some(Json::Object(_)) => true,
            Some(other) => other.as_f64().is_some_and(|v| v != 0.0) || other.as_str().is_some_and(|s| !s.is_empty()),
            None => global.enabled,
        }
    };
    let get = |k: &str| opt.and_then(|o| o.get(k)).filter(|v| !v.is_null());
    let active = is_active(dev);
    let default_timeout = if active { global.active.timeout } else { global.passive.timeout };
    DeviceAvailability {
        enabled,
        active,
        timeout_ms: get("timeout").and_then(Json::as_f64).unwrap_or(default_timeout) * MINUTE_MS,
        max_jitter_ms: get("max_jitter").and_then(Json::as_f64).unwrap_or(global.active.max_jitter),
        backoff: get("backoff").and_then(Json::as_bool).unwrap_or(global.active.backoff),
        pause_on_backoff_gt: get("pause_on_backoff_gt").and_then(Json::as_f64).unwrap_or(global.active.pause_on_backoff_gt),
    }
}

fn device(c: &Controller, ieee: &str) -> Option<DeviceRecord> {
    c.lock().db.by_ieee(ieee).filter(|d| !d.is_coordinator()).cloned()
}

/// `isAvailable`: a message within the timeout.
fn is_available(dev: &DeviceRecord, s: &DeviceAvailability) -> bool {
    ((now_ms() - dev.last_seen.unwrap_or(0)) as f64) < s.timeout_ms
}

fn spawn_after(ms: f64, f: impl std::future::Future<Output = ()> + Send + 'static) -> AbortHandle {
    let ms = ms.clamp(0.0, MAX_TIMEOUT_MS) as u64;
    tokio::spawn(async move {
        tokio::time::sleep(Duration::from_millis(ms)).await;
        f.await;
    })
    .abort_handle()
}

impl Availability {
    fn lock(&self) -> std::sync::MutexGuard<'_, State> {
        self.state.lock().expect("poisoned")
    }

    pub fn last_published(&self, ieee: &str) -> Option<bool> {
        self.lock().last_published.get(ieee).copied()
    }
}

/// Publishes the initial availability of all devices and starts the timers and the ping queue.
pub fn start(c: &Arc<Controller>) {
    c.availability.lock().started = true;
    let devices: Vec<DeviceRecord> = c.lock().db.devices.iter().filter(|d| !d.is_coordinator()).cloned().collect();
    for dev in &devices {
        if settings(c, dev).enabled {
            publish(c, &dev.ieee_addr, true, true);
        }
    }
    let worker = c.clone();
    tokio::spawn(async move { ping_queue_worker(worker).await });
    for dev in &devices {
        let s = settings(c, dev);
        if s.enabled {
            reset_timer(c, &dev.ieee_addr, false);
            // an active device that is unavailable on start is pinged immediately
            if s.active && !is_available(dev, &s) {
                add_to_ping_queue(c, &dev.ieee_addr);
            }
        }
    }
}

fn reset_timer(c: &Arc<Controller>, ieee: &str, reset_backoff: bool) {
    let Some(dev) = device(c, ieee) else { return };
    let s = settings(c, &dev);
    let mut st = c.availability.lock();
    if let Some(t) = st.timers.remove(ieee) {
        t.abort();
    }
    st.ping_queue.retain(|i| i != ieee);
    if s.active {
        let jitter = rand::random::<f64>() * s.max_jitter_ms;
        let mut backoff = 1.0;
        if reset_backoff {
            st.backoff_paused.remove(ieee);
            st.ping_backoffs.remove(ieee);
        } else if s.backoff {
            backoff = st.ping_backoffs.get(ieee).copied().unwrap_or(1.0);
        }
        if !s.backoff || reset_backoff || !st.backoff_paused.contains(ieee) {
            let (this, id) = (c.clone(), ieee.to_string());
            let delay = (s.timeout_ms + 1000.0 + jitter) * backoff;
            st.timers.insert(ieee.to_string(), spawn_after(delay, async move { add_to_ping_queue(&this, &id) }));
        }
    } else {
        let (this, id) = (c.clone(), ieee.to_string());
        st.timers.insert(ieee.to_string(), spawn_after(s.timeout_ms + 1000.0, async move { publish(&this, &id, false, true) }));
    }
}

/// Stops tracking a device (left / removed).
pub fn clear_timer(c: &Controller, ieee: &str) {
    let mut st = c.availability.lock();
    if let Some(t) = st.timers.remove(ieee) {
        t.abort();
    }
    st.ping_queue.retain(|i| i != ieee);
}

fn add_to_ping_queue(c: &Arc<Controller>, ieee: &str) {
    c.availability.lock().ping_queue.push_back(ieee.to_string());
    c.availability.ping_wakeup.notify_one();
}

/// `zh.Device.ping()`: read genBasic `zclVersion` from the endpoint with genBasic.
fn ping_action(dev: &DeviceRecord) -> Action {
    let endpoint = dev.endpoint_with_input_cluster(0x0000).or_else(|| dev.ep_list.first().copied());
    Action::Read { endpoint, cluster: "genBasic".into(), attributes: vec!["zclVersion".into()], manufacturer_code: None }
}

/// `pingQueueExecuteNext`: one ping at a time, 2 s between pings.
async fn ping_queue_worker(c: Arc<Controller>) {
    loop {
        let next = c.availability.lock().ping_queue.front().cloned();
        let Some(ieee) = next else {
            c.availability.ping_wakeup.notified().await;
            continue;
        };
        let Some(dev) = device(&c, &ieee) else {
            c.availability.lock().ping_queue.retain(|i| *i != ieee);
            continue;
        };
        let s = settings(&c, &dev);
        let name = c.lock().config.friendly_name(&ieee);
        let available = c.availability.last_published(&ieee).unwrap_or(false) || is_available(&dev, &s);
        let attempts = if available { 2 } else { 1 };
        let mut success = false;
        for i in 1..=attempts {
            match c.execute(&ieee, &ping_action(&dev)).await {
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
            let mut st = c.availability.lock();
            let current = st.ping_backoffs.get(&ieee).copied().unwrap_or(1.0);
            if s.pause_on_backoff_gt > 0.0 && current >= s.pause_on_backoff_gt {
                st.backoff_paused.insert(ieee.clone());
            } else {
                // backoffs *1.5, *3, *6, *12... (default timeout: 10, 15, 30, 60, 120 minutes)
                st.ping_backoffs.insert(ieee.clone(), current * if available { 1.5 } else { 2.0 });
            }
        }
        publish(&c, &ieee, !success, false);
        reset_timer(&c, &ieee, success);
        c.availability.lock().ping_queue.retain(|i| *i != ieee);
        tokio::time::sleep(Duration::from_secs(2)).await;
    }
}

/// `publishAvailability`: `<friendly_name>/availability`, only on changes unless `force`.
fn publish(c: &Arc<Controller>, ieee: &str, log_last_seen: bool, force: bool) {
    let Some(dev) = device(c, ieee) else { return };
    let s = settings(c, &dev);
    let name = c.lock().config.friendly_name(ieee);
    if log_last_seen {
        let ago = (now_ms() - dev.last_seen.unwrap_or(0)) as f64;
        if s.active {
            tracing::debug!("Active device '{name}' was last seen '{:.2}' minutes ago.", ago / MINUTE_MS);
        } else {
            tracing::debug!("Passive device '{name}' was last seen '{:.2}' hours ago.", ago / (60.0 * MINUTE_MS));
        }
    }
    let available = is_available(&dev, &s);
    let previous = c.availability.last_published(ieee);
    if !force && previous == Some(available) {
        return;
    }
    if available && previous == Some(false) {
        tracing::debug!("Device '{name}' reconnected");
        retrieve_state(c, ieee);
    }
    c.availability.lock().last_published.insert(ieee.to_string(), available);
    let payload = json!({"state": if available { "online" } else { "offline" }});
    c.bus.publish_qos(&format!("{name}/availability"), payload.to_string(), true, 1);
}

/// `onLastSeenChanged`: any message from the device.
pub fn on_last_seen(c: &Arc<Controller>, ieee: &str) {
    if !c.availability.lock().started {
        return;
    }
    let Some(dev) = device(c, ieee) else { return };
    if settings(c, &dev).enabled {
        c.availability.lock().ping_queue.retain(|i| i != ieee);
        reset_timer(c, ieee, true);
        publish(c, ieee, false, false);
    }
}

/// `onEntityRenamed`: clear the old topic, publish under the new name.
pub fn on_renamed(c: &Arc<Controller>, from: &str, ieee: &str) {
    let Some(dev) = device(c, ieee) else { return };
    if settings(c, &dev).enabled {
        c.bus.publish_qos(&format!("{from}/availability"), String::new(), true, 1);
        publish(c, ieee, false, true);
    }
}

/// `onDeviceAnnounce`
pub fn on_announce(c: &Arc<Controller>, ieee: &str) {
    if c.availability.lock().started {
        retrieve_state(c, ieee);
    }
}

/// `retrieveState`: debounced (2 s) read of state / brightness / color after a reconnect.
fn retrieve_state(c: &Arc<Controller>, ieee: &str) {
    let Some(dev) = device(c, ieee) else { return };
    if c.definition_for(&dev).is_none() {
        return;
    }
    let (this, id) = (c.clone(), ieee.to_string());
    let task = spawn_after(2000.0, async move { read_state(&this, &id).await });
    if let Some(old) = c.availability.lock().retrieve.insert(ieee.to_string(), task) {
        old.abort();
    }
}

async fn read_state(c: &Arc<Controller>, ieee: &str) {
    c.availability.lock().retrieve.remove(ieee);
    let Some(dev) = device(c, ieee) else { return };
    let Some(def) = c.definition_for(&dev) else { return };
    let name = c.lock().config.friendly_name(ieee);
    tracing::debug!("Retrieving state of '{name}' after reconnect");
    for (keys, only_when_on) in RETRIEVE_ON_RECONNECT {
        let (options, state) = {
            let inner = c.lock();
            (inner.config.device(ieee).options, inner.state.get(ieee).cloned().unwrap_or_default())
        };
        if only_when_on && state.get("state").and_then(Json::as_str) != Some("ON") {
            continue;
        }
        // the first converter handling one of the keys, `convertGet` with the first key
        if !def.to_zigbee.iter().any(|t| t.keys.iter().any(|k| keys.contains(&k.as_str()))) {
            continue;
        }
        let meta = Meta { model: &def.model, device: &dev, options: &options, state: &state, message: &state };
        let actions = match c.registry.convert_get(&def, keys[0], &meta) {
            Ok(a) => a,
            Err(_) => continue,
        };
        for a in &actions {
            if let Err(e) = c.execute(ieee, a).await {
                tracing::error!("Failed to read state of '{name}' after reconnect ({e:#})");
                break;
            }
        }
        tokio::time::sleep(Duration::from_millis(500)).await;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dev(device_type: &str, power_source: Option<&str>) -> DeviceRecord {
        DeviceRecord { device_type: device_type.into(), power_source: power_source.map(String::from), ..Default::default() }
    }

    #[test]
    fn active_devices_like_zigbee2mqtt() {
        assert!(is_active(&dev("Router", None)));
        assert!(is_active(&dev("Router", Some("Mains (single phase)"))));
        assert!(!is_active(&dev("Router", Some("Battery"))));
        assert!(is_active(&dev("EndDevice", Some("Mains (single phase)"))));
        assert!(!is_active(&dev("EndDevice", Some("Battery"))));
        assert!(!is_active(&dev("EndDevice", Some("Unknown"))));
        assert!(!is_active(&dev("EndDevice", None)));
    }
}
