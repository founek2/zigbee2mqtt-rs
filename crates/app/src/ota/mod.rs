//! Over-the-air firmware updates — port of zigbee-herdsman's OTA (`controller/helpers/ota.ts`,
//! `Device.checkOta` / `updateOta`) and zigbee2mqtt's `otaUpdate` extension.
//!
//! * Images come from the zigbee-OTA index (`index.json`, `index1.json` for downgrades) and an
//!   optional own index (`ota.zigbee_ota_override_index_location`) whose entries win; a request
//!   can also name an index or image file, or carry the image.
//! * Updates run on request ([`OtaRequest::Update`]), or when the device next asks for an image
//!   after [`OtaRequest::Schedule`]; a check asks the device for its version (Image Notify ->
//!   Query Next Image Request) and looks for a newer image.
//! * Queries a device sends on its own are answered with `NO_IMAGE_AVAILABLE`; with
//!   `ota.disable_automatic_update_check: false` they also trigger a check (at most every
//!   `update_check_interval` minutes).
//! * The device state carries `update: {state, installed_version, latest_version, ...}` like
//!   zigbee2mqtt.
//!
//! The extension is one task (`server`) owning the sessions in progress and the last checks.
//! A check, an update or the answer to a device's query runs as a task of its own on a
//! `Worker`, with the device's `Session`: the genOta commands the server routes to it, its
//! abort flag and its announce. Requests come through an [`OtaHandle`].

mod image;
mod index;
mod quirks;
mod request;
mod server;
mod session;

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use anyhow::{Context, Result, anyhow, bail};
use serde_json::{Value as Json, json};
use tokio::sync::{Notify, mpsc, oneshot};
use tokio_util::sync::CancellationToken;

pub use image::{Image, parse_image, validate_firmware};
pub use index::{Current, ImageMeta, Source, find_image};
pub use request::OtaError;

use super::{Events, Extension, ExtensionCx};
use devices::{Fields, OtaExtraMetas, Payload, PayloadExt};
use model::database::DeviceRecord;
use protocol::ota::{CLUSTER, cmd, status};
use protocol::types::Ieee;
use protocol::zcl::SendPolicy;
use zigbee::OtaFrame;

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
/// An OTA request (zigbee2mqtt `bridge/request/device/ota_update/*`, parsed by `z2m/`).
#[derive(Debug)]
pub enum OtaRequest {
    /// `check[/downgrade]`; `url`: an index or image file instead of zigbee-OTA's index
    Check {
        url: Option<String>,
        downgrade: bool,
    },
    /// `update[/downgrade]`
    Update {
        image: ImageSource,
        downgrade: bool,
        transfer: Transfer,
    },
    /// `update/abort`
    Abort,
    /// `schedule[/downgrade]`: the update runs when the device next asks for an image
    Schedule {
        image: ImageSource,
        downgrade: bool,
    },
    Unschedule,
}

/// Where the image of an update comes from.
#[derive(Debug)]
pub enum ImageSource {
    /// The zigbee-OTA index (and the own one), if the device's definition supports OTA
    Index,
    /// An index or image file
    Url(String),
    /// An uploaded image (`hex`), saved below `<data>/ota`; `data` is `None` when missing
    Upload {
        data: Option<String>,
        file_name: Option<String>,
    },
}

/// Transfer settings of a request over the `ota` settings (absent or 0: the setting).
#[derive(Debug, Default)]
pub struct Transfer {
    pub image_block_request_timeout: Option<u64>,
    pub image_block_response_delay: Option<u64>,
    pub default_maximum_data_size: Option<u64>,
}

/// What a request did.
#[derive(Debug)]
pub enum OtaReply {
    Checked {
        available: bool,
        downgrade: bool,
        source: Option<String>,
        release_notes: Option<String>,
    },
    /// `from` / `to`: `file_version`, and `software_build_id` / `date_code` when read
    Updated {
        from: Json,
        to: Json,
    },
    Aborted,
    /// `url`: where the scheduled image comes from, unless the index
    Scheduled {
        url: Option<String>,
    },
    Unscheduled,
}

/// Requests to the extension.
#[derive(Clone)]
pub struct OtaHandle {
    requests: mpsc::Sender<Command>,
}

struct Command {
    ieee: Ieee,
    request: OtaRequest,
    reply: oneshot::Sender<Result<OtaReply, OtaError>>,
}

impl OtaHandle {
    /// Runs `request` for the device `ieee`; an update returns once it is finished.
    pub async fn request(&self, ieee: Ieee, request: OtaRequest) -> Result<OtaReply, OtaError> {
        let stopped = || OtaError::Other(anyhow!("OTA updates are stopped"));
        let (reply, replied) = oneshot::channel();
        let command = Command {
            ieee,
            request,
            reply,
        };
        self.requests.send(command).await.map_err(|_| stopped())?;
        replied.await.map_err(|_| stopped())?
    }
}

/// zigbee2mqtt's OTA extension.
pub struct Ota {
    data_dir: PathBuf,
    requests: mpsc::Receiver<Command>,
}

impl Ota {
    /// The extension, to run with [`super::Extensions::spawn`], and its handle.
    pub fn new(data_dir: &Path) -> (Self, OtaHandle) {
        let (requests, rx) = mpsc::channel(16);
        let ota = Self {
            data_dir: data_dir.to_path_buf(),
            requests: rx,
        };
        (ota, OtaHandle { requests })
    }
}

