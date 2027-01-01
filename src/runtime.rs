//! Startup and shutdown: builds the layers and connects them.

use std::path::{Path, PathBuf};
use std::pin::pin;
use std::sync::Arc;
use std::time::Duration;

use anyhow::{Context, Result, bail};
use tokio::sync::mpsc;
use tracing_subscriber::Layer;
use tracing_subscriber::layer::SubscriberExt;
use tracing_subscriber::util::SubscriberInitExt;

use adapter::{self, Adapter, NetworkInfo, StartResult};
use api::bus::Bus;
use api::homeassistant::{self, HomeAssistant};
use api::log_layer;
use api::log_output::{LogGuard, LogOutputs};
use api::{Bridge, Z2M_VERSION};
use app::availability::Availability;
use app::config::{Config, FrontendSettings};
use app::ota::Ota;
use app::{App, Extensions};
use app::{Event, Events};
use devices::{self, Registry};
use model::database::Database;
use model::tasks::Tasks;
use protocol::pace::Pace;
use transport::{mqtt, websocket};
use zigbee::{CoreEvent, Zigbee};

use crate::sd_notify::{self, SdNotify};

/// Command line options.
#[derive(Debug, Clone)]
pub struct Options {
    /// Directory with configuration.yaml, database.db, state-v2.json.
    pub data: PathBuf,
    /// Use the device definitions of this directory instead of the bundled ones.
    pub devices: Option<PathBuf>,
    /// Own device definitions, taking precedence over the built-in ones (default: see
    /// [`Options::external_dir`]).
    pub external_devices: Option<PathBuf>,
    /// Run without a coordinator (API / frontend only).
    pub no_adapter: bool,
    /// The web UI (`frontend/`) and zigbee2mqtt's `settings.schema.json`, as
    /// scripts/fetch-assets.sh leaves them; both are optional.
    pub assets: PathBuf,
    /// How long the program's own pauses take (shorter in tests).
    pub pace: Pace,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            data: "data".into(),
            devices: None,
            external_devices: None,
            no_adapter: false,
            assets: default_assets(),
            pace: Pace::default(),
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
    /// A task panicked (logged by the panic hook): zigbee2mqtt ends on an uncaught exception.
    Panicked,
}

/// Runs until Ctrl+C / SIGTERM. `bridge/request/restart` stops cleanly and starts the program
/// again in place (same arguments), like zigbee2mqtt's restart. A lost adapter stops the
/// program with an error, like zigbee2mqtt, so its supervisor (systemd, Docker) restarts it;
/// so does a panic in a task, after a clean stop.
pub async fn run(options: Options) -> Result<()> {
    let built = Built::new(options).await?;
    let restart = built.bridge.restart_requested();
    let mut events = built.app.subscribe("runtime");
    let running = built.start().await;
    // zigbee2mqtt: right after `Zigbee2MQTT started!`
    let notify = SdNotify::from_env();
    if let Some(notify) = &notify {
        notify.ready();
    }
    let mut watchdog = pin!(sd_notify::feed_watchdog(notify.as_ref()));
    let stop = tokio::select! {
        r = shutdown_signal() => {
            r?;
            Stop::Signal
        }
        () = restart.notified() => Stop::Restart,
        reason = adapter_disconnected(&mut events) => Stop::AdapterDisconnected(reason),
        () = running.tasks.core.panicked() => Stop::Panicked,
        never = &mut watchdog => match never {},
    };
    // zigbee2mqtt also says STOPPING=1 before restarting in its process; systemd would then
    // wait for this process to end, and the restart keeps it (`exec`)
    if let Some(notify) = &notify
        && !matches!(stop, Stop::Restart)
    {
        notify.stopping();
    }
    let adapter_alive = !matches!(stop, Stop::AdapterDisconnected(_));
    tokio::select! {
        () = running.stop(adapter_alive) => {}
        never = &mut watchdog => match never {},
    }
    match stop {
        Stop::Signal => Ok(()),
        Stop::Restart => Err(restart_in_place()),
        Stop::AdapterDisconnected(reason) => bail!("Adapter disconnected, stopping ({reason})"),
        Stop::Panicked => bail!("A task panicked, stopped"),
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
    extensions: Extensions,
    adapter_events: Option<mpsc::Receiver<adapter::AdapterEvent>>,
    mqtt: Option<mqtt::Mqtt>,
    frontend: FrontendSettings,
    need_backup: bool,
    tasks: Components,
    /// writes out the log file and syslog when dropped
    log: LogGuard,
}

/// The tasks of each component, stopped in zigbee2mqtt's order by [`Running::stop`]. They share
/// one [`Tasks::panicked`]: a panic in any of them stops the program.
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
    log: LogGuard,
}

