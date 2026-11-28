//! zigbee-OTA image index: download, override index, and matching an image to a device.

use std::path::{Path, PathBuf};

use anyhow::{Context, Result, anyhow};
use serde::Deserialize;

use super::image::{parse_image, validate_firmware};
use crate::database::DeviceRecord;
use crate::devices::OtaExtraMetas;
use crate::protocol::zcl::Reader;

const ZIGBEE_OTA_LATEST_URL: &str =
    "https://raw.githubusercontent.com/Koenkk/zigbee-OTA/master/index.json";
const ZIGBEE_OTA_PREVIOUS_URL: &str =
    "https://raw.githubusercontent.com/Koenkk/zigbee-OTA/master/index1.json";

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
    if p.is_absolute() {
        p.to_path_buf()
    } else {
        data_dir.join(p)
    }
}

/// Reads a URL (HTTPS, rustls) or a local file.
pub(super) async fn fetch(data_dir: &Path, location: &str) -> Result<Vec<u8>> {
    if !is_url(location) {
        let path = local_path(data_dir, location);
        return tokio::fs::read(&path)
            .await
            .with_context(|| format!("reading {}", path.display()));
    }
    let url = location.to_string();
    tokio::task::spawn_blocking(move || -> Result<Vec<u8>> {
        tracing::debug!("Downloading {url}");
        let mut rsp = ureq::get(&url)
            .call()
            .with_context(|| format!("GET {url}"))?;
        rsp.body_mut()
            .with_config()
            .limit(32 * 1024 * 1024)
            .read_to_vec()
            .with_context(|| format!("reading {url}"))
    })
    .await?
}

async fn fetch_index(data_dir: &Path, location: &str) -> Result<Vec<ImageMeta>> {
    let bytes = fetch(data_dir, location).await?;
    serde_json::from_slice(&bytes).with_context(|| format!("parsing index {location}"))
}

/// `getOtaIndex`: the override index first (local images get their fields from the file
/// header), then the main index (zigbee-OTA or `source.url`).
pub(super) async fn get_index(
    data_dir: &Path,
    override_location: Option<&str>,
    source: &Source,
) -> Result<Vec<ImageMeta>> {
    let main = match &source.url {
        Some(url) => url.clone(),
        None if source.downgrade => ZIGBEE_OTA_PREVIOUS_URL.into(),
        None => ZIGBEE_OTA_LATEST_URL.into(),
    };
    let Some(override_location) = override_location else {
        return fetch_index(data_dir, &main).await;
    };
    tracing::debug!("Loading override index '{override_location}'");
    let mut images = vec![];
    for mut meta in fetch_index(data_dir, override_location).await? {
        let complete = meta.image_type.is_some()
            && meta.manufacturer_code.is_some()
            && meta.file_version.is_some();
        if !is_url(&meta.url) && !complete {
            let bytes = fetch(data_dir, &meta.url).await?;
            let image = parse_image(validate_firmware(&bytes, meta.sha512.as_deref())?)?;
            meta.image_type = Some(image.image_type);
            meta.manufacturer_code = Some(image.manufacturer_code);
            meta.file_version = Some(image.file_version);
        }
        images.push(meta);
    }
    match fetch_index(data_dir, &main).await {
        Ok(main) => images.extend(main),
        Err(e) => {
            tracing::info!("Failed to download main index, only override index is loaded ({e:#})")
        }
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
        let mut r = Reader::new(p);
        let field_control = r.u8().ok_or_else(|| anyhow!("short query"))?;
        let manufacturer_code = r.u16().ok_or_else(|| anyhow!("short query"))?;
        let image_type = r.u16().ok_or_else(|| anyhow!("short query"))?;
        let file_version = r.uint_n(4).ok_or_else(|| anyhow!("short query"))? as u32;
        let hardware_version = if field_control & 1 != 0 {
            r.u16()
        } else {
            None
        };
        Ok(Self {
            field_control,
            manufacturer_code,
            image_type,
            file_version,
            hardware_version,
        })
    }
}

