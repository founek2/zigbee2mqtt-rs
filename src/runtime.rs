//! Startup and shutdown: builds the layers and connects them.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use anyhow::{Context, Result, bail};
use tokio::sync::mpsc;
use tracing_subscriber::Layer;
use tracing_subscriber::layer::SubscriberExt;
use tracing_subscriber::util::SubscriberInitExt;

use crate::adapter::{self, Adapter, NetworkInfo, StartResult};
use crate::app::{App, Extensions};
use crate::app::{Event, Events};
use crate::bus::Bus;
use crate::config::{Config, FrontendSettings, SerialSettings};
use crate::core::{CoreEvent, Zigbee};
use crate::database::Database;
use crate::devices::{self, Registry};
use crate::services::availability::Availability;
use crate::services::homeassistant::{self, HomeAssistant};
use crate::services::ota::Ota;
use crate::tasks::Tasks;
use crate::transport::{log_layer, mqtt, websocket};
use crate::z2m::{Bridge, Z2M_VERSION};

/// Command line options.
#[derive(Debug, Clone)]
pub struct Options {
    /// Directory with configuration.yaml, database.db, state-v2.json.
    pub data: PathBuf,
    /// Use the device definitions of this directory instead of the bundled ones.
    pub devices: Option<PathBuf>,
    /// Own device definitions, taking precedence over the built-in ones.
    pub external_devices: Option<PathBuf>,
    /// Run without a coordinator (API / frontend only).
    pub no_adapter: bool,
    /// The web UI (`frontend/`) and zigbee2mqtt's `settings.schema.json`, as
    /// scripts/fetch-assets.sh leaves them; both are optional.
    pub assets: PathBuf,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            data: "data".into(),
            devices: None,
            external_devices: None,
            no_adapter: false,
            assets: default_assets(),
        }
    }
}

/// `assets` next to the executable (the Docker image's `/app/assets`), else in the working
/// directory.
fn default_assets() -> PathBuf {
    std::env::current_exe()
        .ok()
        .and_then(|exe| Some(exe.parent()?.join("assets")))
        .filter(|dir| dir.is_dir())
        .unwrap_or_else(|| "assets".into())
}

/// zigbee2mqtt's settings schema (`config_schema` of `bridge/info`, `{}` when missing) from the
/// `assets` directory; the web UI in it is served when `frontend.package_dir` isn't set.
async fn load_assets(assets: &Path, frontend: &mut FrontendSettings) -> serde_json::Value {
    let ui = assets.join("frontend");
    if frontend.package_dir.is_none()
        && tokio::fs::try_exists(ui.join("index.html"))
            .await
            .unwrap_or(false)
    {
        frontend.package_dir = Some(ui);
    }
    tokio::fs::read_to_string(assets.join("settings.schema.json"))
        .await
        .ok()
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_else(|| serde_json::json!({}))
}

/// Why the program stops.
enum Stop {
    /// Ctrl+C / SIGTERM.
    Signal,
    /// `bridge/request/restart`.
    Restart,
    /// The coordinator's port is gone.
    AdapterDisconnected(String),
}

/// Runs until Ctrl+C / SIGTERM. `bridge/request/restart` stops cleanly and starts the program
/// again in place (same arguments), like zigbee2mqtt's restart. A lost adapter stops the
/// program with an error, like zigbee2mqtt, so its supervisor (systemd, Docker) restarts it.
pub async fn run(options: Options) -> Result<()> {
    let built = Built::new(options).await?;
    let restart = built.bridge.restart_requested();
    let mut events = built.app.subscribe("runtime");
    let running = built.start().await;
    let stop = tokio::select! {
        r = shutdown_signal() => {
            r?;
            Stop::Signal
        }
        () = restart.notified() => Stop::Restart,
        reason = adapter_disconnected(&mut events) => Stop::AdapterDisconnected(reason),
    };
    let adapter_alive = !matches!(stop, Stop::AdapterDisconnected(_));
    running.stop(adapter_alive).await;
    match stop {
        Stop::Signal => Ok(()),
        Stop::Restart => Err(restart_in_place()),
        Stop::AdapterDisconnected(reason) => bail!("Adapter disconnected, stopping ({reason})"),
    }
}

