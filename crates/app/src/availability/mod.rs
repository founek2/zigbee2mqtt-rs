//! Port of zigbee2mqtt's availability extension (`lib/extension/availability.ts`).
//!
//! * Active devices (routers / mains powered) are pinged (read of genBasic `zclVersion`) when
//!   they did not send anything for `availability.active.timeout` minutes (+ jitter, with
//!   backoff after failed pings); a failed ping marks them offline.
//! * Passive devices (battery) are offline after `availability.passive.timeout` minutes without
//!   a message.
//! * Every message resets the timer; a change is emitted as [`AppEvent::Availability`], which
//!   the bridge publishes as `<friendly_name>/availability`.
//! * After a device reconnects (announce, or offline -> online) its state is read again.
//! * A group is online while one of its member devices is (`<group>/availability`), when
//!   availability is enabled for all its members.
//!
//! The extension is one task owning its state: its timers send `Timeout`s back to it, and a
//! ping in flight is a branch of its loop.

mod ping;
mod settings;
#[cfg(test)]
mod tests;

use std::collections::{HashMap, HashSet, VecDeque};
use std::pin::Pin;
use std::sync::Arc;
use std::time::Duration;

use tokio::sync::mpsc;
use tokio::task::AbortHandle;
use tokio::time::Instant;

use self::ping::Pinged;
use self::settings::{DeviceAvailability, MINUTE_MS, is_available};
use super::{AppEvent, Event, Events, Extension, ExtensionCx, GroupInfo};
use model::database::DeviceRecord;
use model::util::now_ms;
use protocol::types::{EntityId, Ieee};
use zigbee::{Changed, CoreEvent};

/// zigbee2mqtt's availability extension.
pub struct Availability;

impl Extension for Availability {
    const NAME: &'static str = "availability";

    async fn run(self, cx: ExtensionCx, mut events: Events) {
        // zigbee2mqtt tracks nothing before the extension starts
        loop {
            tokio::select! {
                () = cx.started() => break,
                event = events.recv() => if event.is_none() { return },
            }
        }
        let (tracker, timeouts) = Tracker::new(cx);
        tracker.run(events, timeouts).await;
    }
}

/// A device's timer fired; `timer` tells a replaced timer that had fired already.
struct Timeout {
    ieee: Ieee,
    timer: u64,
    kind: TimeoutKind,
}

enum TimeoutKind {
    /// An active device: ping it
    Ping,
    /// A passive device: it is offline
    Offline,
}

/// What `publishAvailability` does besides publishing a change.
#[derive(Default)]
struct Publish {
    log_last_seen: bool,
    force: bool,
    skip_groups: bool,
    /// The entity was renamed: its old topic is cleared
    renamed_from: Option<String>,
}

type PingInFlight = Pin<Box<dyn Future<Output = Pinged> + Send>>;

struct Tracker {
    cx: ExtensionCx,
    timeouts: mpsc::Sender<Timeout>,
    /// per device: its ping (active) / offline (passive) timer, numbered
    timers: HashMap<Ieee, (u64, AbortHandle)>,
    next_timer: u64,
    last_published: HashMap<Ieee, bool>,
    /// per group ID
    group_published: HashMap<u16, bool>,
    ping_backoffs: HashMap<Ieee, f64>,
    /// waiting for a message to leave the "availability sleep"
    backoff_paused: HashSet<Ieee>,
    /// the device being pinged stays first until its ping is done
    ping_queue: VecDeque<Ieee>,
    /// debounced state retrieval after a reconnect
    retrieve: HashMap<Ieee, AbortHandle>,
}

impl Tracker {
    fn new(cx: ExtensionCx) -> (Self, mpsc::Receiver<Timeout>) {
        let (timeouts, rx) = mpsc::channel(64);
        let tracker = Self {
            cx,
            timeouts,
            timers: HashMap::new(),
            next_timer: 0,
            last_published: HashMap::new(),
            group_published: HashMap::new(),
            ping_backoffs: HashMap::new(),
            backoff_paused: HashSet::new(),
            ping_queue: VecDeque::new(),
            retrieve: HashMap::new(),
        };
        (tracker, rx)
    }

