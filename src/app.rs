//! Startup and shutdown: builds the layers and connects them.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use anyhow::{Context, Result};
use tokio::sync::mpsc;
use tracing_subscriber::Layer;
use tracing_subscriber::layer::SubscriberExt;
use tracing_subscriber::util::SubscriberInitExt;

use crate::adapter::{self, Adapter, NetworkInfo, StartResult};
use crate::bus::Bus;
use crate::config::Config;
use crate::config::SerialSettings;
use crate::database::Database;
use crate::devices::{self, Registry};
use crate::herdsman::Controller;
use crate::services::availability::Availability;
use crate::services::homeassistant::{self, HomeAssistant};
use crate::services::ota::Ota;
use crate::transport::{log_layer, mqtt, websocket};
use crate::z2m::{Bridge, Z2M_VERSION};

/// Command line options.
#[derive(Debug, Clone)]
pub struct Options {
    /// Directory with configuration.yaml, database.db, state.json / state-v2.json.
    pub data: PathBuf,
    /// Use the device definitions of this directory instead of the bundled ones.
    pub devices: Option<PathBuf>,
    /// Own device definitions, taking precedence over the built-in ones.
    pub external_devices: Option<PathBuf>,
    /// Run without a coordinator (API / frontend only).
    pub no_adapter: bool,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            data: "data".into(),
            devices: None,
            external_devices: None,
            no_adapter: false,
        }
    }
}

/// Runs until Ctrl+C / SIGTERM.
pub async fn run(options: Options) -> Result<()> {
    let mut config = Config::load(&options.data.join("configuration.yaml"))?;
    let bus = Arc::new(Bus::new());
    init_logging(&config, &bus);
    tracing::info!("Starting zigbee2mqtt-rs {}", env!("CARGO_PKG_VERSION"));

    let registry = load_registry(&options)?;
    let db_path = options.data.join("database.db");
    let mut db = Database::load(&db_path)?;
    let backup_file = adapter::backup_path(&options.data);
    let (adapter, network, adapter_events) = if options.no_adapter {
        tracing::warn!("Running without a coordinator adapter (--no-adapter)");
        let info = NetworkInfo {
            pan_id: 0,
            extended_pan_id: "0x0000000000000000".into(),
            channel: config.settings.advanced.channel,
            ieee: "0x0000000000000000".into(),
            firmware: "none".into(),
            coordinator_type: "none",
        };
        (None, info, None)
    } else {
        let (adapter, events) = start_adapter(&mut config, &backup_file).await?;
        if adapter.start_result() == StartResult::Reset {
            // zigbee-herdsman: the old network is gone, keep a copy of the database and start empty
            if db_path.exists() {
                std::fs::copy(&db_path, options.data.join("database.db.backup"))
                    .context("backing up database.db")?;
            }
            db.clear();
            tracing::warn!(
                "Network was reset: database.db saved as database.db.backup and cleared, devices must be paired again"
            );
        }
        let info = adapter.info().clone();
        (Some(adapter), info, Some(events))
    };

    let mqtt_settings = config.settings.mqtt.clone();
    let frontend = config.settings.frontend.clone();
    let (availability_settings, ota_settings) = (
        config.settings.availability.clone(),
        config.settings.ota.clone(),
    );
    let homeassistant = config
        .settings
        .homeassistant
        .enabled
        .then(|| homeassistant::Options::from_settings(&config.settings, Z2M_VERSION));
    let need_backup = adapter
        .as_ref()
        .is_some_and(|a| a.start_result() == StartResult::Reset || !backup_file.exists());
    let controller = Arc::new(Controller::new(
        adapter,
        network,
        registry,
        config,
        db,
        &options.data,
    ));

    // subscribe before anything can emit events
    let ota = Ota::spawn(
        controller.clone(),
        ota_settings,
        &options.data,
        controller.subscribe(),
    );
    let availability = Availability::spawn(
        controller.clone(),
        bus.clone(),
        availability_settings,
        controller.subscribe(),
    );
    let _homeassistant = match homeassistant {
        Some(_) if !mqtt_settings.enabled => {
            tracing::warn!("Home Assistant integration needs MQTT (mqtt.enabled: false), disabled");
            None
        }
        Some(options) => HomeAssistant::spawn(
            controller.clone(),
            bus.clone(),
            options,
            controller.network(),
            controller.subscribe(),
        ),
        None => None,
    };
    let bridge = Bridge::new(controller.clone(), bus.clone(), ota);
    let bridge_events = controller.subscribe();

    if need_backup {
        write_backup(&controller, &backup_file).await;
    }
    if controller.adapter().is_some() {
        // zigbee-herdsman backs up the coordinator once a day
        let (c, path) = (controller.clone(), backup_file.clone());
        tokio::spawn(async move {
            let mut tick = tokio::time::interval(Duration::from_secs(24 * 3600));
            tick.tick().await;
            loop {
                tick.tick().await;
                write_backup(&c, &path).await;
            }
        });
    }
    let (inbound_tx, inbound_rx) = mpsc::channel(256);
    bridge.start(bridge_events, inbound_rx);
    controller.spawn_persistence();
    if let Some(events) = adapter_events {
        controller.spawn_event_loop(events);
    }
    controller.start_devices();
    availability.start();
    tracing::info!(
        "Device definitions: {} indexed, scripts compiled for paired devices: {}",
        controller.registry().index.len(),
        controller.registry().loaded_files()
    );

    if mqtt_settings.enabled {
        let (bus, tx) = (bus.clone(), inbound_tx.clone());
        tokio::spawn(async move {
            if let Err(e) = mqtt::run_mqtt(mqtt_settings, bus, tx).await {
                tracing::error!("MQTT stopped: {e:#}");
            }
        });
    }
    if frontend.enabled {
        let (bus, bridge, tx) = (bus.clone(), bridge.clone(), inbound_tx.clone());
        tokio::spawn(async move {
            if let Err(e) = websocket::serve_frontend(frontend, bus, bridge, tx).await {
                tracing::error!("Frontend stopped: {e:#}");
            }
        });
    }
    tracing::info!("Zigbee2MQTT-rs started!");

    shutdown_signal().await?;
    tracing::info!("Stopping zigbee2mqtt-rs");
    bridge.publish_state(false);
    if controller.adapter().is_some() {
        write_backup(&controller, &backup_file).await;
    }
    controller.persist();
    tokio::time::sleep(Duration::from_millis(300)).await;
    Ok(())
}

