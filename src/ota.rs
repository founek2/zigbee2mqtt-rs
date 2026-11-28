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

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use anyhow::{Context, Result, anyhow, bail, ensure};
use serde::Deserialize;
use serde_json::{Value as Json, json};
use sha2::{Digest, Sha512};
use tokio::sync::{mpsc, oneshot};

use crate::controller::{Controller, now_ms};
use crate::database::DeviceRecord;
use crate::devices::{Action, OtaExtraMetas, Payload};
use crate::zcl;

pub const CLUSTER: u16 = 0x0019;
const ZIGBEE_OTA_LATEST_URL: &str = "https://raw.githubusercontent.com/Koenkk/zigbee-OTA/master/index.json";
const ZIGBEE_OTA_PREVIOUS_URL: &str = "https://raw.githubusercontent.com/Koenkk/zigbee-OTA/master/index1.json";
/// `UPGRADE_FILE_IDENTIFIER` (uint32 LE 0x0BEEF11E)
const FILE_IDENTIFIER: [u8; 4] = [0x1e, 0xf1, 0xee, 0x0b];

/// genOta commands
pub mod cmd {
    // client -> server (device -> coordinator)
    pub const QUERY_NEXT_IMAGE_REQUEST: u8 = 0x01;
    pub const IMAGE_BLOCK_REQUEST: u8 = 0x03;
    pub const IMAGE_PAGE_REQUEST: u8 = 0x04;
    pub const UPGRADE_END_REQUEST: u8 = 0x06;
    // server -> client
    pub const IMAGE_NOTIFY: u8 = 0x00;
    pub const QUERY_NEXT_IMAGE_RESPONSE: u8 = 0x02;
    pub const IMAGE_BLOCK_RESPONSE: u8 = 0x05;
    pub const UPGRADE_END_RESPONSE: u8 = 0x07;

    /// Requests that have a response command (no default response is sent for them).
    pub fn has_response(command: u8) -> bool {
        matches!(command, QUERY_NEXT_IMAGE_REQUEST | IMAGE_BLOCK_REQUEST | IMAGE_PAGE_REQUEST | UPGRADE_END_REQUEST)
    }
}

mod status {
    pub const SUCCESS: u8 = 0x00;
    pub const ABORT: u8 = 0x95;
    pub const NO_IMAGE_AVAILABLE: u8 = 0x98;
}

mod manufacturer {
    pub const LEGRAND: u16 = 0x1021;
    pub const DRESDEN_ELEKTRONIK: u16 = 0x1135;
    pub const INSTA: u16 = 0x117a;
    pub const BOSCH: u16 = 0x1209;
    pub const COOLKIT: u16 = 0x1286;
}

// --- index ----------------------------------------------------------------------------------

/// An entry of the zigbee-OTA index (`ZigbeeOtaImageMeta`).
#[derive(Debug, Clone, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ImageMeta {
    pub url: String,
    pub file_version: Option<u32>,
    pub image_type: Option<u16>,
    pub manufacturer_code: Option<u16>,
    pub sha512: Option<String>,
    pub ota_header_string: Option<String>,
    pub model_id: Option<String>,
    pub manufacturer_name: Option<Vec<String>>,
    pub release_notes: Option<String>,
    pub min_file_version: Option<u32>,
    pub max_file_version: Option<u32>,
    pub hardware_version_min: Option<u16>,
    pub hardware_version_max: Option<u16>,
    pub force: Option<bool>,
}

/// `OtaSource`: an index / image file instead of zigbee-OTA, downgrade instead of upgrade.
#[derive(Debug, Clone, Default)]
pub struct Source {
    pub url: Option<String>,
    pub downgrade: bool,
}

fn is_url(s: &str) -> bool {
    s.starts_with("http://") || s.starts_with("https://")
}

/// A local path relative to the data directory unless absolute.
fn local_path(data_dir: &Path, s: &str) -> PathBuf {
    let p = Path::new(s);
    if p.is_absolute() { p.to_path_buf() } else { data_dir.join(p) }
}

/// Reads a URL (HTTPS, rustls) or a local file.
async fn fetch(data_dir: &Path, location: &str) -> Result<Vec<u8>> {
    if !is_url(location) {
        let path = local_path(data_dir, location);
        return tokio::fs::read(&path).await.with_context(|| format!("reading {}", path.display()));
    }
    let url = location.to_string();
    tokio::task::spawn_blocking(move || -> Result<Vec<u8>> {
        tracing::debug!("Downloading {url}");
        let mut rsp = ureq::get(&url).call().with_context(|| format!("GET {url}"))?;
        rsp.body_mut().with_config().limit(32 * 1024 * 1024).read_to_vec().with_context(|| format!("reading {url}"))
    })
    .await?
}

async fn fetch_index(data_dir: &Path, location: &str) -> Result<Vec<ImageMeta>> {
    let bytes = fetch(data_dir, location).await?;
    serde_json::from_slice(&bytes).with_context(|| format!("parsing index {location}"))
}

