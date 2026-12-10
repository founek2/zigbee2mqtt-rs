//! The application as the core's [`Host`].

use std::sync::Arc;

use super::App;
use crate::config::{DeviceSettings, GroupSettings, LastSeen};
use devices::Payload;
use model::util::now_ms;
use protocol::types::{EntityId, Ieee};
use zigbee::{Changed, ConverterContext, CoreEvent, DeviceOptions, Host};

impl DeviceOptions for DeviceSettings {
    fn options(&self) -> &Payload {
        &self.options
    }

    fn disabled(&self) -> bool {
        self.disabled == Some(true)
    }
}

/// A group's options, as its members' converters see them for the group.
impl DeviceOptions for GroupSettings {
    fn options(&self) -> &Payload {
        &self.options
    }

    fn disabled(&self) -> bool {
        false
    }
}

impl Host for App {
    fn emit(&self, event: CoreEvent) {
        self.events.emit(event);
    }

    fn changed(&self, changed: Changed) {
        self.events.emit(changed);
    }

    fn friendly_name(&self, ieee: Ieee) -> String {
        App::friendly_name(self, ieee)
    }

    fn device_options(&self, ieee: Ieee) -> Arc<dyn DeviceOptions> {
        self.device_settings(ieee)
    }

    fn converter_context(&self, id: EntityId) -> ConverterContext {
        match id {
            EntityId::Device(ieee) => App::converter_context(self, ieee),
            EntityId::Group(id) => App::group_converter_context(self, id),
        }
    }

    fn state(&self, id: EntityId) -> Arc<Payload> {
        App::state(self, id)
    }

    fn publish_state(&self, id: EntityId, update: Payload) {
        match id {
            EntityId::Device(ieee) => App::publish_state(self, ieee, update),
            EntityId::Group(id) => self.publish_group_state(id, update),
        }
    }

    fn publish_members_state(&self, group: u16, states: &[(Ieee, Payload)]) {
        App::publish_members_state(self, group, states);
    }

    fn elapsed(&self, ieee: Ieee, converted: bool, handled: bool) -> Option<i64> {
        let mut inner = self.lock();
        let advanced = &inner.config.settings().advanced;
        let published = converted || (handled && advanced.last_seen != LastSeen::Disable);
        if !advanced.elapsed || !published {
            return None;
        }
        inner.states.elapsed(ieee, now_ms())
    }

    fn accepts_joining(&self, ieee: Ieee) -> bool {
        self.lock().config.settings().accepts_joining(ieee)
    }

    fn device_joined(&self, ieee: Ieee) {
        if let Err(e) = self.lock().config.ensure_device(ieee) {
            tracing::error!("Failed to add {ieee} to configuration.yaml: {e}");
        }
    }

    fn device_left(&self, ieee: Ieee) {
        self.forget(ieee);
    }
}
