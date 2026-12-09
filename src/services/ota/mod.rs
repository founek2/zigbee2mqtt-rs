//! Over-the-air firmware updates — port of zigbee-herdsman's OTA (`controller/helpers/ota.ts`,
//! `Device.checkOta` / `updateOta`) and zigbee2mqtt's `otaUpdate` extension.
//!
//! * Images come from the zigbee-OTA index (`index.json`, `index1.json` for downgrades) and an
//!   optional own index (`ota.zigbee_ota_override_index_location`) whose entries win; a request
//!   can also name an index or image file (`url`) or carry the image (`hex`).
//! * Updates run on request (`bridge/request/device/ota_update/update`), or when the device next
//!   asks for an image after `ota_update/schedule`; `check` asks the device for its version
//!   (Image Notify -> Query Next Image Request) and looks for a newer image.
//! * Queries a device sends on its own are answered with `NO_IMAGE_AVAILABLE`; with
//!   `ota.disable_automatic_update_check: false` they also trigger a check (at most every
//!   `update_check_interval` minutes).
//! * The device state carries `update: {state, installed_version, latest_version, ...}` like zigbee2mqtt.

mod image;
mod index;
mod request;
mod session;

use parking_lot::Mutex;
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use anyhow::{Context, Result, anyhow, bail};
use serde_json::{Value as Json, json};
use tokio::sync::{mpsc, oneshot};

pub use image::{Image, parse_image, validate_firmware};
pub use index::{Current, ImageMeta, Source, find_image};
pub use request::OtaError;

use super::DeviceIo;
use crate::app::App;
use crate::core::{ControllerEvent, Events, OtaFrame};
use crate::database::DeviceRecord;
use crate::devices::{Fields, OtaExtraMetas, Payload, PayloadExt};
use crate::protocol::ota::{CLUSTER, cmd, status};
use crate::tasks::Tasks;
use crate::types::Ieee;
use crate::util::now_ms;

/// Transfer parameters (`OtaDataSettings`).
#[derive(Debug, Clone, Copy)]
pub struct DataSettings {
    pub request_timeout: Duration,
    pub response_delay: Duration,
    pub base_size: u8,
}

/// Result of a check (`OtaUpdateAvailableResult`).
#[derive(Debug, Clone)]
pub struct Check {
    pub available: bool,
    pub current: Current,
    pub meta: Option<ImageMeta>,
}

enum UpdateState<'a> {
    Idle,
    Available,
    Scheduled,
    Updating,
    Checked(&'a Check),
}

/// genOta commands of a device in a check / update waiting to be handled: a device sends one
/// request and waits for the answer, so a few are plenty.
const FRAMES_QUEUED: usize = 16;

pub struct Ota<C: DeviceIo = Arc<App>> {
    io: C,
    data_dir: PathBuf,
    /// devices with a check / update in progress
    in_progress: Mutex<HashSet<Ieee>>,
    /// receivers of genOta commands of devices in a check / update
    waiters: Mutex<HashMap<Ieee, mpsc::Sender<OtaFrame>>>,
    abort: Mutex<HashSet<Ieee>>,
    announce: Mutex<HashMap<Ieee, oneshot::Sender<()>>>,
    last_checked: Mutex<HashMap<Ieee, i64>>,
    /// The service's tasks, cancelled at shutdown
    tasks: Tasks,
}

/// Marks a device busy; released on drop.
struct Busy<'a, C: DeviceIo> {
    ota: &'a Ota<C>,
    ieee: Ieee,
}

impl<C: DeviceIo> Drop for Busy<'_, C> {
    fn drop(&mut self) {
        self.ota.in_progress.lock().remove(&self.ieee);
        self.ota.waiters.lock().remove(&self.ieee);
        self.ota.abort.lock().remove(&self.ieee);
    }
}

/// Endpoint of the device with the OTA client cluster (genOta output cluster).
pub(super) fn ota_endpoint(dev: &DeviceRecord) -> Result<u8> {
    dev.endpoints
        .values()
        .find(|e| e.out_cluster_list.contains(&CLUSTER))
        .map(|e| e.ep_id)
        .ok_or_else(|| {
            anyhow!(
                "No endpoint found with OTA cluster support for {}",
                dev.ieee_addr
            )
        })
}

pub(super) async fn next_frame(
    rx: &mut mpsc::Receiver<OtaFrame>,
    commands: &[u8],
    timeout: Duration,
) -> Result<OtaFrame> {
    let wait = async {
        loop {
            match rx.recv().await {
                Some(f) if commands.contains(&f.command) => return Ok(f),
                Some(_) => continue,
                None => bail!("OTA session closed"),
            }
        }
    };
    tokio::time::timeout(timeout, wait)
        .await
        .map_err(|_| anyhow!("timeout"))?
}