fn init_logging(config: &Config, bus: &Arc<Bus>) {
    let (log_tx, log_rx) = mpsc::unbounded_channel();
    let filter = tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| {
        tracing_subscriber::EnvFilter::new(format!(
            "zigbee2mqtt_rs={}",
            config.settings.advanced.log_level
        ))
    });
    tracing_subscriber::registry()
        .with(tracing_subscriber::fmt::layer().with_filter(filter))
        .with(log_layer::BusLogLayer { tx: log_tx })
        .init();
    log_layer::spawn_log_forwarder(bus.clone(), log_rx);
}

fn load_registry(options: &Options) -> Result<Registry> {
    let mut dirs = vec![];
    if let Some(external) = &options.external_devices {
        dirs.push((devices::Location::Dir(external), devices::Source::External));
    }
    let native = options
        .devices
        .as_deref()
        .map_or(devices::Location::Bundled, devices::Location::Dir);
    dirs.push((native, devices::Source::Native));
    Registry::load_dirs(
        &dirs,
        Some(&options.data.join("device_definitions_index.json")),
    )
    .context("loading device definitions")
}

async fn start_adapter(
    config: &mut Config,
    backup_file: &Path,
) -> Result<(Box<dyn Adapter>, mpsc::Receiver<adapter::AdapterEvent>)> {
    let serial: SerialSettings = config.settings.serial.clone();
    let network = config.network()?;
    adapter::start(&serial, network, backup_file).await
}

/// Ctrl+C (SIGINT) or SIGTERM (`docker stop`, systemd).
async fn shutdown_signal() -> Result<()> {
    let mut term = tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())?;
    tokio::select! {
        r = tokio::signal::ctrl_c() => r?,
        _ = term.recv() => {}
    }
    Ok(())
}

async fn write_backup(controller: &Controller, path: &Path) {
    let Some(adapter) = controller.adapter() else {
        return;
    };
    match adapter.backup().await.and_then(|b| b.save(path)) {
        Ok(()) => tracing::info!("Coordinator backup written to {}", path.display()),
        Err(e) => tracing::error!("Failed to write coordinator backup: {e:#}"),
    }
}
