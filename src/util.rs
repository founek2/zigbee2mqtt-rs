//! Small helpers shared by all layers.

use std::ffi::OsString;
use std::path::PathBuf;

/// A file replaced atomically: `content` is written to `<path>.tmp`, which is then renamed over
/// `path`. Built while holding a lock, [`FileWrite::write`] runs later without it (in
/// `spawn_blocking`, the runtime has a single thread).
#[derive(Debug)]
pub struct FileWrite {
    path: PathBuf,
    content: String,
}

impl FileWrite {
    pub fn new(path: PathBuf, content: String) -> Self {
        Self { path, content }
    }

    pub fn path(&self) -> &std::path::Path {
        &self.path
    }

    pub fn write(&self) -> std::io::Result<()> {
        let mut tmp = OsString::from(&self.path);
        tmp.push(".tmp");
        std::fs::write(&tmp, &self.content)?;
        std::fs::rename(&tmp, &self.path)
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
        FileWrite::new(path.clone(), "new".into()).write().unwrap();
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "new");
        assert!(!dir.join("database.db.tmp").exists());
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
