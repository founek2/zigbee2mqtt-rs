//! A core for tests without the application above it: [`TestHost`] stands in for the host,
//! keeps the states the core publishes and answers with options a test sets.

use std::collections::HashMap;
use std::sync::{Arc, Weak};

use parking_lot::Mutex;
use serde_json::Value as Json;

use super::{Changed, ConverterContext, CoreEvent, DeviceOptions, Host, Zigbee};
use adapter::NetworkInfo;
use devices::{DeviceStore, Payload, Registry};
use model::database::Database;
use model::tasks::Tasks;
use protocol::types::{EntityId, Ieee};

/// The network of a test core: a Z-Stack coordinator at `0x00124b0011223344`.
pub(crate) fn network() -> NetworkInfo {
    NetworkInfo {
        pan_id: 0x1a62,
        extended_pan_id: "0xdddddddddddddddd".into(),
        channel: 11,
        ieee: Ieee(0x0012_4b00_1122_3344),
        firmware: "test".into(),
        coordinator_type: "zStack3x0",
    }
}

/// A core without an adapter (every request fails, like a device that doesn't answer) over a
/// database of the device `records` (`database.db` lines) in a new directory, and its host.
/// Keep the host: the core holds it weakly.
pub(crate) fn test_core(name: &str, records: &[Json]) -> (Arc<Zigbee>, Arc<TestHost>) {
    let dir = adapter::test_support::temp_dir(&format!("core-{name}"));
    let lines: Vec<String> = records.iter().map(Json::to_string).collect();
    std::fs::write(dir.join("database.db"), lines.join("\n")).unwrap();
    let db = Database::load(&dir.join("database.db")).unwrap();
    let registry = Registry::bundled_for_tests();
    let zigbee = Arc::new(Zigbee::new(
        None,
        network(),
        registry,
        db,
        &dir,
        Tasks::new(),
    ));
    let host = Arc::new(TestHost::new(zigbee.registry().shared_store()));
    zigbee.set_host(Arc::downgrade(&host) as Weak<dyn Host>);
    (zigbee, host)
}

/// The host of a [`test_core`]: devices are named by their address, a published update is
/// merged into the entity's state, joins are accepted.
pub(crate) struct TestHost {
    store: Arc<DeviceStore>,
    options: Mutex<HashMap<Ieee, Arc<TestOptions>>>,
    states: Mutex<HashMap<EntityId, Arc<Payload>>>,
    published: Mutex<Vec<(EntityId, Payload)>>,
    elapsed: Mutex<Vec<(Ieee, bool, bool)>>,
}

#[derive(Default)]
struct TestOptions {
    options: Payload,
    disabled: bool,
}

impl DeviceOptions for TestOptions {
    fn options(&self) -> &Payload {
        &self.options
    }

    fn disabled(&self) -> bool {
        self.disabled
    }
}

impl TestHost {
    fn new(store: Arc<DeviceStore>) -> Self {
        Self {
            store,
            options: Mutex::default(),
            states: Mutex::default(),
            published: Mutex::default(),
            elapsed: Mutex::default(),
        }
    }

    /// The device's options from now on (zigbee2mqtt `devices.<ieee>`).
    pub(crate) fn set_options(&self, ieee: Ieee, options: Payload, disabled: bool) {
        let options = Arc::new(TestOptions { options, disabled });
        self.options.lock().insert(ieee, options);
    }

    /// The updates published since the last call, in order.
    pub(crate) fn take_published(&self) -> Vec<(EntityId, Payload)> {
        std::mem::take(&mut *self.published.lock())
    }

    /// The `(device, converted, handled)` of every [`Host::elapsed`] question so far.
    pub(crate) fn elapsed_asked(&self) -> Vec<(Ieee, bool, bool)> {
        self.elapsed.lock().clone()
    }
}

impl Host for TestHost {
    fn friendly_name(&self, ieee: Ieee) -> String {
        ieee.to_string()
    }

    fn device_options(&self, ieee: Ieee) -> Arc<dyn DeviceOptions> {
        let options = self.options.lock().get(&ieee).cloned();
        options.unwrap_or_default()
    }

    fn converter_context(&self, ieee: Ieee) -> ConverterContext {
        ConverterContext {
            options: self.device_options(ieee),
            state: self.state(EntityId::Device(ieee)),
            store: self.store.clone(),
        }
    }

    fn state(&self, id: EntityId) -> Arc<Payload> {
        self.states.lock().get(&id).cloned().unwrap_or_default()
    }

    fn publish_state(&self, id: EntityId, update: Payload) {
        let mut states = self.states.lock();
        let state = Arc::make_mut(states.entry(id).or_default());
        state.extend(update.iter().map(|(k, v)| (k.clone(), v.clone())));
        self.published.lock().push((id, update));
    }

    fn publish_members_state(&self, _: u16, states: &[(Ieee, Payload)]) {
        for (ieee, state) in states {
            self.publish_state(EntityId::Device(*ieee), state.clone());
        }
    }

    fn elapsed(&self, ieee: Ieee, converted: bool, handled: bool) -> Option<i64> {
        self.elapsed.lock().push((ieee, converted, handled));
        None
    }

    fn accepts_joining(&self, _: Ieee) -> bool {
        true
    }

    fn device_joined(&self, _: Ieee) {}

    fn device_left(&self, ieee: Ieee) {
        self.states.lock().remove(&EntityId::Device(ieee));
    }

    fn emit(&self, _: CoreEvent) {}

    fn changed(&self, _: Changed) {}
}