/// `getOtaIndex`: the override index first (local images get their fields from the file
/// header), then the main index (zigbee-OTA or `source.url`).
async fn get_index(c: &Controller, source: &Source) -> Result<Vec<ImageMeta>> {
    let data_dir = c.data_dir();
    let main = match &source.url {
        Some(url) => url.clone(),
        None if source.downgrade => ZIGBEE_OTA_PREVIOUS_URL.into(),
        None => ZIGBEE_OTA_LATEST_URL.into(),
    };
    let override_location = c.lock().config.settings.ota.zigbee_ota_override_index_location.clone();
    let Some(override_location) = override_location else { return fetch_index(&data_dir, &main).await };
    tracing::debug!("Loading override index '{override_location}'");
    let mut images = vec![];
    for mut meta in fetch_index(&data_dir, &override_location).await? {
        let complete = meta.image_type.is_some() && meta.manufacturer_code.is_some() && meta.file_version.is_some();
        if !is_url(&meta.url) && !complete {
            let bytes = fetch(&data_dir, &meta.url).await?;
            let image = parse_image(validate_firmware(&bytes, meta.sha512.as_deref())?)?;
            meta.image_type = Some(image.image_type);
            meta.manufacturer_code = Some(image.manufacturer_code);
            meta.file_version = Some(image.file_version);
        }
        images.push(meta);
    }
    match fetch_index(&data_dir, &main).await {
        Ok(main) => images.extend(main),
        Err(e) => tracing::info!("Failed to download main index, only override index is loaded ({e:#})"),
    }
    Ok(images)
}

/// What a device reported in its Query Next Image Request.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Current {
    pub field_control: u8,
    pub manufacturer_code: u16,
    pub image_type: u16,
    pub file_version: u32,
    pub hardware_version: Option<u16>,
}

impl Current {
    pub fn parse(p: &[u8]) -> Result<Self> {
        let mut r = zcl::Reader::new(p);
        let field_control = r.u8().ok_or_else(|| anyhow!("short query"))?;
        let manufacturer_code = r.u16().ok_or_else(|| anyhow!("short query"))?;
        let image_type = r.u16().ok_or_else(|| anyhow!("short query"))?;
        let file_version = r.uint_n(4).ok_or_else(|| anyhow!("short query"))? as u32;
        let hardware_version = if field_control & 1 != 0 { r.u16() } else { None };
        Ok(Self { field_control, manufacturer_code, image_type, file_version, hardware_version })
    }
}

/// `findMatchingOtaImage`
pub fn find_image<'a>(images: &'a [ImageMeta], current: &Current, dev: &DeviceRecord, extra: &OtaExtraMetas) -> Option<&'a ImageMeta> {
    images.iter().find(|i| {
        i.image_type == Some(current.image_type)
            && i.manufacturer_code == Some(current.manufacturer_code)
            && i.min_file_version.is_none_or(|v| current.file_version >= v)
            && i.max_file_version.is_none_or(|v| current.file_version <= v)
            && i.model_id.as_ref().is_none_or(|m| Some(m) == dev.model_id.as_ref() || Some(m) == extra.model_id.as_ref())
            && i.manufacturer_name.as_ref().is_none_or(|names| {
                dev.manuf_name.as_ref().is_some_and(|n| names.contains(n)) || extra.manufacturer_name.as_ref().is_some_and(|n| names.contains(n))
            })
            && extra.ota_header_string.as_ref().is_none_or(|h| i.ota_header_string.as_ref() == Some(h))
            && i.hardware_version_min.is_none_or(|min| {
                current.hardware_version.is_some_and(|h| h >= min) || extra.hardware_version_min.is_some_and(|h| h >= min)
            })
            && i.hardware_version_max.is_none_or(|max| {
                current.hardware_version.is_some_and(|h| h <= max) || extra.hardware_version_max.is_some_and(|h| h <= max)
            })
    })
}

// --- image ----------------------------------------------------------------------------------

/// A parsed OTA upgrade file (only what the transfer needs).
#[derive(Debug, Clone)]
pub struct Image {
    pub manufacturer_code: u16,
    pub image_type: u16,
    pub file_version: u32,
    pub total_size: u32,
    /// the file from the identifier up to `total_size`
    pub raw: Vec<u8>,
}

/// `validateFirmware`: checks the SHA-512 of the whole file and strips anything before the
/// upgrade file identifier (manufacturer specific headers).
pub fn validate_firmware<'a>(file: &'a [u8], sha512: Option<&str>) -> Result<&'a [u8]> {
    let start = file.windows(4).position(|w| w == FILE_IDENTIFIER).ok_or_else(|| anyhow!("Not a valid OTA file"))?;
    if let Some(expected) = sha512 {
        let actual = hex::encode(Sha512::digest(file));
        ensure!(actual.eq_ignore_ascii_case(expected), "File checksum validation failed");
    }
    Ok(&file[start..])
}

/// `parseOtaImage`: header and sub-element sizes must add up.
pub fn parse_image(buf: &[u8]) -> Result<Image> {
    ensure!(buf.len() >= 56 && buf[..4] == FILE_IDENTIFIER, "Not a valid OTA file");
    let u16_at = |o: usize| u16::from_le_bytes([buf[o], buf[o + 1]]);
    let u32_at = |o: usize| u32::from_le_bytes([buf[o], buf[o + 1], buf[o + 2], buf[o + 3]]);
    let header_length = usize::from(u16_at(6));
    let total_size = u32_at(52);
    let total = total_size as usize;
    ensure!(total <= buf.len() && header_length <= total, "OTA file is truncated");
    let mut position = header_length;
    while position < total {
        ensure!(position + 6 <= buf.len(), "Size mismatch");
        let tag = u16_at(position);
        let length = u32_at(position + 2) as usize;
        // Telink AES tag: 2 extra bytes before the data
        position += length + if tag == 0xf000 { 8 } else { 6 };
    }
    ensure!(position == total, "Size mismatch");
    Ok(Image { manufacturer_code: u16_at(10), image_type: u16_at(12), file_version: u32_at(14), total_size, raw: buf[..total].to_vec() })
}

/// An Image Block / Page Request.
#[derive(Debug, Clone, Copy)]
struct BlockRequest {
    manufacturer_code: u16,
    image_type: u16,
    file_version: u32,
    file_offset: u32,
    maximum_data_size: u8,
    /// page requests only
    page_size: u16,
}