impl Built {
    async fn new(options: Options) -> Result<Self> {
        let config_path = options.data.join("configuration.yaml");
        // zigbee2mqtt onboarding: an older configuration.yaml is migrated first
        let migrated = app::config::migrate_if_necessary(&config_path)?;
        let mut config = Config::load(&config_path)?;
        let tasks = Components::new();
        let bus = Arc::new(Bus::new());
        let (log_level, log) = init_logging(&config, &bus)?;
        tracing::info!("Starting zigbee2mqtt-rs {}", model::VERSION);
        let env = config.env_notes();
        if !env.applied.is_empty() {
            tracing::info!(
                "Settings from environment variables: {}",
                env.applied.join(", ")
            );
        }
        for name in &env.unused {
            tracing::warn!("{name} is not a setting zigbee2mqtt-rs uses, ignored");
        }
        for error in &migrated.errors {
            tracing::error!("{error}");
        }
        for notes in &migrated.notes {
            tracing::info!("Migration notes written in {}", notes.display());
        }
        // checked (TLS files read) before the adapter runs: invalid settings stop the start
        let mqtt = (config.settings().mqtt.enabled)
            .then(|| mqtt::Mqtt::new(config.settings().mqtt.clone(), bus.clone()))
            .transpose()?;
        // zigbee2mqtt `settings.validate()`: the schema, friendly names, icons, retention
        config.validate()?;
        // zigbee2mqtt's homeassistant extension constructor
        if config.settings().homeassistant.enabled
            && config.settings().advanced.output == app::config::Output::Attribute
        {
            anyhow::bail!("Home Assistant integration requires 'output: json' under 'advanced'");
        }

        let registry = load_registry(&options, config.settings().advanced.enable_external_js)?;
        let db_path = options.data.join("database.db");
        let mut db = Database::load(&db_path)?;
        // before the adapter starts: a network reset clears the database on purpose
        app::check_database(&db_path, &db, &config);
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
        app.zigbee().set_pace(options.pace);
        log_level.follow(app.settings());

        // subscribe before anything can emit events
        let extensions = Extensions::new(app.clone(), tasks.services.clone());
        let (ota_extension, ota) = Ota::new(&options.data);
        extensions.spawn(ota_extension);
        extensions.spawn(Availability);
        match homeassistant {
            Some(_) if !settings.mqtt.enabled => {
                tracing::warn!(
                    "Home Assistant integration needs MQTT (mqtt.enabled: false), disabled"
                );
            }
            Some(options) => {
                let network = app.zigbee().network();
                if let Some(ha) = HomeAssistant::new(bus.clone(), options, network) {
                    extensions.spawn(ha);
                }
            }
            None => {}
        }
        let mut frontend = settings.frontend.clone();
        let schema = load_assets(&options.assets, &mut frontend).await;
        let bridge = Bridge::new(app.clone(), bus.clone(), ota, schema, tasks.bridge.clone());
        let bridge_events = app.subscribe("bridge");
        Ok(Self {
            bus,
            app,
            bridge,
            bridge_events,
            extensions,
            adapter_events: network.events,
            mqtt,
            frontend,
            need_backup,
            tasks,
            log,
        })
    }

