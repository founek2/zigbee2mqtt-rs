//! `bridge/request/backup`: the data directory (without `log/` and `ota/`) as a base64 zip.

use std::io::Write;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use flate2::Crc;
use flate2::write::DeflateEncoder;

/// The regular files below `dir`, as paths relative to it (sorted, `/` separated). Symbolic
/// links are skipped, as zigbee2mqtt's `getAllFiles` does, so nothing outside `dir` gets in and
/// a link loop ends; so are FIFOs, sockets and devices (which zigbee2mqtt fails on).
fn files(dir: &Path) -> Result<Vec<(String, PathBuf)>> {
    let mut out = vec![];
    let mut pending = vec![dir.to_path_buf()];
    while let Some(d) = pending.pop() {
        for entry in std::fs::read_dir(&d).with_context(|| format!("reading {}", d.display()))? {
            let entry = entry?;
            // the entry itself, not what a link points to
            let kind = entry.file_type()?;
            let path = entry.path();
            if kind.is_dir() {
                pending.push(path);
            } else if !kind.is_file() {
                continue;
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
        central.extend([0; 6]); // comment length, disk, internal attributes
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

    /// zigbee2mqtt `getAllFiles` skips symbolic links: neither a linked file nor a linked
    /// directory outside the data directory is backed up, a link back into it doesn't loop,
    /// and a FIFO (which would block the read) is skipped too.
    #[test]
    fn links_and_special_files_are_not_backed_up() {
        let root = std::env::temp_dir().join(format!("z2m-rs-backup-links-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let (data, outside) = (root.join("data"), root.join("outside"));
        std::fs::create_dir_all(data.join("sub")).unwrap();
        std::fs::create_dir_all(&outside).unwrap();
        std::fs::write(data.join("configuration.yaml"), "a: 1\n").unwrap();
        std::fs::write(data.join("sub/state.json"), "{}").unwrap();
        std::fs::write(outside.join("secret"), "x").unwrap();
        let link = |to: &Path, name: &str| std::os::unix::fs::symlink(to, data.join(name)).unwrap();
        link(&outside.join("secret"), "file_link");
        link(&outside, "dir_link");
        link(&data, "sub/loop");
        let fifo = std::process::Command::new("mkfifo")
            .arg(data.join("fifo"))
            .status()
            .unwrap();
        assert!(fifo.success());

        let names: Vec<String> = files(&data).unwrap().into_iter().map(|(n, _)| n).collect();
        assert_eq!(names, ["configuration.yaml", "sub/state.json"]);
        assert!(data_zip(&data).is_ok());
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn zip_entries_inflate_back() {
        let z = zip(&[
            (
                "configuration.yaml".into(),
                b"homeassistant:\n  enabled: false\n".repeat(20),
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
        assert_eq!(inflated, b"homeassistant:\n  enabled: false\n".repeat(20));
        let mut crc = Crc::new();
        crc.update(&inflated);
        assert_eq!(u32::from_le_bytes(z[14..18].try_into().unwrap()), crc.sum());
    }

    /// Programs read the directory at the end, not the entries: each record starts where the one
    /// before it stops, and the last stops at the end record.
    #[test]
    fn zip_directory_is_read_record_by_record() {
        let names = ["configuration.yaml", "sub/state.json", "geräte.json"];
        let entries = names.map(|n| (n.to_string(), n.as_bytes().repeat(9)));
        let z = zip(&entries).unwrap();
        let u16_at = |at: usize| u16::from_le_bytes(z[at..at + 2].try_into().unwrap()) as usize;
        let u32_at = |at: usize| u32::from_le_bytes(z[at..at + 4].try_into().unwrap()) as usize;
        let end = z.len() - 22;
        let mut at = u32_at(end + 16);
        assert_eq!(at + u32_at(end + 12), end);
        for name in names {
            assert_eq!(u32_at(at), 0x0201_4b50);
            let local = u32_at(at + 42);
            assert_eq!(u32_at(local), 0x0403_4b50);
            assert_eq!(&z[at + 46..at + 46 + name.len()], name.as_bytes());
            assert_eq!(&z[local + 30..local + 30 + name.len()], name.as_bytes());
            at += 46 + u16_at(at + 28) + u16_at(at + 30) + u16_at(at + 32);
        }
        assert_eq!(at, end);
    }
}
