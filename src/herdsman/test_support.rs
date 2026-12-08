//! A [`Controller`] for tests, without an adapter.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use serde_json::Value as Json;

use super::Controller;
use crate::adapter::NetworkInfo;
use crate::config::Config;
use crate::database::Database;
use crate::devices::Registry;
use crate::types::Ieee;

/// A fresh directory for a test: `z2m-rs-<name>-<pid>` in the temporary directory.
pub(crate) fn test_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("z2m-rs-{name}-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// A controller without an adapter, in [`test_dir`] `name`, see [`controller_in`].
pub(crate) fn controller_with(name: &str, yaml: &str, records: &[Json]) -> Arc<Controller> {
    controller_in(&test_dir(name), yaml, records)
}

/// A controller without an adapter in `dir`, holding `configuration.yaml` = `yaml` and a
/// database with the device `records` (`database.db` lines).
pub(crate) fn controller_in(dir: &Path, yaml: &str, records: &[Json]) -> Arc<Controller> {
    std::fs::write(dir.join("configuration.yaml"), yaml).unwrap();
    let lines: Vec<String> = records.iter().map(Json::to_string).collect();
    std::fs::write(dir.join("database.db"), lines.join("\n")).unwrap();
    let network = NetworkInfo {
        pan_id: 0x1a62,
        extended_pan_id: "0xdddddddddddddddd".into(),
        channel: 11,
        ieee: Ieee(0x0012_4b00_1122_3344),
        firmware: "test".into(),
        coordinator_type: "zStack3x0",
    };
    let registry = Registry::bundled_for_tests();
    let config = Config::load(&dir.join("configuration.yaml")).unwrap();
    let db = Database::load(&dir.join("database.db")).unwrap();
    Arc::new(Controller::new(None, network, registry, config, db, dir))
}
