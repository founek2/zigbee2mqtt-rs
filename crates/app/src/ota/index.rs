//! zigbee-OTA image index: download, override index, and matching an image to a device.

use std::path::{Path, PathBuf};
use std::time::Duration;

use anyhow::{Context, Result, anyhow};
use serde::Deserialize;

use super::image::{parse_image, validate_firmware};
use devices::OtaExtraMetas;
use model::database::DeviceRecord;
pub use model::database::OtaSource as Source;
use protocol::zcl::Reader;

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

/// The time a download of an index or an image may take, from the lookup of the server's name to
/// the last byte. Without a limit, a server that stops answering keeps the device's session.
const DOWNLOAD_TIMEOUT: Duration = Duration::from_secs(5 * 60);
/// The part of it for setting up the connection.
const CONNECT_TIMEOUT: Duration = Duration::from_secs(20);

/// The HTTP client of OTA downloads: rustls with the `ring` provider (the only crypto library
/// linked, see `ureq` in Cargo.toml) and webpki's root certificates.
#[expect(
    deprecated,
    reason = "ring keeps aws-lc-rs (cmake, a C toolchain) out of the musl build; no post-quantum key exchange"
)]
fn agent() -> &'static ureq::Agent {
    static AGENT: std::sync::LazyLock<ureq::Agent> = std::sync::LazyLock::new(|| {
        let tls = ureq::tls::TlsConfig::builder()
            .unversioned_rustls_crypto_provider(std::sync::Arc::new(
                rustls::crypto::ring::default_provider(),
            ))
            .build();
        ureq::Agent::config_builder()
            .tls_config(tls)
            .timeout_connect(Some(CONNECT_TIMEOUT))
            .timeout_global(Some(DOWNLOAD_TIMEOUT))
            .build()
            .new_agent()
    });
    &AGENT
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
    // a blocking task can't be cancelled: the client's own limits end its thread
    let download = tokio::task::spawn_blocking(move || -> Result<Vec<u8>> {
        tracing::debug!("Downloading {url}");
        let mut rsp = agent()
            .get(&url)
            .call()
            .with_context(|| format!("GET {url}"))?;
        rsp.body_mut()
            .with_config()
            .limit(32 * 1024 * 1024)
            .read_to_vec()
            .with_context(|| format!("reading {url}"))
    });
    tokio::time::timeout(DOWNLOAD_TIMEOUT, download)
        .await
        .map_err(|_| anyhow!("GET {location}: timeout"))??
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
            tracing::info!("Failed to download main index, only override index is loaded ({e:#})");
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
        let file_version = r.u32().ok_or_else(|| anyhow!("short query"))?;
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
    use std::io::{BufRead, Write};

    use serde_json::json;

    use super::*;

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
            ..dev.test_copy()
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

    /// Serves `files` (path, content) over HTTP, 404 for anything else; returns the base URL.
    fn serve(files: &'static [(&'static str, &'static str)]) -> String {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}", listener.local_addr().unwrap());
        std::thread::spawn(move || {
            for stream in listener.incoming() {
                let mut stream = stream.unwrap();
                let mut request = String::new();
                let mut reader = std::io::BufReader::new(stream.try_clone().unwrap());
                // the request line and the headers, up to the empty line
                while reader.read_line(&mut request).unwrap() > 2 {}
                let path = request.split(' ').nth(1).unwrap();
                let file = files.iter().find(|(name, _)| *name == path);
                let (status, body) = file.map_or(("404 Not Found", ""), |(_, b)| ("200 OK", *b));
                let length = body.len();
                let head = format!(
                    "HTTP/1.1 {status}\r\nContent-Length: {length}\r\nConnection: close\r\n\r\n"
                );
                stream.write_all((head + body).as_bytes()).unwrap();
            }
        });
        url
    }

    /// Entries of zigbee-OTA's index.json (2026-12-20): one with every field, one with few and
    /// a header string that isn't text.
    const MAIN_INDEX: &str = r#"[
        {"fileName": "Pico_Switch_V1.0.6.ota", "fileVersion": 262, "fileSize": 310098,
         "originalUrl": "https://github.com/Aeotec-ccheng/aeotecZigbeeProducts/main/ZigbeeOTAUpdates/Pico_Switch_V1.0.6.ota",
         "url": "https://raw.githubusercontent.com/Koenkk/zigbee-OTA/master/images/Aeotec/Pico_Switch_V1.0.6.ota",
         "imageType": 2050, "manufacturerCode": 4880, "sha512": "5a42d396",
         "otaHeaderString": "EBL SinglePicoSw", "hardwareVersionMax": 1, "hardwareVersionMin": 1,
         "manufacturerName": ["AEOTEC", "Aeotec", "aeotec"], "maxFileVersion": 261,
         "minFileVersion": 0, "modelId": "ZGA002", "releaseNotes": ""},
        {"fileName": "1135-0100-1000002A-Kobold.zigbee", "fileVersion": 268435498, "fileSize": 244094,
         "url": "https://raw.githubusercontent.com/Koenkk/zigbee-OTA/master/images/DresdenElektronik/1135-0100-1000002A-Kobold.zigbee",
         "imageType": 256, "manufacturerCode": 4405, "sha512": "0905f0e6",
         "otaHeaderString": "`\ufffd.@\u0010/@\ufffdn`\n"}
    ]"#;

    const OVERRIDE_INDEX: &str = r#"[
        {"url": "https://x/own.ota", "fileVersion": 1, "imageType": 2, "manufacturerCode": 3}
    ]"#;

    fn source(url: String) -> Source {
        Source {
            url: Some(url),
            ..Source::default()
        }
    }

    #[tokio::test]
    async fn downloads_the_index() {
        let server = serve(&[("/index.json", MAIN_INDEX), ("/own.json", OVERRIDE_INDEX)]);
        let main = source(format!("{server}/index.json"));
        let images = get_index(Path::new("."), None, &main).await.unwrap();
        let [pico, kobold] = images.as_slice() else {
            panic!("{images:?}")
        };
        let expected = ImageMeta {
            url: "https://raw.githubusercontent.com/Koenkk/zigbee-OTA/master/images/Aeotec/Pico_Switch_V1.0.6.ota".into(),
            file_version: Some(262),
            image_type: Some(2050),
            manufacturer_code: Some(4880),
            sha512: Some("5a42d396".into()),
            ota_header_string: Some("EBL SinglePicoSw".into()),
            model_id: Some("ZGA002".into()),
            manufacturer_name: Some(vec!["AEOTEC".into(), "Aeotec".into(), "aeotec".into()]),
            release_notes: Some(String::new()),
            min_file_version: Some(0),
            max_file_version: Some(261),
            hardware_version_min: Some(1),
            hardware_version_max: Some(1),
            force: None,
        };
        assert_eq!(*pico, expected);
        assert_eq!(kobold.file_version, Some(268_435_498));
        assert_eq!(kobold.model_id, None);

        // the override index comes first
        let own = format!("{server}/own.json");
        let images = get_index(Path::new("."), Some(&own), &main).await.unwrap();
        assert_eq!(images.len(), 3);
        assert_eq!(images[0].url, "https://x/own.ota");
    }

    /// Without the main index, the images of an override index are still found.
    #[tokio::test]
    async fn main_index_that_cannot_be_downloaded() {
        let server = serve(&[("/own.json", OVERRIDE_INDEX), ("/page.json", "<html>")]);
        let missing = source(format!("{server}/index.json"));
        let error = get_index(Path::new("."), None, &missing).await.unwrap_err();
        let error = format!("{error:#}");
        assert!(
            error.contains("/index.json") && error.contains("404"),
            "{error}"
        );
        let page = source(format!("{server}/page.json"));
        let error = get_index(Path::new("."), None, &page).await.unwrap_err();
        assert!(
            error.to_string().starts_with("parsing index http://"),
            "{error}"
        );

        let own = format!("{server}/own.json");
        let images = get_index(Path::new("."), Some(&own), &missing)
            .await
            .unwrap();
        assert_eq!(images.len(), 1);
    }

    /// A server that takes the request and never answers: the download fails after five minutes,
    /// which ends the device's session.
    #[tokio::test(start_paused = true)]
    async fn a_download_that_hangs_ends() {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}/index.json", listener.local_addr().unwrap());
        let location = url.clone();
        let download = tokio::spawn(async move { fetch(Path::new("."), &location).await });
        let accepted = tokio::task::spawn_blocking(move || listener.accept().unwrap());
        let (silent, _) = accepted.await.unwrap();
        // the paused clock doesn't advance by itself while the download's thread runs
        let finished_after = async |secs| {
            tokio::time::advance(Duration::from_secs(secs)).await;
            for _ in 0..20 {
                tokio::task::yield_now().await;
            }
            download.is_finished()
        };
        assert!(!finished_after(299).await);
        assert!(finished_after(1).await);
        let error = download.await.unwrap().unwrap_err();
        assert_eq!(error.to_string(), format!("GET {url}: timeout"));
        // the thread, which runs on the real clock, has limits of its own
        let limits = agent().config().timeouts();
        assert_eq!(limits.connect, Some(Duration::from_secs(20)));
        assert_eq!(limits.global, Some(Duration::from_secs(300)));
        // ends it now
        drop(silent);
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