/// `findMatchingOtaImage`
pub fn find_image<'a>(
    images: &'a [ImageMeta],
    current: &Current,
    dev: &DeviceRecord,
    extra: &OtaExtraMetas,
) -> Option<&'a ImageMeta> {
    images.iter().find(|i| {
        i.image_type == Some(current.image_type)
            && i.manufacturer_code == Some(current.manufacturer_code)
            && i.min_file_version.is_none_or(|v| current.file_version >= v)
            && i.max_file_version.is_none_or(|v| current.file_version <= v)
            && i.model_id.as_ref().is_none_or(|m| {
                Some(m) == dev.model_id.as_ref() || Some(m) == extra.model_id.as_ref()
            })
            && i.manufacturer_name.as_ref().is_none_or(|names| {
                dev.manuf_name.as_ref().is_some_and(|n| names.contains(n))
                    || extra
                        .manufacturer_name
                        .as_ref()
                        .is_some_and(|n| names.contains(n))
            })
            && extra
                .ota_header_string
                .as_ref()
                .is_none_or(|h| i.ota_header_string.as_ref() == Some(h))
            && i.hardware_version_min.is_none_or(|min| {
                current.hardware_version.is_some_and(|h| h >= min)
                    || extra.hardware_version_min.is_some_and(|h| h >= min)
            })
            && i.hardware_version_max.is_none_or(|max| {
                current.hardware_version.is_some_and(|h| h <= max)
                    || extra.hardware_version_max.is_some_and(|h| h <= max)
            })
    })
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::services::ota::image::manufacturer;

    #[test]
    fn finds_matching_index_entry() {
        let index: Vec<ImageMeta> = serde_json::from_value(json!([
            {"fileName": "a.ota", "fileVersion": 10, "url": "https://x/a.ota", "imageType": 1, "manufacturerCode": 4742, "modelId": "OTHER"},
            {"fileName": "tuya.ota", "fileVersion": 20, "url": "https://x/t.ota", "imageType": 1, "manufacturerCode": 4742,
             "manufacturerName": ["_TZ3000_2iiimqs9"], "minFileVersion": 5},
            {"fileName": "b.ota", "fileVersion": 9, "url": "https://x/b.ota", "imageType": 1, "manufacturerCode": 4742, "releaseNotes": "fixes"},
        ]))
        .unwrap();
        let dev = DeviceRecord {
            model_id: Some("TS011F".into()),
            manuf_name: Some("_TZ3000_2iiimqs9".into()),
            ..Default::default()
        };
        let current = Current {
            field_control: 0,
            manufacturer_code: 4742,
            image_type: 1,
            file_version: 7,
            hardware_version: None,
        };
        assert_eq!(
            find_image(&index, &current, &dev, &OtaExtraMetas::default())
                .unwrap()
                .url,
            "https://x/t.ota"
        );
        let old = Current {
            file_version: 3,
            ..current
        };
        assert_eq!(
            find_image(&index, &old, &dev, &OtaExtraMetas::default())
                .unwrap()
                .url,
            "https://x/b.ota"
        );
        let other = DeviceRecord {
            manuf_name: Some("x".into()),
            ..dev.clone()
        };
        assert_eq!(
            find_image(&index, &current, &other, &OtaExtraMetas::default())
                .unwrap()
                .url,
            "https://x/b.ota"
        );
        let wrong_type = Current {
            image_type: 2,
            ..current
        };
        assert!(find_image(&index, &wrong_type, &dev, &OtaExtraMetas::default()).is_none());
    }

    /// Downloads the real zigbee-OTA index (network): HTTPS with the bundled root certificates
    /// and the index format. Run with `cargo test -- --ignored`.
    #[tokio::test]
    #[ignore = "needs network access"]
    async fn real_zigbee_ota_index_parses() {
        let images = fetch_index(Path::new("."), ZIGBEE_OTA_LATEST_URL)
            .await
            .unwrap();
        assert!(images.len() > 500, "{}", images.len());
        assert!(
            images
                .iter()
                .filter(|i| i.manufacturer_code == Some(manufacturer::COOLKIT))
                .count()
                > 10
        );
        assert!(
            images
                .iter()
                .all(|i| i.file_version.is_some() && i.image_type.is_some())
        );
    }

    #[test]
    fn parses_query_next_image_request() {
        let q = Current::parse(&[
            0x01, 0x86, 0x12, 0x07, 0x20, 0x09, 0x10, 0x00, 0x00, 0x02, 0x00,
        ])
        .unwrap();
        assert_eq!(
            q,
            Current {
                field_control: 1,
                manufacturer_code: 0x1286,
                image_type: 0x2007,
                file_version: 0x1009,
                hardware_version: Some(2)
            }
        );
        assert!(Current::parse(&[0x00, 0x86]).is_err());
    }
}
