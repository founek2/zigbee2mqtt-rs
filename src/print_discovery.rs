//! `zigbee2mqtt-rs print-definition --discovery <file>`: the Home Assistant discovery messages
//! of one device of every definition, to compare them with zigbee2mqtt's extension (the
//! `ha-discovery` skill in `.claude/skills/`).

use std::collections::HashMap;
use std::fmt::Write;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use anyhow::{Context, Result, bail};
use serde_json::{Map, Value as Json, json};
use tokio::sync::broadcast::error::TryRecvError;

use adapter::NetworkInfo;
use api::Z2M_VERSION;
use api::bus::Bus;
use api::homeassistant::{HomeAssistant, Options, Timings};
use app::config::Config;
use app::{App, Extensions};
use devices::Registry;
use model::database::Database;
use model::tasks::Tasks;
use protocol::types::Ieee;

/// The coordinator `devices.js` of the skill expects.
const COORDINATOR: Ieee = Ieee(0x0012_4b00_1122_3344);

/// `devices.js` runs zigbee2mqtt's extension with the same settings.
const DEFAULT_CONFIG: &str = "\
homeassistant:
  enabled: true
mqtt:
  enabled: false
availability:
  enabled: true
advanced:
  last_seen: ISO_8601
";

/// Every message of all definitions has to fit (about 40,000 now).
const BUS_CAPACITY: usize = 1 << 18;

/// Writes the devices (exposes, messages by topic) and the bridge's messages as JSON to `out`;
/// returns the number of devices. `config` replaces [`DEFAULT_CONFIG`].
pub(crate) async fn write(registry: Registry, config: Option<&Path>, out: &Path) -> Result<usize> {
    let config = match config {
        Some(path) => std::fs::read_to_string(path).with_context(|| path.display().to_string())?,
        None => DEFAULT_CONFIG.to_string(),
    };
    let dump = discover(registry, config).await?;
    let json = serde_json::to_string_pretty(&dump)?;
    std::fs::write(out, json).with_context(|| out.display().to_string())?;
    Ok(dump["devices"].as_array().map_or(0, Vec::len))
}

/// The data directory of the run, removed afterwards.
struct TempDir(PathBuf);

