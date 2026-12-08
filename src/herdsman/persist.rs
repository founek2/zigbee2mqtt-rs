//! Writing `configuration.yaml`, `state-v2.json` and `database.db`.

use std::sync::Arc;
use std::time::Duration;

use tokio::time::Instant;

use anyhow::{Context, Result};

use super::{Controller, Inner};
use crate::util::FileWrite;

/// What [`Controller::persist`] writes.
#[derive(Clone, Copy)]
enum Store {
    Config,
    State,
    Database,
}

impl Store {
    const ALL: [Self; 3] = [Self::Config, Self::State, Self::Database];

    fn name(self) -> &'static str {
        match self {
            Self::Config => "configuration",
            Self::State => "state",
            Self::Database => "database",
        }
    }

    fn take_dirty(self, inner: &mut Inner) -> Result<Vec<FileWrite>> {
        match self {
            Self::Config => inner.config.take_dirty(),
            // zigbee2mqtt `state.save()`: written only with `cache_state_persistent`
            Self::State => {
                let files = inner.states.take_dirty()?;
                let persistent = inner.config.settings.advanced.cache_state_persistent;
                Ok(if persistent { files } else { vec![] })
            }
            Self::Database => inner.db.take_dirty(),
        }
    }

    fn mark_dirty(self, inner: &mut Inner) {
        match self {
            Self::Config => inner.config.mark_dirty(),
            Self::State => inner.states.mark_dirty(),
            Self::Database => inner.db.mark_dirty(),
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

impl Controller {
    /// Persists the configuration and database every 10 s and right away when the
    /// configuration changed, the state every `advanced.cache_state_save_interval` seconds
    /// (5 minutes like zigbee2mqtt's `state.ts` `SAVE_INTERVAL` by default; read at start). With
    /// an interval of 0 the state is written only at shutdown ([`Controller::persist_all`]).
    pub fn spawn_persistence(self: &Arc<Self>) {
        let this = self.clone();
        let seconds = self
            .lock()
            .config
            .settings
            .advanced
            .cache_state_save_interval;
        let state_interval = (seconds > 0).then(|| Duration::from_secs(seconds));
        tokio::spawn(async move {
            let mut tick = tokio::time::interval(Duration::from_secs(10));
            let mut state_tick =
                state_interval.map(|i| tokio::time::interval_at(Instant::now() + i, i));
            loop {
                tokio::select! {
                    _ = tick.tick() => this.persist().await,
                    () = this.config_changed.notified() => this.persist().await,
                    _ = next_tick(state_tick.as_mut()) => {
                        this.write_stores(&[Store::State]).await;
                    }
                }
            }
        });
    }

    /// Writes the configuration and database when they changed (the state has its own interval,
    /// see [`Controller::spawn_persistence`]).
    pub async fn persist(&self) {
        self.write_stores(&[Store::Config, Store::Database]).await;
    }

    /// Writes everything that changed, the state included (at shutdown).
    pub async fn persist_all(&self) {
        self.write_stores(&Store::ALL).await;
    }

    /// Writes the `stores` that changed. They are serialised under the lock, then written on
    /// Tokio's blocking pool: file I/O would stall the single runtime thread. A failed write
    /// marks them dirty again, so the next call retries.
    async fn write_stores(&self, stores: &[Store]) {
        // two calls must not write the same files concurrently, or an older snapshot could
        // replace a newer one
        let _writing = self.persisting.lock().await;
        let pending: Vec<_> = {
            let mut inner = self.lock();
            (stores.iter())
                .map(|&store| (store, store.take_dirty(&mut inner)))
                .collect()
        };
        if pending
            .iter()
            .all(|(_, files)| files.as_ref().is_ok_and(Vec::is_empty))
        {
            return;
        }
        let failed = tokio::task::spawn_blocking(move || {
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
        if !failed.is_empty() {
            let mut inner = self.lock();
            for store in failed {
                store.mark_dirty(&mut inner);
            }
        }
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::adapter::NetworkInfo;
    use crate::config::Config;
    use crate::database::Database;
    use crate::devices::Registry;

    fn controller(dir: &std::path::Path) -> Controller {
        controller_with(dir, "homeassistant: false\n")
    }

    fn controller_with(dir: &std::path::Path, yaml: &str) -> Controller {
        std::fs::create_dir_all(dir).unwrap();
        std::fs::write(dir.join("configuration.yaml"), yaml).unwrap();
        std::fs::write(dir.join("database.db"), "").unwrap();
        let network = NetworkInfo {
            pan_id: 0x1a62,
            extended_pan_id: "0xdddddddddddddddd".into(),
            channel: 11,
            ieee: "0x00124b0011223344".into(),
            firmware: "test".into(),
            coordinator_type: "zStack3x0",
        };
        let config = Config::load(&dir.join("configuration.yaml")).unwrap();
        let db = Database::load(&dir.join("database.db")).unwrap();
        Controller::new(
            None,
            network,
            Registry::bundled_for_tests(),
            config,
            db,
            dir,
        )
    }

    #[tokio::test]
    async fn a_failed_write_is_retried_by_the_next_persist() {
        let dir = std::env::temp_dir().join(format!("z2m-rs-persist-{}", std::process::id()));
        let c = controller(&dir);
        // a directory in place of database.db makes the rename fail
        std::fs::remove_file(dir.join("database.db")).unwrap();
        std::fs::create_dir(dir.join("database.db")).unwrap();
        c.persist().await;
        assert!(c.lock().db.take_dirty().is_ok_and(|f| !f.is_empty()));
        c.lock().db.mark_dirty();

        std::fs::remove_dir(dir.join("database.db")).unwrap();
        c.persist().await;
        let db = std::fs::read_to_string(dir.join("database.db")).unwrap();
        assert!(db.contains("\"type\":\"Coordinator\""), "{db}");
        assert!(c.lock().db.take_dirty().is_ok_and(|f| f.is_empty()));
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
        c.publish_state("0x01", update.as_object().unwrap().clone());
        c.persist().await;
        assert!(dir.join("database.db").exists());
        assert!(!dir.join("state-v2.json").exists());
        c.persist_all().await;
        assert!(dir.join("state-v2.json").exists());
        assert!(!dir.join("state.json").exists(), "never written");
        let _ = std::fs::remove_dir_all(&dir);

        let yaml = "homeassistant: false\nadvanced:\n  cache_state_persistent: false\n";
        let c = controller_with(&dir, yaml);
        c.publish_state("0x01", update.as_object().unwrap().clone());
        c.persist_all().await;
        assert!(!dir.join("state-v2.json").exists());
        assert_eq!(c.state("0x01")["state"], "ON");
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
                "homeassistant: false\nadvanced:\n  cache_state_save_interval: {seconds}\n"
            );
            let c = Arc::new(controller_with(&dir, &yaml));
            let update = serde_json::json!({"state": "ON"});
            c.publish_state("0x01", update.as_object().unwrap().clone());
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
