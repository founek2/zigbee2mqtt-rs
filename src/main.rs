//! zigbee2mqtt-rs — a Rust proof of concept of zigbee2mqtt for EmberZNet adapters.

mod adapter;
mod api;
mod availability;
mod backup;
mod bridge;
mod config;
mod controller;
mod database;
mod devices;
mod ota;
mod state;
mod zcl;
mod zdo;

use std::path::PathBuf;

use anyhow::{Context, Result, bail};
use tokio::sync::mpsc;
use tracing_subscriber::Layer;
use tracing_subscriber::layer::SubscriberExt;
use tracing_subscriber::util::SubscriberInitExt;

struct Args {
    data: PathBuf,
    devices: Option<PathBuf>,
    external_devices: Option<PathBuf>,
    no_adapter: bool,
}

fn parse_args() -> Result<Args> {
    let mut args = Args { data: "data".into(), devices: None, external_devices: None, no_adapter: false };
    let mut it = std::env::args().skip(1);
    while let Some(a) = it.next() {
        match a.as_str() {
            "--data" => args.data = it.next().context("--data needs a directory")?.into(),
            "--devices" => args.devices = Some(it.next().context("--devices needs a directory")?.into()),
            "--external-devices" => args.external_devices = Some(it.next().context("--external-devices needs a directory")?.into()),
            "--no-adapter" => args.no_adapter = true,
            "-h" | "--help" => {
                println!(
                    "Usage: zigbee2mqtt-rs [--data DIR] [--devices DIR] [--external-devices DIR] [--no-adapter]\n\n\
                     --data DIR      directory with configuration.yaml, database.db, state.json / state-v2.json (default: data)\n\
                     --devices DIR   use the *.rhai device definitions of DIR instead of the ones built into the binary\n\
                     --external-devices DIR\n\
                                     optional directory with your own *.rhai definitions (may be missing); they take precedence\n\
                                     over the built-in ones and show up as \"external\" in the frontend\n\
                     --no-adapter    run without a coordinator (API / frontend only)"
                );
                std::process::exit(0);
            }
            other => bail!("unknown argument '{other}' (see --help)"),
        }
    }
    Ok(args)
}

