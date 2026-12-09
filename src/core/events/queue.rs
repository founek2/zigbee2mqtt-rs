//! A subscriber's queue of [`ControllerEvent`]s: bounded, and emitting never waits.
//!
//! A subscriber that keeps up gets every event, in order. One that falls behind gets less,
//! depending on the class of the event:
//!
//! | Class | Events | Queued |
//! |---|---|---|
//! | notification | `DevicesChanged`, `InfoChanged`, `GroupsChanged`, `ScenesChanged`, `DeviceSeen` | once: while an equal one is queued, a new one is dropped |
//! | state | `StateChanged`, `GroupStateChanged` | every one until [`LAG`] events are queued; from then on an entity's newer state replaces its queued one |
//! | discrete | everything else | every one; beyond [`CAPACITY`] queued events the oldest discrete one is dropped |
//!
//! An event never merges with one queued before a discrete event, so discrete events keep their
//! order relative to everything else. A notification only says "read it again", and its queued
//! copy comes first, so step 0's "snapshot before event" order holds.

use std::collections::VecDeque;
use std::sync::Arc;

use parking_lot::Mutex;
use tokio::sync::Notify;

use super::ControllerEvent;
use crate::types::{EntityId, Ieee};

/// Queued events from which a subscriber lags: an entity's newer state then replaces its queued
/// one (below, every state message is delivered, `action` values included).
pub(super) const LAG: usize = 256;
/// Queued events beyond which the oldest discrete event is dropped.
pub(super) const CAPACITY: usize = 1024;

/// Why [`Events::try_recv`] returned no event.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TryRecvError {
    /// Nothing queued now.
    Empty,
    /// Nothing queued and the hub is gone.
    Disconnected,
}

/// The receiving side of a subscription, see [`super::EventHub::subscribe`].
pub struct Events {
    queue: Arc<Queue>,
}

impl Events {
    /// The next event; `None` once the hub is gone and the queue is empty. Cancel safe.
    pub async fn recv(&mut self) -> Option<ControllerEvent> {
        loop {
            match self.try_recv() {
                Ok(event) => return Some(event),
                Err(TryRecvError::Disconnected) => return None,
                // a push in between leaves a permit: `notified` returns right away
                Err(TryRecvError::Empty) => self.queue.notify.notified().await,
            }
        }
    }

    pub fn try_recv(&mut self) -> Result<ControllerEvent, TryRecvError> {
        let mut state = self.queue.state.lock();
        match state.pop(self.queue.name) {
            Some(event) => Ok(event),
            None if state.closed => Err(TryRecvError::Disconnected),
            None => Err(TryRecvError::Empty),
        }
    }
}

impl Drop for Events {
    fn drop(&mut self) {
        self.queue.state.lock().abandoned = true;
    }
}

pub(super) struct Queue {
    /// The subscriber, for the warnings
    name: &'static str,
    state: Mutex<State>,
    notify: Notify,
}

impl Queue {
    pub(super) fn new(name: &'static str) -> (Arc<Self>, Events) {
        let queue = Arc::new(Self {
            name,
            state: Mutex::default(),
            notify: Notify::new(),
        });
        let events = Events {
            queue: queue.clone(),
        };
        (queue, events)
    }

    /// Queues a copy of `event`; `false` when the receiver is gone.
    pub(super) fn push(&self, event: &ControllerEvent) -> bool {
        {
            let mut state = self.state.lock();
            if state.abandoned {
                return false;
            }
            state.push(self.name, event);
        }
        self.notify.notify_one();
        true
    }

    /// Nothing more will come: `recv` ends once the queue is empty.
    pub(super) fn close(&self) {
        self.state.lock().closed = true;
        self.notify.notify_one();
    }
}

#[derive(Default)]
struct State {
    events: VecDeque<ControllerEvent>,
    /// The hub is gone.
    closed: bool,
    /// The receiver is gone: the hub drops the queue.
    abandoned: bool,
    lag: Lag,
}

/// What a subscriber missed while it lagged, logged when it has caught up.
#[derive(Default)]
struct Lag {
    lagging: bool,
    replaced: u64,
    dropped: u64,
}