impl BlockRequest {
    fn parse(command: u8, p: &[u8]) -> Result<Self> {
        let mut r = zcl::Reader::new(p);
        let short = || anyhow!("short block request");
        let _field_control = r.u8().ok_or_else(short)?;
        let manufacturer_code = r.u16().ok_or_else(short)?;
        let image_type = r.u16().ok_or_else(short)?;
        let file_version = r.uint_n(4).ok_or_else(short)? as u32;
        let file_offset = r.uint_n(4).ok_or_else(short)? as u32;
        let maximum_data_size = r.u8().ok_or_else(short)?;
        let page_size = if command == cmd::IMAGE_PAGE_REQUEST { r.u16().ok_or_else(short)? } else { 0 };
        Ok(Self { manufacturer_code, image_type, file_version, file_offset, maximum_data_size, page_size })
    }
}

/// `buildImageBlockPayload`: `(fileOffset, data)` of the next block.
fn block(image: &Image, req: &BlockRequest, page_offset: u32, page_size: u32, base_size: u8) -> (u32, Vec<u8>) {
    let mut size = u32::from(base_size);
    if matches!(req.manufacturer_code, manufacturer::INSTA | manufacturer::DRESDEN_ELEKTRONIK) {
        // OTA only works with data sizes of 40 and smaller
        size = 40;
    }
    if req.manufacturer_code == manufacturer::LEGRAND {
        size = u32::from(req.maximum_data_size);
    }
    size = size.min(u32::from(req.maximum_data_size));
    let mut start = req.file_offset + page_offset;
    if req.manufacturer_code == manufacturer::LEGRAND && req.file_offset == 50 && req.maximum_data_size == 12 {
        // Koenkk/zigbee-OTA#328: resets the OTA stack of these devices
        tracing::info!("Detected Legrand firmware issue, attempting to reset the OTA stack");
        start = 78;
        size = 64;
    }
    if page_size > 0 {
        size = size.min(page_size - page_offset);
    }
    let len = image.raw.len() as u32;
    let start = start.min(len);
    let end = (start + size).min(len);
    (start, image.raw[start as usize..end as usize].to_vec())
}

fn block_response(req: &BlockRequest, offset: u32, data: &[u8]) -> Vec<u8> {
    let mut p = vec![status::SUCCESS];
    p.extend_from_slice(&req.manufacturer_code.to_le_bytes());
    p.extend_from_slice(&req.image_type.to_le_bytes());
    p.extend_from_slice(&req.file_version.to_le_bytes());
    p.extend_from_slice(&offset.to_le_bytes());
    p.push(data.len() as u8);
    p.extend_from_slice(data);
    p
}

// --- device communication -------------------------------------------------------------------

/// A genOta command received from a device.
#[derive(Debug, Clone)]
pub struct Frame {
    pub endpoint: u8,
    pub tsn: u8,
    pub command: u8,
    pub payload: Vec<u8>,
}

/// Transfer parameters (`OtaDataSettings`).
#[derive(Debug, Clone, Copy)]
pub struct DataSettings {
    pub request_timeout: Duration,
    pub response_delay: Duration,
    pub base_size: u8,
}

#[derive(Default)]
pub struct Ota {
    /// devices with a check / update in progress
    in_progress: Mutex<HashSet<String>>,
    /// receivers of genOta commands of devices in a check / update
    waiters: Mutex<HashMap<String, mpsc::UnboundedSender<Frame>>>,
    abort: Mutex<HashSet<String>>,
    announce: Mutex<HashMap<String, oneshot::Sender<()>>>,
    last_checked: Mutex<HashMap<String, i64>>,
}

/// Marks a device busy; released on drop.
struct Busy<'a> {
    ota: &'a Ota,
    ieee: String,
}

impl Drop for Busy<'_> {
    fn drop(&mut self) {
        self.ota.in_progress.lock().expect("poisoned").remove(&self.ieee);
        self.ota.waiters.lock().expect("poisoned").remove(&self.ieee);
        self.ota.abort.lock().expect("poisoned").remove(&self.ieee);
    }
}

impl Ota {
    fn busy(&self, ieee: &str) -> Option<(Busy<'_>, mpsc::UnboundedReceiver<Frame>)> {
        if !self.in_progress.lock().expect("poisoned").insert(ieee.to_string()) {
            return None;
        }
        let (tx, rx) = mpsc::unbounded_channel();
        self.waiters.lock().expect("poisoned").insert(ieee.to_string(), tx);
        Some((Busy { ota: self, ieee: ieee.to_string() }, rx))
    }

    pub fn in_progress(&self, ieee: &str) -> bool {
        self.in_progress.lock().expect("poisoned").contains(ieee)
    }
}

/// Endpoint of the device with the OTA client cluster (genOta output cluster).
fn ota_endpoint(dev: &DeviceRecord) -> Result<u8> {
    dev.endpoints
        .values()
        .find(|e| e.out_cluster_list.contains(&CLUSTER))
        .map(|e| e.ep_id)
        .ok_or_else(|| anyhow!("No endpoint found with OTA cluster support for {}", dev.ieee_addr))
}

async fn send(c: &Controller, dev: &DeviceRecord, endpoint: u8, command: u8, tsn: Option<u8>, payload: Vec<u8>) -> Result<()> {
    c.send_zcl_response(dev.nwk_addr, endpoint, CLUSTER, command, tsn, payload).await
}

