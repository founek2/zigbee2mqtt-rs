//! Over-the-air firmware updates — port of zigbee-herdsman's OTA (`controller/helpers/ota.ts`,
//! `Device.checkOta` / `updateOta`) and zigbee2mqtt's `otaUpdate` extension.
//!
//! * Images come from the zigbee-OTA index (`index.json`, `index1.json` for downgrades) and an
//!   optional own index (`ota.zigbee_ota_override_index_location`) whose entries win; a request
//!   can also name an index or image file (`url`) or carry the image (`hex`).
//! * Updates only run on request (`bridge/request/device/ota_update/update`); `check` asks the
//!   device for its version (Image Notify -> Query Next Image Request) and looks for a newer image.
//! * Queries a device sends on its own are answered with `NO_IMAGE_AVAILABLE`; with
//!   `ota.disable_automatic_update_check: false` they also trigger a check (at most every
//!   `update_check_interval` minutes).
//! * The device state carries `update: {state, installed_version, latest_version, ...}` like zigbee2mqtt.

mod image;
mod index;

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use anyhow::{Context, Result, anyhow, bail};
use serde_json::{Value as Json, json};
use tokio::sync::{mpsc, oneshot};

use image::{BlockRequest, block, block_response, manufacturer};
pub use image::{Image, parse_image, validate_firmware};
pub use index::{Current, ImageMeta, Source, find_image};

use super::DeviceIo;
use crate::config::OtaSettings;
use crate::database::DeviceRecord;
use crate::devices::{Action, OtaExtraMetas, Payload, ZclAction};
use crate::herdsman::{Controller, ControllerEvent, OtaFrame};
use crate::protocol::ota::{CLUSTER, cmd, status};
use crate::protocol::zcl::Reader;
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
        self.ota
            .in_progress
            .lock()
            .expect("poisoned")
            .remove(&self.ieee);
        self.ota
            .waiters
            .lock()
            .expect("poisoned")
            .remove(&self.ieee);
        self.ota.abort.lock().expect("poisoned").remove(&self.ieee);
    }
}