impl State {
    fn push(&mut self, name: &str, event: &ControllerEvent) {
        let kind = Kind::of(event);
        match kind {
            Kind::Notice(_) if self.queued(&kind).is_some() => return,
            Kind::State(_) if self.events.len() >= LAG => {
                if let Some(i) = self.queued(&kind) {
                    self.events[i] = event.clone();
                    self.lag.replaced += 1;
                    return;
                }
            }
            _ => {}
        }
        self.events.push_back(event.clone());
        if self.events.len() >= LAG && !self.lag.lagging {
            self.lag.lagging = true;
            tracing::warn!(
                "Event subscriber '{name}' is falling behind ({} events queued)",
                self.events.len()
            );
        }
        if self.events.len() > CAPACITY
            && let Some(i) = self
                .events
                .iter()
                .position(|e| Kind::of(e) == Kind::Discrete)
        {
            self.events.remove(i);
            if self.lag.dropped == 0 {
                tracing::warn!("Event subscriber '{name}' is full, dropping its oldest events");
            }
            self.lag.dropped += 1;
        }
    }

    /// The position of the last queued event of `kind`, unless a discrete event follows it.
    fn queued(&self, kind: &Kind) -> Option<usize> {
        for (i, e) in self.events.iter().enumerate().rev() {
            match Kind::of(e) {
                k if k == *kind => return Some(i),
                Kind::Discrete => return None,
                _ => {}
            }
        }
        None
    }

    fn pop(&mut self, name: &str) -> Option<ControllerEvent> {
        let event = self.events.pop_front();
        if self.events.is_empty() && self.lag.lagging {
            let Lag {
                replaced, dropped, ..
            } = std::mem::take(&mut self.lag);
            tracing::info!(
                "Event subscriber '{name}' caught up ({replaced} state updates replaced by newer ones, {dropped} events dropped)"
            );
        }
        event
    }
}

/// How an event merges with a queued one, see the module documentation.
#[derive(Debug, PartialEq, Eq)]
enum Kind {
    Notice(Notice),
    State(EntityId),
    Discrete,
}

#[derive(Debug, PartialEq, Eq)]
enum Notice {
    Devices,
    Info,
    Groups,
    Scenes(EntityId),
    Seen(Ieee),
}

impl Kind {
    fn of(event: &ControllerEvent) -> Self {
        use ControllerEvent as E;
        match event {
            E::DevicesChanged => Self::Notice(Notice::Devices),
            E::InfoChanged => Self::Notice(Notice::Info),
            E::GroupsChanged => Self::Notice(Notice::Groups),
            E::ScenesChanged(id) => Self::Notice(Notice::Scenes(*id)),
            E::DeviceSeen { ieee } => Self::Notice(Notice::Seen(*ieee)),
            E::StateChanged { ieee, .. } => Self::State(EntityId::Device(*ieee)),
            E::GroupStateChanged { id, .. } => Self::State(EntityId::Group(*id)),
            E::DeviceJoined { .. }
            | E::DeviceAnnounced { .. }
            | E::DeviceLeft { .. }
            | E::DeviceRemoved { .. }
            | E::DeviceRenamed { .. }
            | E::Interview { .. }
            | E::OtaCommand { .. }
            | E::GroupRemoved { .. }
            | E::GroupRenamed { .. }
            | E::AdapterDisconnected { .. } => Self::Discrete,
        }
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::devices::Payload;

    const LAMP: Ieee = Ieee(0x0017_8801_0000_0001);

    fn state(n: usize) -> ControllerEvent {
        ControllerEvent::StateChanged {
            ieee: LAMP,
            state: Payload::from_iter([("brightness".to_string(), json!(n))]),
        }
    }

    fn joined(n: u64) -> ControllerEvent {
        ControllerEvent::DeviceJoined { ieee: Ieee(n) }
    }

    fn drain(events: &mut Events) -> Vec<ControllerEvent> {
        std::iter::from_fn(|| events.try_recv().ok()).collect()
    }

    /// What `f` logs.
    fn logged(f: impl FnOnce()) -> String {
        #[derive(Clone, Default)]
        struct Buffer(Arc<Mutex<Vec<u8>>>);
        impl std::io::Write for Buffer {
            fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
                self.0.lock().extend_from_slice(bytes);
                Ok(bytes.len())
            }
            fn flush(&mut self) -> std::io::Result<()> {
                Ok(())
            }
        }
        let buffer = Buffer::default();
        let writer = buffer.clone();
        let subscriber = tracing_subscriber::fmt()
            .with_ansi(false)
            .with_writer(move || writer.clone())
            .finish();
        tracing::subscriber::with_default(subscriber, f);
        String::from_utf8(buffer.0.lock().clone()).unwrap()
    }