    async fn run(mut self, mut events: Events, mut timeouts: mpsc::Receiver<Timeout>) {
        self.start();
        let mut ping: Option<PingInFlight> = None;
        let mut next_ping = Instant::now();
        loop {
            tokio::select! {
                event = events.recv() => match event {
                    Some(event) => self.on_event(event),
                    None => return,
                },
                Some(timeout) = timeouts.recv() => self.on_timeout(timeout),
                pinged = async { ping.as_mut().expect("a ping in flight").await }, if ping.is_some() => {
                    ping = None;
                    self.on_pinged(pinged);
                    // `pingQueueExecuteNext`: 2 s between pings
                    next_ping = Instant::now() + self.cx.pause(Duration::from_secs(2));
                }
                () = tokio::time::sleep_until(next_ping), if ping.is_none() && !self.ping_queue.is_empty() => {
                    ping = self.next_ping();
                }
            }
        }
    }

    /// Publishes the availability of all devices and groups and starts the timers.
    fn start(&mut self) {
        let devices: Vec<Arc<DeviceRecord>> = (self.cx.devices().into_iter())
            .filter(|d| !d.is_coordinator())
            .collect();
        for dev in &devices {
            if self.settings(dev).enabled {
                let publish = Publish {
                    log_last_seen: true,
                    force: true,
                    skip_groups: true,
                    renamed_from: None,
                };
                self.publish_device(dev.ieee_addr, publish);
            }
        }
        for g in self.cx.groups() {
            if self.group_enabled(&g) {
                self.publish_group(&g, true, None);
            }
        }
        for dev in &devices {
            let s = self.settings(dev);
            if s.enabled {
                self.reset_timer(dev.ieee_addr, false);
                // an active device that is unavailable on start is pinged immediately
                if s.active && !is_available(dev, &s) {
                    self.ping_queue.push_back(dev.ieee_addr);
                }
            }
        }
    }

    fn on_event(&mut self, event: Event) {
        match event {
            Event::Core(CoreEvent::DeviceSeen { ieee }) => self.on_last_seen(ieee),
            // `onDeviceAnnounce`
            Event::Core(CoreEvent::DeviceAnnounced { ieee, .. }) => self.retrieve_state(ieee),
            Event::App(AppEvent::DeviceRenamed { ieee, from, .. }) => self.on_renamed(from, ieee),
            Event::Core(CoreEvent::DeviceLeft { ieee, .. }) => self.clear_device(ieee),
            Event::App(AppEvent::DeviceRemoved { ieee, .. }) => self.forget(ieee),
            Event::App(AppEvent::GroupRenamed { id, from, .. }) => self.on_group_renamed(id, from),
            // `onGroupMembersChanged`
            Event::Changed(Changed::Groups) => {
                for g in self.cx.groups() {
                    if self.group_enabled(&g) {
                        self.publish_group(&g, false, None);
                    }
                }
            }
            _ => {}
        }
    }

    fn settings(&self, dev: &DeviceRecord) -> DeviceAvailability {
        DeviceAvailability::of(&self.cx, dev)
    }

    fn device(&self, ieee: Ieee) -> Option<Arc<DeviceRecord>> {
        self.cx.device(ieee).filter(|d| !d.is_coordinator())
    }

    // --- timers and pings ------------------------------------------------------------------

    /// zigbee2mqtt `setTimeout` for a device, replacing its timer.
    fn set_timer(&mut self, ieee: Ieee, ms: f64, kind: TimeoutKind) {
        self.next_timer += 1;
        let timer = self.next_timer;
        let timeouts = self.timeouts.clone();
        let handle = self.cx.after(ms, async move {
            let _ = timeouts.send(Timeout { ieee, timer, kind }).await;
        });
        if let Some((_, old)) = self.timers.insert(ieee, (timer, handle)) {
            old.abort();
        }
    }

