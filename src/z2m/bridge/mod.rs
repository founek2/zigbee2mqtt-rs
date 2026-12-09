//! Published bridge topics (`bridge/state`, `bridge/info`, `bridge/devices`, ...), device state
//! messages and `bridge/event`s, driven by the controller's events. The snapshot topics are
//! coalesced ([`coalesce`]).

mod coalesce;
#[cfg(test)]
mod snapshot_tests;
mod snapshots;
mod state;
#[cfg(test)]
mod stop_tests;
#[cfg(test)]
pub(super) mod test_support;

use std::sync::Arc;
use std::time::Duration;

use serde_json::{Value as Json, json};
use tokio::sync::mpsc;

use crate::app::App;
use crate::app::ota::OtaHandle;
use crate::app::{AppEvent, Event, Events};
use crate::bus::{Bus, Inbound};
use crate::core::{Changed, CoreEvent, InterviewStatus};
use crate::tasks::Tasks;
use crate::types::Ieee;
use coalesce::Snapshots;

/// Emulated zigbee2mqtt version (the frontend uses it to enable features).
pub const Z2M_VERSION: &str = "2.14.3";

/// The zigbee2mqtt `bridge/*` API on top of the controller, transport independent: everything
/// goes through the [`Bus`].
pub struct Bridge {
    pub(super) app: Arc<App>,
    pub(super) bus: Arc<Bus>,
    pub(super) ota: OtaHandle,
    /// `config_schema` of `bridge/info`
    schema: Json,
    /// Signalled by `bridge/request/restart`
    restart: Arc<tokio::sync::Notify>,
    /// Start of the bridge (`bridge/health` uptime)
    pub(super) started: std::time::Instant,
    pub(super) health: parking_lot::Mutex<super::health::HealthStats>,
    /// `bridge/info` `os.cpus` / `os.memory_mb`
    cpus: String,
    memory_mb: u64,
    /// Stale snapshot topics ([`coalesce`])
    pending: parking_lot::Mutex<coalesce::Pending>,
    /// The publisher task's queue ([`coalesce`]), set when it starts
    outgoing: std::sync::OnceLock<mpsc::Sender<coalesce::Outgoing>>,
    /// The publisher and `bridge/health`, stopped by [`Bridge::stop`]
    pub(super) tasks: Tasks,
    /// Taking requests and the requests in flight, stopped by [`Bridge::stop_requests`]
    pub(super) requests: Tasks,
}

fn device_ref(friendly_name: &str, ieee: Ieee) -> Json {
    json!({"friendly_name": friendly_name, "ieee_address": ieee})
}

impl Bridge {
    /// `schema`: zigbee2mqtt's settings schema, published as `config_schema` in `bridge/info`.
    pub fn new(
        app: Arc<App>,
        bus: Arc<Bus>,
        ota: OtaHandle,
        schema: Json,
        tasks: Tasks,
    ) -> Arc<Self> {
        Arc::new(Self {
            app,
            bus,
            ota,
            schema,
            restart: Arc::default(),
            started: std::time::Instant::now(),
            health: parking_lot::Mutex::default(),
            cpus: crate::sysinfo::cpus(),
            memory_mb: crate::sysinfo::total_memory_mb(),
            pending: parking_lot::Mutex::default(),
            outgoing: std::sync::OnceLock::new(),
            requests: tasks.child(),
            tasks,
        })
    }

    /// Notified when a restart is requested (`bridge/request/restart`).
    pub fn restart_requested(&self) -> Arc<tokio::sync::Notify> {
        self.restart.clone()
    }

    /// Publishes everything retained, then follows the controller `events` and handles the
    /// requests arriving on `inbound` (MQTT / WebSocket).
    pub fn start(self: &Arc<Self>, events: Events, mut inbound: mpsc::Receiver<Inbound>) {
        self.publish_all();
        self.publish_cached_states();
        self.spawn_health();
        self.spawn_publisher(events);
        let this = self.clone();
        self.requests.spawn(async move {
            while let Some(msg) = inbound.recv().await {
                let bridge = this.clone();
                // a request in flight is finished at shutdown
                (this.requests).spawn_to_end(async move { bridge.handle_inbound(msg).await });
            }
        });
    }

    /// Stops taking requests (zigbee2mqtt stops its extensions) and waits up to `deadline` for
    /// those in flight.
    pub async fn stop_requests(&self, deadline: Duration) {
        self.requests.stop("requests in flight", deadline).await;
    }

    /// Publishes the stale snapshots, stops the publisher and `bridge/health`, then publishes
    /// `bridge/state` offline (zigbee2mqtt `mqtt.disconnect`).
    pub async fn stop(&self) {
        self.flush().await;
        self.tasks
            .stop("bridge tasks", Duration::from_secs(1))
            .await;
        self.publish_state(false);
    }

