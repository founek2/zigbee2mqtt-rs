//! A subscriber's queue of [`Event`]s: bounded, and emitting never waits.
//!
//! A subscriber that keeps up gets every event, in order. One that falls behind gets less,
//! depending on the class of the event:
//!
//! | Class | Events | Queued |
//! |---|---|---|
//! | notification | `Event::Changed`, `DeviceSeen` | once: while an equal one is queued, a new one is dropped |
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

use super::{AppEvent, Event};
use protocol::types::{EntityId, Ieee};
use zigbee::{Changed, CoreEvent};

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
    pub async fn recv(&mut self) -> Option<Event> {
        loop {
            match self.try_recv() {
                Ok(event) => return Some(event),
                Err(TryRecvError::Disconnected) => return None,
                // a push in between leaves a permit: `notified` returns right away
                Err(TryRecvError::Empty) => self.queue.notify.notified().await,
            }
        }
    }

    pub fn try_recv(&mut self) -> Result<Event, TryRecvError> {
        let (event, report) = {
            let mut state = self.queue.state.lock();
            let (event, report) = state.pop();
            let event = match event {
                Some(event) => Ok(event),
                None if state.closed => Err(TryRecvError::Disconnected),
                None => Err(TryRecvError::Empty),
            };
            (event, report)
        };
        if let Some(report) = report {
            report.log(self.queue.name);
        }
        event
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
    pub(super) fn push(&self, event: &Event) -> bool {
        let report = {
            let mut state = self.state.lock();
            if state.abandoned {
                return false;
            }
            state.push(event)
        };
        self.notify.notify_one();
        if let Some(report) = report {
            report.log(self.name);
        }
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
    events: VecDeque<Event>,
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

/// A change in how a subscriber keeps up. [`State`] returns it and the queue logs it after
/// releasing its lock.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Report {
    /// It started lagging, with this many events queued ([`LAG`]).
    FallingBehind(usize),
    /// Its first discrete event was dropped.
    Full,
    /// Its queue is empty again, after it lagged.
    CaughtUp { replaced: u64, dropped: u64 },
}

impl Report {
    fn message(self, name: &str) -> String {
        match self {
            Self::FallingBehind(queued) => {
                format!("Event subscriber '{name}' is falling behind ({queued} events queued)")
            }
            Self::Full => format!("Event subscriber '{name}' is full, dropping its oldest events"),
            Self::CaughtUp { replaced, dropped } => format!(
                "Event subscriber '{name}' caught up ({replaced} state updates replaced by newer ones, {dropped} events dropped)"
            ),
        }
    }

    fn log(self, name: &str) {
        match self {
            Self::FallingBehind(_) | Self::Full => tracing::warn!("{}", self.message(name)),
            Self::CaughtUp { .. } => tracing::info!("{}", self.message(name)),
        }
    }
}

impl State {
    fn push(&mut self, event: &Event) -> Option<Report> {
        let kind = Kind::of(event);
        match kind {
            Kind::Notice(_) if self.queued(&kind).is_some() => return None,
            Kind::State(_) if self.events.len() >= LAG => {
                if let Some(i) = self.queued(&kind) {
                    self.events[i] = event.clone();
                    self.lag.replaced += 1;
                    return None;
                }
            }
            _ => {}
        }
        self.events.push_back(event.clone());
        if self.events.len() >= LAG && !self.lag.lagging {
            self.lag.lagging = true;
            // the queue grows by one event at a time, so it can't be full yet
            return Some(Report::FallingBehind(self.events.len()));
        }
        if self.events.len() > CAPACITY
            && let Some(i) = self
                .events
                .iter()
                .position(|e| Kind::of(e) == Kind::Discrete)
        {
            self.events.remove(i);
            self.lag.dropped += 1;
            return (self.lag.dropped == 1).then_some(Report::Full);
        }
        None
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

    fn pop(&mut self) -> (Option<Event>, Option<Report>) {
        let event = self.events.pop_front();
        if self.events.is_empty() && self.lag.lagging {
            let Lag {
                replaced, dropped, ..
            } = std::mem::take(&mut self.lag);
            return (event, Some(Report::CaughtUp { replaced, dropped }));
        }
        (event, None)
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
    Changed(Changed),
    Seen(Ieee),
}

impl Kind {
    fn of(event: &Event) -> Self {
        match event {
            Event::Changed(changed) => Self::Notice(Notice::Changed(*changed)),
            Event::Core(CoreEvent::DeviceSeen { ieee }) => Self::Notice(Notice::Seen(*ieee)),
            Event::App(AppEvent::StateChanged { ieee, .. }) => Self::State(EntityId::Device(*ieee)),
            Event::App(AppEvent::GroupStateChanged { id, .. }) => Self::State(EntityId::Group(*id)),
            Event::Core(
                CoreEvent::DeviceJoined { .. }
                | CoreEvent::DeviceAnnounced { .. }
                | CoreEvent::DeviceLeft { .. }
                | CoreEvent::Interview { .. }
                | CoreEvent::OtaCommand { .. }
                | CoreEvent::AdapterDisconnected { .. },
            )
            | Event::App(
                AppEvent::DeviceRemoved { .. }
                | AppEvent::DeviceRenamed { .. }
                | AppEvent::GroupRemoved { .. }
                | AppEvent::GroupRenamed { .. }
                | AppEvent::Availability { .. },
            ) => Self::Discrete,
        }
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use devices::Payload;

    const LAMP: Ieee = Ieee(0x0017_8801_0000_0001);

    fn state(n: usize) -> Event {
        Event::App(AppEvent::StateChanged {
            ieee: LAMP,
            state: Payload::from_iter([("brightness".to_string(), json!(n))]),
        })
    }

    fn joined(n: u64) -> Event {
        Event::Core(CoreEvent::DeviceJoined { ieee: Ieee(n) })
    }

    fn drain(events: &mut Events) -> Vec<Event> {
        std::iter::from_fn(|| events.try_recv().ok()).collect()
    }

    /// Pushes `events`; what the queue reported.
    fn push_all(queue: &mut State, events: impl IntoIterator<Item = Event>) -> Vec<Report> {
        events.into_iter().filter_map(|e| queue.push(&e)).collect()
    }

    /// Pops every queued event; the events and what the queue reported.
    fn pop_all(queue: &mut State) -> (Vec<Event>, Vec<Report>) {
        let (mut events, mut reports) = (vec![], vec![]);
        while let (Some(event), report) = queue.pop() {
            events.push(event);
            reports.extend(report);
        }
        (events, reports)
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
        let mut queue = State::default();
        let reports = push_all(&mut queue, (0..10_000).map(state));
        assert_eq!(reports, [Report::FallingBehind(LAG)]);
        assert_eq!(
            reports[0].message("bridge"),
            "Event subscriber 'bridge' is falling behind (256 events queued)"
        );
        let (queued, _) = pop_all(&mut queue);
        assert_eq!(queued.len(), LAG);
        let Event::App(AppEvent::StateChanged { state, .. }) = queued.last().unwrap() else {
            panic!("a state");
        };
        assert_eq!(state["brightness"], 9_999);
    }

    #[test]
    fn notifications_collapse_but_never_across_a_discrete_event() {
        let (queue, mut events) = Queue::new("homeassistant");
        for _ in 0..3 {
            queue.push(&Event::Changed(Changed::Devices));
            queue.push(&Event::Core(CoreEvent::DeviceSeen { ieee: LAMP }));
            queue.push(&state(1));
        }
        queue.push(&Event::Core(CoreEvent::DeviceSeen { ieee: Ieee(2) }));
        let kinds: Vec<Kind> = drain(&mut events).iter().map(Kind::of).collect();
        assert_eq!(
            kinds,
            [
                Kind::Notice(Notice::Changed(Changed::Devices)),
                Kind::Notice(Notice::Seen(LAMP)),
                Kind::State(EntityId::Device(LAMP)),
                Kind::State(EntityId::Device(LAMP)),
                Kind::State(EntityId::Device(LAMP)),
                Kind::Notice(Notice::Seen(Ieee(2))),
            ]
        );

        // a device seen, gone and seen again is still there in the end
        queue.push(&Event::Core(CoreEvent::DeviceSeen { ieee: LAMP }));
        queue.push(&Event::Core(CoreEvent::DeviceLeft {
            ieee: LAMP,
            friendly_name: "lamp".into(),
        }));
        queue.push(&Event::Core(CoreEvent::DeviceSeen { ieee: LAMP }));
        assert_eq!(drain(&mut events).len(), 3);
    }

    #[test]
    fn discrete_overflow_drops_the_oldest_and_names_the_subscriber() {
        let mut queue = State::default();
        let reports = push_all(&mut queue, (0..(CAPACITY as u64 + 10)).map(joined));
        assert_eq!(reports, [Report::FallingBehind(LAG), Report::Full]);
        assert_eq!(
            reports[1].message("availability"),
            "Event subscriber 'availability' is full, dropping its oldest events"
        );
        let (queued, _) = pop_all(&mut queue);
        assert_eq!(queued.len(), CAPACITY);
        assert!(
            matches!(queued[0], Event::Core(CoreEvent::DeviceJoined { ieee }) if ieee == Ieee(10))
        );
    }

    #[test]
    fn catching_up_is_logged_with_what_was_missed() {
        let mut queue = State::default();
        push_all(&mut queue, (0..(LAG + 5)).map(state));
        let (queued, reports) = pop_all(&mut queue);
        assert_eq!(queued.len(), LAG);
        assert_eq!(
            reports,
            [Report::CaughtUp {
                replaced: 5,
                dropped: 0
            }]
        );
        assert_eq!(
            reports[0].message("bridge"),
            "Event subscriber 'bridge' caught up (5 state updates replaced by newer ones, 0 events dropped)"
        );
        // the next lag is counted from zero
        assert_eq!(
            push_all(&mut queue, (0..LAG).map(state)),
            [Report::FallingBehind(LAG)]
        );
    }
}
