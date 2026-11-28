//! Helpers shared by the adapter tests against `zigbee-sim`.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use tokio::io::DuplexStream;
use tokio::sync::mpsc;
use zigbee_primitives::Ieee as SimIeee;
use zigbee_sim::{SimConfig, SimDevice, SimNcp, Simulator};

use super::{Adapter, AdapterEvent};
use crate::herdsman::Controller;

/// A simulator playing `ncp` with the coordinator address `ieee` and `devices` in range.
pub fn simulator(ncp: SimNcp, ieee: u64, devices: Vec<SimDevice>) -> Simulator {
    Simulator::new(SimConfig {
        ncp,
        ieee: SimIeee(ieee),
        devices,
        join_delay: Duration::from_millis(50),
        reply_delay: Duration::from_millis(5),
        ..Default::default()
    })
}

/// The host end of a new connection to `sim` (as if the dongle was plugged in again: the
/// simulator keeps its stored network).
pub fn connect(sim: &Simulator) -> DuplexStream {
    let (host, ncp) = tokio::io::duplex(4096);
    let sim = sim.clone();
    tokio::spawn(async move {
        let _ = sim.serve(ncp).await;
    });
    host
}

/// A new empty directory (unique within the test run).
pub fn temp_dir(name: &str) -> PathBuf {
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let n = NEXT.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!("z2m-rs-sim-{}-{n}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// Polls `f` every 10 ms for up to `seconds`.
pub async fn wait_for<T>(seconds: u64, mut f: impl FnMut() -> Option<T>) -> Option<T> {
    for _ in 0..seconds * 100 {
        if let Some(v) = f() {
            return Some(v);
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    None
}

/// A running controller on `adapter`, with `dir/configuration.yaml` (written with MQTT
/// disabled when missing) and an empty database.
pub fn controller(
    adapter: Box<dyn Adapter>,
    events: mpsc::Receiver<AdapterEvent>,
    dir: &Path,
) -> Arc<Controller> {
    let config = dir.join("configuration.yaml");
    if !config.exists() {
        std::fs::write(&config, "mqtt:\n  enabled: false\n").unwrap();
    }
    let registry = crate::devices::Registry::load_dirs(
        &[(
            crate::devices::Location::Bundled,
            crate::devices::Source::Native,
        )],
        None,
    )
    .unwrap();
    let cfg = crate::config::Config::load(&config).unwrap();
    let db = crate::database::Database::load(&dir.join("database.db")).unwrap();
    let info = adapter.info().clone();
    let c = Arc::new(Controller::new(Some(adapter), info, registry, cfg, db, dir));
    c.spawn_event_loop(events);
    c
}

/// Waits (up to 5 s) until the controller finished interviewing `ieee`.
pub async fn interviewed(c: &Controller, ieee: &str) -> crate::database::DeviceRecord {
    wait_for(5, || c.device(ieee).filter(|d| d.interview_completed))
        .await
        .unwrap_or_else(|| panic!("{ieee} interviewed"))
}