async fn next_frame(rx: &mut mpsc::UnboundedReceiver<Frame>, commands: &[u8], timeout: Duration) -> Result<Frame> {
    let wait = async {
        loop {
            match rx.recv().await {
                Some(f) if commands.contains(&f.command) => return Ok(f),
                Some(_) => continue,
                None => bail!("OTA session closed"),
            }
        }
    };
    tokio::time::timeout(timeout, wait).await.map_err(|_| anyhow!("timeout"))?
}

/// Called for every genOta command a device sends (client -> server).
pub fn on_device_command(c: &Arc<Controller>, ieee: &str, frame: Frame) {
    if let Some(tx) = c.ota.waiters.lock().expect("poisoned").get(ieee) {
        let _ = tx.send(frame);
        return;
    }
    if frame.command == cmd::QUERY_NEXT_IMAGE_REQUEST {
        let (c, ieee) = (c.clone(), ieee.to_string());
        tokio::spawn(async move {
            if let Err(e) = on_query(&c, &ieee, frame).await {
                tracing::debug!("OTA query of {ieee}: {e:#}");
            }
        });
    }
}

/// Called on a device announce (end of an update).
pub fn on_announce(c: &Controller, ieee: &str) {
    if let Some(tx) = c.ota.announce.lock().expect("poisoned").remove(ieee) {
        let _ = tx.send(());
    }
}

/// A Query Next Image Request outside of a check / update (zigbee2mqtt `onZigbeeEvent`).
async fn on_query(c: &Arc<Controller>, ieee: &str, frame: Frame) -> Result<()> {
    let dev = c.lock().db.by_ieee(ieee).cloned().ok_or_else(|| anyhow!("unknown device"))?;
    let Some(def) = c.definition_for(&dev) else { return Ok(()) };
    let Some((_busy, _rx)) = c.ota.busy(ieee) else { return Ok(()) };
    let name = c.lock().config.friendly_name(ieee);
    tracing::debug!("Device '{name}' requested OTA");
    if let Some(extra) = &def.ota {
        let (global_disabled, interval_min, device_disabled) = {
            let inner = c.lock();
            let s = &inner.config.settings.ota;
            let opt = inner.config.device(ieee).options.get("disable_automatic_update_check").and_then(Json::as_bool);
            (s.disable_automatic_update_check, s.update_check_interval, opt.unwrap_or(false))
        };
        if !global_disabled && !device_disabled {
            let due = c.ota.last_checked.lock().expect("poisoned").get(ieee).is_none_or(|t| (now_ms() - t) as f64 > interval_min * 60_000.0);
            if due {
                c.ota.last_checked.lock().expect("poisoned").insert(ieee.to_string(), now_ms());
                match Current::parse(&frame.payload) {
                    Ok(current) => match check_current(c, &Source::default(), &current, &dev, extra).await {
                        Ok(check) => {
                            if check.available {
                                tracing::info!("OTA update available for '{name}'");
                            }
                            publish_update(c, ieee, UpdateState::Checked(&check), None, None);
                        }
                        Err(e) => {
                            tracing::debug!("Failed to check if OTA update available for '{name}' ({e:#})");
                            publish_update(c, ieee, UpdateState::Idle, None, None);
                        }
                    },
                    Err(e) => tracing::debug!("Invalid OTA query of '{name}': {e:#}"),
                }
            }
        }
    }
    // stops the device from requesting OTAs
    send(c, &dev, frame.endpoint, cmd::QUERY_NEXT_IMAGE_RESPONSE, Some(frame.tsn), vec![status::NO_IMAGE_AVAILABLE]).await?;
    tracing::debug!("Responded to OTA request of '{name}' with 'NO_IMAGE_AVAILABLE'");
    Ok(())
}

/// `#notifyOta`: Image Notify, then wait (60 s) for the device's Query Next Image Request.
async fn notify(c: &Controller, dev: &DeviceRecord, endpoint: u8, rx: &mut mpsc::UnboundedReceiver<Frame>) -> Result<(Current, Frame)> {
    send(c, dev, endpoint, cmd::IMAGE_NOTIFY, None, vec![0x00, 100]).await.context("Device didn't respond to OTA request")?;
    let frame = next_frame(rx, &[cmd::QUERY_NEXT_IMAGE_REQUEST], Duration::from_secs(60))
        .await
        .map_err(|_| anyhow!("Device didn't respond to OTA request"))?;
    Ok((Current::parse(&frame.payload)?, frame))
}

/// Result of a check (`OtaUpdateAvailableResult`).
#[derive(Debug, Clone)]
pub struct Check {
    pub available: bool,
    pub current: Current,
    pub meta: Option<ImageMeta>,
}

/// `checkOta` for a known current version.
async fn check_current(c: &Controller, source: &Source, current: &Current, dev: &DeviceRecord, extra: &OtaExtraMetas) -> Result<Check> {
    tracing::debug!(
        "Checking OTA {} {} image availability, current={current:?}",
        dev.ieee_addr,
        if source.downgrade { "downgrade" } else { "upgrade" }
    );
    let images = get_index(c, source).await?;
    let Some(meta) = find_image(&images, current, dev, extra).cloned() else {
        return Ok(Check { available: false, current: *current, meta: None });
    };
    let version = meta.file_version.unwrap_or(0);
    let available = meta.force == Some(true) || if source.downgrade { current.file_version > version } else { current.file_version < version };
    Ok(Check { available, current: *current, meta: Some(meta) })
}

// --- update state -----------------------------------------------------------------------------

enum UpdateState<'a> {
    Idle,
    Available,
    Updating,
    Checked(&'a Check),
}

