//! Small helpers shared by all layers.

use std::ffi::OsString;
use std::fs::{File, OpenOptions, Permissions};
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};

/// A file replaced atomically: `content` is written to `<path>.tmp`, synced to disk and renamed
/// over `path`, so neither a crash nor a power loss leaves a truncated or empty file. Every file
/// the program writes goes through it. Build it while holding a lock and write it after
/// releasing the lock: from async code with [`FileWrite::write_async`] (the runtime has a single
/// thread, which blocking I/O would stall), at startup or in `spawn_blocking` with
/// [`FileWrite::write`].
///
/// The file replaced keeps its permissions, and a symbolic link its place: its target is
/// replaced (zigbee2mqtt writes `configuration.yaml` in place, which keeps both). A new file has
/// the default mode, as zigbee2mqtt's.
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

    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Writes the file now, blocking the calling thread.
    pub fn write(&self) -> std::io::Result<()> {
        let path = link_target(&self.path)?;
        let mut tmp = OsString::from(&path);
        tmp.push(".tmp");
        let tmp = PathBuf::from(tmp);
        let permissions = std::fs::metadata(&path).ok().map(|m| m.permissions());
        write_synced(&tmp, &self.content, permissions)?;
        match std::fs::rename(&tmp, &path) {
            Ok(()) => {
                sync_dir(&path);
                Ok(())
            }
            // a file bind-mounted on its own (Docker) or `.tmp` on another file system: the
            // file is written in place, as zigbee2mqtt writes `configuration.yaml`
            Err(e)
                if matches!(
                    e.kind(),
                    ErrorKind::ResourceBusy | ErrorKind::CrossesDevices
                ) =>
            {
                let _ = std::fs::remove_file(&tmp);
                write_synced(&path, &self.content, None)
            }
            Err(e) => Err(e),
        }
    }

    /// Writes the file on Tokio's blocking pool.
    pub async fn write_async(self) -> std::io::Result<()> {
        tokio::task::spawn_blocking(move || self.write())
            .await
            .map_err(std::io::Error::other)?
    }
}

/// `path`, or the file a symbolic link at `path` points to (through every link).
fn link_target(path: &Path) -> std::io::Result<PathBuf> {
    let mut path = path.to_path_buf();
    // the kernel's limit of links followed in a path (ELOOP)
    for _ in 0..40 {
        match std::fs::symlink_metadata(&path) {
            Ok(m) if m.file_type().is_symlink() => {
                let target = std::fs::read_link(&path)?;
                path = match path.parent() {
                    Some(dir) => dir.join(target),
                    None => target,
                };
            }
            _ => return Ok(path),
        }
    }
    Err(std::io::Error::other(format!(
        "{}: too many levels of symbolic links",
        path.display()
    )))
}

/// Writes `content` to `path` with `permissions` (those it has, or the default for a new file)
/// and syncs it to disk: a rename can reach the disk before the data, which a power loss then
/// leaves empty (zigbee2mqtt issue 11759, herdsman's `fsyncSync`).
fn write_synced(
    path: &Path,
    content: &[u8],
    permissions: Option<Permissions>,
) -> std::io::Result<()> {
    let mut file = OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .open(path)?;
    // before the content: a 0600 file never has its content readable to others
    if let Some(permissions) = permissions {
        file.set_permissions(permissions)?;
    }
    file.write_all(content)?;
    file.sync_all()
}

/// Syncs the directory of `path`, so that the rename is on disk too. Some file systems refuse
/// to sync a directory; the file itself is synced already.
fn sync_dir(path: &Path) {
    let dir = match path.parent() {
        Some(dir) if !dir.as_os_str().is_empty() => dir,
        _ => Path::new("."),
    };
    if let Err(e) = File::open(dir).and_then(|d| d.sync_all()) {
        tracing::debug!("Syncing {}: {e}", dir.display());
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

    /// S6 / X6 of docs/notes/hardening-plan.md: a replaced file keeps its mode, a symbolic link
    /// stays one and its target gets the content.
    #[cfg(unix)]
    #[test]
    fn file_write_keeps_the_mode_and_the_symlink() {
        use std::os::unix::fs::PermissionsExt;
        let dir = std::env::temp_dir().join(format!("z2m-rs-file-mode-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("real")).unwrap();
        let target = dir.join("real/configuration.yaml");
        std::fs::write(&target, "old").unwrap();
        std::fs::set_permissions(&target, Permissions::from_mode(0o600)).unwrap();
        let link = dir.join("configuration.yaml");
        std::os::unix::fs::symlink("real/configuration.yaml", &link).unwrap();
        FileWrite::new(link.clone(), "new").write().unwrap();
        assert!(
            std::fs::symlink_metadata(&link)
                .unwrap()
                .file_type()
                .is_symlink()
        );
        assert_eq!(std::fs::read_to_string(&target).unwrap(), "new");
        let mode = std::fs::metadata(&target).unwrap().permissions().mode();
        assert_eq!(mode & 0o777, 0o600);
        assert!(!dir.join("real/configuration.yaml.tmp").exists());
        // a new file: the default mode, as zigbee2mqtt's
        let new = dir.join("new.json");
        FileWrite::new(new.clone(), "{}").write().unwrap();
        std::fs::write(dir.join("plain"), "").unwrap();
        let mode = |p: &Path| std::fs::metadata(p).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode(&new), mode(&dir.join("plain")));
        let _ = std::fs::remove_dir_all(dir);
    }

    /// The write in place (a file that can't be replaced, `EBUSY` / `EXDEV`, which needs a bind
    /// mount to happen) replaces the whole content.
    #[test]
    fn writing_in_place_replaces_the_content() {
        let dir = std::env::temp_dir().join(format!("z2m-rs-file-place-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("state.json");
        write_synced(&path, b"older content", None).unwrap();
        write_synced(&path, b"new", None).unwrap();
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "new");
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
