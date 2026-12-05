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

use super::DeviceIo;
use crate::config::OtaSettings;
use crate::database::DeviceRecord;
use crate::devices::{OtaExtraMetas, Payload};
use crate::herdsman::{Controller, ControllerEvent, OtaFrame};
use crate::protocol::ota::{CLUSTER, cmd, status};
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

pub struct Ota<C: DeviceIo = Arc<Controller>> {
    io: C,
    settings: OtaSettings,
    data_dir: PathBuf,
    /// devices with a check / update in progress
    in_progress: Mutex<HashSet<String>>,
    /// receivers of genOta commands of devices in a check / update
    waiters: Mutex<HashMap<String, mpsc::UnboundedSender<OtaFrame>>>,
    abort: Mutex<HashSet<String>>,
    announce: Mutex<HashMap<String, oneshot::Sender<()>>>,
    last_checked: Mutex<HashMap<String, i64>>,
}

/// Marks a device busy; released on drop.
struct Busy<'a, C: DeviceIo> {
    ota: &'a Ota<C>,
    ieee: String,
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
    rx: &mut mpsc::UnboundedReceiver<OtaFrame>,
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
    pub fn spawn(
        io: C,
        settings: OtaSettings,
        data_dir: &Path,
        mut events: mpsc::UnboundedReceiver<ControllerEvent>,
    ) -> Arc<Self> {
        io.edit_states(|state| {
            if let Some(Json::Object(update)) = state.get_mut("update") {
                update.remove("progress");
                update.remove("remaining");
                if update.get("state").and_then(Json::as_str) == Some("updating") {
                    update.insert("state".into(), json!("idle"));
                }
            }
        });
        let this = Arc::new(Self {
            io,
            settings,
            data_dir: data_dir.to_path_buf(),
            in_progress: Mutex::default(),
            waiters: Mutex::default(),
            abort: Mutex::default(),
            announce: Mutex::default(),
            last_checked: Mutex::default(),
        });
        let service = this.clone();
        tokio::spawn(async move {
            while let Some(event) = events.recv().await {
                match event {
                    ControllerEvent::OtaCommand { ieee, frame } => {
                        service.on_device_command(&ieee, frame);
                    }
                    ControllerEvent::DeviceAnnounced { ieee, .. } => service.on_announce(&ieee),
                    _ => {}
                }
            }
        });
        this
    }

    fn busy(&self, ieee: &str) -> Option<(Busy<'_, C>, mpsc::UnboundedReceiver<OtaFrame>)> {
        if !self.in_progress.lock().insert(ieee.to_string()) {
            return None;
        }
        let (tx, rx) = mpsc::unbounded_channel();
        self.waiters.lock().insert(ieee.to_string(), tx);
        Some((
            Busy {
                ota: self,
                ieee: ieee.to_string(),
            },
            rx,
        ))
    }

    pub fn in_progress(&self, ieee: &str) -> bool {
        self.in_progress.lock().contains(ieee)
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

    fn device(&self, ieee: &str) -> Result<DeviceRecord> {
        self.io
            .device(ieee)
            .ok_or_else(|| anyhow!("device {ieee} not found"))
    }

    /// Called for every genOta command a device sends (client -> server).
    fn on_device_command(self: &Arc<Self>, ieee: &str, frame: OtaFrame) {
        if let Some(tx) = self.waiters.lock().get(ieee) {
            let _ = tx.send(frame);
            return;
        }
        if frame.command == cmd::QUERY_NEXT_IMAGE_REQUEST {
            let (this, ieee) = (self.clone(), ieee.to_string());
            tokio::spawn(async move {
                if let Err(e) = this.on_query(&ieee, frame).await {
                    tracing::debug!("OTA query of {ieee}: {e:#}");
                }
            });
        }
    }

    /// Called on a device announce (end of an update).
    fn on_announce(&self, ieee: &str) {
        if let Some(tx) = self.announce.lock().remove(ieee) {
            let _ = tx.send(());
        }
    }

    /// A Query Next Image Request outside of a check / update (zigbee2mqtt `onZigbeeEvent`).
    async fn on_query(&self, ieee: &str, frame: OtaFrame) -> Result<()> {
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
        if let Some(extra) = &def.ota {
            let device_disabled = self
                .io
                .device_settings(ieee)
                .options
                .get("disable_automatic_update_check")
                .and_then(Json::as_bool);
            if !self.settings.disable_automatic_update_check && !device_disabled.unwrap_or(false) {
                let interval_ms = self.settings.update_check_interval * 60_000.0;
                let due = self
                    .last_checked
                    .lock()
                    .get(ieee)
                    .is_none_or(|t| (now_ms() - t) as f64 > interval_ms);
                if due {
                    self.last_checked.lock().insert(ieee.to_string(), now_ms());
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

    /// The scheduled update, answering the device's query `frame`. It stays scheduled until an
    /// update succeeds (herdsman), so a failed one is retried on the next query.
    async fn run_scheduled(
        &self,
        ieee: &str,
        name: &str,
        source: &Source,
        frame: OtaFrame,
        rx: &mut mpsc::UnboundedReceiver<OtaFrame>,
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
        rx: &mut mpsc::UnboundedReceiver<OtaFrame>,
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
        let images = index::get_index(
            &self.data_dir,
            self.settings.zigbee_ota_override_index_location.as_deref(),
            source,
        )
        .await?;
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
        ieee: &str,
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
        ieee: &str,
        source: &Source,
        rx: &mut mpsc::UnboundedReceiver<OtaFrame>,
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