impl Extension for Ota {
    const NAME: &'static str = "ota";

    /// After a restart nothing is updating any more: progress is dropped from the device
    /// states, `updating` -> `idle` (zigbee2mqtt `start`, before the states are published).
    fn init(&mut self, cx: &ExtensionCx) {
        cx.edit_states(|state| {
            if let Some(Json::Object(update)) = state.get_mut("update") {
                update.remove("progress");
                update.remove("remaining");
                if update.get_str("state") == Some("updating") {
                    update.set("state", "idle");
                }
            }
        });
    }

    async fn run(self, cx: ExtensionCx, events: Events) {
        server::Server::new(cx, self.data_dir)
            .run(events, self.requests)
            .await;
    }
}

/// What a check or an update of one device gets: the genOta commands it sends, whether the
/// update is aborted, and its announce (the end of an update).
struct Session {
    frames: mpsc::Receiver<OtaFrame>,
    abort: CancellationToken,
    announce: Arc<Notify>,
}

/// The stateless part of the extension, run in the tasks of checks, updates and queries.
#[derive(Clone)]
struct Worker {
    cx: ExtensionCx,
    data_dir: PathBuf,
    /// Tells the server about a check done on request (zigbee2mqtt's `lastChecked`)
    checked: mpsc::Sender<Ieee>,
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

async fn next_frame(session: &mut Session, commands: &[u8], timeout: Duration) -> Result<OtaFrame> {
    let wait = async {
        loop {
            match session.frames.recv().await {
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

impl Worker {
    /// An OTA cluster command to the device (herdsman `commandResponse`), with herdsman's
    /// `sendPolicy` (`None`: the default for the command).
    async fn send(
        &self,
        dev: &DeviceRecord,
        endpoint: u8,
        command: u8,
        tsn: Option<u8>,
        payload: Vec<u8>,
        send_policy: Option<SendPolicy>,
    ) -> Result<()> {
        let nwk = dev.nwk_addr;
        (self.cx)
            .send_zcl_response(nwk, endpoint, CLUSTER, command, tsn, payload, send_policy)
            .await
    }

    fn device(&self, ieee: Ieee) -> Result<Arc<DeviceRecord>> {
        self.cx
            .device(ieee)
            .ok_or_else(|| anyhow!("device {ieee} not found"))
    }

    /// `#notifyOta`: Image Notify, then wait (60 s) for the device's Query Next Image Request.
    async fn notify(
        &self,
        dev: &DeviceRecord,
        endpoint: u8,
        session: &mut Session,
    ) -> Result<(Current, OtaFrame)> {
        let payload = vec![0x00, 100];
        let immediate = Some(SendPolicy::Immediate);
        self.send(dev, endpoint, cmd::IMAGE_NOTIFY, None, payload, immediate)
            .await
            .context("Device didn't respond to OTA request")?;
        let frame = next_frame(
            session,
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
        self.before_check(dev).await?;
        self.lookup(source, current, dev, extra).await
    }

    /// The write `checkOta` starts with for some devices ([`quirks::before_check`]).
    async fn before_check(&self, dev: &DeviceRecord) -> Result<()> {
        match quirks::before_check(dev) {
            Some(action) => self.cx.execute(dev.ieee_addr, &action).await,
            None => Ok(()),
        }
    }

    /// `checkOta` after its first write and Image Notify: the index's image for `current`.
    async fn lookup(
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
            .cx
            .settings()
            .ota
            .zigbee_ota_override_index_location
            .clone();
        let current = &quirks::current_version(dev, current);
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
            .cx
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
            self.cx.edit_state(ieee, |s| {
                if let Some(Json::Object(u)) = s.get_mut("update") {
                    u.remove("progress");
                    u.remove("remaining");
                }
            });
        }
        if let Some(p) = progress {
            update["progress"] = devices::number_json(p);
        }
        if let Some(r) = remaining {
            update["remaining"] = json!(r.round() as i64);
        }
        self.cx
            .publish_state(ieee, Payload::from_iter([("update".to_string(), update)]));
    }

    /// `checkOta` with Image Notify; the query is answered with `NO_IMAGE_AVAILABLE`.
    async fn check(&self, ieee: Ieee, source: &Source, session: &mut Session) -> Result<Check> {
        let dev = self.device(ieee)?;
        let extra = self
            .cx
            .definition_for(&dev)
            .and_then(|d| d.ota.clone())
            .unwrap_or_default();
        let endpoint = ota_endpoint(&dev)?;
        self.before_check(&dev).await?;
        let (current, query) = self.notify(&dev, endpoint, session).await?;
        self.send(
            &dev,
            query.endpoint,
            cmd::QUERY_NEXT_IMAGE_RESPONSE,
            Some(query.tsn),
            vec![status::NO_IMAGE_AVAILABLE],
            None,
        )
        .await?;
        self.lookup(source, &current, &dev, &extra).await
    }

    /// Downloads / reads and validates an image.
    async fn load_image(&self, location: &str, sha512: Option<&str>) -> Result<Image> {
        let bytes = index::fetch(&self.data_dir, location).await?;
        parse_image(validate_firmware(&bytes, sha512)?)
    }
}
