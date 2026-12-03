//! Small helpers shared by all layers.

use std::ffi::OsString;
use std::path::PathBuf;

/// A file replaced atomically: `content` is written to `<path>.tmp`, which is then renamed over
/// `path`, so a crash never leaves a truncated file. Every file the program writes goes through
/// it. Build it while holding a lock and write it after releasing the lock: from async code with
/// [`FileWrite::write_async`] (the runtime has a single thread, which blocking I/O would stall),
/// at startup or in `spawn_blocking` with [`FileWrite::write`].
#[derive(Debug)]
pub struct FileWrite {
    path: PathBuf,
    content: Vec<u8>,
}

impl FileWrite {
    pub fn new(path: PathBuf, content: impl Into<Vec<u8>>) -> Self {
        Self {
            path,
            content: content.into(),
        }
    }

    pub fn path(&self) -> &std::path::Path {
        &self.path
    }

    /// Writes the file now, blocking the calling thread.
    pub fn write(&self) -> std::io::Result<()> {
        let mut tmp = OsString::from(&self.path);
        tmp.push(".tmp");
        std::fs::write(&tmp, &self.content)?;
        std::fs::rename(&tmp, &self.path)
    }

    /// Writes the file on Tokio's blocking pool.
    pub async fn write_async(self) -> std::io::Result<()> {
        tokio::task::spawn_blocking(move || self.write())
            .await
            .map_err(std::io::Error::other)?
    }
}

/// Current time as milliseconds since the Unix epoch (the unit zigbee2mqtt uses everywhere).
pub fn now_ms() -> i64 {
    chrono::Utc::now().timestamp_millis()
}

/// The local time zone offset now, in seconds east of UTC (JavaScript
/// `-new Date().getTimezoneOffset() * 60`).
pub fn local_utc_offset_secs() -> i64 {
    i64::from(chrono::Local::now().offset().local_minus_utc())
}

/// zigbee2mqtt `utils.capitalize`: the first character upper case.
pub fn capitalize(s: &str) -> String {
    let mut c = s.chars();
    c.next().map_or_else(String::new, |first| {
        first.to_uppercase().collect::<String>() + c.as_str()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn file_write_replaces_the_file_through_a_tmp_file() {
        let dir = std::env::temp_dir().join(format!("z2m-rs-file-write-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("database.db");
        std::fs::write(&path, "old").unwrap();
        FileWrite::new(path.clone(), "new").write().unwrap();
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "new");
        assert!(!dir.join("database.db.tmp").exists());
        let _ = std::fs::remove_dir_all(dir);
    }

    #[tokio::test]
    async fn file_write_async_writes_on_the_blocking_pool() {
        let dir = std::env::temp_dir().join(format!("z2m-rs-file-async-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("image.ota");
        FileWrite::new(path.clone(), vec![0x1e, 0xf1])
            .write_async()
            .await
            .unwrap();
        assert_eq!(std::fs::read(&path).unwrap(), [0x1e, 0xf1]);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn capitalizes_the_first_character() {
        assert_eq!(
            capitalize("statusChangeNotification"),
            "StatusChangeNotification"
        );
        assert_eq!(capitalize("l1"), "L1");
        assert_eq!(capitalize(""), "");
    }
}