    fn on_timeout(&mut self, Timeout { ieee, timer, kind }: Timeout) {
        if self.timers.get(&ieee).map(|(n, _)| *n) != Some(timer) {
            return;
        }
        match kind {
            TimeoutKind::Ping => self.ping_queue.push_back(ieee),
            TimeoutKind::Offline => {
                // `publishAvailability.bind(this, device, true)`: not forced
                let publish = Publish {
                    log_last_seen: true,
                    ..Publish::default()
                };
                self.publish_device(ieee, publish);
            }
        }
    }

    fn reset_timer(&mut self, ieee: Ieee, reset_backoff: bool) {
        let Some(dev) = self.device(ieee) else { return };
        let s = self.settings(&dev);
        if let Some((_, t)) = self.timers.remove(&ieee) {
            t.abort();
        }
        self.ping_queue.retain(|i| *i != ieee);
        // zigbee2mqtt's extra second
        let grace = self.cx.pause(Duration::from_secs(1)).as_secs_f64() * 1000.0;
        if s.active {
            let jitter = rand::random::<f64>() * s.max_jitter_ms;
            let mut backoff = 1.0;
            if reset_backoff {
                self.backoff_paused.remove(&ieee);
                self.ping_backoffs.remove(&ieee);
            } else if s.backoff {
                backoff = self.ping_backoffs.get(&ieee).copied().unwrap_or(1.0);
            }
            if !s.backoff || reset_backoff || !self.backoff_paused.contains(&ieee) {
                let delay = (s.timeout_ms + grace + jitter) * backoff;
                self.set_timer(ieee, delay, TimeoutKind::Ping);
            }
        } else {
            self.set_timer(ieee, s.timeout_ms + grace, TimeoutKind::Offline);
        }
    }

    /// `clearDevice`: stops tracking a device (left / removed), its pending state read
    /// after a reconnect included (zigbee2mqtt 2.14.4).
    fn clear_device(&mut self, ieee: Ieee) {
        if let Some((_, t)) = self.timers.remove(&ieee) {
            t.abort();
        }
        self.ping_queue.retain(|i| *i != ieee);
        if let Some(retrieve) = self.retrieve.remove(&ieee) {
            retrieve.abort();
        }
    }

    /// A removed device: nothing kept about it. zigbee2mqtt keeps its `availabilityCache`
    /// entry, so a device removed while online and paired again (under a new name) is never
    /// published as online again, and the frontend shows it offline; here it is published on
    /// its first message.
    fn forget(&mut self, ieee: Ieee) {
        self.clear_device(ieee);
        self.last_published.remove(&ieee);
        self.ping_backoffs.remove(&ieee);
        self.backoff_paused.remove(&ieee);
    }

    /// The ping of the first device of the queue (`pingQueueExecuteNext`).
    fn next_ping(&mut self) -> Option<PingInFlight> {
        let ieee = *self.ping_queue.front()?;
        let Some(dev) = self.device(ieee) else {
            self.ping_queue.retain(|i| *i != ieee);
            return None;
        };
        let s = self.settings(&dev);
        let available =
            self.last_published.get(&ieee).copied().unwrap_or(false) || is_available(&dev, &s);
        Some(Box::pin(ping::ping(self.cx.clone(), dev, available)))
    }

    fn on_pinged(&mut self, pinged: Pinged) {
        let Pinged {
            ieee,
            success,
            available,
        } = pinged;
        let Some(dev) = self.device(ieee) else {
            self.ping_queue.retain(|i| *i != ieee);
            return;
        };
        let s = self.settings(&dev);
        if !success && s.backoff {
            let current = self.ping_backoffs.get(&ieee).copied().unwrap_or(1.0);
            if s.pause_on_backoff_gt > 0.0 && current >= s.pause_on_backoff_gt {
                self.backoff_paused.insert(ieee);
            } else {
                // backoffs *1.5, *3, *6, *12... (default timeout: 10, 15, 30, 60, 120 minutes)
                let factor = if available { 1.5 } else { 2.0 };
                self.ping_backoffs.insert(ieee, current * factor);
            }
        }
        let publish = Publish {
            log_last_seen: !success,
            ..Publish::default()
        };
        self.publish_device(ieee, publish);
        self.reset_timer(ieee, success);
        self.ping_queue.retain(|i| *i != ieee);
    }

