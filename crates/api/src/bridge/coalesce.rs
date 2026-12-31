//! Coalescing of the bridge snapshots: `bridge/devices`, `bridge/groups`, `bridge/definitions`
//! and `bridge/info`.
//!
//! Each of them is a full, retained snapshot. zigbee2mqtt republishes it on every change. Here a
//! change marks the topic stale and starts a window of [`WINDOW`]; when the window ends, one
//! snapshot of each stale topic is published, built from the state at that moment. The window is
//! fixed: later changes don't extend it, so a steady stream of changes still publishes every
//! [`WINDOW`].
//!
//! zigbee2mqtt's order is kept. Stale snapshots are published before a `bridge/event`
//! ([`Bridge::publish_event`]), before a `bridge/response` ([`Bridge::publish_response`]), and at
//! shutdown before `bridge/state` goes offline ([`Bridge::flush`]).
//!
//! One publisher task follows the controller's events, the end of the window and the outgoing
//! responses. A request handler emits its events before it returns, so they are queued when its
//! response reaches the task; the task handles them first.

use std::ops::BitOr;
use std::sync::Arc;
use std::time::Duration;

use tokio::sync::{mpsc, oneshot};
use tokio::time::Instant;

use super::Bridge;
use app::Events;
use model::util::until;

/// How long changes are collected before the snapshots are published.
const WINDOW: Duration = Duration::from_millis(100);

/// Responses waiting for the publisher task.
const OUTGOING_CAPACITY: usize = 64;

/// A set of snapshot topics.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Snapshots(u8);

impl Snapshots {
    pub(super) const DEVICES: Self = Self(1);
    pub(super) const GROUPS: Self = Self(1 << 1);
    pub(super) const DEFINITIONS: Self = Self(1 << 2);
    pub(super) const INFO: Self = Self(1 << 3);
    pub(super) const ALL: Self = Self(0b1111);

    fn contains(self, other: Self) -> bool {
        self.0 & other.0 == other.0
    }

    fn is_empty(self) -> bool {
        self.0 == 0
    }
}

impl BitOr for Snapshots {
    type Output = Self;

    fn bitor(self, other: Self) -> Self {
        Self(self.0 | other.0)
    }
}

/// The stale snapshots and the end of the current window.
#[derive(Default)]
pub(super) struct Pending {
    stale: Snapshots,
    window_end: Option<Instant>,
}

impl Pending {
    /// The first change starts the window; a later one doesn't extend it.
    fn mark(&mut self, topics: Snapshots, now: Instant) {
        if topics.is_empty() {
            return;
        }
        self.stale = self.stale | topics;
        self.window_end.get_or_insert(now + WINDOW);
    }

    /// The stale snapshots; ends the window.
    fn take(&mut self) -> Snapshots {
        self.window_end = None;
        std::mem::take(&mut self.stale)
    }
}

/// What the publisher task publishes after the stale snapshots.
pub(super) enum Outgoing {
    /// A `bridge/response/*`.
    Response { topic: String, payload: String },
    /// Nothing more: answered once the snapshots are out.
    Flushed(oneshot::Sender<()>),
}

impl Bridge {
    /// Marks `topics` stale; they are published when the window ends.
    pub(super) fn mark(&self, topics: Snapshots) {
        self.pending.lock().mark(topics, Instant::now());
    }

    /// Publishes the stale snapshots now, in zigbee2mqtt's startup order.
    pub(super) fn publish_stale(&self) {
        let stale = self.pending.lock().take();
        if stale.contains(Snapshots::INFO) {
            self.publish_info();
        }
        if stale.contains(Snapshots::DEVICES) {
            self.publish_devices();
        }
        if stale.contains(Snapshots::GROUPS) {
            self.publish_groups();
        }
        if stale.contains(Snapshots::DEFINITIONS) {
            self.publish_definitions();
        }
    }

    /// A `bridge/event` that zigbee2mqtt precedes with fresh snapshots (`publishDevices()`
    /// before `device_joined`, ...): `stale` and every other stale snapshot go out first.
    pub(super) fn publish_event(&self, stale: Snapshots, event: &super::BridgeEvent<'_>) {
        self.mark(stale);
        self.publish_stale();
        self.bus.event(event);
    }

    /// Publishes a `bridge/response/*` after the snapshots that the request changed, like
    /// zigbee2mqtt, whose handlers publish them before they return.
    pub(crate) async fn publish_response(&self, topic: String, payload: String) {
        self.send_outgoing(Outgoing::Response { topic, payload })
            .await;
    }

    /// Publishes the stale snapshots, those of the controller events still queued included
    /// (at shutdown, before `bridge/state` goes offline).
    pub async fn flush(&self) {
        let (done, flushed) = oneshot::channel();
        self.send_outgoing(Outgoing::Flushed(done)).await;
        // the task stopped with the request still queued
        if flushed.await.is_err() {
            self.publish_stale();
        }
    }