impl<C: DeviceIo> Ota<C> {
    /// Creates the service and follows the controller `events`. After a restart nothing is
    /// updating any more: progress is dropped from the device states, `updating` -> `idle`.
    pub fn spawn(io: C, data_dir: &Path, mut events: Events, tasks: Tasks) -> Arc<Self> {
        io.edit_states(|state| {
            if let Some(Json::Object(update)) = state.get_mut("update") {
                update.remove("progress");
                update.remove("remaining");
                if update.get_str("state") == Some("updating") {
                    update.set("state", "idle");
                }
            }
        });
        let this = Arc::new(Self {
            io,
            data_dir: data_dir.to_path_buf(),
            in_progress: Mutex::default(),
            waiters: Mutex::default(),
            abort: Mutex::default(),
            announce: Mutex::default(),
            last_checked: Mutex::default(),
            tasks,
        });
        let service = this.clone();
        this.tasks.spawn(async move {
            while let Some(event) = events.recv().await {
                match event {
                    ControllerEvent::OtaCommand { ieee, frame } => {
                        service.on_device_command(ieee, frame);
                    }
                    ControllerEvent::DeviceAnnounced { ieee, .. } => service.on_announce(ieee),
                    _ => {}
                }
            }
        });
        this
    }

    fn busy(&self, ieee: Ieee) -> Option<(Busy<'_, C>, mpsc::Receiver<OtaFrame>)> {
        if !self.in_progress.lock().insert(ieee) {
            return None;
        }
        let (tx, rx) = mpsc::channel(FRAMES_QUEUED);
        self.waiters.lock().insert(ieee, tx);
        Some((Busy { ota: self, ieee }, rx))
    }

    pub fn in_progress(&self, ieee: Ieee) -> bool {
        self.in_progress.lock().contains(&ieee)
    }

    async fn send(
        &self,
        dev: &DeviceRecord,
        endpoint: u8,
        command: u8,
        tsn: Option<u8>,
        payload: Vec<u8>,
    ) -> Result<()> {
        self.io
            .send_zcl_response(dev.nwk_addr, endpoint, CLUSTER, command, tsn, payload)
            .await
    }

    fn device(&self, ieee: Ieee) -> Result<Arc<DeviceRecord>> {
        self.io
            .device(ieee)
            .ok_or_else(|| anyhow!("device {ieee} not found"))
    }

    /// Called for every genOta command a device sends (client -> server).
    fn on_device_command(self: &Arc<Self>, ieee: Ieee, frame: OtaFrame) {
        if let Some(tx) = self.waiters.lock().get(&ieee) {
            // the device repeats a request that gets no answer
            if let Err(mpsc::error::TrySendError::Full(_)) = tx.try_send(frame) {
                tracing::warn!("OTA of {ieee}: a request is dropped, the update falls behind");
            }
            return;
        }
        if frame.command == cmd::QUERY_NEXT_IMAGE_REQUEST {
            let (this, ieee) = (self.clone(), ieee);
            self.tasks.spawn(async move {
                if let Err(e) = this.on_query(ieee, frame).await {
                    tracing::debug!("OTA query of {ieee}: {e:#}");
                }
            });
        }
    }

    /// Called on a device announce (end of an update).
    fn on_announce(&self, ieee: Ieee) {
        if let Some(tx) = self.announce.lock().remove(&ieee) {
            let _ = tx.send(());
        }
    }

    /// A Query Next Image Request outside of a check / update (zigbee2mqtt `onZigbeeEvent`).
    async fn on_query(&self, ieee: Ieee, frame: OtaFrame) -> Result<()> {
        let dev = self.device(ieee)?;
        let Some(def) = self.io.definition_for(&dev) else {
            return Ok(());
        };
        let Some((_busy, mut rx)) = self.busy(ieee) else {
            return Ok(());
        };
        let name = self.io.friendly_name(ieee);
        tracing::debug!("Device '{name}' requested OTA");
        // a custom source overrides the definition's `ota`
        if let Some(source) = dev
            .scheduled_ota
            .as_ref()
            .filter(|s| s.url.is_some() || def.ota.is_some())
        {
            self.run_scheduled(ieee, &name, source, frame, &mut rx)
                .await;
            return Ok(());
        }
        if let Some(extra) = &def.ota
            && self.automatic_check_due(ieee)
        {
            self.last_checked.lock().insert(ieee, now_ms());
            match Current::parse(&frame.payload) {
                Ok(current) => match self
                    .check_current(&Source::default(), &current, &dev, extra)
                    .await
                {
                    Ok(check) => {
                        if check.available {
                            tracing::info!("OTA update available for '{name}'");
                        }
                        self.publish_update(ieee, UpdateState::Checked(&check), None, None);
                    }
                    Err(e) => {
                        tracing::debug!(
                            "Failed to check if OTA update available for '{name}' ({e:#})"
                        );
                        self.publish_update(ieee, UpdateState::Idle, None, None);
                    }
                },
                Err(e) => tracing::debug!("Invalid OTA query of '{name}': {e:#}"),
            }
        }
        // stops the device from requesting OTAs
        self.send(
            &dev,
            frame.endpoint,
            cmd::QUERY_NEXT_IMAGE_RESPONSE,
            Some(frame.tsn),
            vec![status::NO_IMAGE_AVAILABLE],
        )
        .await?;
        tracing::debug!("Responded to OTA request of '{name}' with 'NO_IMAGE_AVAILABLE'");
        Ok(())
    }

