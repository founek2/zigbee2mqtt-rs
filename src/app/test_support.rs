//! An [`App`] over a Zigbee core without an adapter, for tests (of the core too).

use std::path::{Path, PathBuf};
use std::sync::Arc;

use serde_json::Value as Json;

use super::App;
use crate::adapter::{Adapter, AdapterEvent, NetworkInfo};
use crate::config::Config;
use crate::database::Database;
use crate::devices::Registry;
use crate::tasks::Tasks;
use protocol::types::Ieee;

/// A fresh directory for a test: `z2m-rs-<name>-<pid>` in the temporary directory.
pub(crate) fn test_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("z2m-rs-{name}-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// An application without an adapter, in [`test_dir`] `name`, see [`controller_in`].
pub(crate) fn controller_with(name: &str, yaml: &str, records: &[Json]) -> Arc<App> {
    controller_in(&test_dir(name), yaml, records)
}

/// An application without an adapter in `dir`, holding `configuration.yaml` = `yaml` and a
/// database with the device `records` (`database.db` lines).
pub(crate) fn controller_in(dir: &Path, yaml: &str, records: &[Json]) -> Arc<App> {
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
    App::new(None, network, registry, config, db, dir, Tasks::new())
}

/// The context and events of an extension `name` of `app`, its tasks on their own.
pub(crate) fn extension(app: &Arc<App>, name: &'static str) -> (super::ExtensionCx, super::Events) {
    super::Extensions::new(app.clone(), Tasks::new()).context(name)
}

/// Runs `extension` on `app`, its tasks on their own.
pub(crate) fn spawn_extension<E: super::Extension>(app: &Arc<App>, extension: E) {
    super::Extensions::new(app.clone(), Tasks::new()).spawn(extension);
}

/// A running application on `adapter`, with `dir/configuration.yaml` (written with MQTT
/// disabled when missing) and an empty database.
pub(crate) fn on_adapter(
    adapter: Box<dyn Adapter>,
    events: tokio::sync::mpsc::Receiver<AdapterEvent>,
    dir: &Path,
) -> Arc<App> {
    let config = dir.join("configuration.yaml");
    if !config.exists() {
        std::fs::write(&config, "mqtt:\n  enabled: false\n").unwrap();
    }
    let registry = Registry::bundled_for_tests();
    let cfg = Config::load(&config).unwrap();
    let db = Database::load(&dir.join("database.db")).unwrap();
    let info = adapter.info().clone();
    let app = App::new(Some(adapter), info, registry, cfg, db, dir, Tasks::new());
    app.zigbee().spawn_event_loop(events);
    app
}

/// Waits (up to 5 s) until the core finished interviewing `ieee`.
pub(crate) async fn interviewed(app: &App, ieee: Ieee) -> Arc<crate::database::DeviceRecord> {
    crate::adapter::test_support::wait_for(5, || {
        app.zigbee().device(ieee).filter(|d| d.interview_completed)
    })
    .await
    .unwrap_or_else(|| panic!("{ieee} interviewed"))
}