    /// `retrieveState`: a debounced (2 s) read of state / brightness / color.
    fn retrieve_state(&mut self, ieee: Ieee) {
        let Some(dev) = self.device(ieee) else { return };
        if self.cx.definition_for(&dev).is_none() {
            return;
        }
        let task = (self.cx).after(2000.0, ping::read_state(self.cx.clone(), ieee));
        if let Some(old) = self.retrieve.insert(ieee, task) {
            old.abort();
        }
    }

    // --- publishing ------------------------------------------------------------------------

    /// `publishAvailability` of a device: on a change unless forced; the groups it is a
    /// member of follow unless skipped.
    fn publish_device(&mut self, ieee: Ieee, publish: Publish) {
        let Some(dev) = self.device(ieee) else { return };
        let s = self.settings(&dev);
        let name = self.cx.friendly_name(ieee);
        if publish.log_last_seen {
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
        let previous = self.last_published.get(&ieee).copied();
        if !publish.force && previous == Some(available) {
            return;
        }
        if available && previous == Some(false) {
            tracing::debug!("Device '{name}' reconnected");
            self.retrieve_state(ieee);
        }
        self.last_published.insert(ieee, available);
        self.cx.emit(AppEvent::Availability {
            entity: EntityId::Device(ieee),
            online: available,
            renamed_from: publish.renamed_from,
        });
        if !publish.skip_groups {
            for g in self.cx.groups() {
                if g.members.iter().any(|m| m.device_ieee_addr == ieee) && self.group_enabled(&g) {
                    self.publish_group(&g, publish.force, None);
                }
            }
        }
    }

    /// `isAvailabilityEnabledForEntity` of a group: enabled for all its member devices.
    fn group_enabled(&self, group: &GroupInfo) -> bool {
        (group.members.iter())
            .filter_map(|m| self.device(m.device_ieee_addr))
            .all(|dev| self.settings(&dev).enabled)
    }

    /// `publishAvailability` of a group: online while a member device was last published online.
    fn publish_group(&mut self, group: &GroupInfo, force: bool, renamed_from: Option<String>) {
        let available = (group.members.iter())
            .any(|m| self.last_published.get(&m.device_ieee_addr) == Some(&true));
        if !force && self.group_published.get(&group.id) == Some(&available) {
            return;
        }
        self.group_published.insert(group.id, available);
        self.cx.emit(AppEvent::Availability {
            entity: EntityId::Group(group.id),
            online: available,
            renamed_from,
        });
    }

    /// `onEntityRenamed` of a group: published under the new name, the old topic cleared.
    fn on_group_renamed(&mut self, id: u16, from: String) {
        let Some(g) = self.cx.groups().into_iter().find(|g| g.id == id) else {
            return;
        };
        if self.group_enabled(&g) {
            self.publish_group(&g, true, Some(from));
        }
    }

    /// `onLastSeenChanged`: any message from the device.
    fn on_last_seen(&mut self, ieee: Ieee) {
        let Some(dev) = self.device(ieee) else { return };
        if self.settings(&dev).enabled {
            self.ping_queue.retain(|i| *i != ieee);
            self.reset_timer(ieee, true);
            self.publish_device(ieee, Publish::default());
        }
    }

    /// `onEntityRenamed`: published under the new name, the old topic cleared.
    fn on_renamed(&mut self, from: String, ieee: Ieee) {
        let Some(dev) = self.device(ieee) else { return };
        if self.settings(&dev).enabled {
            let publish = Publish {
                force: true,
                renamed_from: Some(from),
                ..Publish::default()
            };
            self.publish_device(ieee, publish);
        }
    }
}
