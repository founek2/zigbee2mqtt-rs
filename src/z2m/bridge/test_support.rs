//! A [`Bridge`] for tests, on a controller without an adapter.

use std::sync::Arc;

use super::Bridge;
use crate::bus::Bus;
use crate::herdsman::test_support::{controller_in, test_dir};
use crate::services::ota::Ota;

/// A bridge on a controller without an adapter, in a fresh directory (`z2m-rs-<name>-<pid>`,
/// removed by the caller) holding `configuration.yaml` = `yaml` and an empty database.
pub(in crate::z2m) fn test_bridge(
    name: &str,
    yaml: &str,
) -> (Arc<Bridge>, Arc<Bus>, std::path::PathBuf) {
    let dir = test_dir(name);
    let controller = controller_in(&dir, yaml, &[]);
    let ota = Ota::spawn(controller.clone(), &dir, controller.subscribe());
    let bus = Arc::new(Bus::new());
    let schema = serde_json::json!({});
    (Bridge::new(controller, bus.clone(), ota, schema), bus, dir)
}
