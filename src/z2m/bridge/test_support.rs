//! A [`Bridge`] for tests, on a controller without an adapter.

use std::sync::Arc;

use super::Bridge;
use crate::bus::Bus;
use crate::herdsman::Controller;
use crate::services::ota::Ota;

/// A bridge on a controller without an adapter, in a fresh directory (`z2m-rs-<name>-<pid>`,
/// removed by the caller) holding `configuration.yaml` = `yaml` and an empty database.
pub(super) fn test_bridge(name: &str, yaml: &str) -> (Arc<Bridge>, Arc<Bus>, std::path::PathBuf) {
    use crate::adapter::NetworkInfo;
    use crate::config::Config;
    use crate::database::Database;
    use crate::devices::Registry;

    let dir = std::env::temp_dir().join(format!("z2m-rs-{name}-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("configuration.yaml"), yaml).unwrap();
    std::fs::write(dir.join("database.db"), "").unwrap();
    let network = NetworkInfo {
        pan_id: 0x1a62,
        extended_pan_id: "0xdddddddddddddddd".into(),
        channel: 11,
        ieee: crate::types::Ieee(0x0012_4b00_1122_3344),
        firmware: "test".into(),
        coordinator_type: "zStack3x0",
    };
    let config = Config::load(&dir.join("configuration.yaml")).unwrap();
    let db = Database::load(&dir.join("database.db")).unwrap();
    let registry = Registry::bundled_for_tests();
    let controller = Arc::new(Controller::new(None, network, registry, config, db, &dir));
    let ota = Ota::spawn(
        controller.clone(),
        Default::default(),
        &dir,
        controller.subscribe(),
    );
    let bus = Arc::new(Bus::new());
    (Bridge::new(controller, bus.clone(), ota), bus, dir)
}