    /// Starts the background tasks, the device handling and the transports.
    async fn start(self) -> Running {
        let Self {
            bus,
            app,
            bridge,
            bridge_events,
            extensions,
            adapter_events,
            mqtt,
            frontend,
            need_backup,
            tasks,
            log,
        } = self;
        let zigbee = app.zigbee().clone();
        if need_backup {
            zigbee.write_coordinator_backup().await;
        }
        if zigbee.has_adapter() {
            spawn_daily_backup(zigbee.clone(), &tasks.core);
        }
        let (inbound_tx, inbound_rx) = mpsc::channel(256);
        bridge.start(bridge_events, inbound_rx);
        app.spawn_persistence();
        if let Some(events) = adapter_events {
            zigbee.spawn_event_loop(events);
        }
        zigbee.start_devices();
        if zigbee.has_adapter() {
            let app = app.clone();
            (tasks.core).spawn(async move { app.remove_unwelcome_devices().await });
        }
        extensions.start();
        // zigbee2mqtt sends them once the extensions are started, which see them too
        app.publish_cached_states_at_start();
        tracing::info!(
            "Device definitions: {} indexed, scripts compiled for paired devices: {}",
            zigbee.registry().index().len(),
            zigbee.registry().loaded_files()
        );

        if let Some(mqtt) = mqtt {
            // not cancelled: it ends after sending what is on the bus and DISCONNECT
            (tasks.mqtt).spawn_to_end(mqtt.run(inbound_tx.clone(), tasks.mqtt.clone()));
        }
        if frontend.enabled {
            let (bus, bridge, tx) = (bus.clone(), bridge.clone(), inbound_tx);
            let data_dir = app.zigbee().data_dir().to_path_buf();
            let stop = tasks.frontend.clone();
            // not cancelled: it ends after telling the clients that the bridge is offline
            (tasks.frontend).spawn_to_end(async move {
                if let Err(e) =
                    websocket::serve_frontend(frontend, &data_dir, bus, bridge, tx, stop).await
                {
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
            log,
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
            log,
        } = self;
        // requests waiting for a sleeping device would keep the requests in flight waiting
        app.zigbee().reject_pending_requests();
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
        // zigbee2mqtt `logger.end`: the file written out before the process ends
        drop(log);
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
            ieee: protocol::types::Ieee::default(),
            firmware: "none".into(),
            coordinator_type: "none",
        };
        return Ok(Network {
            adapter: None,
            info,
            events: None,
        });
    }
    let (adapter, events) = start_adapter(config, options.pace, backup_file).await?;
    if adapter.start_result() == StartResult::Reset {
        // the old network is gone, keep a copy of the database and start empty
        let db_path = options.data.join("database.db");
        if tokio::fs::try_exists(&db_path).await.unwrap_or(false) {
            tokio::fs::copy(&db_path, options.data.join("database.db.backup"))
                .await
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

/// The log targets of every crate of zigbee2mqtt-rs: the namespaces of
/// `advanced.log_namespaced_levels`.
fn log_modules() -> Vec<&'static str> {
    [
        crate::LOG_MODULES,
        adapter::LOG_MODULES,
        api::LOG_MODULES,
        app::LOG_MODULES,
        devices::LOG_MODULES,
        model::LOG_MODULES,
        transport::LOG_MODULES,
        zigbee::LOG_MODULES,
    ]
    .concat()
}

/// Installs the console log and `bridge/logging`; the returned control changes their level.
/// The outputs of `advanced.log_output` under one `log_level` filter (`RUST_LOG` overrides it),
/// and `bridge/logging`.
fn init_logging(config: &Config, bus: &Arc<Bus>) -> Result<(log_layer::LogLevelControl, LogGuard)> {
    let mut outputs = LogOutputs::open(config)?;
    let (log_tx, log_rx) = mpsc::unbounded_channel();
    // `RUST_LOG` sets the outputs' filter for good
    let from_env = tracing_subscriber::EnvFilter::try_from_default_env().ok();
    let fixed = from_env.is_some();
    let filter =
        from_env.unwrap_or_else(|| log_layer::level_filter(config.settings().advanced.log_level));
    let (filter, reload) = tracing_subscriber::reload::Layer::new(filter);
    let bus_layer = log_layer::BusLogLayer::new(
        log_tx,
        config.settings().advanced.log_level,
        config.settings().advanced.log_debug_to_mqtt_frontend,
    );
    let control =
        log_layer::LogLevelControl::new((!fixed).then_some(reload), &bus_layer, log_modules());
    tracing_subscriber::registry()
        .with(outputs.layers().with_filter(filter))
        .with(bus_layer)
        .init();
    log_layer::spawn_log_forwarder(bus.clone(), log_rx);
    Ok((control, outputs.started()))
}

/// The folder of the data directory with the user's own definitions when `--external-devices`
/// isn't given (zigbee2mqtt's `external_converters`).
pub const EXTERNAL_CONVERTERS: &str = "external_converters";

impl Options {
    /// The directory of the user's own definitions: `--external-devices`, else the data
    /// directory's `external_converters` (where zigbee2mqtt reads its external converters).
    pub fn external_dir(&self) -> PathBuf {
        self.external_devices
            .clone()
            .unwrap_or_else(|| self.data.join(EXTERNAL_CONVERTERS))
    }
}

/// The bundled (or `--devices`) definitions, after the user's own ones when `external` (zigbee2mqtt
/// loads its external converters only with `advanced.enable_external_js`).
fn load_registry(options: &Options, external: bool) -> Result<Registry> {
    let external_dir = options.external_dir();
    let mut dirs = vec![];
    if external {
        dirs.push((
            devices::Location::Dir(&external_dir),
            devices::Source::External,
        ));
    } else {
        tracing::info!("External JS (converters/extensions) is disabled");
    }
    let native = options
        .devices
        .as_deref()
        .map_or(devices::Location::Bundled, devices::Location::Dir);
    dirs.push((native, devices::Source::Native));
    // the index cache of earlier versions (the index is read from the scripts' text now)
    let _ = std::fs::remove_file(options.data.join("device_definitions_index.json"));
    Registry::load_dirs(&dirs).context("loading device definitions")
}

async fn start_adapter(
    config: &mut Config,
    pace: Pace,
    backup_file: &Path,
) -> Result<(Box<dyn Adapter>, mpsc::Receiver<adapter::AdapterEvent>)> {
    let network = config.network()?;
    let serial = config.settings().serial.adapter_config()?;
    let advanced = &config.settings().advanced;
    let options = adapter::AdapterOptions {
        transmit_power: advanced.transmit_power,
        pace,
    };
    let started = adapter::start(&serial, network, options, backup_file).await;
    started.map_err(|e| {
        for line in crate::failure::ADAPTER_START_FAILURE {
            tracing::error!("{line}");
        }
        e.into_anyhow()
    })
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
