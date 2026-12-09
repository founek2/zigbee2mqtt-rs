//! Domain events emitted by the [`super::Zigbee`] and the application.
//!
//! They don't know who consumes them: the zigbee2mqtt bridge turns them into `bridge/*` topics
//! and device state messages, the services react to device activity. Every subscriber has its
//! own bounded queue ([`Events`]); emitting never waits, see [`queue`] for what a subscriber
//! that falls behind gets.

mod queue;

use std::sync::Arc;

use parking_lot::Mutex;

pub use queue::Events;

use crate::devices::Payload;
use crate::types::{EntityId, Ieee};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InterviewStatus {
    Started,
    Successful,
    Failed,
}

/// A genOta command received from a device (client -> server).
#[derive(Debug, Clone)]
pub struct OtaFrame {
    pub endpoint: u8,
    pub tsn: u8,
    pub command: u8,
    pub payload: Vec<u8>,
}

#[derive(Debug, Clone)]
pub enum ControllerEvent {
    /// A device was added, removed or changed (interview, configure, ...).
    DevicesChanged,
    /// Bridge level information changed (permit join, options, ...).
    InfoChanged,
    /// The cached state of a device changed; `state` is the full merged state.
    StateChanged {
        ieee: Ieee,
        state: Payload,
    },
    /// A device sent something (its last seen time changed).
    DeviceSeen {
        ieee: Ieee,
    },
    DeviceJoined {
        ieee: Ieee,
    },
    /// A device announce; `joined` when it is also the device's first appearance.
    DeviceAnnounced {
        ieee: Ieee,
        joined: bool,
    },
    /// The device left the network on its own.
    DeviceLeft {
        ieee: Ieee,
        friendly_name: String,
    },
    /// The device was removed on request.
    DeviceRemoved {
        ieee: Ieee,
        friendly_name: String,
    },
    DeviceRenamed {
        ieee: Ieee,
        from: String,
        /// Home Assistant should rename the entity ids too (`homeassistant_rename`).
        homeassistant_rename: bool,
    },
    Interview {
        ieee: Ieee,
        status: InterviewStatus,
    },
    OtaCommand {
        ieee: Ieee,
        frame: OtaFrame,
    },
    /// A group was added, removed, renamed or its members / options changed.
    GroupsChanged,
    /// The stored scenes of a device or of a group's members changed (zigbee2mqtt
    /// `scenesChanged`).
    ScenesChanged(EntityId),
    /// The cached state of a group changed; `state` is the full merged state.
    GroupStateChanged {
        id: u16,
        state: Payload,
    },
    /// The group was removed (its retained state topic is cleared).
    GroupRemoved {
        id: u16,
        friendly_name: String,
    },
    GroupRenamed {
        id: u16,
        from: String,
        homeassistant_rename: bool,
    },
    /// The coordinator's port is gone. Like zigbee2mqtt, the program stops (its supervisor
    /// restarts it).
    AdapterDisconnected {
        reason: String,
    },
}

/// The subscribers' queues. Both the core and the application emit into the one hub.
#[derive(Default)]
pub(crate) struct EventHub {
    subscribers: Mutex<Vec<Arc<queue::Queue>>>,
}

impl EventHub {
    /// A new subscriber; `name` appears in the warnings when it falls behind.
    pub(crate) fn subscribe(&self, name: &'static str) -> Events {
        let (queue, events) = queue::Queue::new(name);
        self.subscribers.lock().push(queue);
        events
    }

    /// Queues `event` for every subscriber, without waiting (it may be called under a lock).
    pub(crate) fn emit(&self, event: ControllerEvent) {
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
        hub.emit(ControllerEvent::DevicesChanged);
        hub.emit(ControllerEvent::DeviceSeen { ieee: Ieee(1) });
        for rx in [&mut a, &mut b] {
            assert!(matches!(rx.try_recv(), Ok(ControllerEvent::DevicesChanged)));
            assert!(
                matches!(rx.try_recv(), Ok(ControllerEvent::DeviceSeen { ieee }) if ieee == Ieee(1))
            );
        }
        drop(a);
        hub.emit(ControllerEvent::InfoChanged);
        assert_eq!(hub.subscribers.lock().len(), 1);
        assert!(matches!(b.try_recv(), Ok(ControllerEvent::InfoChanged)));
    }

    #[tokio::test]
    async fn receivers_end_when_the_hub_is_gone() {
        let hub = EventHub::default();
        let mut rx = hub.subscribe("a");
        hub.emit(ControllerEvent::InfoChanged);
        drop(hub);
        assert!(matches!(
            rx.recv().await,
            Some(ControllerEvent::InfoChanged)
        ));
        assert!(rx.recv().await.is_none());
        assert!(matches!(
            rx.try_recv(),
            Err(queue::TryRecvError::Disconnected)
        ));
    }
}
