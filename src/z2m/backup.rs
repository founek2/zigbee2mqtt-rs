//! `bridge/request/backup`: the data directory (without `log/` and `ota/`) as a base64 zip.

use std::io::Write;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use flate2::Crc;
use flate2::write::DeflateEncoder;

/// The files below `dir`, as paths relative to it (sorted, `/` separated).
fn files(dir: &Path) -> Result<Vec<(String, PathBuf)>> {
    let mut out = vec![];
    let mut pending = vec![dir.to_path_buf()];
    while let Some(d) = pending.pop() {
        for entry in std::fs::read_dir(&d).with_context(|| format!("reading {}", d.display()))? {
            let path = entry?.path();
            if path.is_dir() {
                pending.push(path);
            } else if let Ok(rel) = path.strip_prefix(dir) {
                let name = rel
                    .components()
                    .map(|c| c.as_os_str().to_string_lossy())
                    .collect::<Vec<_>>()
                    .join("/");
                out.push((name, path));
            }
        }
    }
    out.sort();
    Ok(out)
}

/// MS-DOS date and time of now (local time)
#[expect(
    clippy::cast_possible_truncation,
    reason = "the MS-DOS fields fit 16 bits (years 1980..2107)"
)]
fn dos_time() -> (u16, u16) {
    use chrono::{Datelike, Timelike};
    let now = chrono::Local::now();
    let time = (now.hour() << 11 | now.minute() << 5 | (now.second() / 2)) as u16;
    let year = u32::try_from(now.year() - 1980).unwrap_or(0);
    let date = (year << 9 | now.month() << 5 | now.day()) as u16;
    (time, date)
}

/// A zip archive of `entries` (deflated, level 6 like zigbee2mqtt's fflate).
#[expect(
    clippy::cast_possible_truncation,
    reason = "zip32: the data directory is far below 4 GiB and 65535 files"
)]
pub fn zip(entries: &[(String, Vec<u8>)]) -> Result<Vec<u8>> {
    let (time, date) = dos_time();
    let (mut out, mut central) = (vec![], vec![]);
    for (name, data) in entries {
        let mut crc = Crc::new();
        crc.update(data);
        let mut encoder = DeflateEncoder::new(vec![], flate2::Compression::new(6));
        encoder.write_all(data)?;
        let compressed = encoder.finish()?;
        let offset = out.len() as u32;
        // UTF-8 names (bit 11)
        let flags: u16 = if name.is_ascii() { 0 } else { 1 << 11 };
        let common = |v: &mut Vec<u8>| {
            v.extend(20u16.to_le_bytes()); // version needed
            v.extend(flags.to_le_bytes());
            v.extend(8u16.to_le_bytes()); // deflate
            v.extend(time.to_le_bytes());
            v.extend(date.to_le_bytes());
            v.extend(crc.sum().to_le_bytes());
            v.extend((compressed.len() as u32).to_le_bytes());
            v.extend((data.len() as u32).to_le_bytes());
            v.extend((name.len() as u16).to_le_bytes());
            v.extend(0u16.to_le_bytes()); // extra
        };
        out.extend(0x0403_4b50u32.to_le_bytes());
        common(&mut out);
        out.extend(name.as_bytes());
        out.extend(&compressed);
        central.extend(0x0201_4b50u32.to_le_bytes());
        central.extend(20u16.to_le_bytes()); // version made by
        common(&mut central);
        central.extend([0; 8]); // comment length, disk, internal attributes
        central.extend(0u32.to_le_bytes()); // external attributes
        central.extend(offset.to_le_bytes());
        central.extend(name.as_bytes());
    }
    let central_offset = out.len() as u32;
    out.extend(&central);
    out.extend(0x0605_4b50u32.to_le_bytes());
    out.extend([0; 4]); // disk numbers
    out.extend((entries.len() as u16).to_le_bytes());
    out.extend((entries.len() as u16).to_le_bytes());
    out.extend((central.len() as u32).to_le_bytes());
    out.extend(central_offset.to_le_bytes());
    out.extend(0u16.to_le_bytes()); // comment
    Ok(out)
}

/// Standard base64 with padding
pub fn base64(data: &[u8]) -> String {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(data.len().div_ceil(3) * 4);
    for chunk in data.chunks(3) {
        let b = [
            chunk[0],
            chunk.get(1).copied().unwrap_or(0),
            chunk.get(2).copied().unwrap_or(0),
        ];
        let n = u32::from(b[0]) << 16 | u32::from(b[1]) << 8 | u32::from(b[2]);
        for i in 0..4 {
            if i <= chunk.len() {
                out.push(ALPHABET[(n >> (18 - 6 * i) & 63) as usize] as char);
            } else {
                out.push('=');
            }
        }
    }
    out
}

/// zigbee2mqtt `backup`: every file of the data directory but `log/` and `ota/`, zipped.
pub fn data_zip(dir: &Path) -> Result<Vec<u8>> {
    let mut entries = vec![];
    for (name, path) in files(dir)? {
        if name.starts_with("log/") || name.starts_with("ota/") {
            continue;
        }
        let data = std::fs::read(&path).with_context(|| format!("reading {}", path.display()))?;
        entries.push((name, data));
    }
    zip(&entries)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn base64_pads() {
        assert_eq!(base64(b""), "");
        assert_eq!(base64(b"f"), "Zg==");
        assert_eq!(base64(b"fo"), "Zm8=");
        assert_eq!(base64(b"foobar"), "Zm9vYmFy");
    }

    #[test]
    fn zip_entries_inflate_back() {
        let z = zip(&[
            (
                "configuration.yaml".into(),
                b"homeassistant: false\n".repeat(20),
            ),
            ("sub/state.json".into(), b"{}".to_vec()),
        ])
        .unwrap();
        // end of central directory: 2 entries
        let eocd = &z[z.len() - 22..];
        assert_eq!(&eocd[..4], &0x0605_4b50u32.to_le_bytes());
        assert_eq!(u16::from_le_bytes([eocd[10], eocd[11]]), 2);
        // the first entry inflates to its content and matches its CRC
        let csize = u32::from_le_bytes(z[18..22].try_into().unwrap()) as usize;
        let name_len = u16::from_le_bytes([z[26], z[27]]) as usize;
        let start = 30 + name_len;
        let mut inflated = vec![];
        std::io::Read::read_to_end(
            &mut flate2::read::DeflateDecoder::new(&z[start..start + csize]),
            &mut inflated,
        )
        .unwrap();
        assert_eq!(inflated, b"homeassistant: false\n".repeat(20));
        let mut crc = Crc::new();
        crc.update(&inflated);
        assert_eq!(u32::from_le_bytes(z[14..18].try_into().unwrap()), crc.sum());
    }
}
