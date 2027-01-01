//! A core for tests without the application above it: [`TestHost`] stands in for the host,
//! keeps the states the core publishes and answers with options a test sets.

use std::collections::HashMap;
use std::sync::{Arc, Weak};

use parking_lot::Mutex;
use serde_json::Value as Json;

use super::{Changed, ConverterContext, CoreEvent, DeviceOptions, Host, Link, Zigbee};
use adapter::{
    Adapter, BoxFuture, CoordinatorBackup, Destination, JoinScope, Multicast, NetworkInfo,
    StartResult, Unicast,
};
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
    test_core_on(name, records, None)
}

/// A [`test_core`] on the coordinator behind `link`.
pub(crate) fn test_core_on(
    name: &str,
    records: &[Json],
    link: Option<Link>,
) -> (Arc<Zigbee>, Arc<TestHost>) {
    let dir = adapter::test_support::temp_dir(&format!("core-{name}"));
    let lines: Vec<String> = records.iter().map(Json::to_string).collect();
    std::fs::write(dir.join("database.db"), lines.join("\n")).unwrap();
    let db = Database::load(&dir.join("database.db")).unwrap();
    let registry = Registry::bundled_for_tests();
    let zigbee = Arc::new(Zigbee::new(
        link,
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

/// A coordinator in front of a sleeping device: a frame can't be delivered while the device
/// sleeps ([`Sleepy::wake`]); the frames delivered, and those sent to groups, are kept.
#[derive(Clone, Default)]
pub(crate) struct Sleepy {
    awake: Arc<Mutex<bool>>,
    frames: Arc<Mutex<Frames>>,
}

/// The frames a [`Sleepy`] coordinator sent.
#[derive(Default)]
struct Frames {
    /// (source endpoint, destination endpoint, ZCL frame)
    delivered: Vec<(u8, u8, Vec<u8>)>,
    /// (destination, ZCL frame)
    multicast: Vec<(Destination, Vec<u8>)>,
}

impl Sleepy {
    pub(crate) fn link(&self) -> Link {
        Link::new(Box::new(self.clone()), None)
    }

    pub(crate) fn wake(&self, awake: bool) {
        *self.awake.lock() = awake;
    }

    /// The ZCL frames delivered so far.
    pub(crate) fn take_delivered(&self) -> Vec<Vec<u8>> {
        let delivered = self.take_delivered_to().into_iter();
        delivered.map(|(_, frame)| frame).collect()
    }

    /// The ZCL frames delivered so far, with their destination endpoints.
    pub(crate) fn take_delivered_to(&self) -> Vec<(u8, Vec<u8>)> {
        let delivered = self.take_delivered_from().into_iter();
        delivered.map(|(_, to, frame)| (to, frame)).collect()
    }

    /// The ZCL frames delivered so far, with their source and destination endpoints.
    pub(crate) fn take_delivered_from(&self) -> Vec<(u8, u8, Vec<u8>)> {
        std::mem::take(&mut self.frames.lock().delivered)
    }

    /// The ZCL frames sent to groups or broadcast so far, with their destinations.
    pub(crate) fn take_multicast(&self) -> Vec<(Destination, Vec<u8>)> {
        std::mem::take(&mut self.frames.lock().multicast)
    }
}

impl Adapter for Sleepy {
    fn info(&self) -> &NetworkInfo {
        static INFO: std::sync::OnceLock<NetworkInfo> = std::sync::OnceLock::new();
        INFO.get_or_init(network)
    }
    fn start_result(&self) -> StartResult {
        StartResult::Resumed
    }
    fn send_unicast<'a>(
        &'a self,
        frame: Unicast<'a>,
    ) -> BoxFuture<'a, adapter::AdapterResult<adapter::Delivery>> {
        let awake = *self.awake.lock();
        if awake {
            let delivered = (
                frame.src_endpoint,
                frame.dst_endpoint,
                frame.payload.to_vec(),
            );
            self.frames.lock().delivered.push(delivered);
        }
        Box::pin(async move {
            if !awake {
                let e = anyhow::anyhow!("Data request failed with error: 'MAC_NO_ACK' (0xe9)");
                return Err(e.into());
            }
            Ok(adapter::Delivery::default())
        })
    }
    fn send_multicast<'a>(
        &'a self,
        frame: Multicast<'a>,
    ) -> BoxFuture<'a, adapter::AdapterResult<()>> {
        let sent = (frame.destination, frame.payload.to_vec());
        self.frames.lock().multicast.push(sent);
        Box::pin(async { Ok(()) })
    }
    fn permit_join(&self, _: u8, _: JoinScope) -> BoxFuture<'_, adapter::AdapterResult<()>> {
        Box::pin(async { Ok(()) })
    }
    fn add_install_code(
        &self,
        _: Ieee,
        _: Vec<u8>,
        _: bool,
    ) -> BoxFuture<'_, adapter::AdapterResult<()>> {
        Box::pin(async { Ok(()) })
    }
    fn backup(&self, _: Vec<Ieee>) -> BoxFuture<'_, adapter::AdapterResult<CoordinatorBackup>> {
        Box::pin(async { Err(anyhow::anyhow!("no backup").into()) })
    }
}

