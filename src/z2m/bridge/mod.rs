//! Published bridge topics (`bridge/state`, `bridge/info`, `bridge/devices`, ...), device state
//! messages and `bridge/event`s, driven by the controller's events. The snapshot topics are
//! coalesced ([`coalesce`]).

mod coalesce;
mod state;
#[cfg(test)]
mod stop_tests;
#[cfg(test)]
pub(super) mod test_support;

use std::sync::Arc;
use std::time::Duration;

use serde_json::{Map, Value as Json, json};
use tokio::sync::mpsc;

use crate::app::App;
use crate::app::ota::OtaHandle;
use crate::app::{AppEvent, Event, Events};
use crate::bus::{Bus, Inbound};
use crate::config::DeviceSettings;
use crate::core::{Changed, CoreEvent, InterviewStatus};
use crate::database::{BindTarget, DeviceRecord, InterviewState, scene_list};
use crate::devices::PayloadExt;
use crate::protocol::zcl;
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
            data["definition"] = definition.map_or(Json::Null, |def| def.payload(dev.as_deref()));
        }
        self.publish_event(Snapshots::DEVICES, "device_interview", data);
    }

    pub fn publish_state(&self, online: bool) {
        self.bus.publish(
            "bridge/state",
            json!({"state": if online { "online" } else { "offline" }}).to_string(),
            true,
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

    pub fn devices_json(&self) -> Json {
        let records = self.app.zigbee().devices();
        let devices: Vec<(Arc<DeviceRecord>, Arc<DeviceSettings>, String)> = self.app.read(|v| {
            records
                .into_iter()
                .map(|d| {
                    let ieee = d.ieee_addr;
                    (d, v.config.device(ieee), v.config.friendly_name(ieee))
                })
                .collect()
        });
        Json::Array(
            devices
                .iter()
                .map(|(d, settings, friendly_name)| self.device_json(d, settings, friendly_name))
                .collect(),
        )
    }

    fn device_json(
        &self,
        d: &DeviceRecord,
        settings: &DeviceSettings,
        friendly_name: &str,
    ) -> Json {
        let definition = self.app.zigbee().definition_for(d);
        let endpoints: Map<String, Json> = d
            .endpoints
            .iter()
            .map(|(id, ep)| {
                let bindings: Vec<Json> = ep
                    .binds
                    .iter()
                    .map(|b| {
                        let target = match &b.target {
                            BindTarget::Group { id } => json!({"type": "group", "id": id}),
                            BindTarget::Endpoint { ieee, endpoint } => {
                                json!({"type": "endpoint", "ieee_address": ieee, "endpoint": endpoint})
                            }
                        };
                        json!({"cluster": zcl::cluster_name(b.cluster), "target": target})
                    })
                    .collect();
                let reportings: Vec<Json> = ep
                    .configured_reportings
                    .iter()
                    .map(|r| {
                        json!({
                            "cluster": zcl::cluster_name(r.cluster),
                            "attribute": zcl::attribute_name(r.cluster, r.attribute),
                            "minimum_report_interval": r.min,
                            "maximum_report_interval": r.max,
                            "reportable_change": r.change,
                        })
                    })
                    .collect();
                // zigbee2mqtt `device.endpointName`: unnamed (and `default`) endpoints have no
                // `name` key (`undefined` is left out of the JSON)
                let mut endpoint = Map::new();
                if let Some(name) = definition
                    .as_ref()
                    .and_then(|def| def.endpoints.name_of(Some(d), ep.ep_id))
                    .filter(|n| n != "default")
                {
                    endpoint.set("name", name);
                }
                let rest = json!({
                        "scenes": scene_list([ep], 0),
                        "bindings": bindings,
                        "configured_reportings": reportings,
                        "clusters": {
                            "input": ep.in_cluster_list.iter().map(|c| zcl::cluster_name(*c)).collect::<Vec<_>>(),
                            "output": ep.out_cluster_list.iter().map(|c| zcl::cluster_name(*c)).collect::<Vec<_>>(),
                        },
                    });
                if let Json::Object(rest) = rest {
                    endpoint.extend(rest);
                }
                (id.to_string(), Json::Object(endpoint))
            })
            .collect();
        let state = d.interview_state();
        let mut entry = json!({
            "ieee_address": d.ieee_addr,
            "type": d.device_type,
            "network_address": d.nwk_addr,
            "supported": d.is_coordinator() || definition.as_ref().is_some_and(|d| d.is_supported()),
            "friendly_name": if d.is_coordinator() { "Coordinator" } else { friendly_name },
            "disabled": settings.disabled.unwrap_or(false),
            "description": settings.description,
            "power_source": d.power_source,
            "software_build_id": d.sw_build_id,
            "date_code": d.date_code,
            "model_id": d.model_id,
            "interviewing": state == InterviewState::InProgress,
            "interview_completed": state == InterviewState::Successful,
            "interview_state": state,
            "manufacturer": d.manuf_name,
            "endpoints": endpoints,
        });
        if let Some(def) = definition {
            entry["definition"] = def.payload_with(Some(d), &settings.options);
        }
        // zigbee2mqtt omits undefined values
        if let Some(m) = entry.as_object_mut() {
            m.retain(|_, v| !v.is_null());
        }
        entry
    }

    fn publish_devices(&self) {
        self.bus
            .publish("bridge/devices", self.devices_json().to_string(), true);
    }

    /// `bridge/groups`: `[{id, friendly_name, description?, scenes, members: [{ieee_address, endpoint}]}]`.
    pub fn groups_json(&self) -> Json {
        let groups = self.app.groups();
        Json::Array(
            groups
                .into_iter()
                .map(|g| {
                    let mut entry = json!({
                        "id": g.id,
                        "friendly_name": g.settings.friendly_name.unwrap_or_else(|| g.id.to_string()),
                        "description": g.settings.description,
                        "scenes": self.app.zigbee().group_scenes(g.id),
                        "members": g.members.iter().map(|m| json!({"ieee_address": m.device_ieee_addr, "endpoint": m.endpoint_id})).collect::<Vec<_>>(),
                    });
                    if let Some(m) = entry.as_object_mut() {
                        m.retain(|_, v| !v.is_null());
                    }
                    entry
                })
                .collect(),
        )
    }

    fn publish_groups(&self) {
        self.bus
            .publish("bridge/groups", self.groups_json().to_string(), true);
    }

    /// herdsman's cluster table, the custom clusters of the devices (by IEEE address) and the
    /// action names, as zigbee2mqtt publishes them.
    fn publish_definitions(&self) {
        let mut custom = Map::new();
        for d in self.app.zigbee().devices() {
            let Some(def) = self.app.zigbee().definition_for(&d) else {
                continue;
            };
            if def.custom_clusters.is_empty() {
                continue;
            }
            let clusters: Map<String, Json> = def
                .custom_clusters
                .iter()
                .map(|c| {
                    let attributes: Map<String, Json> = c
                        .attributes
                        .iter()
                        .map(|a| {
                            let mut attr = json!({"name": a.name, "ID": a.id, "type": a.data_type});
                            if let Some(m) = a.manufacturer_code {
                                attr["manufacturerCode"] = json!(m);
                            }
                            (a.name.clone(), attr)
                        })
                        .collect();
                    (
                        c.name.clone(),
                        json!({"name": c.name, "ID": c.id, "attributes": attributes,
                               "commands": {}, "commandsResponse": {}}),
                    )
                })
                .collect();
            custom.insert(d.ieee_addr.to_string(), Json::Object(clusters));
        }
        self.bus
            .publish("bridge/definitions", definitions_payload(&custom), true);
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

/// The `bridge/definitions` payload: herdsman's cluster table and action names spliced in as
/// the embedded JSON text (no copy of the large table is parsed / built per publish).
fn definitions_payload(custom: &Map<String, Json>) -> String {
    let h = &*zcl::HERDSMAN;
    let custom = serde_json::to_string(custom).unwrap_or_else(|_| "{}".into());
    let (clusters, actions) = (h.clusters.get(), h.actions.get());
    let mut out = String::with_capacity(clusters.len() + custom.len() + actions.len() + 48);
    out.push_str(r#"{"clusters":"#);
    out.push_str(clusters);
    out.push_str(r#","custom_clusters":"#);
    out.push_str(&custom);
    out.push_str(r#","actions":"#);
    out.push_str(actions);
    out.push('}');
    out
}

#[cfg(test)]
mod definitions_tests {
    use super::*;

    /// The spliced payload is byte for byte what serializing the parsed table gives (the
    /// payload zigbee2mqtt-rs published before, over MQTT and the WebSocket alike).
    #[test]
    fn definitions_payload_matches_serialized_table() {
        let table: Json =
            serde_json::from_str(include_str!("../../protocol/zcl/herdsman_clusters.json"))
                .expect("table");
        let mut custom = Map::new();
        custom.set("0x00158d0001", json!({"manuSpecificX": {"name": "manuSpecificX", "ID": 64704,
                "attributes": {"mode": {"name": "mode", "ID": 9, "type": 32, "manufacturerCode": 4447}},
                "commands": {}, "commandsResponse": {}}}));
        for custom in [Map::new(), custom] {
            let expected = json!({"clusters": table["clusters"], "custom_clusters": custom,
                                  "actions": table["actions"]})
            .to_string();
            assert!(definitions_payload(&custom) == expected, "payload differs");
        }
    }
}