    /// The topics follow zigbee2mqtt's bridge extension (`onDevicesChanged`, `onDeviceJoined`,
    /// ...); the snapshots are coalesced.
    fn on_event(&self, event: Event) {
        match event {
            Event::Changed(Changed::Devices) => {
                self.mark(Snapshots::DEVICES | Snapshots::INFO | Snapshots::DEFINITIONS);
            }
            Event::Changed(Changed::Info) => self.mark(Snapshots::INFO),
            Event::App(AppEvent::StateChanged { ieee, state }) => {
                self.publish_device_state(ieee, state);
            }
            Event::Core(CoreEvent::DeviceJoined { ieee }) => self.publish_event(
                Snapshots::DEVICES,
                "device_joined",
                device_ref(&self.app.friendly_name(ieee), ieee),
            ),
            Event::Core(CoreEvent::DeviceAnnounced {
                ieee,
                joined: false,
            }) => self.publish_event(
                Snapshots::DEVICES,
                "device_announce",
                device_ref(&self.app.friendly_name(ieee), ieee),
            ),
            Event::Core(CoreEvent::DeviceLeft {
                ieee,
                friendly_name,
            }) => {
                self.health.lock().left(ieee);
                self.publish_event(
                    Snapshots::GROUPS | Snapshots::DEVICES | Snapshots::DEFINITIONS,
                    "device_leave",
                    device_ref(&friendly_name, ieee),
                );
            }
            Event::Core(CoreEvent::DeviceSeen { ieee }) => {
                self.health.lock().message(ieee);
            }
            // clear the retained state of the old topic
            Event::App(AppEvent::DeviceRemoved { friendly_name, .. }) => {
                self.bus.publish(&friendly_name, String::new(), true);
            }
            // zigbee2mqtt bridge `onEntityRenamed` republishes `bridge/info`
            Event::App(AppEvent::DeviceRenamed { from, .. }) => {
                self.bus.publish(&from, String::new(), true);
                self.mark(Snapshots::INFO);
            }
            Event::Core(CoreEvent::Interview { ieee, status }) => {
                self.publish_interview(ieee, status);
            }
            Event::Changed(Changed::Groups) => self.mark(Snapshots::GROUPS),
            Event::Changed(Changed::Scenes(_)) => self.mark(Snapshots::DEVICES | Snapshots::GROUPS),
            Event::App(AppEvent::GroupStateChanged { id, state }) => {
                self.publish_group_state(id, state);
            }
            Event::App(AppEvent::GroupRemoved { friendly_name, .. }) => {
                self.bus.publish(&friendly_name, String::new(), true);
            }
            Event::App(AppEvent::GroupRenamed { from, .. }) => {
                self.bus.publish(&from, String::new(), true);
                self.mark(Snapshots::INFO);
            }
            Event::App(AppEvent::Availability {
                entity,
                online,
                renamed_from,
            }) => self.publish_availability(entity, online, renamed_from.as_deref()),
            // the app stops on it
            Event::Core(CoreEvent::DeviceAnnounced { .. })
            | Event::Core(CoreEvent::OtaCommand { .. })
            | Event::Core(CoreEvent::AdapterDisconnected { .. }) => {}
        }
    }

    fn publish_interview(&self, ieee: Ieee, status: InterviewStatus) {
        let mut data = device_ref(&self.app.friendly_name(ieee), ieee);
        data["status"] = json!(match status {
            InterviewStatus::Started => "started",
            InterviewStatus::Successful => "successful",
            InterviewStatus::Failed => "failed",
        });
        if status == InterviewStatus::Successful {
            let dev = self.app.zigbee().device(ieee);
            let definition = dev
                .as_ref()
                .and_then(|d| self.app.zigbee().definition_for(d));
            data["supported"] = json!(definition.as_ref().is_some_and(|d| d.is_supported()));
            // zigbee2mqtt `getDefinitionPayload`, as in `bridge/devices`
            let settings = self.app.read(|v| v.config.device(ieee));
            data["definition"] = definition.map_or(Json::Null, |def| {
                def.payload_with(dev.as_deref(), &settings.options)
            });
        }
        self.publish_event(Snapshots::DEVICES, "device_interview", data);
    }

    /// `bridge/state`, which zigbee2mqtt writes with `JSON.stringify`.
    pub fn publish_state(&self, online: bool) {
        self.bus.publish_verbatim(
            "bridge/state",
            json!({"state": if online { "online" } else { "offline" }}).to_string(),
            true,
            0,
        );
    }

    fn publish_info(&self) {
        let network = self.app.zigbee().network();
        let permit_join_end = self.app.zigbee().read(|v| v.permit_join_end);
        let mut payload = self.app.read(|v| {
            json!({
                "os": { "version": std::env::consts::OS, "node_version": env!("RUSTC_VERSION"), "cpus": self.cpus, "memory_mb": self.memory_mb },
                "mqtt": {
                    "server": v.config.settings().mqtt.server,
                    "version": v.config.settings().mqtt.version.unwrap_or(4),
                },
                "version": Z2M_VERSION,
                "commit": format!("zigbee2mqtt-rs {}", env!("CARGO_PKG_VERSION")),
                "zigbee_herdsman_converters": { "version": "rhai" },
                "zigbee_herdsman": { "version": "rust" },
                "coordinator": {
                    "ieee_address": network.ieee,
                    "type": network.coordinator_type,
                    "meta": { "revision": network.firmware },
                },
                "network": {
                    "pan_id": network.pan_id,
                    "extended_pan_id": network.extended_pan_id,
                    "channel": network.channel,
                },
                "log_level": v.config.settings().advanced.log_level,
                "permit_join": permit_join_end.is_some(),
                "permit_join_end": permit_join_end,
                "restart_required": v.config.restart_required(),
                "config": v.config.info_json(),
                "config_schema": self.schema,
            })
        });
        if payload["permit_join_end"].is_null() {
            payload
                .as_object_mut()
                .expect("object")
                .remove("permit_join_end");
        }
        self.bus.publish("bridge/info", payload.to_string(), true);
    }

    fn publish_extensions(&self) {
        self.bus.publish("bridge/extensions", "[]".into(), true);
        self.bus.publish("bridge/converters", "[]".into(), true);
    }

    fn publish_all(&self) {
        self.publish_state(true);
        self.mark(Snapshots::ALL);
        self.publish_stale();
        self.publish_extensions();
    }
}
