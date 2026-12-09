//! Domain events of the core ([`CoreEvent`], through [`crate::core::Host::emit`]) and of the
//! application ([`AppEvent`]), in the order they were emitted.
//!
//! They don't know who consumes them: the zigbee2mqtt bridge turns them into `bridge/*` topics
//! and device state messages, the services react to device activity. Every subscriber has its
//! own bounded queue ([`Events`]); emitting never waits, see [`queue`] for what a subscriber
//! that falls behind gets.

mod queue;

use parking_lot::Mutex;

pub use queue::Events;

use crate::core::{Changed, CoreEvent};
use crate::devices::Payload;
use protocol::types::{EntityId, Ieee};

/// What the application reports: state, availability, and devices and groups renamed or
/// removed on request.
#[derive(Debug, Clone)]
pub enum AppEvent {
    /// The cached state of a device changed; `state` is the full merged state.
    StateChanged { ieee: Ieee, state: Payload },
    /// The cached state of a group changed; `state` is the full merged state.
    GroupStateChanged { id: u16, state: Payload },
    /// The device was removed on request.
    DeviceRemoved { ieee: Ieee, friendly_name: String },
    DeviceRenamed {
        ieee: Ieee,
        from: String,
        /// Home Assistant should rename the entity ids too (`homeassistant_rename`).
        homeassistant_rename: bool,
    },
    /// The group was removed (its retained state topic is cleared).
    GroupRemoved { id: u16, friendly_name: String },
    GroupRenamed {
        id: u16,
        from: String,
        homeassistant_rename: bool,
    },
    /// A device or group became available or not (zigbee2mqtt availability
    /// `publishAvailability`), or is published again (start, rename); `renamed_from` is the
    /// name whose topic is cleared first.
    Availability {
        entity: EntityId,
        online: bool,
        renamed_from: Option<String>,
    },
}

/// An event as subscribers get it; a snapshot that changed is [`Event::Changed`] whoever emitted
/// it.
#[derive(Debug, Clone)]
pub enum Event {
    Changed(Changed),
    Core(CoreEvent),
    App(AppEvent),
}

impl From<Changed> for Event {
    fn from(changed: Changed) -> Self {
        Self::Changed(changed)
    }
}

impl From<CoreEvent> for Event {
    fn from(event: CoreEvent) -> Self {
        Self::Core(event)
    }
}

impl From<AppEvent> for Event {
    fn from(event: AppEvent) -> Self {
        Self::App(event)
    }
}

/// The subscribers' queues.
#[derive(Default)]
pub(crate) struct EventHub {
    subscribers: Mutex<Vec<std::sync::Arc<queue::Queue>>>,
}

impl EventHub {
    /// A new subscriber; `name` appears in the warnings when it falls behind.
    pub(crate) fn subscribe(&self, name: &'static str) -> Events {
        let (queue, events) = queue::Queue::new(name);
        self.subscribers.lock().push(queue);
        events
    }

    /// Queues `event` for every subscriber, without waiting (it may be called under a lock).
    pub(crate) fn emit(&self, event: impl Into<Event>) {
        let event = event.into();
        // subscribers that went away are dropped
        self.subscribers.lock().retain(|q| q.push(&event));
    }
}

impl Drop for EventHub {
    /// The subscribers' `recv` returns `None` once their queue is empty.
    fn drop(&mut self) {
        for q in self.subscribers.get_mut().iter() {
            q.close();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_subscriber_gets_every_event_in_order() {
        let hub = EventHub::default();
        let (mut a, mut b) = (hub.subscribe("a"), hub.subscribe("b"));
        hub.emit(Changed::Devices);
        hub.emit(CoreEvent::DeviceSeen { ieee: Ieee(1) });
        for rx in [&mut a, &mut b] {
            assert!(matches!(
                rx.try_recv(),
                Ok(Event::Changed(Changed::Devices))
            ));
            assert!(
                matches!(rx.try_recv(), Ok(Event::Core(CoreEvent::DeviceSeen { ieee })) if ieee == Ieee(1))
            );
        }
        drop(a);
        hub.emit(Changed::Info);
        assert_eq!(hub.subscribers.lock().len(), 1);
        assert!(matches!(b.try_recv(), Ok(Event::Changed(Changed::Info))));
    }

    #[tokio::test]
    async fn receivers_end_when_the_hub_is_gone() {
        let hub = EventHub::default();
        let mut rx = hub.subscribe("a");
        hub.emit(Changed::Info);
        drop(hub);
        assert!(matches!(
            rx.recv().await,
            Some(Event::Changed(Changed::Info))
        ));
        assert!(rx.recv().await.is_none());
        assert!(matches!(
            rx.try_recv(),
            Err(queue::TryRecvError::Disconnected)
        ));
    }
}
