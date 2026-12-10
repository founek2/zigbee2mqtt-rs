//! What the Zigbee core needs from the application above it: names for zigbee2mqtt's log
//! lines, device options, the cached state the converters see, and publishing state. The core
//! defines the trait, the application implements it ([`super::Zigbee::set_host`]).
//!
//! The core never calls the host while it holds its own lock, except [`Host::emit`], which
//! and [`Host::changed`], which only queue; the host may call the core (it holds no lock of its own while doing so).

use std::sync::Arc;

use super::{Changed, CoreEvent};
use devices::{Definition, DeviceStore, Meta, Payload};
use model::database::DeviceRecord;
use protocol::types::{EntityId, Ieee};

/// A device's options (`devices.<ieee>` over `device_options`).
pub trait DeviceOptions: Send + Sync {
    /// The options the converters get (calibration, precision, ...).
    fn options(&self) -> &Payload;
    /// zigbee2mqtt's `disabled`: no configure, no `onEvent` actions, no network map entry.
    fn disabled(&self) -> bool;
}

/// The application's side of the core.
pub trait Host: Send + Sync {
    /// The friendly name of a device (its IEEE address when it has none).
    fn friendly_name(&self, ieee: Ieee) -> String;
    /// A device's options.
    fn device_options(&self, ieee: Ieee) -> Arc<dyn DeviceOptions>;
    /// What converters see besides the message, read at once: a device's options and state,
    /// or for a group's (a member's converters building the group's requests) the group's.
    fn converter_context(&self, id: EntityId) -> ConverterContext;
    /// The cached state of a device or group.
    fn state(&self, id: EntityId) -> Arc<Payload>;
    /// Merges `update` into the cached state of a device or group and publishes it.
    fn publish_state(&self, id: EntityId, update: Payload);
    /// zigbee2mqtt `result.membersState` of a group command: the members' optimistic states.
    fn publish_members_state(&self, group: u16, states: &[(Ieee, Payload)]);
    /// zigbee2mqtt `advanced.elapsed`: milliseconds since the device's previous published
    /// message, when this message is published (`converted`: it has a payload; `handled`: it
    /// has converters or is of a cluster zigbee2mqtt doesn't log as unconverted).
    fn elapsed(&self, ieee: Ieee, converted: bool, handled: bool) -> Option<i64>;
    /// zigbee2mqtt `acceptJoiningDeviceHandler` (`passlist` / `blocklist`).
    fn accepts_joining(&self, ieee: Ieee) -> bool;
    /// A new device joined (zigbee2mqtt adds it to `configuration.yaml`).
    fn device_joined(&self, ieee: Ieee);
    /// A device left the network on its own: the application forgets it
    /// ([`super::Zigbee::forget`] included).
    fn device_left(&self, ieee: Ieee);
    /// Queues `event` for the subscribers, in order with the application's own events. It
    /// takes no lock of the application and never waits: the core may call it under its lock.
    fn emit(&self, event: CoreEvent);
    /// Queues a snapshot to read again, like [`Self::emit`].
    fn changed(&self, changed: Changed);
}

/// What a device's converters see besides the message (`Meta`): its options, its cached state
/// and the converters' store.
pub struct ConverterContext {
    pub options: Arc<dyn DeviceOptions>,
    pub state: Arc<Payload>,
    pub store: Arc<DeviceStore>,
}

impl ConverterContext {
    pub fn meta<'a>(&'a self, def: &'a Definition, dev: &'a Arc<DeviceRecord>) -> Meta<'a> {
        Meta::new(def, dev, &self.store, self.options.options(), &self.state)
    }
}

/// The host of a core whose application is gone (shutdown) or was never attached: devices
/// are named by their address, have no options and no state, and nothing is published.
pub(super) struct Detached;

struct NoOptions;

impl DeviceOptions for NoOptions {
    fn options(&self) -> &Payload {
        static EMPTY: std::sync::LazyLock<Payload> = std::sync::LazyLock::new(Payload::new);
        &EMPTY
    }

    fn disabled(&self) -> bool {
        false
    }
}

impl Host for Detached {
    fn friendly_name(&self, ieee: Ieee) -> String {
        ieee.to_string()
    }

    fn device_options(&self, _: Ieee) -> Arc<dyn DeviceOptions> {
        Arc::new(NoOptions)
    }

    fn converter_context(&self, _: EntityId) -> ConverterContext {
        ConverterContext {
            options: Arc::new(NoOptions),
            state: Arc::default(),
            store: Arc::default(),
        }
    }

    fn state(&self, _: EntityId) -> Arc<Payload> {
        Arc::default()
    }

    fn publish_state(&self, _: EntityId, _: Payload) {}

    fn publish_members_state(&self, _: u16, _: &[(Ieee, Payload)]) {}

    fn elapsed(&self, _: Ieee, _: bool, _: bool) -> Option<i64> {
        None
    }

    fn accepts_joining(&self, _: Ieee) -> bool {
        true
    }

    fn device_joined(&self, _: Ieee) {}

    fn device_left(&self, _: Ieee) {}

    fn emit(&self, _: CoreEvent) {}

    fn changed(&self, _: Changed) {}
}