/// Waits for [`Event::Core(CoreEvent::AdapterDisconnected)`].
async fn adapter_disconnected(events: &mut Events) -> String {
    while let Some(event) = events.recv().await {
        if let Event::Core(CoreEvent::AdapterDisconnected { reason }) = event {
            return reason;
        }
    }
    std::future::pending().await
}

/// Replaces the process with a new instance of the program (returns only on failure).
fn restart_in_place() -> anyhow::Error {
    use std::os::unix::process::CommandExt;
    let exe = match std::env::current_exe() {
        Ok(exe) => exe,
        Err(e) => return anyhow::Error::new(e).context("restart: locating the executable"),
    };
    let error = std::process::Command::new(exe)
        .args(std::env::args_os().skip(1))
        .exec();
    anyhow::Error::new(error).context("restart failed")
}

/// The coordinator connection, or a stand-in without one (`--no-adapter`).
struct Network {
    adapter: Option<Box<dyn Adapter>>,
    info: NetworkInfo,
    events: Option<mpsc::Receiver<adapter::AdapterEvent>>,
}

/// Everything built, nothing running yet: the services are subscribed to the application.
struct Built {
    bus: Arc<Bus>,
    app: Arc<App>,
    bridge: Arc<Bridge>,
    bridge_events: Events,
    availability: Arc<Availability>,
    extensions: Extensions,
    homeassistant: Option<Arc<HomeAssistant>>,
    adapter_events: Option<mpsc::Receiver<adapter::AdapterEvent>>,
    mqtt: Option<mqtt::Mqtt>,
    frontend: FrontendSettings,
    need_backup: bool,
    tasks: Components,
}

/// The tasks of each component, stopped in zigbee2mqtt's order by [`Running::stop`].
struct Components {
    /// The core and the application (event loop, timers, persistence, backups)
    core: Tasks,
    /// The extensions (availability, OTA, Home Assistant), see [`Extensions`]
    services: Tasks,
    /// The bridge's publisher and `bridge/health` (its requests are a child of these)
    bridge: Tasks,
    frontend: Tasks,
    mqtt: Tasks,
}

impl Components {
    fn new() -> Self {
        let root = Tasks::new();
        Self {
            core: root.child(),
            services: root.child(),
            bridge: root.child(),
            frontend: root.child(),
            mqtt: root.child(),
        }
    }
}

/// The running application, see [`Built::start`].
struct Running {
    app: Arc<App>,
    bridge: Arc<Bridge>,
    extensions: Extensions,
    tasks: Components,
    _homeassistant: Option<Arc<HomeAssistant>>,
}