/// Endpoint of the device with the OTA client cluster (genOta output cluster).
fn ota_endpoint(dev: &DeviceRecord) -> Result<u8> {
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

async fn next_frame(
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

fn merge(a: &mut Json, b: Json) {
    if let (Json::Object(a), Json::Object(b)) = (a, b) {
        a.extend(b);
    }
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
                        service.on_device_command(&ieee, frame)
                    }
                    ControllerEvent::DeviceAnnounced { ieee, .. } => service.on_announce(&ieee),
                    _ => {}
                }
            }
        });
        this
    }

    fn busy(&self, ieee: &str) -> Option<(Busy<'_, C>, mpsc::UnboundedReceiver<OtaFrame>)> {
        if !self
            .in_progress
            .lock()
            .expect("poisoned")
            .insert(ieee.to_string())
        {
            return None;
        }
        let (tx, rx) = mpsc::unbounded_channel();
        self.waiters
            .lock()
            .expect("poisoned")
            .insert(ieee.to_string(), tx);
        Some((
            Busy {
                ota: self,
                ieee: ieee.to_string(),
            },
            rx,
        ))
    }

    pub fn in_progress(&self, ieee: &str) -> bool {
        self.in_progress.lock().expect("poisoned").contains(ieee)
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
        if let Some(tx) = self.waiters.lock().expect("poisoned").get(ieee) {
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
        if let Some(tx) = self.announce.lock().expect("poisoned").remove(ieee) {
            let _ = tx.send(());
        }
    }

    /// A Query Next Image Request outside of a check / update (zigbee2mqtt `onZigbeeEvent`).
    async fn on_query(&self, ieee: &str, frame: OtaFrame) -> Result<()> {
        let dev = self.device(ieee)?;
        let Some(def) = self.io.definition_for(&dev) else {
            return Ok(());
        };
        let Some((_busy, _rx)) = self.busy(ieee) else {
            return Ok(());
        };
        let name = self.io.friendly_name(ieee);
        tracing::debug!("Device '{name}' requested OTA");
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
                    .expect("poisoned")
                    .get(ieee)
                    .is_none_or(|t| (now_ms() - t) as f64 > interval_ms);
                if due {
                    self.last_checked
                        .lock()
                        .expect("poisoned")
                        .insert(ieee.to_string(), now_ms());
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
                "state": match other { UpdateState::Available => "available", UpdateState::Updating => "updating", _ => "idle" },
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

    /// `updateOta` + zigbee2mqtt `#update`: returns `(from, to)` file versions, `to` is `None` when
    /// no image is available.
    async fn update(
        &self,
        ieee: &str,
        source: &Source,
        mut settings: DataSettings,
        rx: &mut mpsc::UnboundedReceiver<OtaFrame>,
    ) -> Result<(u32, Option<u32>)> {
        let dev = self.device(ieee)?;
        let name = self.io.friendly_name(ieee);
        let extra = self
            .io
            .definition_for(&dev)
            .and_then(|d| d.ota.clone())
            .unwrap_or_default();
        let endpoint = ota_endpoint(&dev)?;
        let (current, query) = self.notify(&dev, endpoint, rx).await?;

        let mut image = None;
        let mut available = false;
        match source.url.as_deref().filter(|u| !u.ends_with(".json")) {
            // an image file
            Some(url) => match self.load_image(url, None).await {
                Ok(i) => {
                    available = if source.downgrade {
                        current.file_version > i.file_version
                    } else {
                        current.file_version < i.file_version
                    };
                    image = Some(i);
                }
                Err(e) => tracing::error!(
                    "Failed to parse OTA image from '{url}' for {ieee}, aborting ({e:#})"
                ),
            },
            // an index (zigbee-OTA, or `url`)
            None => match self.check_current(source, &current, &dev, &extra).await {
                Ok(Check {
                    available: true,
                    meta: Some(meta),
                    ..
                }) => match self.load_image(&meta.url, meta.sha512.as_deref()).await {
                    Ok(i) => {
                        available = true;
                        image = Some(i);
                    }
                    Err(e) => {
                        tracing::error!("Failed to parse OTA image for {ieee}, aborting ({e:#})")
                    }
                },
                Ok(_) => tracing::info!(
                    "No OTA {} image currently available for {ieee}",
                    if source.downgrade {
                        "downgrade"
                    } else {
                        "upgrade"
                    }
                ),
                Err(e) => {
                    let _ = self
                        .send(
                            &dev,
                            query.endpoint,
                            cmd::QUERY_NEXT_IMAGE_RESPONSE,
                            Some(query.tsn),
                            vec![status::NO_IMAGE_AVAILABLE],
                        )
                        .await;
                    return Err(e);
                }
            },
        }

        // reply to the query; with an image this starts the block requests
        let reply = match (&image, available) {
            (Some(i), true) => {
                let mut p = vec![status::SUCCESS];
                p.extend_from_slice(&i.manufacturer_code.to_le_bytes());
                p.extend_from_slice(&i.image_type.to_le_bytes());
                p.extend_from_slice(&i.file_version.to_le_bytes());
                p.extend_from_slice(&i.total_size.to_le_bytes());
                p
            }
            _ => vec![status::NO_IMAGE_AVAILABLE],
        };
        self.send(
            &dev,
            query.endpoint,
            cmd::QUERY_NEXT_IMAGE_RESPONSE,
            Some(query.tsn),
            reply,
        )
        .await?;
        let (Some(image), true) = (image, available) else {
            self.publish_update(
                ieee,
                UpdateState::Checked(&Check {
                    available: false,
                    current,
                    meta: None,
                }),
                None,
                None,
            );
            return Ok((current.file_version, None));
        };

        // OtaSession: vendor specific timeouts
        match image.manufacturer_code {
            manufacturer::BOSCH => settings.request_timeout = Duration::from_secs(3600),
            manufacturer::LEGRAND => settings.request_timeout = Duration::from_secs(30 * 60),
            manufacturer::COOLKIT if image.image_type == 8199 => {
                settings.request_timeout = Duration::from_secs(3600)
            }
            _ => {}
        }
        if settings.request_timeout.is_zero() {
            settings.request_timeout = Duration::from_millis(150_000);
        }
        if settings.base_size == 0 {
            settings.base_size = 50;
        }
        let blocks = image.total_size.div_ceil(u32::from(settings.base_size));
        let per_sec = if settings.response_delay.is_zero() {
            20.0
        } else {
            1000.0 / settings.response_delay.as_millis() as f64
        };
        let estimate = f64::from(blocks) / per_sec;
        tracing::info!(
            "OTA update of '{name}' estimated at {estimate:.0} seconds ({blocks} chunks, {per_sec:.2} per second)"
        );
        self.publish_update(ieee, UpdateState::Updating, Some(0.0), Some(estimate));

        let started = Instant::now();
        let mut last_block = Instant::now() - settings.response_delay;
        let mut last_progress = Instant::now();
        let end = loop {
            let frame = next_frame(rx, &[cmd::IMAGE_BLOCK_REQUEST, cmd::IMAGE_PAGE_REQUEST, cmd::UPGRADE_END_REQUEST], settings.request_timeout)
                .await
                .map_err(|e| anyhow!("Device {ieee} did not start/finish firmware download after being notified. ({e})"))?;
            if frame.command == cmd::UPGRADE_END_REQUEST {
                break frame;
            }
            let req = BlockRequest::parse(frame.command, &frame.payload)?;
            let page_size = u32::from(req.page_size);
            let mut page_offset = 0;
            loop {
                // throttle
                let wait = settings.response_delay.saturating_sub(last_block.elapsed());
                if !wait.is_zero() {
                    tokio::time::sleep(wait).await;
                }
                last_block = Instant::now();
                if self.abort.lock().expect("poisoned").contains(ieee) {
                    let _ = self
                        .send(
                            &dev,
                            frame.endpoint,
                            cmd::IMAGE_BLOCK_RESPONSE,
                            Some(frame.tsn),
                            vec![status::ABORT],
                        )
                        .await;
                    bail!("OTA for device {ieee} was aborted");
                }
                let (offset, data) =
                    block(&image, &req, page_offset, page_size, settings.base_size);
                match self
                    .send(
                        &dev,
                        frame.endpoint,
                        cmd::IMAGE_BLOCK_RESPONSE,
                        Some(frame.tsn),
                        block_response(&req, offset, &data),
                    )
                    .await
                {
                    Ok(()) => page_offset += data.len() as u32,
                    Err(e) => tracing::debug!("Image block response failed for {ieee}: {e:#}"),
                }
                if last_progress.elapsed() > Duration::from_secs(30) {
                    let bytes_per_sec =
                        f64::from(req.file_offset) / started.elapsed().as_secs_f64();
                    if bytes_per_sec > 0.0 {
                        let percent = (f64::from(req.file_offset) / f64::from(image.total_size)
                            * 10_000.0)
                            .round()
                            / 100.0;
                        let remaining =
                            f64::from(image.total_size - req.file_offset.min(image.total_size))
                                / bytes_per_sec;
                        tracing::info!(
                            "OTA update of '{name}' at {percent}%, {remaining:.0} seconds remaining"
                        );
                        self.publish_update(
                            ieee,
                            UpdateState::Updating,
                            Some(percent),
                            Some(remaining),
                        );
                    }
                    last_progress = Instant::now();
                }
                if page_size == 0 || page_offset >= page_size || data.is_empty() {
                    break;
                }
            }
        };

        let end_status = Reader::new(&end.payload).u8().unwrap_or(0xff);
        if end_status != status::SUCCESS {
            // the server sends a default response (success) and waits for the client to restart
            let _ = self
                .io
                .send_default_response(
                    dev.nwk_addr,
                    end.endpoint,
                    CLUSTER,
                    cmd::UPGRADE_END_REQUEST,
                    end.tsn,
                )
                .await;
            bail!("OTA update of {ieee} failed with reason: {end_status:#04x}");
        }
        let mut p = image.manufacturer_code.to_le_bytes().to_vec();
        p.extend_from_slice(&image.image_type.to_le_bytes());
        p.extend_from_slice(&image.file_version.to_le_bytes());
        // currentTime 0: the device uses upgradeTime as an offset
        p.extend_from_slice(&0u32.to_le_bytes());
        p.extend_from_slice(&1u32.to_le_bytes());
        let (tx, announced) = oneshot::channel();
        self.announce
            .lock()
            .expect("poisoned")
            .insert(ieee.to_string(), tx);
        self.send(
            &dev,
            end.endpoint,
            cmd::UPGRADE_END_RESPONSE,
            Some(end.tsn),
            p,
        )
        .await
        .context("OTA upgrade end response failed")?;
        self.publish_update(ieee, UpdateState::Updating, Some(100.0), Some(0.0));
        tracing::info!(
            "Update of '{name}' successful ({} seconds). Waiting for device announce...",
            started.elapsed().as_secs()
        );
        if tokio::time::timeout(Duration::from_secs(120), announced)
            .await
            .is_err()
        {
            tracing::debug!(
                "Timed out waiting for device announce for {ieee}, OTA update considered finished."
            );
        }
        self.announce.lock().expect("poisoned").remove(ieee);
        let to = Current {
            file_version: image.file_version,
            image_type: image.image_type,
            manufacturer_code: image.manufacturer_code,
            ..current
        };
        self.publish_update(
            ieee,
            UpdateState::Checked(&Check {
                available: false,
                current: to,
                meta: None,
            }),
            None,
            None,
        );
        tracing::info!(
            "Device '{name}' was OTA updated from '{}' to '{}'",
            current.file_version,
            image.file_version
        );

        // new firmware can bring new features: re-interview and re-configure like a new device
        self.io.update_device(ieee, |d| d.meta.remove("configured"));
        let (io, id) = (self.io.clone(), ieee.to_string());
        tokio::spawn(async move {
            tokio::time::sleep(Duration::from_secs(5)).await;
            io.reinterview(&id);
        });
        Ok((current.file_version, Some(image.file_version)))
    }

    /// `swBuildId` / `dateCode` (read from the device, cached in the database).
    async fn read_build_id(&self, ieee: &str) -> Json {
        let read = Action::Zcl(ZclAction::Read {
            endpoint: None,
            cluster: "genBasic".into(),
            attributes: vec!["dateCode".into(), "swBuildId".into()],
            manufacturer_code: None,
        });
        if self.io.execute(ieee, &read).await.is_err() {
            return json!({});
        }
        self.io
            .update_device(ieee, |d| {
                let get = |a: &str| {
                    d.endpoints
                        .values()
                        .find_map(|e| e.cached_attribute("genBasic", a))
                        .and_then(Json::as_str)
                        .map(String::from)
                };
                let (sw, date) = (get("swBuildId"), get("dateCode"));
                if sw.is_some() {
                    d.sw_build_id.clone_from(&sw);
                }
                if date.is_some() {
                    d.date_code.clone_from(&date);
                }
                json!({"software_build_id": sw, "date_code": date})
            })
            .unwrap_or_else(|| json!({}))
    }

    /// `bridge/request/device/ota_update/{check,update}[/downgrade|/abort]` for the device `ieee`
    /// (`id` as given in the request).
    pub async fn handle_request(
        &self,
        name: &str,
        ieee: &str,
        id: &str,
        payload: &Json,
    ) -> Result<Json> {
        let mut parts = name.trim_start_matches("device/ota_update/").split('/');
        let kind = parts.next().unwrap_or_default();
        let modifier = parts.next();
        let (downgrade, abort) = (modifier == Some("downgrade"), modifier == Some("abort"));
        let dev = self
            .io
            .device(ieee)
            .ok_or_else(|| anyhow!("Device '{id}' does not exist"))?;
        let device_name = self.io.friendly_name(ieee);
        let field = |k: &str| payload.get(k).filter(|v| !v.is_null());
        let supports_ota = self
            .io
            .definition_for(&dev)
            .is_some_and(|d| d.ota.is_some());

        if self.in_progress(ieee) {
            if kind == "update" && abort {
                self.abort
                    .lock()
                    .expect("poisoned")
                    .insert(ieee.to_string());
                self.publish_update(ieee, UpdateState::Available, None, None);
                return Ok(json!({"id": id}));
            }
            bail!("OTA update or check for update already in progress for '{device_name}'");
        }
        match kind {
            "check" => {
                let source = Source {
                    url: field("url").and_then(Json::as_str).map(String::from),
                    downgrade,
                };
                if source.url.is_none() && !supports_ota {
                    bail!("Device '{device_name}' does not support OTA updates");
                }
                let (_busy, mut rx) = self.busy(ieee).ok_or_else(|| {
                    anyhow!(
                        "OTA update or check for update already in progress for '{device_name}'"
                    )
                })?;
                tracing::info!("Checking if OTA update available for '{device_name}'");
                let result = self.check(ieee, &source, &mut rx).await.map_err(|e| {
                    anyhow!("Failed to check if OTA update available for '{device_name}' ({e:#})")
                })?;
                tracing::info!(
                    "{}OTA update available for '{device_name}'",
                    if result.available { "" } else { "No " }
                );
                self.publish_update(ieee, UpdateState::Checked(&result), None, None);
                self.last_checked
                    .lock()
                    .expect("poisoned")
                    .insert(ieee.to_string(), now_ms());
                Ok(json!({
                    "id": id,
                    "update_available": result.available,
                    "downgrade": downgrade,
                    "source": result.meta.as_ref().map(|m| m.url.clone()),
                    "release_notes": result.meta.as_ref().and_then(|m| m.release_notes.clone()),
                }))
            }
            "update" => {
                if abort {
                    bail!("No OTA in progress to abort for device '{device_name}'");
                }
                let mut source = Source {
                    url: None,
                    downgrade,
                };
                let s = &self.settings;
                let ms = |k: &str, default: u64| {
                    Duration::from_millis(
                        field(k)
                            .and_then(Json::as_u64)
                            .filter(|v| *v > 0)
                            .unwrap_or(default),
                    )
                };
                let settings = DataSettings {
                    request_timeout: ms(
                        "image_block_request_timeout",
                        s.image_block_request_timeout,
                    ),
                    response_delay: ms("image_block_response_delay", s.image_block_response_delay),
                    base_size: field("default_maximum_data_size")
                        .and_then(Json::as_u64)
                        .filter(|v| *v > 0)
                        .map_or(s.default_maximum_data_size, |v| v.min(255) as u8),
                };
                if let Some(hex) = field("hex") {
                    let data = hex
                        .get("data")
                        .and_then(Json::as_str)
                        .ok_or_else(|| anyhow!("Invalid payload"))?;
                    let file_name = hex
                        .get("file_name")
                        .and_then(Json::as_str)
                        .map_or_else(|| format!("{ieee}_{}", now_ms()), String::from);
                    let dir = self.data_dir.join("ota");
                    std::fs::create_dir_all(&dir)?;
                    let path = dir.join(
                        Path::new(&file_name)
                            .file_name()
                            .ok_or_else(|| anyhow!("invalid file_name"))?,
                    );
                    std::fs::write(&path, hex::decode(data).context("invalid hex data")?)?;
                    source.url = Some(path.to_string_lossy().into_owned());
                } else if let Some(url) = field("url").and_then(Json::as_str) {
                    source.url = Some(url.into());
                } else if !supports_ota {
                    bail!("Device '{device_name}' does not support OTA updates");
                }
                let (_busy, mut rx) = self.busy(ieee).ok_or_else(|| {
                    anyhow!(
                        "OTA update or check for update already in progress for '{device_name}'"
                    )
                })?;
                tracing::info!(
                    "OTA updating '{device_name}' to {} firmware",
                    if downgrade { "previous" } else { "latest" }
                );
                let from_build = self.read_build_id(ieee).await;
                match self.update(ieee, &source, settings, &mut rx).await {
                    Ok((from, Some(to))) => {
                        tracing::info!("Finished update of '{device_name}'");
                        let mut from_json = json!({"file_version": from});
                        let mut to_json = json!({"file_version": to});
                        merge(&mut from_json, from_build);
                        merge(&mut to_json, self.read_build_id(ieee).await);
                        Ok(json!({"id": id, "from": from_json, "to": to_json}))
                    }
                    Ok((_, None)) => {
                        bail!("Update of '{device_name}' failed (No image currently available)")
                    }
                    Err(e) => {
                        self.publish_update(ieee, UpdateState::Available, None, None);
                        tracing::debug!("OTA update of '{device_name}' failed ({e:#})");
                        bail!("OTA update of '{device_name}' failed ({e:#})")
                    }
                }
            }
            "schedule" | "unschedule" => {
                bail!("Scheduled OTA updates are not supported, use 'device/ota_update/update'")
            }
            other => bail!("Unknown OTA request '{other}'"),
        }
    }
}
