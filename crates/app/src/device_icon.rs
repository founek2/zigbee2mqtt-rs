//! Device icons sent as base64 images (zigbee2mqtt `utils.matchBase64File` /
//! `saveBase64DeviceIcon`): `device/options` saves them as `device_icons/<md5>.<extension>` in
//! the data directory, and the option keeps that path, which the frontend serves.

use std::path::Path;

use md5::{Digest, Md5};
use model::util::FileWrite;
use protocol::js::buffer::base64_decode;

/// Node's `crypto.createHash("md5").update(data).digest("hex")`.
fn md5_hex(data: &[u8]) -> String {
    hex::encode(Md5::digest(data))
}

/// The image subtypes zigbee2mqtt accepts (its regex's allowlist, in its order): the subtype is
/// the file's extension.
const EXTENSIONS: [&str; 6] = ["gif", "jpeg", "jpg", "png", "svg+xml", "webp"];

/// A `data:image/<extension>;base64,<data>` found in an option value.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Base64Icon<'a> {
    /// lower case
    extension: String,
    data: &'a str,
}

/// zigbee2mqtt's `/data:image\/(?<extension>gif|jpe?g|png|svg\+xml|webp);base64,(?<data>.+)/i`:
/// anywhere in `value`, case-insensitive; the data runs to the end of the line.
pub(crate) fn match_base64(value: &str) -> Option<Base64Icon<'_>> {
    const PREFIX: &str = "data:image/";
    const MARKER: &str = ";base64,";
    let lower = value.to_ascii_lowercase();
    lower.match_indices(PREFIX).find_map(|(at, _)| {
        let rest = &lower[at + PREFIX.len()..];
        let extension = EXTENSIONS
            .iter()
            .find(|e| rest.starts_with(*e) && rest[e.len()..].starts_with(MARKER))?;
        let start = at + PREFIX.len() + extension.len() + MARKER.len();
        // JavaScript's `.` stops at line terminators
        let data = value[start..]
            .split(['\n', '\r', '\u{2028}', '\u{2029}'])
            .next()
            .unwrap_or_default();
        (!data.is_empty()).then(|| Base64Icon {
            extension: (*extension).to_string(),
            data,
        })
    })
}

/// The path to put in the option (`device_icons/<md5>.<extension>`) and the file to write.
fn icon_file(data_dir: &Path, icon: &Base64Icon<'_>) -> (String, FileWrite) {
    let setting = format!(
        "device_icons/{}.{}",
        md5_hex(icon.data.as_bytes()),
        icon.extension
    );
    let file = FileWrite::new(data_dir.join(&setting), base64_decode(icon.data));
    (setting, file)
}

/// Saves `icon` in `data_dir`; the path to put in the option (`device_icons/<md5>.<extension>`).
pub(crate) async fn save(data_dir: &Path, icon: &Base64Icon<'_>) -> std::io::Result<String> {
    let (setting, file) = icon_file(data_dir, icon);
    if let Some(dir) = file.path().parent() {
        tokio::fs::create_dir_all(dir).await?;
    }
    file.write_async().await?;
    Ok(setting)
}

/// [`save`] at startup (the settings migration).
pub(crate) fn save_now(data_dir: &Path, icon: &Base64Icon<'_>) -> std::io::Result<String> {
    let (setting, file) = icon_file(data_dir, icon);
    if let Some(dir) = file.path().parent() {
        std::fs::create_dir_all(dir)?;
    }
    file.write()?;
    Ok(setting)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn matched(value: &str) -> Option<(String, &str)> {
        match_base64(value).map(|m| (m.extension, m.data))
    }

    /// Cases of zigbee2mqtt's regex: the allowlist, case, anywhere in the value, up to the end
    /// of the line.
    #[test]
    fn matches_like_zigbee2mqtt() {
        assert_eq!(
            matched("data:image/png;base64,iVBORw0KGgo="),
            Some(("png".into(), "iVBORw0KGgo="))
        );
        assert_eq!(
            matched("x DATA:Image/SVG+XML;BASE64,PHN2Zz4=\nnext"),
            Some(("svg+xml".into(), "PHN2Zz4="))
        );
        assert_eq!(
            matched("data:image/jpg;base64,/9j/"),
            Some(("jpg".into(), "/9j/"))
        );
        assert_eq!(
            matched("data:image/bmp;base64,Qk0= data:image/gif;base64,R0lG"),
            Some(("gif".into(), "R0lG"))
        );
        for value in [
            "device_icons/a.png",
            "https://example.com/a.png",
            "data:image/png;base64,",
            "data:image/../x;base64,AAAA",
            "data:image/png,AAAA",
        ] {
            assert_eq!(matched(value), None, "{value}");
        }
    }

    #[tokio::test]
    async fn saves_the_decoded_image_under_its_hash() {
        let dir = std::env::temp_dir().join(format!("z2m-icons-{}", std::process::id()));
        let icon = match_base64("data:image/PNG;base64,aGVsbG8=").unwrap();
        let setting = save(&dir, &icon).await.unwrap();
        // md5("aGVsbG8="): the hash is of the base64 text, as zigbee2mqtt's
        assert_eq!(setting, "device_icons/0733351879b2fa9bd05c7ca3061529c0.png");
        assert_eq!(std::fs::read(dir.join(&setting)).unwrap(), b"hello");
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
