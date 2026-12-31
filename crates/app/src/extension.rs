//! The extensions' host (zigbee2mqtt's `lib/extension/*`, the ones above the bridge API):
//! availability, OTA updates, Home Assistant discovery.
//!
//! An [`Extension`] is one task that owns its state ([`Extensions::spawn`] runs it). Its
//! [`ExtensionCx`] is all it sees of the application: snapshots of devices, groups and state,
//! the settings, executing actions, emitting [`AppEvent`]s, and spawning tasks of its own,
//! which [`Extensions::stop`] cancels and waits for at shutdown. Extensions are spawned early,
//! so they miss no event, and wait for [`Extensions::start`] (zigbee2mqtt starts them once the
//! network is up) through [`ExtensionCx::started`].

use std::sync::Arc;
use std::time::Duration;

use anyhow::Result;
use parking_lot::Mutex;
use tokio::sync::watch;
use tokio::task::{AbortHandle, JoinHandle};

use super::{App, AppEvent, Events, GroupInfo};
use crate::config::{DeviceSettings, Settings};
use devices::{Action, Definition, Payload};
use model::database::{Change, DeviceRecord, SceneInfo};
use model::tasks::Tasks;
use protocol::types::Ieee;
use protocol::zcl::SendPolicy;

/// A zigbee2mqtt extension: one task owning its state (see [`super::availability`]).
pub trait Extension: Send + 'static {
    /// For the logs (a lagging subscriber, tasks that did not end).
    const NAME: &'static str;

    /// Called when it is spawned, before any event and before the bridge publishes the cached
    /// states (zigbee2mqtt `start` work that must come first).
    fn init(&mut self, _cx: &ExtensionCx) {}

    /// Runs until the extension's tasks are cancelled (or its events end).
    fn run(self, cx: ExtensionCx, events: Events) -> impl Future<Output = ()> + Send;
}

/// Starts the extensions and stops them at shutdown.
pub struct Extensions {
    app: Arc<App>,
    tasks: Tasks,
    running: Mutex<Vec<(&'static str, Tasks)>>,
    started: watch::Sender<bool>,
}

impl Extensions {
    /// The extensions' tasks are children of `tasks`.
    pub fn new(app: Arc<App>, tasks: Tasks) -> Self {
        Self {
            app,
            tasks,
            running: Mutex::default(),
            started: watch::Sender::new(false),
        }
    }

    /// Runs `extension`; it gets every event from now on.
    pub fn spawn<E: Extension>(&self, mut extension: E) {
        let (cx, events) = self.context(E::NAME);
        extension.init(&cx);
        cx.spawn(extension.run(cx.clone(), events));
    }

    /// The context of an extension `name` that runs as tasks of its own, and its events from
    /// now on.
    pub fn context(&self, name: &'static str) -> (ExtensionCx, Events) {
        let tasks = self.tasks.child();
        self.running.lock().push((name, tasks.clone()));
        let cx = ExtensionCx {
            app: self.app.clone(),
            tasks,
            started: self.started.subscribe(),
        };
        (cx, self.app.subscribe(name))
    }

    /// The network is up and the devices are started: the extensions start (zigbee2mqtt
    /// `startExtension`), see [`ExtensionCx::started`].
    pub fn start(&self) {
        self.started.send_replace(true);
    }

    /// Cancels every extension, then waits up to `deadline` for each one's tasks.
    pub async fn stop(&self, deadline: Duration) {
        let started = std::mem::take(&mut *self.running.lock());
        for (_, tasks) in &started {
            tasks.cancel();
        }
        for (name, tasks) in &started {
            tasks
                .stop(&format!("tasks of the {name} extension"), deadline)
                .await;
        }
    }
}

/// What an extension sees of the application.
#[derive(Clone)]
pub struct ExtensionCx {
    app: Arc<App>,
    tasks: Tasks,
    started: watch::Receiver<bool>,
}

impl ExtensionCx {
    /// Returns once the extensions are started ([`Extensions::start`]).
    pub async fn started(&self) {
        let mut started = self.started.clone();
        // the sender lives as long as the extensions: an error means shutdown
        if started.wait_for(|s| *s).await.is_err() {
            std::future::pending::<()>().await;
        }
    }

    /// Emits an event of the application (for the bridge, the other extensions).
    pub fn emit(&self, event: AppEvent) {
        self.app.emit(event);
    }

    /// The pause to make where zigbee2mqtt makes `pause` (shorter in tests).
    pub fn pause(&self, pause: Duration) -> Duration {
        self.app.zigbee().pace().of(pause)
    }

    // --- tasks ------------------------------------------------------------------------------

    /// Spawns a task of the extension, cancelled when it stops.
    pub fn spawn<F>(&self, task: F) -> JoinHandle<()>
    where
        F: Future<Output = ()> + Send + 'static,
    {
        self.tasks.spawn(task)
    }

    /// zigbee2mqtt `setTimeout`: runs `f` after `ms` milliseconds (clamped like `setTimeout`)
    /// unless the handle is aborted first.
    pub fn after(&self, ms: f64, f: impl Future<Output = ()> + Send + 'static) -> AbortHandle {
        let delay = protocol::js::timer_delay(ms);
        self.spawn(async move {
            tokio::time::sleep(delay).await;
            f.await;
        })
        .abort_handle()
    }

    // --- reading ----------------------------------------------------------------------------

    /// The settings now: read them where they are used, so a change applies right away.
    pub fn settings(&self) -> Arc<Settings> {
        self.app.settings().borrow().clone()
    }

    pub fn device(&self, ieee: Ieee) -> Option<Arc<DeviceRecord>> {
        self.app.zigbee().device(ieee)
    }