/// The host of a [`test_core`]: devices are named by their address, a published update is
/// merged into the entity's state, joins are accepted.
pub(crate) struct TestHost {
    store: Arc<DeviceStore>,
    options: Mutex<HashMap<Ieee, Arc<TestOptions>>>,
    states: Mutex<HashMap<EntityId, Arc<Payload>>>,
    published: Mutex<Vec<(EntityId, Payload)>>,
    /// The devices of the updates published as received ([`Host::publish_received`])
    received: Mutex<Vec<Ieee>>,
    elapsed: Mutex<Vec<(Ieee, bool, bool)>>,
    rejected: Mutex<Vec<Ieee>>,
    left: Mutex<Vec<Ieee>>,
    events: Mutex<Vec<CoreEvent>>,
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
            received: Mutex::default(),
            elapsed: Mutex::default(),
            rejected: Mutex::default(),
            left: Mutex::default(),
            events: Mutex::default(),
        }
    }

    /// The devices that left (the application would forget them), in order.
    pub(crate) fn left(&self) -> Vec<Ieee> {
        self.left.lock().clone()
    }

    /// `passlist` / `blocklist` reject the device from now on.
    pub(crate) fn reject(&self, ieee: Ieee) {
        self.rejected.lock().push(ieee);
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

    /// The devices whose updates were published as received since the last call, in order.
    pub(crate) fn take_received(&self) -> Vec<Ieee> {
        std::mem::take(&mut *self.received.lock())
    }

    /// The events the core emitted since the last call, in order.
    pub(crate) fn take_events(&self) -> Vec<CoreEvent> {
        std::mem::take(&mut *self.events.lock())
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

    fn converter_context(&self, id: EntityId) -> ConverterContext {
        let options = match id {
            EntityId::Device(ieee) => self.device_options(ieee),
            EntityId::Group(_) => Arc::new(TestOptions::default()),
        };
        ConverterContext {
            options,
            state: self.state(id),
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

    fn cache_state(&self, id: EntityId, update: Payload) {
        let mut states = self.states.lock();
        Arc::make_mut(states.entry(id).or_default()).extend(update);
    }

    fn publish_received(&self, ieee: Ieee, update: Payload) {
        self.received.lock().push(ieee);
        self.publish_state(EntityId::Device(ieee), update);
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

    fn accepts_joining(&self, ieee: Ieee) -> bool {
        !self.rejected.lock().contains(&ieee)
    }

    fn device_joined(&self, _: Ieee) {}

    fn device_left(&self, ieee: Ieee) {
        self.left.lock().push(ieee);
        self.states.lock().remove(&EntityId::Device(ieee));
    }

    fn emit(&self, event: CoreEvent) {
        self.events.lock().push(event);
    }

    fn changed(&self, _: Changed) {}
}