/// `#getEntityPublishPayload`: publishes `update` in the device state.
fn publish_update(c: &Controller, ieee: &str, state: UpdateState, progress: Option<f64>, remaining: Option<f64>) {
    let previous = c.lock().state.get(ieee).and_then(|s| s.get("update")).cloned().unwrap_or(Json::Null);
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
    if let Some(p) = progress {
        update["progress"] = crate::devices::number_json(p);
    }
    if let Some(r) = remaining {
        update["remaining"] = json!(r.round() as i64);
    }
    c.publish_state(ieee, Payload::from_iter([("update".to_string(), update)]));
}

/// After a restart nothing is updating any more: drop progress / remaining, `updating` -> `idle`.
pub fn start(c: &Controller) {
    let mut inner = c.lock();
    for state in inner.state.values_mut() {
        if let Some(Json::Object(update)) = state.get_mut("update") {
            update.remove("progress");
            update.remove("remaining");
            if update.get("state").and_then(Json::as_str) == Some("updating") {
                update.insert("state".into(), json!("idle"));
            }
        }
    }
}

// --- check / update -------------------------------------------------------------------------

/// `checkOta` with Image Notify; the query is answered with `NO_IMAGE_AVAILABLE`.
async fn check(c: &Arc<Controller>, ieee: &str, source: &Source, rx: &mut mpsc::UnboundedReceiver<Frame>) -> Result<Check> {
    let dev = c.lock().db.by_ieee(ieee).cloned().ok_or_else(|| anyhow!("device {ieee} not found"))?;
    let extra = c.definition_for(&dev).and_then(|d| d.ota.clone()).unwrap_or_default();
    let endpoint = ota_endpoint(&dev)?;
    let (current, query) = notify(c, &dev, endpoint, rx).await?;
    send(c, &dev, query.endpoint, cmd::QUERY_NEXT_IMAGE_RESPONSE, Some(query.tsn), vec![status::NO_IMAGE_AVAILABLE]).await?;
    check_current(c, source, &current, &dev, &extra).await
}

/// Downloads / reads and validates an image.
async fn load_image(c: &Controller, location: &str, sha512: Option<&str>) -> Result<Image> {
    let bytes = fetch(&c.data_dir(), location).await?;
    parse_image(validate_firmware(&bytes, sha512)?)
}