    /// A subscriber that keeps up gets every state message: bursts of one device's messages
    /// (a remote's `action`s) are published one by one, like zigbee2mqtt does.
    #[test]
    fn states_are_all_delivered_below_the_lag() {
        let (queue, mut events) = Queue::new("bridge");
        for n in 0..100 {
            queue.push(&state(n));
        }
        assert_eq!(drain(&mut events).len(), 100);
    }

    /// 10 000 state messages of one device to a stalled subscriber: it keeps what it had
    /// queued when it started lagging, the newest state last.
    #[test]
    fn a_stalled_subscriber_keeps_the_latest_state() {
        let (queue, mut events) = Queue::new("bridge");
        let log = logged(|| {
            for n in 0..10_000 {
                queue.push(&state(n));
            }
        });
        assert!(
            log.contains("Event subscriber 'bridge' is falling behind"),
            "{log}"
        );
        let queued = drain(&mut events);
        assert_eq!(queued.len(), LAG);
        let ControllerEvent::StateChanged { state, .. } = queued.last().unwrap() else {
            panic!("a state");
        };
        assert_eq!(state["brightness"], 9_999);
    }

    #[test]
    fn notifications_collapse_but_never_across_a_discrete_event() {
        let (queue, mut events) = Queue::new("homeassistant");
        for _ in 0..3 {
            queue.push(&ControllerEvent::DevicesChanged);
            queue.push(&ControllerEvent::DeviceSeen { ieee: LAMP });
            queue.push(&state(1));
        }
        queue.push(&ControllerEvent::DeviceSeen { ieee: Ieee(2) });
        let kinds: Vec<Kind> = drain(&mut events).iter().map(Kind::of).collect();
        assert_eq!(
            kinds,
            [
                Kind::Notice(Notice::Devices),
                Kind::Notice(Notice::Seen(LAMP)),
                Kind::State(EntityId::Device(LAMP)),
                Kind::State(EntityId::Device(LAMP)),
                Kind::State(EntityId::Device(LAMP)),
                Kind::Notice(Notice::Seen(Ieee(2))),
            ]
        );

        // a device seen, gone and seen again is still there in the end
        queue.push(&ControllerEvent::DeviceSeen { ieee: LAMP });
        queue.push(&ControllerEvent::DeviceLeft {
            ieee: LAMP,
            friendly_name: "lamp".into(),
        });
        queue.push(&ControllerEvent::DeviceSeen { ieee: LAMP });
        assert_eq!(drain(&mut events).len(), 3);
    }

    #[test]
    fn discrete_overflow_drops_the_oldest_and_names_the_subscriber() {
        let (queue, mut events) = Queue::new("availability");
        let log = logged(|| {
            for n in 0..(CAPACITY as u64 + 10) {
                queue.push(&joined(n));
            }
        });
        assert!(
            log.contains("Event subscriber 'availability' is full"),
            "{log}"
        );
        let queued = drain(&mut events);
        assert_eq!(queued.len(), CAPACITY);
        assert!(matches!(queued[0], ControllerEvent::DeviceJoined { ieee } if ieee == Ieee(10)));
    }

    #[test]
    fn catching_up_is_logged_with_what_was_missed() {
        let (queue, mut events) = Queue::new("bridge");
        for n in 0..(LAG + 5) {
            queue.push(&state(n));
        }
        let log = logged(|| drop(drain(&mut events)));
        assert!(
            log.contains("Event subscriber 'bridge' caught up (5 state updates replaced"),
            "{log}"
        );
    }
}
