//! What the core reports: devices that were seen, joined, announced or left, interviews, genOta
//! commands, a lost adapter, and snapshots that changed. It emits them through
//! [`super::Host::emit`] and [`super::Host::changed`]; the application queues them for its subscribers, in order with its
//! own events.

use protocol::types::{EntityId, Ieee};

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

/// A snapshot to read again; the core and the application both emit them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Changed {
    /// A device was added, removed or changed (interview, configure, rename, options, ...).
    Devices,
    /// Bridge level information changed (permit join, options, ...).
    Info,
    /// A group was added, removed, renamed or its members / options changed.
    Groups,
    /// The stored scenes of a device or of a group's members changed (zigbee2mqtt
    /// `scenesChanged`).
    Scenes(EntityId),
}

#[derive(Debug, Clone)]
pub enum CoreEvent {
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
    /// The device left the network on its own; `friendly_name` is the name it had.
    DeviceLeft {
        ieee: Ieee,
        friendly_name: String,
    },
    Interview {
        ieee: Ieee,
        status: InterviewStatus,
    },
    OtaCommand {
        ieee: Ieee,
        frame: OtaFrame,
    },
    /// The coordinator's port is gone. Like zigbee2mqtt, the program stops (its supervisor
    /// restarts it).
    AdapterDisconnected {
        reason: String,
    },
}