    pub fn devices(&self) -> Vec<Arc<DeviceRecord>> {
        self.app.zigbee().devices()
    }

    pub fn friendly_name(&self, ieee: Ieee) -> String {
        self.app.friendly_name(ieee)
    }

    pub fn device_settings(&self, ieee: Ieee) -> Arc<DeviceSettings> {
        self.app.device_settings(ieee)
    }

    pub fn definition_for(&self, dev: &DeviceRecord) -> Option<Arc<Definition>> {
        self.app.zigbee().definition_for(dev)
    }

    /// The definition's `overrideHaDiscoveryPayload` applied to a discovery payload.
    pub fn override_ha_discovery(
        &self,
        def: &Definition,
        payload: &mut Payload,
        options: &Payload,
    ) -> Result<()> {
        (self.app.zigbee().registry()).override_ha_discovery(def, payload, options)
    }

    /// Configured groups with their members.
    pub fn groups(&self) -> Vec<GroupInfo> {
        self.app.groups()
    }

    /// The scenes of a group stored with its member endpoints.
    pub fn group_scenes(&self, id: u16) -> Vec<SceneInfo> {
        self.app.zigbee().group_scenes(id)
    }

    /// Cached state of a group.
    pub fn group_state(&self, id: u16) -> Arc<Payload> {
        self.app.group_state(id)
    }

    /// Cached state of a device.
    pub fn state(&self, ieee: Ieee) -> Arc<Payload> {
        self.app.state(ieee)
    }

    // --- changing ---------------------------------------------------------------------------

    /// Merges `update` into the group state and publishes it.
    pub fn publish_group_state(&self, id: u16, update: Payload) {
        self.app.publish_group_state(id, update);
    }

    /// Merges `update` into the device state and publishes it.
    pub fn publish_state(&self, ieee: Ieee, update: Payload) {
        self.app.publish_state(ieee, update);
    }

    /// [`App::publish_cached_states`]
    pub fn publish_cached_states(&self) {
        self.app.publish_cached_states();
    }

    /// Changes the state of every device in place, without publishing it.
    pub fn edit_states(&self, f: impl FnMut(&mut Payload)) {
        self.app.edit_states(f);
    }

    /// Changes the state of one device in place, without publishing it.
    pub fn edit_state(&self, ieee: Ieee, f: impl FnOnce(&mut Payload)) {
        self.app.edit_state(ieee, f);
    }

    /// Changes a device in the database, written as soon as `change` asks for.
    pub fn update_device<R>(
        &self,
        ieee: Ieee,
        change: Change,
        f: impl FnOnce(&mut DeviceRecord) -> R,
    ) -> Option<R> {
        self.app.zigbee().update_device(ieee, change, f)
    }

    /// zigbee2mqtt `eventBus.emitReconfigure`, see [`zigbee::Zigbee::reconfigure`].
    pub fn reconfigure(&self, ieee: Ieee) {
        self.app.zigbee().reconfigure(ieee);
    }

    // --- Zigbee -----------------------------------------------------------------------------

    /// `convertGet` of the converter handling `key`.
    pub fn get_actions(&self, ieee: Ieee, key: &str) -> Result<Vec<Action>> {
        Ok(self.app.get_actions(ieee, key)?)
    }

    pub async fn execute(&self, ieee: Ieee, action: &Action) -> Result<()> {
        self.app.zigbee().execute(ieee, action).await?;
        Ok(())
    }

    /// See [`zigbee::Zigbee::ping`].
    pub async fn ping(&self, ieee: Ieee, disable_recovery: bool) -> Result<()> {
        Ok(self.app.zigbee().ping(ieee, disable_recovery).await?)
    }

    /// A cluster specific server -> client command, see
    /// [`zigbee::Zigbee::send_zcl_response`].
    #[expect(
        clippy::too_many_arguments,
        reason = "the arguments of zigbee::Zigbee::send_zcl_response"
    )]
    pub async fn send_zcl_response(
        &self,
        nwk: u16,
        endpoint: u8,
        cluster: u16,
        command: u8,
        tsn: Option<u8>,
        payload: Vec<u8>,
        send_policy: Option<SendPolicy>,
    ) -> Result<()> {
        (self.app.zigbee())
            .send_zcl_response(nwk, endpoint, cluster, command, tsn, payload, send_policy)
            .await?;
        Ok(())
    }

    pub async fn send_default_response(
        &self,
        nwk: u16,
        endpoint: u8,
        cluster: u16,
        command: u8,
        tsn: u8,
        status: u8,
    ) -> Result<()> {
        (self.app.zigbee())
            .send_default_response(nwk, endpoint, cluster, command, tsn, status)
            .await?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicBool, Ordering};

    use super::*;
    use crate::test_support::controller_with;

    /// `stop` ends every extension's tasks, its pending `setTimeout`s included.
    #[tokio::test(start_paused = true)]
    async fn stop_ends_the_tasks_and_timeouts_of_every_extension() {
        let app = controller_with("extensions", "homeassistant:\n  enabled: false\n", &[]);
        let extensions = Extensions::new(app, Tasks::new());
        let fired = Arc::new(AtomicBool::new(false));
        let (a, _) = extensions.context("a");
        let (b, _) = extensions.context("b");
        let looping = a.spawn(std::future::pending());
        let flag = fired.clone();
        b.after(60_000.0, async move { flag.store(true, Ordering::SeqCst) });

        extensions.stop(Duration::from_secs(1)).await;
        assert!(looping.is_finished());
        tokio::time::sleep(Duration::from_secs(120)).await;
        assert!(
            !fired.load(Ordering::SeqCst),
            "a cancelled timeout never fires"
        );
    }
}