/// `updateOta` + zigbee2mqtt `#update`: returns `(from, to)` file versions, `to` is `None` when
/// no image is available.
async fn update(
    c: &Arc<Controller>,
    ieee: &str,
    source: &Source,
    mut settings: DataSettings,
    rx: &mut mpsc::UnboundedReceiver<Frame>,
) -> Result<(u32, Option<u32>)> {
    let dev = c.lock().db.by_ieee(ieee).cloned().ok_or_else(|| anyhow!("device {ieee} not found"))?;
    let name = c.lock().config.friendly_name(ieee);
    let extra = c.definition_for(&dev).and_then(|d| d.ota.clone()).unwrap_or_default();
    let endpoint = ota_endpoint(&dev)?;
    let (current, query) = notify(c, &dev, endpoint, rx).await?;

    let mut image = None;
    let mut available = false;
    match source.url.as_deref().filter(|u| !u.ends_with(".json")) {
        // an image file
        Some(url) => match load_image(c, url, None).await {
            Ok(i) => {
                available = if source.downgrade { current.file_version > i.file_version } else { current.file_version < i.file_version };
                image = Some(i);
            }
            Err(e) => tracing::error!("Failed to parse OTA image from '{url}' for {ieee}, aborting ({e:#})"),
        },
        // an index (zigbee-OTA, or `url`)
        None => {
            let check = check_current(c, source, &current, &dev, &extra).await;
            match check {
                Ok(Check { available: true, meta: Some(meta), .. }) => match load_image(c, &meta.url, meta.sha512.as_deref()).await {
                    Ok(i) => {
                        available = true;
                        image = Some(i);
                    }
                    Err(e) => tracing::error!("Failed to parse OTA image for {ieee}, aborting ({e:#})"),
                },
                Ok(_) => tracing::info!("No OTA {} image currently available for {ieee}", if source.downgrade { "downgrade" } else { "upgrade" }),
                Err(e) => {
                    let _ = send(c, &dev, query.endpoint, cmd::QUERY_NEXT_IMAGE_RESPONSE, Some(query.tsn), vec![status::NO_IMAGE_AVAILABLE]).await;
                    return Err(e);
                }
            }
        }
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
    send(c, &dev, query.endpoint, cmd::QUERY_NEXT_IMAGE_RESPONSE, Some(query.tsn), reply).await?;
    let (Some(image), true) = (image, available) else {
        publish_update(c, ieee, UpdateState::Checked(&Check { available: false, current, meta: None }), None, None);
        return Ok((current.file_version, None));
    };

    // OtaSession: vendor specific timeouts
    match image.manufacturer_code {
        manufacturer::BOSCH => settings.request_timeout = Duration::from_secs(3600),
        manufacturer::LEGRAND => settings.request_timeout = Duration::from_secs(30 * 60),
        manufacturer::COOLKIT if image.image_type == 8199 => settings.request_timeout = Duration::from_secs(3600),
        _ => {}
    }
    if settings.request_timeout.is_zero() {
        settings.request_timeout = Duration::from_millis(150_000);
    }
    if settings.base_size == 0 {
        settings.base_size = 50;
    }
    let blocks = image.total_size.div_ceil(u32::from(settings.base_size));
    let per_sec = if settings.response_delay.is_zero() { 20.0 } else { 1000.0 / settings.response_delay.as_millis() as f64 };
    let estimate = f64::from(blocks) / per_sec;
    tracing::info!("OTA update of '{name}' estimated at {estimate:.0} seconds ({blocks} chunks, {per_sec:.2} per second)");
    publish_update(c, ieee, UpdateState::Updating, Some(0.0), Some(estimate));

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
            if c.ota.abort.lock().expect("poisoned").contains(ieee) {
                let _ = send(c, &dev, frame.endpoint, cmd::IMAGE_BLOCK_RESPONSE, Some(frame.tsn), vec![status::ABORT]).await;
                bail!("OTA for device {ieee} was aborted");
            }
            let (offset, data) = block(&image, &req, page_offset, page_size, settings.base_size);
            match send(c, &dev, frame.endpoint, cmd::IMAGE_BLOCK_RESPONSE, Some(frame.tsn), block_response(&req, offset, &data)).await {
                Ok(()) => page_offset += data.len() as u32,
                Err(e) => tracing::debug!("Image block response failed for {ieee}: {e:#}"),
            }
            if last_progress.elapsed() > Duration::from_secs(30) {
                let bytes_per_sec = f64::from(req.file_offset) / started.elapsed().as_secs_f64();
                if bytes_per_sec > 0.0 {
                    let percent = (f64::from(req.file_offset) / f64::from(image.total_size) * 10_000.0).round() / 100.0;
                    let remaining = f64::from(image.total_size - req.file_offset.min(image.total_size)) / bytes_per_sec;
                    tracing::info!("OTA update of '{name}' at {percent}%, {remaining:.0} seconds remaining");
                    publish_update(c, ieee, UpdateState::Updating, Some(percent), Some(remaining));
                }
                last_progress = Instant::now();
            }
            if page_size == 0 || page_offset >= page_size || data.is_empty() {
                break;
            }
        }
    };

    let mut r = zcl::Reader::new(&end.payload);
    let end_status = r.u8().unwrap_or(0xff);
    if end_status != status::SUCCESS {
        // the server sends a default response (success) and waits for the client to restart
        let _ = c.send_default_response(dev.nwk_addr, end.endpoint, CLUSTER, cmd::UPGRADE_END_REQUEST, end.tsn).await;
        bail!("OTA update of {ieee} failed with reason: {end_status:#04x}");
    }
    let mut p = image.manufacturer_code.to_le_bytes().to_vec();
    p.extend_from_slice(&image.image_type.to_le_bytes());
    p.extend_from_slice(&image.file_version.to_le_bytes());
    // currentTime 0: the device uses upgradeTime as an offset
    p.extend_from_slice(&0u32.to_le_bytes());
    p.extend_from_slice(&1u32.to_le_bytes());
    let (tx, announced) = oneshot::channel();
    c.ota.announce.lock().expect("poisoned").insert(ieee.to_string(), tx);
    send(c, &dev, end.endpoint, cmd::UPGRADE_END_RESPONSE, Some(end.tsn), p).await.context("OTA upgrade end response failed")?;
    publish_update(c, ieee, UpdateState::Updating, Some(100.0), Some(0.0));
    tracing::info!("Update of '{name}' successful ({} seconds). Waiting for device announce...", started.elapsed().as_secs());
    if tokio::time::timeout(Duration::from_secs(120), announced).await.is_err() {
        tracing::debug!("Timed out waiting for device announce for {ieee}, OTA update considered finished.");
    }
    c.ota.announce.lock().expect("poisoned").remove(ieee);
    let to = Current { file_version: image.file_version, image_type: image.image_type, manufacturer_code: image.manufacturer_code, ..current };
    publish_update(c, ieee, UpdateState::Checked(&Check { available: false, current: to, meta: None }), None, None);
    tracing::info!("Device '{name}' was OTA updated from '{}' to '{}'", current.file_version, image.file_version);

    // new firmware can bring new features: re-interview and re-configure like a new device
    {
        let mut inner = c.lock();
        if let Some(d) = inner.db.by_ieee_mut(ieee) {
            d.meta.remove("configured");
        }
    }
    let (c2, id) = (c.clone(), ieee.to_string());
    tokio::spawn(async move {
        tokio::time::sleep(Duration::from_secs(5)).await;
        c2.interview(&id).await;
    });
    Ok((current.file_version, Some(image.file_version)))
}

/// `swBuildId` / `dateCode` (read from the device, cached in the database).
async fn read_build_id(c: &Arc<Controller>, ieee: &str) -> Json {
    let read = Action::Read { endpoint: None, cluster: "genBasic".into(), attributes: vec!["dateCode".into(), "swBuildId".into()], manufacturer_code: None };
    if c.execute(ieee, &read).await.is_err() {
        return json!({});
    }
    let mut inner = c.lock();
    let Some(d) = inner.db.by_ieee_mut(ieee) else { return json!({}) };
    let get = |a: &str| d.endpoints.values().find_map(|e| e.cached_attribute("genBasic", a)).and_then(Json::as_str).map(String::from);
    let (sw, date) = (get("swBuildId"), get("dateCode"));
    if sw.is_some() {
        d.sw_build_id.clone_from(&sw);
    }
    if date.is_some() {
        d.date_code.clone_from(&date);
    }
    json!({"software_build_id": sw, "date_code": date})
}