    /// Hands `out` to the publisher task, or handles it here when there is none (not started,
    /// or stopped).
    async fn send_outgoing(&self, out: Outgoing) {
        let out = match self.outgoing.get() {
            Some(tx) => match tx.send(out).await {
                Ok(()) => return,
                Err(mpsc::error::SendError(out)) => out,
            },
            None => out,
        };
        self.publish_outgoing(out);
    }

    fn publish_outgoing(&self, out: Outgoing) {
        self.publish_stale();
        match out {
            Outgoing::Response { topic, payload } => self.bus.publish(&topic, payload, false),
            // the caller may have stopped waiting
            Outgoing::Flushed(done) => {
                let _ = done.send(());
            }
        }
    }

    /// Starts the publisher task on the controller's `events`.
    pub(super) fn spawn_publisher(self: &Arc<Self>, events: Events) {
        let (tx, rx) = mpsc::channel(OUTGOING_CAPACITY);
        if self.outgoing.set(tx).is_err() {
            tracing::warn!("The bridge publisher is already running");
            return;
        }
        self.tasks.spawn(self.clone().publisher(events, rx));
    }

    async fn publisher(
        self: Arc<Self>,
        mut events: Events,
        mut outgoing: mpsc::Receiver<Outgoing>,
    ) {
        loop {
            // events wait in their queue (which keeps an entity's latest state) while MQTT
            // catches up, instead of overwriting what it hasn't sent
            self.bus.room().await;
            let window_end = self.pending.lock().window_end;
            tokio::select! {
                // first, so a steady stream of events can't hold the snapshots back
                biased;
                () = until(window_end) => self.publish_stale(),
                Some(out) = outgoing.recv() => {
                    while let Ok(event) = events.try_recv() {
                        self.on_event(event);
                    }
                    self.publish_outgoing(out);
                }
                event = events.recv() => match event {
                    Some(event) => self.on_event(event),
                    None => break,
                },
            }
        }
        self.publish_stale();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bus::{Bus, Published};
    use app::{Event, EventHub};
    use tokio::sync::broadcast;
    use zigbee::{Changed, CoreEvent, InterviewStatus};

    struct Harness {
        bridge: Arc<Bridge>,
        events: EventHub,
        rx: broadcast::Receiver<Arc<Published>>,
        dir: std::path::PathBuf,
        _bus: Arc<Bus>,
    }

    impl Harness {
        /// A publisher on its own event channel (nothing is published at start).
        fn new(name: &str) -> Self {
            let (bridge, bus, dir) =
                super::super::test_support::test_bridge(name, "homeassistant:\n  enabled: false\n");
            let rx = bus.subscribe();
            let events = EventHub::default();
            bridge.spawn_publisher(events.subscribe("bridge"));
            Self {
                bridge,
                events,
                rx,
                dir,
                _bus: bus,
            }
        }

        fn emit(&self, event: impl Into<Event>) {
            self.events.emit(event);
        }

        /// The topics published since the last call, in order (only bridge topics).
        fn published(&mut self) -> Vec<String> {
            std::iter::from_fn(|| self.rx.try_recv().ok())
                .map(|p| p.topic.clone())
                .filter(|t| t.starts_with("bridge/"))
                .collect()
        }

        fn count(topics: &[String], topic: &str) -> usize {
            topics.iter().filter(|t| *t == topic).count()
        }
    }

    impl Drop for Harness {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.dir);
        }
    }

    async fn sleep_ms(ms: u64) {
        tokio::time::sleep(Duration::from_millis(ms)).await;
    }

    #[test]
    fn window_is_fixed_and_ends_on_take() {
        let t0 = Instant::now();
        let mut p = Pending::default();
        p.mark(Snapshots::default(), t0);
        assert_eq!(p.window_end, None, "no change, no window");
        p.mark(Snapshots::DEVICES, t0);
        p.mark(Snapshots::GROUPS, t0 + Duration::from_millis(60));
        assert_eq!(p.window_end, Some(t0 + WINDOW), "not extended");
        assert_eq!(p.take(), Snapshots::DEVICES | Snapshots::GROUPS);
        assert_eq!((p.take(), p.window_end), (Snapshots::default(), None));
    }

    /// Several changes within the window give one snapshot each; zigbee2mqtt's
    /// `onDevicesChanged` publishes devices, info and definitions.
    #[tokio::test(start_paused = true)]
    async fn changes_within_the_window_give_one_snapshot() {
        let mut h = Harness::new("coalesce-window");
        for _ in 0..3 {
            h.emit(Event::Changed(Changed::Devices));
        }
        sleep_ms(50).await;
        assert!(
            h.published().is_empty(),
            "published before the window ended"
        );
        sleep_ms(60).await;
        assert_eq!(
            h.published(),
            ["bridge/info", "bridge/devices", "bridge/definitions"]
        );
        sleep_ms(200).await;
        assert!(h.published().is_empty(), "published twice");
    }

    #[tokio::test(start_paused = true)]
    async fn a_steady_stream_publishes_every_window() {
        let mut h = Harness::new("coalesce-stream");
        for _ in 0..13 {
            h.emit(Event::Changed(Changed::Groups));
            sleep_ms(20).await;
        }
        let published = h.published();
        assert!(
            (2..=3).contains(&Harness::count(&published, "bridge/groups")),
            "{published:?}"
        );
    }

    /// zigbee2mqtt bridge `onDeviceJoined`, `onDeviceInterview`: `publishDevices()`, then the
    /// event, without waiting for the window.
    #[tokio::test(start_paused = true)]
    async fn events_follow_fresh_snapshots() {
        let mut h = Harness::new("coalesce-events");
        h.emit(Event::Changed(Changed::Groups));
        h.emit(Event::Core(CoreEvent::DeviceJoined {
            ieee: protocol::types::Ieee(1),
        }));
        h.emit(Event::Core(CoreEvent::Interview {
            ieee: protocol::types::Ieee(1),
            status: InterviewStatus::Started,
        }));
        sleep_ms(1).await;
        assert_eq!(
            h.published(),
            [
                "bridge/devices",
                "bridge/groups",
                "bridge/event",
                "bridge/devices",
                "bridge/event"
            ]
        );
        sleep_ms(200).await;
        assert!(h.published().is_empty());
    }

    #[tokio::test(start_paused = true)]
    async fn device_leave_republishes_groups_devices_and_definitions() {
        let mut h = Harness::new("coalesce-leave");
        h.emit(Event::Core(CoreEvent::DeviceLeft {
            ieee: protocol::types::Ieee(1),
            friendly_name: "plug".into(),
        }));
        sleep_ms(1).await;
        assert_eq!(
            h.published(),
            [
                "bridge/devices",
                "bridge/groups",
                "bridge/definitions",
                "bridge/event"
            ]
        );
    }

    /// The events a request handler emitted before it returned are published before its
    /// response, without waiting for the window.
    #[tokio::test(start_paused = true)]
    async fn responses_follow_the_snapshots_they_changed() {
        let mut h = Harness::new("coalesce-response");
        h.emit(Event::Changed(Changed::Devices));
        h.bridge
            .publish_response("bridge/response/device/options".into(), "{}".into())
            .await;
        sleep_ms(1).await;
        assert_eq!(
            h.published(),
            [
                "bridge/info",
                "bridge/devices",
                "bridge/definitions",
                "bridge/response/device/options"
            ]
        );
    }

    #[tokio::test(start_paused = true)]
    async fn flush_publishes_queued_changes() {
        let mut h = Harness::new("coalesce-flush");
        h.emit(Event::Changed(Changed::Info));
        h.bridge.flush().await;
        assert_eq!(h.published(), ["bridge/info"]);
        sleep_ms(200).await;
        assert!(h.published().is_empty());
    }

    /// The options of the groups are in `bridge/info` too (zigbee2mqtt `changeEntityOptions`
    /// publishes it), the members are not.
    #[tokio::test(start_paused = true)]
    async fn group_options_publish_info() {
        let (bridge, bus, dir) = super::super::test_support::test_bridge(
            "coalesce-group-options",
            "homeassistant:\n  enabled: false\ngroups:\n  '1':\n    friendly_name: living\n    retain: true\n",
        );
        bridge.spawn_publisher(bridge.app.subscribe("bridge"));
        let mut rx = bus.subscribe();
        let options = serde_json::json!({"retain": false});
        (bridge.app)
            .set_group_options(1, options.as_object().unwrap())
            .unwrap();
        sleep_ms(200).await;
        let info = std::iter::from_fn(|| rx.try_recv().ok())
            .find(|p| p.topic == "bridge/info")
            .expect("bridge/info is published");
        let info: serde_json::Value = serde_json::from_str(&info.payload).unwrap();
        assert_eq!(info["config"]["groups"]["1"]["retain"], false);
        let _ = std::fs::remove_dir_all(dir);
    }

    /// Before the publisher runs (and after it stopped), responses and flushes are handled
    /// by the caller.
    #[tokio::test(start_paused = true)]
    async fn without_a_publisher_the_caller_publishes() {
        let (bridge, bus, dir) = super::super::test_support::test_bridge(
            "coalesce-direct",
            "homeassistant:\n  enabled: false\n",
        );
        let mut rx = bus.subscribe();
        bridge.mark(Snapshots::GROUPS);
        bridge
            .publish_response("bridge/response/x".into(), "{}".into())
            .await;
        bridge.mark(Snapshots::INFO);
        bridge.flush().await;
        let topics: Vec<String> = std::iter::from_fn(|| rx.try_recv().ok())
            .map(|p| p.topic.clone())
            .collect();
        assert_eq!(
            topics,
            ["bridge/groups", "bridge/response/x", "bridge/info"]
        );
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn all_is_every_snapshot() {
        let all = [
            Snapshots::DEVICES,
            Snapshots::GROUPS,
            Snapshots::DEFINITIONS,
            Snapshots::INFO,
        ];
        assert_eq!(
            all.into_iter().fold(Snapshots::default(), BitOr::bitor),
            Snapshots::ALL
        );
    }
}
