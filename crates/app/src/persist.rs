//! Writing `configuration.yaml`, `state-v2.json` and `database.db`.
//!
//! | Store | Written |
//! |---|---|
//! | `configuration.yaml` | right away |
//! | `database.db`, structural change ([`Change::Structural`]) | [`STRUCTURAL_DELAY`] after the first change |
//! | `database.db`, volatile change (`last_seen`, attribute cache) | every [`VOLATILE_INTERVAL`] (herdsman `databaseSave()`) |
//! | `state-v2.json` | every `advanced.cache_state_save_interval` |
//! | all | at shutdown ([`App::persist_all`]) |
//!
//! A failed write is tried again after [`RETRY_DELAY`].

use std::sync::Arc;
use std::time::Duration;

use tokio::time::Instant;

use anyhow::{Context, Result};

use super::App;
use crate::config::Config;
use model::database::{Change, Database};
use model::util::{FileWrite, until};

/// How long structural changes of the database are collected before it is written. herdsman
/// writes right away; this bounds the writes to one per second.
const STRUCTURAL_DELAY: Duration = Duration::from_secs(1);

/// herdsman's `databaseSave()` interval: volatile changes (`last_seen`, the attribute cache).
const VOLATILE_INTERVAL: Duration = Duration::from_secs(300);

/// A failed write is tried again after this long.
const RETRY_DELAY: Duration = Duration::from_secs(10);

/// What [`App::persist`] writes.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Store {
    Config,
    State,
    /// `database.db`, when a change at least this urgent is pending
    Database(Change),
}

impl Store {
    const ALL: [Self; 3] = [Self::Config, Self::State, Self::DATABASE];
    /// `database.db` with any change pending
    const DATABASE: Self = Self::Database(Change::Volatile);

    fn name(self) -> &'static str {
        match self {
            Self::Config => "configuration",
            Self::State => "state",
            Self::Database(_) => "database",
        }
    }

    /// The files to write, taken under the application's or the core's lock (one at a time).
    fn take_dirty(self, app: &App) -> Result<Vec<FileWrite>> {
        match self {
            Self::Config => Ok(app.lock().config.take_dirty()?),
            // zigbee2mqtt `state.save()`: written only with `cache_state_persistent`
            Self::State => {
                let mut inner = app.lock();
                let files = inner.states.take_dirty()?;
                let persistent = inner.config.settings().advanced.cache_state_persistent;
                Ok(if persistent { files } else { vec![] })
            }
            Self::Database(at_least) => app.zigbee.take_dirty(at_least),
        }
    }

    fn mark_dirty(self, app: &App) {
        match self {
            Self::Config => app.lock().config.mark_dirty(),
            Self::State => app.lock().states.mark_dirty(),
            Self::Database(_) => app.zigbee.mark_dirty(),
        }
    }
}

/// The next tick of `interval`, never without one.
async fn next_tick(interval: Option<&mut tokio::time::Interval>) -> Instant {
    match interval {
        Some(i) => i.tick().await,
        None => std::future::pending().await,
    }
}

impl App {
    /// Writes the stores as the table of the module says. The state interval
    /// (`advanced.cache_state_save_interval`, 5 minutes like zigbee2mqtt's `state.ts`
    /// `SAVE_INTERVAL` by default) is read at start; with 0 the state is written only at
    /// shutdown.
    pub fn spawn_persistence(self: &Arc<Self>) {
        let this = self.clone();
        let seconds = self
            .lock()
            .config
            .settings()
            .advanced
            .cache_state_save_interval;
        let state_interval = (seconds > 0).then(|| Duration::from_secs(seconds));
        self.tasks.spawn(async move {
            let every = |i| tokio::time::interval_at(Instant::now() + i, i);
            let mut volatile_tick = every(VOLATILE_INTERVAL);
            let mut state_tick = state_interval.map(every);
            let mut database_due = None;
            let (mut retry, mut retry_due) = (vec![], None);
            // written once at startup, like zigbee2mqtt
            let mut failed = this.persist_stores().await;
            loop {
                for store in failed {
                    if !retry.contains(&store) {
                        retry.push(store);
                    }
                }
                if !retry.is_empty() {
                    retry_due.get_or_insert(Instant::now() + RETRY_DELAY);
                }
                failed = tokio::select! {
                    () = this.config_changed.notified() => this.write_stores(&[Store::Config]).await,
                    () = this.db_changed.notified() => {
                        database_due.get_or_insert(Instant::now() + STRUCTURAL_DELAY);
                        vec![]
                    }
                    // only while a structural change is pending (`persist` may have written it)
                    () = until(database_due) => {
                        database_due = None;
                        this.write_stores(&[Store::Database(Change::Structural)]).await
                    }
                    // the configuration too: a failed write outside this task is retried here
                    _ = volatile_tick.tick() => this.persist_stores().await,
                    _ = next_tick(state_tick.as_mut()) => this.write_stores(&[Store::State]).await,
                    () = until(retry_due) => {
                        retry_due = None;
                        this.write_stores(&std::mem::take(&mut retry)).await
                    }
                };
            }
        });
    }