impl TempDir {
    fn new() -> Result<Self> {
        let dir = std::env::temp_dir().join(format!("z2m-rs-discovery-{}", std::process::id()));
        std::fs::create_dir_all(&dir).with_context(|| dir.display().to_string())?;
        Ok(Self(dir))
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// Runs the extension on one device of every definition of `registry`.
async fn discover(registry: Registry, mut config: String) -> Result<Json> {
    let (devices, records) = devices_of(&registry);
    // listed here, as adding thousands of missing devices one by one takes half a minute
    if !config.lines().any(|line| line.starts_with("devices:")) {
        config.push_str("\ndevices:\n");
        for ieee in &devices {
            writeln!(config, "  '{ieee}':\n    friendly_name: '{ieee}'")?;
        }
    }
    let dir = TempDir::new()?;
    let (config_file, db_file) = (dir.0.join("configuration.yaml"), dir.0.join("database.db"));
    std::fs::write(&config_file, config)?;
    std::fs::write(&db_file, records.join("\n"))?;

    let config = Config::load(&config_file)?;
    let db = Database::load(&db_file)?;
    let options = Options {
        timings: Timings {
            discover_wait: Duration::ZERO,
            ..Timings::default()
        },
        ..Options::from_settings(config.settings(), Z2M_VERSION)
    };
    let network = network();
    let tasks = Tasks::new();
    let app = App::new(
        None,
        network.clone(),
        registry,
        config,
        db,
        &dir.0,
        tasks.clone(),
    );
    let bus = Arc::new(Bus::with_capacity(BUS_CAPACITY));
    let extension = HomeAssistant::new(bus.clone(), options, &network)
        .context("the settings don't allow Home Assistant discovery")?;
    let extensions = Extensions::new(app.clone(), tasks.child());
    let mut published = bus.subscribe();
    extensions.spawn(extension);

    // the extension publishes everything in one go, without an await in between
    let mut messages = vec![published.recv().await?];
    loop {
        match published.try_recv() {
            Ok(message) => messages.push(message),
            Err(TryRecvError::Lagged(n)) => bail!("{n} messages lost: raise BUS_CAPACITY"),
            Err(TryRecvError::Empty | TryRecvError::Closed) => break,
        }
    }
    extensions.stop(Duration::from_secs(1)).await;

    let mut by_device: HashMap<Ieee, Map<String, Json>> = HashMap::new();
    for message in messages.iter().filter(|m| m.is_external()) {
        // <discovery topic>/<component>/<ieee>/<object id>/config; the bridge's third part is
        // <encoded base topic>_<ieee>
        let mut ids =
            (message.topic.split('/')).map(|part| part.rsplit('_').next().unwrap_or(part));
        if let Some(ieee) = ids.find_map(Ieee::parse_exact) {
            let payload = serde_json::from_str(message.payload.as_str())
                .with_context(|| message.topic.clone())?;
            let of_device = by_device.entry(ieee).or_default();
            of_device.insert(message.topic.clone(), payload);
        }
    }
    let bridge = by_device.remove(&COORDINATOR).unwrap_or_default();
    let devices: Vec<Json> = (devices.into_iter())
        .filter_map(|ieee| describe(&app, ieee, by_device.remove(&ieee).unwrap_or_default()))
        .collect();
    Ok(json!({"devices": devices, "bridge": bridge}))
}

/// One interviewed device per definition: their addresses and `database.db` lines.
fn devices_of(registry: &Registry) -> (Vec<Ieee>, Vec<String>) {
    let mut devices = vec![];
    let mut records = vec![];
    for (ieee, entry) in (0x0015_8d00_0000_0000_u64..).zip(registry.index()) {
        let (model_id, manufacturer) = match (entry.zigbee_model.first(), entry.fingerprint.first())
        {
            (Some(model), _) => (
                model.to_string(),
                (registry.find(Some(model), None)).map_or_else(String::new, |d| d.vendor.clone()),
            ),
            (None, Some(f)) => (
                f.model_id.as_deref().unwrap_or_default().to_string(),
                (f.manufacturer_name.as_deref())
                    .unwrap_or_default()
                    .to_string(),
            ),
            _ => continue,
        };
        let ieee = Ieee(ieee);
        devices.push(ieee);
        records.push(record(ieee, &model_id, &manufacturer));
    }
    (devices, records)
}

fn record(ieee: Ieee, model_id: &str, manufacturer: &str) -> String {
    json!({
        "id": 2, "type": "Router", "ieeeAddr": ieee, "nwkAddr": 4660, "manufName": manufacturer,
        "powerSource": "Mains (single phase)", "modelId": model_id, "epList": [1],
        "endpoints": {"1": {"profId": 260, "epId": 1, "devId": 81, "inClusterList": [0, 6],
            "outClusterList": [25], "clusters": {}, "binds": [], "configuredReportings": [], "meta": {}}},
        "swBuildId": "0.0.1", "interviewCompleted": true, "interviewState": "SUCCESSFUL", "meta": {}
    })
    .to_string()
}

fn network() -> NetworkInfo {
    NetworkInfo {
        pan_id: 0x1a62,
        extended_pan_id: "0xdddddddddddddddd".into(),
        channel: 11,
        ieee: COORDINATOR,
        firmware: "Z-Stack 3.x.0 20240710".into(),
        coordinator_type: "zStack3x0",
    }
}

/// What zigbee2mqtt's extension needs to know of a device, and our messages.
fn describe(app: &App, ieee: Ieee, messages: Map<String, Json>) -> Option<Json> {
    let dev = app.zigbee().device(ieee)?;
    let Some(def) = app.zigbee().definition_for(&dev) else {
        eprintln!("{ieee}: no definition for {:?}", dev.model_id);
        return None;
    };
    Some(json!({
        "ieee": ieee,
        "friendly_name": app.friendly_name(ieee),
        "model": def.model,
        "vendor": def.vendor,
        "description": def.description,
        "ota": def.ota.is_some(),
        "sw_build_id": dev.sw_build_id,
        "exposes": def.exposes_with_linkquality(Some(&dev), &Default::default()),
        "messages": messages,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// One device per definition, each with its exposes and messages, and the bridge's.
    #[tokio::test]
    async fn every_definition_is_discovered() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("crates/devices/definitions/nous");
        let registry = devices::print::load_registry(Some(&dir)).unwrap();
        let definitions = registry.index().len();
        assert!(definitions > 10);
        let dump = discover(registry, DEFAULT_CONFIG.to_string())
            .await
            .unwrap();

        let devices = dump["devices"].as_array().unwrap();
        assert_eq!(devices.len(), definitions);
        for device in devices {
            let ieee = device["ieee"].as_str().unwrap();
            let messages = device["messages"].as_object().unwrap();
            assert!(!device["exposes"].as_array().unwrap().is_empty());
            let last_seen = format!("homeassistant/sensor/{ieee}/last_seen/config");
            assert!(messages.contains_key(&last_seen), "{ieee}: {messages:?}");
        }
        let bridge = dump["bridge"].as_object().unwrap();
        assert!(
            bridge
                .keys()
                .all(|topic| topic.contains("_0x00124b0011223344/"))
        );
        assert!(!bridge.is_empty());
    }
}
