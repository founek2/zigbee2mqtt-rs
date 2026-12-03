//! Writing `state.json`, `state-v2.json` and `database.db`.

use std::sync::Arc;
use std::time::Duration;

use anyhow::{Context, Result};

use super::Controller;
use crate::util::FileWrite;

impl Controller {
    /// Persists state and database periodically.
    pub fn spawn_persistence(self: &Arc<Self>) {
        let this = self.clone();
        tokio::spawn(async move {
            let mut tick = tokio::time::interval(Duration::from_secs(10));
            loop {
                tick.tick().await;
                this.persist().await;
            }
        });
    }

    /// Writes state and database when they changed. They are serialised under the lock, then
    /// written on Tokio's blocking pool: file I/O would stall the single runtime thread.
    /// A failed write marks them dirty again, so the next call retries.
    pub async fn persist(&self) {
        // two calls must not write the same files concurrently, or an older snapshot could
        // replace a newer one
        let _writing = self.persisting.lock().await;
        let (states, db) = {
            let mut inner = self.lock();
            (inner.states.take_dirty(), inner.db.take_dirty())
        };
        if matches!((&states, &db), (Ok(s), Ok(d)) if s.is_empty() && d.is_empty()) {
            return;
        }
        let written = tokio::task::spawn_blocking(move || {
            (write_files("state", states), write_files("database", db))
        })
        .await;
        let (states_ok, db_ok) = written.unwrap_or_else(|e| {
            tracing::error!("Failed to write state and database: {e}");
            (false, false)
        });
        if !(states_ok && db_ok) {
            let mut inner = self.lock();
            if !states_ok {
                inner.states.mark_dirty();
            }
            if !db_ok {
                inner.db.mark_dirty();
            }
        }
    }
}

/// Writes `files`, logging what failed. False when any of them could not be serialised or written.
fn write_files(what: &str, files: Result<Vec<FileWrite>>) -> bool {
    let written = files.and_then(|files| {
        files
            .iter()
            .try_for_each(|f| f.write().with_context(|| f.path().display().to_string()))
    });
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
        std::fs::create_dir_all(dir).unwrap();
        std::fs::write(dir.join("configuration.yaml"), "homeassistant: false\n").unwrap();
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
}