    /// Writes the configuration and database now when they changed (the state has its own
    /// interval, see [`App::spawn_persistence`]).
    pub async fn persist(&self) {
        self.persist_stores().await;
    }

    async fn persist_stores(&self) -> Vec<Store> {
        self.write_stores(&[Store::Config, Store::DATABASE]).await
    }

    /// Writes everything that changed, the state included (at shutdown).
    pub async fn persist_all(&self) {
        self.write_stores(&Store::ALL).await;
    }

    /// Writes the `stores` that changed. They are serialised under the lock, then written on
    /// Tokio's blocking pool: file I/O would stall the single runtime thread. A failed write
    /// marks them dirty again, so the next call retries; returns them.
    async fn write_stores(&self, stores: &[Store]) -> Vec<Store> {
        // two calls must not write the same files concurrently, or an older snapshot could
        // replace a newer one; the write keeps the lock even when this task is cancelled
        let writing = self.persisting.clone().lock_owned().await;
        let pending: Vec<_> = (stores.iter())
            .map(|&store| (store, store.take_dirty(self)))
            .collect();
        if pending
            .iter()
            .all(|(_, files)| files.as_ref().is_ok_and(Vec::is_empty))
        {
            return vec![];
        }
        let failed = tokio::task::spawn_blocking(move || {
            let _writing = writing;
            pending
                .into_iter()
                .filter(|(store, files)| !write_files(store.name(), files))
                .map(|(store, _)| store)
                .collect::<Vec<_>>()
        })
        .await
        .unwrap_or_else(|e| {
            tracing::error!("Failed to write configuration, state and database: {e}");
            stores.to_vec()
        });
        for &store in &failed {
            store.mark_dirty(self);
        }
        failed
    }
}

/// Writes `files`, logging what failed. False when any of them could not be serialised or written.
fn write_files(what: &str, files: &Result<Vec<FileWrite>>) -> bool {
    let written = match files {
        Ok(files) => files
            .iter()
            .try_for_each(|f| f.write().with_context(|| f.path().display().to_string())),
        Err(e) => Err(anyhow::anyhow!("{e:#}")),
    };
    if let Err(e) = &written {
        tracing::error!("Failed to write {what}: {e:#}");
    }
    written.is_ok()
}

/// Logs an error at start when `database.db` exists without a device while
/// `configuration.yaml` lists some: the database was likely lost (a power loss during a write
/// left it empty), and the next write would make that final. The start goes on, as
/// zigbee-herdsman's with an empty database.
pub fn check_database(path: &std::path::Path, db: &Database, config: &Config) {
    if let Some(message) = lost_database(path, db, config) {
        tracing::error!("{message}");
    }
}

