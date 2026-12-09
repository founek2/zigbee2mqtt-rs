//! A [`Bridge`] for tests, on a controller without an adapter.

use std::sync::Arc;

use super::Bridge;
use crate::app::test_support::{controller_in, test_dir};
use crate::bus::Bus;
use crate::services::ota::Ota;
use crate::tasks::Tasks;

/// A bridge on a controller without an adapter, in a fresh directory (`z2m-rs-<name>-<pid>`,
/// removed by the caller) holding `configuration.yaml` = `yaml` and an empty database.
pub(in crate::z2m) fn test_bridge(
    name: &str,
    yaml: &str,
) -> (Arc<Bridge>, Arc<Bus>, std::path::PathBuf) {
    let dir = test_dir(name);
    let app = controller_in(&dir, yaml, &[]);
    let (cx, events) = crate::app::test_support::extension(&app, "ota");
    let ota = Ota::spawn(cx, &dir, events);
    let bus = Arc::new(Bus::new());
    let schema = serde_json::json!({});
    let bridge = Bridge::new(app, bus.clone(), ota, schema, Tasks::new());
    (bridge, bus, dir)
}