    /// zigbee2mqtt `onZigbeeEvent`: a query starts a check unless automatic checks are disabled
    /// (`ota.disable_automatic_update_check`, also per device) or the last one is less than
    /// `ota.update_check_interval` minutes ago. The settings are read now.
    fn automatic_check_due(&self, ieee: Ieee) -> bool {
        let device_disabled = self
            .io
            .device_settings(ieee)
            .options
            .get_bool("disable_automatic_update_check");
        let ota = &self.io.settings().ota;
        if ota.disable_automatic_update_check || device_disabled.unwrap_or(false) {
            return false;
        }
        let interval_ms = ota.update_check_interval * 60_000.0;
        self.last_checked
            .lock()
            .get(&ieee)
            .is_none_or(|t| (now_ms() - t) as f64 > interval_ms)
    }

    /// The scheduled update, answering the device's query `frame`. It stays scheduled until an
    /// update succeeds (herdsman), so a failed one is retried on the next query.
    async fn run_scheduled(
        &self,
        ieee: Ieee,
        name: &str,
        source: &Source,
        frame: OtaFrame,
        rx: &mut mpsc::Receiver<OtaFrame>,
    ) {
        tracing::info!("Updating '{name}' to latest firmware");
        let settings = self.data_settings(&Json::Null);
        match self.update(ieee, source, settings, rx, Some(frame)).await {
            Ok((_, Some(_))) => tracing::info!("Finished update of '{name}'"),
            Ok((_, None)) => {
                tracing::info!("No OTA image currently available for '{name}'. Unscheduled.");
            }
            Err(e) => {
                tracing::debug!(
                    "OTA update of '{name}' failed ({e:#}). Retry scheduled for next request."
                );
                self.publish_update(ieee, UpdateState::Scheduled, None, None);
            }
        }
    }

    /// `#notifyOta`: Image Notify, then wait (60 s) for the device's Query Next Image Request.
    async fn notify(
        &self,
        dev: &DeviceRecord,
        endpoint: u8,
        rx: &mut mpsc::Receiver<OtaFrame>,
    ) -> Result<(Current, OtaFrame)> {
        self.send(dev, endpoint, cmd::IMAGE_NOTIFY, None, vec![0x00, 100])
            .await
            .context("Device didn't respond to OTA request")?;
        let frame = next_frame(
            rx,
            &[cmd::QUERY_NEXT_IMAGE_REQUEST],
            Duration::from_secs(60),
        )
        .await
        .map_err(|_| anyhow!("Device didn't respond to OTA request"))?;
        Ok((Current::parse(&frame.payload)?, frame))
    }

    /// `checkOta` for a known current version.
    async fn check_current(
        &self,
        source: &Source,
        current: &Current,
        dev: &DeviceRecord,
        extra: &OtaExtraMetas,
    ) -> Result<Check> {
        tracing::debug!(
            "Checking OTA {} {} image availability, current={current:?}",
            dev.ieee_addr,
            if source.downgrade {
                "downgrade"
            } else {
                "upgrade"
            }
        );
        let override_index = self
            .io
            .settings()
            .ota
            .zigbee_ota_override_index_location
            .clone();
        let images = index::get_index(&self.data_dir, override_index.as_deref(), source).await?;
        let Some(meta) = find_image(&images, current, dev, extra).cloned() else {
            return Ok(Check {
                available: false,
                current: *current,
                meta: None,
            });
        };
        let version = meta.file_version.unwrap_or(0);
        let available = meta.force == Some(true)
            || if source.downgrade {
                current.file_version > version
            } else {
                current.file_version < version
            };
        Ok(Check {
            available,
            current: *current,
            meta: Some(meta),
        })
    }