fn lost_database(path: &std::path::Path, db: &Database, config: &Config) -> Option<String> {
    let configured = config.settings().devices.len();
    (configured > 0 && db.devices().len() == 0 && path.exists()).then(|| {
        format!(
            "{} holds no device, but configuration.yaml lists {configured}: the database may \
             have been lost. Restore it from a backup before the devices are paired again",
            path.display()
        )
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use protocol::types::Ieee;

    #[test]
    fn an_empty_database_next_to_configured_devices_is_reported() {
        let dir = super::super::test_support::test_dir("lost-database");
        let (yaml, db_path) = (dir.join("configuration.yaml"), dir.join("database.db"));
        let devices = "devices:\n  '0x00158d0001234567':\n    friendly_name: lamp\n";
        std::fs::write(
            &yaml,
            format!("homeassistant:\n  enabled: false\n{devices}"),
        )
        .unwrap();
        let config = Config::load(&yaml).unwrap();
        let missing = Database::load(&db_path).unwrap();
        assert_eq!(
            lost_database(&db_path, &missing, &config),
            None,
            "a new network"
        );
        std::fs::write(&db_path, "").unwrap();
        let empty = Database::load(&db_path).unwrap();
        let message = lost_database(&db_path, &empty, &config).expect("reported");
        assert!(message.contains("configuration.yaml lists 1"), "{message}");
        std::fs::write(&yaml, "homeassistant:\n  enabled: false\n").unwrap();
        let unconfigured = Config::load(&yaml).unwrap();
        assert_eq!(lost_database(&db_path, &empty, &unconfigured), None);
        let _ = std::fs::remove_dir_all(dir);
    }

    /// The coordinator, the device every test database holds.
    const COORDINATOR: Ieee = Ieee(0x0012_4b00_1122_3344);

    fn controller(dir: &std::path::Path) -> Arc<App> {
        controller_with(dir, "homeassistant:\n  enabled: false\n")
    }

    fn controller_with(dir: &std::path::Path, yaml: &str) -> Arc<App> {
        std::fs::create_dir_all(dir).unwrap();
        super::super::test_support::controller_in(dir, yaml, &[])
    }

    #[tokio::test]
    async fn a_failed_write_is_retried_by_the_next_persist() {
        let dir = std::env::temp_dir().join(format!("z2m-rs-persist-{}", std::process::id()));
        let c = controller(&dir);
        // a directory in place of database.db makes the rename fail
        std::fs::remove_file(dir.join("database.db")).unwrap();
        std::fs::create_dir(dir.join("database.db")).unwrap();
        c.persist().await;
        assert!(
            c.zigbee
                .take_dirty(Change::Volatile)
                .is_ok_and(|f| !f.is_empty())
        );
        c.zigbee.mark_dirty();

        std::fs::remove_dir(dir.join("database.db")).unwrap();
        c.persist().await;
        let db = std::fs::read_to_string(dir.join("database.db")).unwrap();
        assert!(db.contains("\"type\":\"Coordinator\""), "{db}");
        assert!(
            c.zigbee
                .take_dirty(Change::Volatile)
                .is_ok_and(|f| f.is_empty())
        );
        let _ = std::fs::remove_dir_all(dir);
    }

    #[tokio::test]
    async fn a_configuration_change_wakes_the_persistence_and_is_written() {
        let dir = std::env::temp_dir().join(format!("z2m-rs-persist-cfg-{}", std::process::id()));
        let c = controller(&dir);
        let options = serde_json::json!({"advanced": {"log_level": "debug"}});
        c.lock()
            .config
            .apply_options(options.as_object().unwrap())
            .unwrap();
        tokio::time::timeout(Duration::from_secs(1), c.config_changed.notified())
            .await
            .expect("the persistence is woken");
        c.persist().await;
        let yaml = std::fs::read_to_string(dir.join("configuration.yaml")).unwrap();
        assert!(yaml.contains("log_level: debug"), "{yaml}");
        assert!(!dir.join("configuration.yaml.tmp").exists());
        let _ = std::fs::remove_dir_all(dir);
    }

    /// zigbee2mqtt `state.save()`: the state is written on its own interval and at shutdown,
    /// not with the configuration / database; never without `cache_state_persistent` (still
    /// cached).
    #[tokio::test]
    async fn state_is_written_on_its_own_and_only_when_persistent() {
        let dir = std::env::temp_dir().join(format!("z2m-rs-persist-st-{}", std::process::id()));
        let update = serde_json::json!({"state": "ON"});
        let c = controller(&dir);
        c.publish_state(Ieee(1), update.as_object().unwrap().clone());
        c.persist().await;
        assert!(dir.join("database.db").exists());
        assert!(!dir.join("state-v2.json").exists());
        c.persist_all().await;
        assert!(dir.join("state-v2.json").exists());
        assert!(!dir.join("state.json").exists(), "never written");
        let _ = std::fs::remove_dir_all(&dir);

        let yaml = "homeassistant:\n  enabled: false\nadvanced:\n  cache_state_persistent: false\n";
        let c = controller_with(&dir, yaml);
        c.publish_state(Ieee(1), update.as_object().unwrap().clone());
        c.persist_all().await;
        assert!(!dir.join("state-v2.json").exists());
        assert_eq!(c.state(Ieee(1))["state"], "ON");
        let _ = std::fs::remove_dir_all(dir);
    }

    /// herdsman: `save()` right after a structural change; `lastSeen` and the attribute cache
    /// only with `databaseSave()` every 5 minutes, and at stop.
    #[tokio::test(start_paused = true)]
    async fn database_is_written_by_change_class() {
        let dir = std::env::temp_dir().join(format!("z2m-rs-persist-cls-{}", std::process::id()));
        let c = controller(&dir);
        let pending = || c.zigbee.pending();
        c.spawn_persistence();
        tokio::time::sleep(Duration::from_millis(1)).await;
        assert_eq!(pending(), None, "written at startup");

        c.zigbee
            .update_device(COORDINATOR, Change::Volatile, |d| d.last_seen = Some(1));
        tokio::time::sleep(Duration::from_secs(290)).await;
        assert_eq!(
            pending(),
            Some(Change::Volatile),
            "not written within 290 s"
        );
        tokio::time::sleep(Duration::from_secs(11)).await;
        assert_eq!(pending(), None, "written by the 5 minute interval");

        c.zigbee
            .update_device(COORDINATOR, Change::Structural, |d| {
                d.sw_build_id = Some("1.0".into());
            });
        tokio::time::sleep(Duration::from_millis(900)).await;
        assert_eq!(pending(), Some(Change::Structural));
        tokio::time::sleep(Duration::from_millis(200)).await;
        assert_eq!(pending(), None, "written within a second");

        c.zigbee
            .update_device(COORDINATOR, Change::Volatile, |d| d.last_seen = Some(2));
        c.persist_all().await;
        let db = std::fs::read_to_string(dir.join("database.db")).unwrap();
        assert!(db.contains(r#""swBuildId":"1.0""#), "{db}");
        assert!(db.contains(r#""lastSeen":2"#), "written at shutdown: {db}");
        let _ = std::fs::remove_dir_all(dir);
    }

    #[tokio::test(start_paused = true)]
    async fn the_persistence_retries_a_failed_write() {
        let dir = std::env::temp_dir().join(format!("z2m-rs-persist-rt-{}", std::process::id()));
        let c = controller(&dir);
        c.spawn_persistence();
        tokio::time::sleep(Duration::from_millis(1)).await;
        // a directory in place of database.db makes the rename fail
        std::fs::remove_file(dir.join("database.db")).unwrap();
        std::fs::create_dir(dir.join("database.db")).unwrap();
        c.zigbee
            .update_device(COORDINATOR, Change::Structural, |d| {
                d.sw_build_id = Some("2.0".into());
            });
        tokio::time::sleep(Duration::from_millis(1100)).await;
        assert_eq!(c.zigbee.pending(), Some(Change::Structural), "failed");

        std::fs::remove_dir(dir.join("database.db")).unwrap();
        tokio::time::sleep(RETRY_DELAY).await;
        assert_eq!(c.zigbee.pending(), None);
        let db = std::fs::read_to_string(dir.join("database.db")).unwrap();
        assert!(db.contains(r#""swBuildId":"2.0""#), "{db}");
        let _ = std::fs::remove_dir_all(dir);
    }

    /// `advanced.cache_state_save_interval`: the state is written on that interval, never by
    /// the persistence task with 0 (only at shutdown).
    #[tokio::test(start_paused = true)]
    async fn state_save_interval_and_zero_for_shutdown_only() {
        for (seconds, written) in [(60, true), (0, false)] {
            let dir = std::env::temp_dir()
                .join(format!("z2m-rs-persist-iv{seconds}-{}", std::process::id()));
            let yaml = format!(
                "homeassistant:\n  enabled: false\nadvanced:\n  cache_state_save_interval: {seconds}\n"
            );
            let c = controller_with(&dir, &yaml);
            let update = serde_json::json!({"state": "ON"});
            c.publish_state(Ieee(1), update.as_object().unwrap().clone());
            c.spawn_persistence();
            tokio::time::sleep(Duration::from_secs(3600)).await;
            // the write itself runs on the blocking pool, in real time
            for _ in 0..200 {
                if dir.join("state-v2.json").exists() {
                    break;
                }
                tokio::time::sleep(Duration::from_millis(10)).await;
            }
            assert_eq!(dir.join("state-v2.json").exists(), written, "{seconds}");
            let _ = std::fs::remove_dir_all(dir);
        }
    }
}