/// `bridge/request/device/ota_update/{check,update}[/downgrade|/abort]`
pub async fn handle_request(c: &Arc<Controller>, name: &str, payload: &Json) -> Result<Json> {
    let mut parts = name.trim_start_matches("device/ota_update/").split('/');
    let kind = parts.next().unwrap_or_default();
    let modifier = parts.next();
    let (downgrade, abort) = (modifier == Some("downgrade"), modifier == Some("abort"));
    let id = match payload {
        Json::String(s) => s.clone(),
        Json::Object(o) => o.get("id").and_then(Json::as_str).ok_or_else(|| anyhow!("Invalid payload"))?.to_string(),
        _ => bail!("Invalid payload"),
    };
    let ieee = crate::bridge::resolve_device(c, &id)?;
    let dev = c.lock().db.by_ieee(&ieee).cloned().ok_or_else(|| anyhow!("Device '{id}' does not exist"))?;
    let device_name = c.lock().config.friendly_name(&ieee);
    let field = |k: &str| payload.get(k).filter(|v| !v.is_null());
    let supports_ota = c.definition_for(&dev).is_some_and(|d| d.ota.is_some());

    if c.ota.in_progress(&ieee) {
        if kind == "update" && abort {
            c.ota.abort.lock().expect("poisoned").insert(ieee.clone());
            publish_update(c, &ieee, UpdateState::Available, None, None);
            return Ok(json!({"id": id}));
        }
        bail!("OTA update or check for update already in progress for '{device_name}'");
    }
    match kind {
        "check" => {
            let source = Source { url: field("url").and_then(Json::as_str).map(String::from), downgrade };
            if source.url.is_none() && !supports_ota {
                bail!("Device '{device_name}' does not support OTA updates");
            }
            let (_busy, mut rx) = c.ota.busy(&ieee).ok_or_else(|| anyhow!("OTA update or check for update already in progress for '{device_name}'"))?;
            tracing::info!("Checking if OTA update available for '{device_name}'");
            let result = check(c, &ieee, &source, &mut rx)
                .await
                .map_err(|e| anyhow!("Failed to check if OTA update available for '{device_name}' ({e:#})"))?;
            tracing::info!("{}OTA update available for '{device_name}'", if result.available { "" } else { "No " });
            publish_update(c, &ieee, UpdateState::Checked(&result), None, None);
            c.ota.last_checked.lock().expect("poisoned").insert(ieee.clone(), now_ms());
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
            let mut source = Source { url: None, downgrade };
            let s = c.lock().config.settings.ota.clone();
            let ms = |k: &str, default: u64| Duration::from_millis(field(k).and_then(Json::as_u64).filter(|v| *v > 0).unwrap_or(default));
            let settings = DataSettings {
                request_timeout: ms("image_block_request_timeout", s.image_block_request_timeout),
                response_delay: ms("image_block_response_delay", s.image_block_response_delay),
                base_size: field("default_maximum_data_size")
                    .and_then(Json::as_u64)
                    .filter(|v| *v > 0)
                    .map_or(s.default_maximum_data_size, |v| v.min(255) as u8),
            };
            if let Some(hex) = field("hex") {
                let data = hex.get("data").and_then(Json::as_str).ok_or_else(|| anyhow!("Invalid payload"))?;
                let file_name = hex.get("file_name").and_then(Json::as_str).map_or_else(|| format!("{ieee}_{}", now_ms()), String::from);
                let dir = c.data_dir().join("ota");
                std::fs::create_dir_all(&dir)?;
                let path = dir.join(Path::new(&file_name).file_name().ok_or_else(|| anyhow!("invalid file_name"))?);
                std::fs::write(&path, hex::decode(data).context("invalid hex data")?)?;
                source.url = Some(path.to_string_lossy().into_owned());
            } else if let Some(url) = field("url").and_then(Json::as_str) {
                source.url = Some(url.into());
            } else if !supports_ota {
                bail!("Device '{device_name}' does not support OTA updates");
            }
            let (_busy, mut rx) = c.ota.busy(&ieee).ok_or_else(|| anyhow!("OTA update or check for update already in progress for '{device_name}'"))?;
            tracing::info!("OTA updating '{device_name}' to {} firmware", if downgrade { "previous" } else { "latest" });
            let from_build = read_build_id(c, &ieee).await;
            match update(c, &ieee, &source, settings, &mut rx).await {
                Ok((from, Some(to))) => {
                    tracing::info!("Finished update of '{device_name}'");
                    let mut from_json = json!({"file_version": from});
                    let mut to_json = json!({"file_version": to});
                    merge(&mut from_json, from_build);
                    merge(&mut to_json, read_build_id(c, &ieee).await);
                    Ok(json!({"id": id, "from": from_json, "to": to_json}))
                }
                Ok((_, None)) => bail!("Update of '{device_name}' failed (No image currently available)"),
                Err(e) => {
                    publish_update(c, &ieee, UpdateState::Available, None, None);
                    tracing::debug!("OTA update of '{device_name}' failed ({e:#})");
                    bail!("OTA update of '{device_name}' failed ({e:#})")
                }
            }
        }
        "schedule" | "unschedule" => bail!("Scheduled OTA updates are not supported, use 'device/ota_update/update'"),
        other => bail!("Unknown OTA request '{other}'"),
    }
}