    /// `#getEntityPublishPayload`: publishes `update` in the device state.
    #[expect(
        clippy::cast_possible_truncation,
        reason = "the remaining time is published in whole seconds"
    )]
    fn publish_update(
        &self,
        ieee: Ieee,
        state: UpdateState,
        progress: Option<f64>,
        remaining: Option<f64>,
    ) {
        let previous = self
            .io
            .state(ieee)
            .get("update")
            .cloned()
            .unwrap_or(Json::Null);
        let keep = |k: &str| previous.get(k).cloned().unwrap_or(Json::Null);
        let mut update = match state {
            UpdateState::Checked(check) => json!({
                "state": if check.available { "available" } else { "idle" },
                "installed_version": check.current.file_version,
                "latest_version": check.meta.as_ref().and_then(|m| m.file_version).unwrap_or(check.current.file_version),
                "latest_source": check.meta.as_ref().map(|m| m.url.clone()),
                "latest_release_notes": check.meta.as_ref().and_then(|m| m.release_notes.clone()),
            }),
            other => json!({
                "state": match other { UpdateState::Available => "available", UpdateState::Scheduled => "scheduled", UpdateState::Updating => "updating", _ => "idle" },
                "installed_version": keep("installed_version"),
                "latest_version": keep("latest_version"),
                "latest_source": keep("latest_source"),
                "latest_release_notes": keep("latest_release_notes"),
            }),
        };
        // `#removeProgressAndRemainingFromState`: the cached state is merged deeply, so a
        // finished / checked / aborted update must drop the progress explicitly
        if progress.is_none() {
            self.io.edit_state(ieee, |s| {
                if let Some(Json::Object(u)) = s.get_mut("update") {
                    u.remove("progress");
                    u.remove("remaining");
                }
            });
        }
        if let Some(p) = progress {
            update["progress"] = crate::devices::number_json(p);
        }
        if let Some(r) = remaining {
            update["remaining"] = json!(r.round() as i64);
        }
        self.io
            .publish_state(ieee, Payload::from_iter([("update".to_string(), update)]));
    }

    /// `checkOta` with Image Notify; the query is answered with `NO_IMAGE_AVAILABLE`.
    async fn check(
        &self,
        ieee: Ieee,
        source: &Source,
        rx: &mut mpsc::Receiver<OtaFrame>,
    ) -> Result<Check> {
        let dev = self.device(ieee)?;
        let extra = self
            .io
            .definition_for(&dev)
            .and_then(|d| d.ota.clone())
            .unwrap_or_default();
        let endpoint = ota_endpoint(&dev)?;
        let (current, query) = self.notify(&dev, endpoint, rx).await?;
        self.send(
            &dev,
            query.endpoint,
            cmd::QUERY_NEXT_IMAGE_RESPONSE,
            Some(query.tsn),
            vec![status::NO_IMAGE_AVAILABLE],
        )
        .await?;
        self.check_current(source, &current, &dev, &extra).await
    }

    /// Downloads / reads and validates an image.
    async fn load_image(&self, location: &str, sha512: Option<&str>) -> Result<Image> {
        let bytes = index::fetch(&self.data_dir, location).await?;
        parse_image(validate_firmware(&bytes, sha512)?)
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::app::test_support::controller_with;

    /// zigbee2mqtt reads `ota.update_check_interval` on each query: a changed interval applies
    /// to the next one, and the schema doesn't mark it `requiresRestart`.
    #[tokio::test]
    async fn automatic_checks_follow_a_changed_interval() {
        // automatic checks are off by default here
        let yaml = "homeassistant: false\nota:\n  disable_automatic_update_check: false\n";
        let c = controller_with("ota-interval", yaml, &[]);
        let ota = Ota::spawn(
            c.clone(),
            &std::env::temp_dir(),
            c.subscribe("test"),
            Tasks::new(),
        );
        let ieee = Ieee(0x0012_4b00_0000_0001);
        assert!(ota.automatic_check_due(ieee), "never checked");
        ota.last_checked.lock().insert(ieee, now_ms() - 5 * 60_000);
        assert!(
            !ota.automatic_check_due(ieee),
            "checked 5 minutes ago, every 1440 minutes"
        );
        let options = json!({"ota": {"update_check_interval": 1}});
        let restart = c.apply_options(options.as_object().unwrap()).await.unwrap();
        assert!(!restart);
        assert!(ota.automatic_check_due(ieee));
        let options = json!({"ota": {"disable_automatic_update_check": true}});
        c.apply_options(options.as_object().unwrap()).await.unwrap();
        assert!(!ota.automatic_check_due(ieee));
    }
}