impl Built {
    async fn new(options: Options) -> Result<Self> {
        let mut config = Config::load(&options.data.join("configuration.yaml"))?;
        let tasks = Components::new();
        let bus = Arc::new(Bus::new());
        let log_level = init_logging(&config, &bus);
        tracing::info!("Starting zigbee2mqtt-rs {}", env!("CARGO_PKG_VERSION"));
        // checked (TLS files read) before the adapter runs: invalid settings stop the start
        let mqtt = (config.settings().mqtt.enabled)
            .then(|| mqtt::Mqtt::new(config.settings().mqtt.clone()))
            .transpose()?;
        config.check_mqtt_retention()?;
        // zigbee2mqtt's homeassistant extension constructor
        if config.settings().homeassistant.enabled
            && config.settings().advanced.output == crate::config::Output::Attribute
        {
            anyhow::bail!("Home Assistant integration requires 'output: json' under 'advanced'");
        }

        let registry = load_registry(&options)?;
        let mut db = Database::load(&options.data.join("database.db"))?;
        let backup_file = adapter::backup_path(&options.data);
        let network = open_network(&options, &mut config, &mut db, &backup_file).await?;

        let settings = config.settings().clone();
        let homeassistant = settings
            .homeassistant
            .enabled
            .then(|| homeassistant::Options::from_settings(&settings, Z2M_VERSION));
        let need_backup = network
            .adapter
            .as_ref()
            .is_some_and(|a| a.start_result() == StartResult::Reset || !backup_file.exists());
        let app = App::new(
            network.adapter,
            network.info,
            registry,
            config,
            db,
            &options.data,
            tasks.core.clone(),
        );
        log_level.follow(app.settings());

        // subscribe before anything can emit events
        let extensions = Extensions::new(app.clone(), tasks.services.clone());
        let (cx, events) = extensions.start("ota");
        let ota = Ota::spawn(cx, &options.data, events);
        let (cx, events) = extensions.start("availability");
        let availability = Availability::spawn(cx, bus.clone(), events);
        let homeassistant = match homeassistant {
            Some(_) if !settings.mqtt.enabled => {
                tracing::warn!(
                    "Home Assistant integration needs MQTT (mqtt.enabled: false), disabled"
                );
                None
            }
            Some(options) => {
                let (cx, events) = extensions.start("homeassistant");
                HomeAssistant::spawn(cx, bus.clone(), options, app.zigbee().network(), events)
            }
            None => None,
        };
        let mut frontend = settings.frontend.clone();
        let schema = load_assets(&options.assets, &mut frontend).await;
        let bridge = Bridge::new(app.clone(), bus.clone(), ota, schema, tasks.bridge.clone());
        let bridge_events = app.subscribe("bridge");
        Ok(Self {
            bus,
            app,
            bridge,
            bridge_events,
            availability,
            extensions,
            homeassistant,
            adapter_events: network.events,
            mqtt,
            frontend,
            need_backup,
            tasks,
        })
    }

    /// Starts the background tasks, the device handling and the transports.
    async fn start(self) -> Running {
        let Self {
            bus,
            app,
            bridge,
            bridge_events,
            availability,
            extensions,
            homeassistant,
            adapter_events,
            mqtt,
            frontend,
            need_backup,
            tasks,
        } = self;
        let zigbee = app.zigbee().clone();
        if need_backup {
            zigbee.write_coordinator_backup().await;
        }
        if zigbee.adapter().is_some() {
            spawn_daily_backup(zigbee.clone(), &tasks.core);
        }
        let (inbound_tx, inbound_rx) = mpsc::channel(256);
        bridge.start(bridge_events, inbound_rx);
        app.spawn_persistence();
        if let Some(events) = adapter_events {
            zigbee.spawn_event_loop(events);
        }
        zigbee.start_devices();
        if zigbee.adapter().is_some() {
            let app = app.clone();
            (tasks.core).spawn(async move { app.remove_unwelcome_devices().await });
        }
        availability.start();
        tracing::info!(
            "Device definitions: {} indexed, scripts compiled for paired devices: {}",
            zigbee.registry().index().len(),
            zigbee.registry().loaded_files()
        );

        if let Some(mqtt) = mqtt {
            let (bus, tx, stop) = (bus.clone(), inbound_tx.clone(), tasks.mqtt.clone());
            // not cancelled: it ends after sending what is on the bus and DISCONNECT
            (tasks.mqtt).spawn_to_end(async move {
                if let Err(e) = mqtt.run(bus, tx, stop).await {
                    tracing::error!("MQTT stopped: {e:#}");
                }
            });
        }
        if frontend.enabled {
            let (bus, bridge, tx) = (bus.clone(), bridge.clone(), inbound_tx);
            let stop = tasks.frontend.clone();
            // not cancelled: it ends after telling the clients that the bridge is offline
            (tasks.frontend).spawn_to_end(async move {
                if let Err(e) = websocket::serve_frontend(frontend, bus, bridge, tx, stop).await {
                    tracing::error!("Frontend stopped: {e:#}");
                }
            });
        }
        tracing::info!("Zigbee2MQTT-rs started!");
        Running {
            app,
            bridge,
            extensions,
            tasks,
            _homeassistant: homeassistant,
        }
    }
}

