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

/// Completes at `deadline`, never without one (a `select!` branch for an optional timer).
pub async fn until(deadline: Option<tokio::time::Instant>) {
    match deadline {
        Some(deadline) => tokio::time::sleep_until(deadline).await,
        None => std::future::pending().await,
    }
}

/// Current time as milliseconds since the Unix epoch (the unit zigbee2mqtt uses everywhere).
pub fn now_ms() -> i64 {
    chrono::Utc::now().timestamp_millis()
}

/// The local time zone offset now, in seconds east of UTC (JavaScript
/// `-new Date().getTimezoneOffset() * 60`).
pub fn local_utc_offset_secs() -> i64 {
    local_utc_offset_at(chrono::Utc::now().timestamp())
}

/// The local time zone offset at the Unix time `utc`, in seconds east of UTC (herdsman
/// `getRuntimeLocalOffsetSeconds`); 0 when the local time doesn't exist.
pub fn local_utc_offset_at(utc: i64) -> i64 {
    use chrono::{Local, Offset, TimeZone};
    #[cfg(any(test, feature = "test-support"))]
    if let Some(offset) = TEST_UTC_OFFSET.get() {
        return offset;
    }
    Local
        .timestamp_opt(utc, 0)
        .single()
        .map_or(0, |t| i64::from(t.offset().fix().local_minus_utc()))
}

#[cfg(any(test, feature = "test-support"))]
thread_local! {
    static TEST_UTC_OFFSET: std::cell::Cell<Option<i64>> = const { std::cell::Cell::new(None) };
}

/// Runs `f` with the local time zone offset fixed to `secs` on this thread, so tests of time
/// formatting don't depend on the machine's zone.
#[cfg(any(test, feature = "test-support"))]
pub fn with_utc_offset<R>(secs: i64, f: impl FnOnce() -> R) -> R {
    let previous = TEST_UTC_OFFSET.replace(Some(secs));
    let r = f();
    TEST_UTC_OFFSET.set(previous);
    r
}

/// zigbee2mqtt `utils.capitalize`: the first character upper case.
pub fn capitalize(s: &str) -> String {
    let mut c = s.chars();
    c.next().map_or_else(String::new, |first| {
        first.to_uppercase().collect::<String>() + c.as_str()
    })
}

/// Runs `f`, catching a panic: its message as the error. For code that contains a panic as
/// zigbee2mqtt contains an exception (a converter); any other panic stops the program
/// ([`crate::tasks::Tasks`]). The panic hook has logged it with its location already.
pub fn catch_panic<T>(f: impl FnOnce() -> T) -> Result<T, String> {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)).map_err(|p| panic_message(&*p))
}

/// The message of a caught panic (`panic!` with a literal or a formatted message).
pub fn panic_message(payload: &(dyn std::any::Any + Send)) -> String {
    match (
        payload.downcast_ref::<&str>(),
        payload.downcast_ref::<String>(),
    ) {
        (Some(s), _) => (*s).to_string(),
        (_, Some(s)) => s.clone(),
        _ => "panic".to_string(),
    }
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
