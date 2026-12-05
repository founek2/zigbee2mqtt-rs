//! Domain events emitted by the [`super::Controller`].
//!
//! The controller does not know who consumes them: the zigbee2mqtt bridge turns them into
//! `bridge/*` topics and device state messages, the availability and OTA services react to
//! device activity. Every subscriber gets every event, in order, over its own unbounded
//! channel (nothing is dropped when a subscriber is slow).

use parking_lot::Mutex;

use tokio::sync::mpsc;

use crate::devices::Payload;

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
        ieee: String,
        state: Payload,
    },
    /// A device sent something (its last seen time changed).
    DeviceSeen {
        ieee: String,
    },
    DeviceJoined {
        ieee: String,
    },
    /// A device announce; `joined` when it is also the device's first appearance.
    DeviceAnnounced {
        ieee: String,
        joined: bool,
    },
    /// The device left the network on its own.
    DeviceLeft {
        ieee: String,
        friendly_name: String,
    },
    /// The device was removed on request.
    DeviceRemoved {
        ieee: String,
        friendly_name: String,
    },
    DeviceRenamed {
        ieee: String,
        from: String,
        /// Home Assistant should rename the entity ids too (`homeassistant_rename`).
        homeassistant_rename: bool,
    },
    Interview {
        ieee: String,
        status: InterviewStatus,
    },
    OtaCommand {
        ieee: String,
        frame: OtaFrame,
    },
    /// A group was added, removed, renamed or its members / options changed.
    GroupsChanged,
    /// The stored scenes of a device or of a group's members changed (zigbee2mqtt
    /// `scenesChanged`).
    ScenesChanged(SceneOwner),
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

/// Whose scenes changed.
#[derive(Debug, Clone, PartialEq)]
pub enum SceneOwner {
    Device(String),
    Group(u16),
}

#[derive(Default)]
pub(super) struct EventHub {
    subscribers: Mutex<Vec<mpsc::UnboundedSender<ControllerEvent>>>,
}

impl EventHub {
    pub(super) fn subscribe(&self) -> mpsc::UnboundedReceiver<ControllerEvent> {
        let (tx, rx) = mpsc::unbounded_channel();
        self.subscribers.lock().push(tx);
        rx
    }

    pub(super) fn emit(&self, event: ControllerEvent) {
        // subscribers that went away are dropped
        self.subscribers
            .lock()
            .retain(|tx| tx.send(event.clone()).is_ok());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_subscriber_gets_every_event_in_order() {
        let hub = EventHub::default();
        let (mut a, mut b) = (hub.subscribe(), hub.subscribe());
        hub.emit(ControllerEvent::DevicesChanged);
        hub.emit(ControllerEvent::DeviceSeen {
            ieee: "0x01".into(),
        });
        for rx in [&mut a, &mut b] {
            assert!(matches!(rx.try_recv(), Ok(ControllerEvent::DevicesChanged)));
            assert!(
                matches!(rx.try_recv(), Ok(ControllerEvent::DeviceSeen { ieee }) if ieee == "0x01")
            );
        }
        drop(a);
        hub.emit(ControllerEvent::InfoChanged);
        assert_eq!(hub.subscribers.lock().len(), 1);
        assert!(matches!(b.try_recv(), Ok(ControllerEvent::InfoChanged)));
    }
}