impl Running {
    /// Stops in zigbee2mqtt's order (`Controller.stop`): requests and the frontend, the
    /// services, the state saved, the bridge offline, MQTT disconnected, then the core
    /// (join disabled, coordinator backup unless its port is gone) and the database saved.
    async fn stop(self, adapter_alive: bool) {
        tracing::info!("Stopping zigbee2mqtt-rs");
        let Self {
            app,
            bridge,
            extensions,
            tasks,
            ..
        } = self;
        bridge.stop_requests(Duration::from_secs(5)).await;
        (tasks.frontend)
            .stop("frontend tasks", Duration::from_secs(1))
            .await;
        extensions.stop(Duration::from_secs(1)).await;
        app.persist_all().await;
        bridge.stop().await;
        (tasks.mqtt)
            .stop("MQTT tasks", Duration::from_secs(3))
            .await;
        app.zigbee().stop(adapter_alive).await;
        // zigbee-herdsman's stop saves the database after the backup
        app.persist_all().await;
    }
}

/// Starts the coordinator (or the stand-in for `--no-adapter`). After a network reset the
/// database is backed up and cleared, like zigbee-herdsman does.
async fn open_network(
    options: &Options,
    config: &mut Config,
    db: &mut Database,
    backup_file: &Path,
) -> Result<Network> {
    if options.no_adapter {
        tracing::warn!("Running without a coordinator adapter (--no-adapter)");
        let info = NetworkInfo {
            pan_id: 0,
            extended_pan_id: "0x0000000000000000".into(),
            channel: config.settings().advanced.channel,
            ieee: crate::types::Ieee::default(),
            firmware: "none".into(),
            coordinator_type: "none",
        };
        return Ok(Network {
            adapter: None,
            info,
            events: None,
        });
    }
    let (adapter, events) = start_adapter(config, backup_file).await?;
    if adapter.start_result() == StartResult::Reset {
        // the old network is gone, keep a copy of the database and start empty
        let db_path = options.data.join("database.db");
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
    Ok(Network {
        adapter: Some(adapter),
        info,
        events: Some(events),
    })
}

/// zigbee-herdsman backs up the coordinator once a day.
fn spawn_daily_backup(zigbee: Arc<Zigbee>, tasks: &Tasks) {
    tasks.spawn(async move {
        let mut tick = tokio::time::interval(Duration::from_secs(24 * 3600));
        tick.tick().await;
        loop {
            tick.tick().await;
            zigbee.write_coordinator_backup().await;
        }
    });
}

/// Installs the console log and `bridge/logging`; the returned control changes their level.
fn init_logging(config: &Config, bus: &Arc<Bus>) -> log_layer::LogLevelControl {
    let (log_tx, log_rx) = mpsc::unbounded_channel();
    let filter = tracing_subscriber::EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| log_layer::level_filter(config.settings().advanced.log_level));
    let (filter, reload) = tracing_subscriber::reload::Layer::new(filter);
    let bus_layer = log_layer::BusLogLayer::new(
        log_tx,
        config.settings().advanced.log_level,
        config.settings().advanced.log_debug_to_mqtt_frontend,
    );
    let control = log_layer::LogLevelControl::new(Some(reload), &bus_layer);
    tracing_subscriber::registry()
        .with(tracing_subscriber::fmt::layer().with_filter(filter))
        .with(bus_layer)
        .init();
    log_layer::spawn_log_forwarder(bus.clone(), log_rx);
    control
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
    let serial: SerialSettings = config.settings().serial.clone();
    let network = config.network()?;
    let advanced = &config.settings().advanced;
    let options = adapter::AdapterOptions {
        transmit_power: advanced.transmit_power,
        concurrent: advanced.adapter_concurrent,
    };
    adapter::start(&serial, network, options, backup_file).await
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