fn merge(a: &mut Json, b: Json) {
    if let (Json::Object(a), Json::Object(b)) = (a, b) {
        a.extend(b);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A minimal valid OTA file: 56 byte header + one upgrade image sub-element.
    pub fn image_file(manufacturer: u16, image_type: u16, version: u32, data: &[u8]) -> Vec<u8> {
        let total = 56 + 6 + data.len() as u32;
        let mut f = FILE_IDENTIFIER.to_vec();
        f.extend_from_slice(&0x0100u16.to_le_bytes()); // header version
        f.extend_from_slice(&56u16.to_le_bytes()); // header length
        f.extend_from_slice(&0u16.to_le_bytes()); // field control
        f.extend_from_slice(&manufacturer.to_le_bytes());
        f.extend_from_slice(&image_type.to_le_bytes());
        f.extend_from_slice(&version.to_le_bytes());
        f.extend_from_slice(&2u16.to_le_bytes()); // stack version
        f.extend_from_slice(&[0u8; 32]); // header string
        f.extend_from_slice(&total.to_le_bytes());
        f.extend_from_slice(&0u16.to_le_bytes()); // tag: upgrade image
        f.extend_from_slice(&(data.len() as u32).to_le_bytes());
        f.extend_from_slice(data);
        f
    }

    #[test]
    fn parses_and_validates_images() {
        let data: Vec<u8> = (0..200u8).collect();
        let file = image_file(0x1286, 8199, 0x1009, &data);
        // a vendor prefix before the identifier is stripped
        let mut prefixed = vec![0xaa; 10];
        prefixed.extend_from_slice(&file);
        let sha = hex::encode(Sha512::digest(&prefixed));
        let image = parse_image(validate_firmware(&prefixed, Some(&sha)).unwrap()).unwrap();
        assert_eq!((image.manufacturer_code, image.image_type, image.file_version, image.total_size), (0x1286, 8199, 0x1009, 262));
        assert_eq!(image.raw, file);
        assert!(validate_firmware(&prefixed, Some("00")).is_err());
        let mut truncated = file.clone();
        truncated.truncate(100);
        assert!(parse_image(&truncated).is_err());
        let mut bad_size = file;
        bad_size[52] = 10;
        assert!(parse_image(&bad_size).is_err());
    }

    #[test]
    fn image_blocks_follow_herdsman() {
        let data = vec![7u8; 300];
        let image = parse_image(&image_file(0x1286, 1, 2, &data)).unwrap();
        let req = BlockRequest { manufacturer_code: 0x1286, image_type: 1, file_version: 2, file_offset: 100, maximum_data_size: 64, page_size: 0 };
        let (offset, chunk) = block(&image, &req, 0, 0, 50);
        assert_eq!((offset, chunk.len()), (100, 50));
        // limited by the device's maximum data size
        let small = BlockRequest { maximum_data_size: 32, ..req };
        assert_eq!(block(&image, &small, 0, 0, 50).1.len(), 32);
        // Insta / dresden elektronik: 40 bytes
        let insta = BlockRequest { manufacturer_code: manufacturer::INSTA, ..req };
        assert_eq!(block(&image, &insta, 0, 0, 50).1.len(), 40);
        // end of file
        let last = BlockRequest { file_offset: 340, ..req };
        assert_eq!(block(&image, &last, 0, 0, 50), (340, image.raw[340..].to_vec()));
        // page requests: blocks within the page
        assert_eq!(block(&image, &req, 50, 70, 50).1.len(), 20);
        let rsp = block_response(&req, 100, &[1, 2, 3]);
        assert_eq!(rsp, [0, 0x86, 0x12, 1, 0, 2, 0, 0, 0, 100, 0, 0, 0, 3, 1, 2, 3]);
    }

    #[test]
    fn finds_matching_index_entry() {
        let index: Vec<ImageMeta> = serde_json::from_value(json!([
            {"fileName": "a.ota", "fileVersion": 10, "url": "https://x/a.ota", "imageType": 1, "manufacturerCode": 4742, "modelId": "OTHER"},
            {"fileName": "tuya.ota", "fileVersion": 20, "url": "https://x/t.ota", "imageType": 1, "manufacturerCode": 4742,
             "manufacturerName": ["_TZ3000_2iiimqs9"], "minFileVersion": 5},
            {"fileName": "b.ota", "fileVersion": 9, "url": "https://x/b.ota", "imageType": 1, "manufacturerCode": 4742, "releaseNotes": "fixes"},
        ]))
        .unwrap();
        let dev = DeviceRecord { model_id: Some("TS011F".into()), manuf_name: Some("_TZ3000_2iiimqs9".into()), ..Default::default() };
        let current = Current { field_control: 0, manufacturer_code: 4742, image_type: 1, file_version: 7, hardware_version: None };
        assert_eq!(find_image(&index, &current, &dev, &OtaExtraMetas::default()).unwrap().url, "https://x/t.ota");
        let old = Current { file_version: 3, ..current };
        assert_eq!(find_image(&index, &old, &dev, &OtaExtraMetas::default()).unwrap().url, "https://x/b.ota");
        let other = DeviceRecord { manuf_name: Some("x".into()), ..dev.clone() };
        assert_eq!(find_image(&index, &current, &other, &OtaExtraMetas::default()).unwrap().url, "https://x/b.ota");
        let wrong_type = Current { image_type: 2, ..current };
        assert!(find_image(&index, &wrong_type, &dev, &OtaExtraMetas::default()).is_none());
    }

    /// Downloads the real zigbee-OTA index (network): HTTPS with the bundled root certificates
    /// and the index format. Run with `cargo test -- --ignored`.
    #[tokio::test]
    #[ignore = "needs network access"]
    async fn real_zigbee_ota_index_parses() {
        let images = fetch_index(Path::new("."), ZIGBEE_OTA_LATEST_URL).await.unwrap();
        assert!(images.len() > 500, "{}", images.len());
        assert!(images.iter().filter(|i| i.manufacturer_code == Some(manufacturer::COOLKIT)).count() > 10);
        assert!(images.iter().all(|i| i.file_version.is_some() && i.image_type.is_some()));
    }

    #[test]
    fn parses_query_next_image_request() {
        let q = Current::parse(&[0x01, 0x86, 0x12, 0x07, 0x20, 0x09, 0x10, 0x00, 0x00, 0x02, 0x00]).unwrap();
        assert_eq!(q, Current { field_control: 1, manufacturer_code: 0x1286, image_type: 0x2007, file_version: 0x1009, hardware_version: Some(2) });
        assert!(Current::parse(&[0x00, 0x86]).is_err());
    }
}