#[tokio::main]
async fn main() -> Result<()> {
    let args = parse_args()?;
    let mut config = config::Config::load(&args.data.join("configuration.yaml"))?;

    let bus = bridge::Bus::new();
    let (log_tx, log_rx) = mpsc::unbounded_channel();
    let filter = tracing_subscriber::EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new(format!("zigbee2mqtt_rs={}", config.settings.advanced.log_level)));
    tracing_subscriber::registry()
        .with(tracing_subscriber::fmt::layer().with_filter(filter))
        .with(api::BusLogLayer { tx: log_tx })
        .init();
    api::spawn_log_forwarder(bus.clone(), log_rx);

    tracing::info!("Starting zigbee2mqtt-rs {}", env!("CARGO_PKG_VERSION"));
    let mut dirs = vec![];
    if let Some(external) = &args.external_devices {
        dirs.push((devices::Location::Dir(external), devices::Source::External));
    }
    let native = args.devices.as_deref().map_or(devices::Location::Bundled, devices::Location::Dir);
    dirs.push((native, devices::Source::Native));
    let registry = devices::Registry::load_dirs(&dirs, Some(&args.data.join("device_definitions_index.json"))).context("loading device definitions")?;
    let db_path = args.data.join("database.db");
    let mut db = database::Database::load(&db_path)?;
    let backup_file = adapter::backup_path(&args.data);

    let (adapter, network, events) = if args.no_adapter {
        tracing::warn!("Running without a coordinator adapter (--no-adapter)");
        let info = adapter::NetworkInfo {
            pan_id: 0,
            extended_pan_id: "0x0000000000000000".into(),
            channel: config.settings.advanced.channel,
            ieee: "0x0000000000000000".into(),
            firmware: "none".into(),
        };
        (None, info, None)
    } else {
        let serial = config.settings.serial.clone();
        let port = serial.port.clone().context("serial.port is not set in configuration.yaml")?;
        if let Some(a) = serial.adapter.as_deref()
            && a != "ember"
        {
            bail!("serial.adapter '{a}' is not supported, only 'ember' (Sonoff ZBDongle-E)");
        }
        let network = config.network()?;
        let (adapter, events) =
            adapter::Adapter::start(&port, serial.baudrate.unwrap_or(115_200), serial.rtscts.unwrap_or(false), network, &backup_file).await?;
        if adapter.start_result == adapter::StartResult::Reset {
            // zigbee-herdsman: the old network is gone, keep a copy of the database and start empty
            if db_path.exists() {
                std::fs::copy(&db_path, args.data.join("database.db.backup")).context("backing up database.db")?;
            }
            db.clear();
            tracing::warn!("Network was reset: database.db saved as database.db.backup and cleared, devices must be paired again");
        }
        let info = adapter.info.clone();
        (Some(adapter), info, Some(events))
    };

    let mqtt = config.settings.mqtt.clone();
    let frontend = config.settings.frontend.clone();
    let need_backup = adapter.as_ref().is_some_and(|a| a.start_result == adapter::StartResult::Reset || !backup_file.exists());
    let controller = controller::Controller::new(adapter, network, registry, bus.clone(), config, db, args.data.join("state.json"));
    ota::start(&controller);
    if need_backup {
        write_backup(&controller, &backup_file).await;
    }
    if controller.adapter.is_some() {
        // zigbee-herdsman backs up the coordinator once a day
        let (c, path) = (controller.clone(), backup_file.clone());
        tokio::spawn(async move {
            let mut tick = tokio::time::interval(std::time::Duration::from_secs(24 * 3600));
            tick.tick().await;
            loop {
                tick.tick().await;
                write_backup(&c, &path).await;
            }
        });
    }
    bridge::publish_all(&controller);
    controller.spawn_persistence();
    if let Some(events) = events {
        controller.spawn_event_loop(events);
    }
    controller.start_devices();
    availability::start(&controller);
    tracing::info!(
        "Device definitions: {} indexed, scripts compiled for paired devices: {}",
        controller.registry.index.len(),
        controller.registry.loaded_files()
    );

    let (inbound_tx, inbound_rx) = mpsc::channel(256);
    bridge::spawn_inbound(controller.clone(), inbound_rx);
    if mqtt.enabled {
        let (bus, tx) = (bus.clone(), inbound_tx.clone());
        tokio::spawn(async move {
            if let Err(e) = api::run_mqtt(mqtt, bus, tx).await {
                tracing::error!("MQTT stopped: {e:#}");
            }
        });
    }
    if frontend.enabled {
        let (c, tx) = (controller.clone(), inbound_tx.clone());
        tokio::spawn(async move {
            if let Err(e) = api::serve_frontend(frontend, c, tx).await {
                tracing::error!("Frontend stopped: {e:#}");
            }
        });
    }
    tracing::info!("Zigbee2MQTT-rs started!");

    shutdown_signal().await?;
    tracing::info!("Stopping zigbee2mqtt-rs");
    bridge::publish_state(&controller, false);
    if controller.adapter.is_some() {
        write_backup(&controller, &backup_file).await;
    }
    controller.persist();
    tokio::time::sleep(std::time::Duration::from_millis(300)).await;
    Ok(())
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

async fn write_backup(controller: &controller::Controller, path: &std::path::Path) {
    let Some(adapter) = &controller.adapter else { return };
    match adapter.backup().await.and_then(|b| b.save(path)) {
        Ok(()) => tracing::info!("Coordinator backup written to {}", path.display()),
        Err(e) => tracing::error!("Failed to write coordinator backup: {e:#}"),
    }
}
