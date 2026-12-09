//! The extensions' host (zigbee2mqtt's `lib/extension/*`, the ones above the bridge API):
//! availability, OTA updates, Home Assistant discovery.
//!
//! An extension gets an [`ExtensionCx`] and its [`Events`] from [`Extensions::start`]. The
//! context is all it sees of the application: snapshots of devices, groups and state, the
//! settings, executing actions, and spawning tasks of its own, which [`Extensions::stop`]
//! cancels and waits for at shutdown.

use std::sync::Arc;
use std::time::Duration;

use anyhow::Result;
use parking_lot::Mutex;
use tokio::task::{AbortHandle, JoinHandle};

use super::{App, Events, GroupInfo};
use crate::config::{DeviceSettings, Settings};
use crate::database::{Change, DeviceRecord, SceneInfo};
use crate::devices::{Action, Definition, Payload};
use crate::tasks::Tasks;
use crate::types::Ieee;

/// `setTimeout`'s upper bound, which zigbee2mqtt's delays are clamped to.
const MAX_TIMEOUT_MS: f64 = 2_147_483_647.0;

/// Starts the extensions and stops them at shutdown.
pub struct Extensions {
    app: Arc<App>,
    tasks: Tasks,
    started: Mutex<Vec<(&'static str, Tasks)>>,
}

impl Extensions {
    /// The extensions' tasks are children of `tasks`.
    pub fn new(app: Arc<App>, tasks: Tasks) -> Self {
        Self {
            app,
            tasks,
            started: Mutex::default(),
        }
    }

    /// The context of a new extension, and its events from now on.
    pub fn start(&self, name: &'static str) -> (ExtensionCx, Events) {
        let tasks = self.tasks.child();
        self.started.lock().push((name, tasks.clone()));
        let cx = ExtensionCx {
            app: self.app.clone(),
            tasks,
        };
        (cx, self.app.subscribe(name))
    }

    /// Cancels every extension, then waits up to `deadline` for each one's tasks.
    pub async fn stop(&self, deadline: Duration) {
        let started = std::mem::take(&mut *self.started.lock());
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
}

impl ExtensionCx {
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
    #[expect(
        clippy::cast_possible_truncation,
        reason = "the delay is clamped to the setTimeout maximum first"
    )]
    pub fn after(&self, ms: f64, f: impl Future<Output = ()> + Send + 'static) -> AbortHandle {
        let ms = ms.clamp(0.0, MAX_TIMEOUT_MS) as u64;
        self.spawn(async move {
            tokio::time::sleep(Duration::from_millis(ms)).await;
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

    /// zigbee2mqtt `eventBus.emitReconfigure`, see [`crate::core::Zigbee::reconfigure`].
    pub fn reconfigure(&self, ieee: Ieee) {
        self.app.zigbee().reconfigure(ieee);
    }

    // --- Zigbee -----------------------------------------------------------------------------

    /// `convertGet` of the converter handling `key`.
    pub fn get_actions(&self, ieee: Ieee, key: &str) -> Result<Vec<Action>> {
        Ok(self.app.get_actions(ieee, key)?)
    }

    pub async fn execute(&self, ieee: Ieee, action: &Action) -> Result<()> {
        Ok(self.app.zigbee().execute(ieee, action).await?)
    }

    /// A cluster specific server -> client command, see
    /// [`crate::core::Zigbee::send_zcl_response`].
    pub async fn send_zcl_response(
        &self,
        nwk: u16,
        endpoint: u8,
        cluster: u16,
        command: u8,
        tsn: Option<u8>,
        payload: Vec<u8>,
    ) -> Result<()> {
        (self.app.zigbee())
            .send_zcl_response(nwk, endpoint, cluster, command, tsn, payload)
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
    ) -> Result<()> {
        (self.app.zigbee())
            .send_default_response(nwk, endpoint, cluster, command, tsn)
            .await?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicBool, Ordering};

    use super::*;
    use crate::app::test_support::controller_with;

    /// `stop` ends every extension's tasks, its pending `setTimeout`s included.
    #[tokio::test(start_paused = true)]
    async fn stop_ends_the_tasks_and_timeouts_of_every_extension() {
        let app = controller_with("extensions", "homeassistant: false\n", &[]);
        let extensions = Extensions::new(app, Tasks::new());
        let fired = Arc::new(AtomicBool::new(false));
        let (a, _) = extensions.start("a");
        let (b, _) = extensions.start("b");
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
