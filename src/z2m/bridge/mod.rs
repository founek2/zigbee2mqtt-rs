//! Published bridge topics (`bridge/state`, `bridge/info`, `bridge/devices`, ...), device state
//! messages and `bridge/event`s, driven by the controller's events.

use std::sync::Arc;

use serde_json::{Map, Value as Json, json};
use tokio::sync::mpsc;

use crate::bus::{Bus, Inbound};
use crate::config::DeviceSettings;
use crate::database::{BindTarget, DeviceRecord, InterviewState, scene_list};
use crate::devices::PayloadExt;
use crate::herdsman::{Controller, ControllerEvent, InterviewStatus};
use crate::protocol::zcl;
use crate::services::ota::Ota;

/// Emulated zigbee2mqtt version (the frontend uses it to enable features).
pub const Z2M_VERSION: &str = "2.14.3";

/// The zigbee2mqtt `bridge/*` API on top of the controller, transport independent: everything
/// goes through the [`Bus`].
pub struct Bridge {
    pub(super) controller: Arc<Controller>,
    pub(super) bus: Arc<Bus>,
    pub(super) ota: Arc<Ota>,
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
}

fn device_ref(friendly_name: &str, ieee: &str) -> Json {
    json!({"friendly_name": friendly_name, "ieee_address": ieee})
}

/// `advanced.last_seen` formatting of a device's last seen time.
fn format_last_seen(ts: i64, mode: &str) -> Option<Json> {
    let dt = chrono::DateTime::from_timestamp_millis(ts)?;
    match mode {
        "ISO_8601" => Some(json!(
            dt.to_rfc3339_opts(chrono::SecondsFormat::Millis, true)
        )),
        "ISO_8601_local" => Some(json!(
            dt.with_timezone(&chrono::Local)
                .to_rfc3339_opts(chrono::SecondsFormat::Millis, false)
        )),
        "epoch" => Some(json!(ts)),
        _ => None,
    }
}

impl Bridge {
    pub fn new(controller: Arc<Controller>, bus: Arc<Bus>, ota: Arc<Ota>) -> Arc<Self> {
        let schema = std::fs::read_to_string("assets/settings.schema.json")
            .ok()
            .and_then(|s| serde_json::from_str::<Json>(&s).ok())
            .unwrap_or_else(|| json!({}));
        Arc::new(Self {
            controller,
            bus,
            ota,
            schema,
            restart: Arc::default(),
            started: std::time::Instant::now(),
            health: parking_lot::Mutex::default(),
            cpus: crate::sysinfo::cpus(),
            memory_mb: crate::sysinfo::total_memory_mb(),
        })
    }

    /// Notified when a restart is requested (`bridge/request/restart`).
    pub fn restart_requested(&self) -> Arc<tokio::sync::Notify> {
        self.restart.clone()
    }

    /// Publishes everything retained, then follows the controller `events` and handles the
    /// requests arriving on `inbound` (MQTT / WebSocket).
    pub fn start(
        self: &Arc<Self>,
        mut events: mpsc::UnboundedReceiver<ControllerEvent>,
        mut inbound: mpsc::Receiver<Inbound>,
    ) {
        self.publish_all();
        self.spawn_health();
        let this = self.clone();
        tokio::spawn(async move {
            while let Some(event) = events.recv().await {
                this.on_event(event);
            }
        });
        let this = self.clone();
        tokio::spawn(async move {
            while let Some(msg) = inbound.recv().await {
                let this = this.clone();
                tokio::spawn(async move { this.handle_inbound(msg).await });
            }
        });
    }

    fn on_event(&self, event: ControllerEvent) {
        match event {
            ControllerEvent::DevicesChanged => self.publish_devices(),
            ControllerEvent::InfoChanged => self.publish_info(),
            ControllerEvent::StateChanged { ieee, state } => {
                self.publish_device_state(&ieee, state);
            }
            ControllerEvent::DeviceJoined { ieee } => self.bus.event(
                "device_joined",
                device_ref(&self.controller.friendly_name(&ieee), &ieee),
            ),
            ControllerEvent::DeviceAnnounced {
                ieee,
                joined: false,
            } => {
                self.bus.event(
                    "device_announce",
                    device_ref(&self.controller.friendly_name(&ieee), &ieee),
                );
            }
            ControllerEvent::DeviceLeft {
                ieee,
                friendly_name,
            } => {
                self.health.lock().left(&ieee);
                self.bus
                    .event("device_leave", device_ref(&friendly_name, &ieee));
            }
            ControllerEvent::DeviceSeen { ieee } => {
                self.health.lock().message(&ieee);
            }
            // clear the retained state of the old topic
            ControllerEvent::DeviceRemoved { friendly_name, .. } => {
                self.bus.publish(&friendly_name, String::new(), true);
            }
            ControllerEvent::DeviceRenamed { from, .. } => {
                self.bus.publish(&from, String::new(), true);
            }
            ControllerEvent::Interview { ieee, status } => self.publish_interview(&ieee, status),
            ControllerEvent::GroupsChanged => self.publish_groups(),
            // zigbee2mqtt bridge `onScenesChanged`
            ControllerEvent::ScenesChanged(_) => {
                self.publish_devices();
                self.publish_groups();
            }
            ControllerEvent::GroupStateChanged { id, state } => {
                self.publish_group_state(id, state);
            }
            ControllerEvent::GroupRemoved { friendly_name, .. }
            | ControllerEvent::GroupRenamed {
                from: friendly_name,
                ..
            } => self.bus.publish(&friendly_name, String::new(), true),
            // the app stops on it
            ControllerEvent::DeviceAnnounced { .. }
            | ControllerEvent::OtaCommand { .. }
            | ControllerEvent::AdapterDisconnected { .. } => {}
        }
    }

    fn publish_interview(&self, ieee: &str, status: InterviewStatus) {
        let mut data = device_ref(&self.controller.friendly_name(ieee), ieee);
        data["status"] = json!(match status {
            InterviewStatus::Started => "started",
            InterviewStatus::Successful => "successful",
            InterviewStatus::Failed => "failed",
        });
        if status == InterviewStatus::Successful {
            let dev = self.controller.device(ieee);
            let definition = dev.as_ref().and_then(|d| self.controller.definition_for(d));
            data["supported"] = json!(definition.as_ref().is_some_and(|d| d.is_supported()));
            data["definition"] = definition.map_or(Json::Null, |def| def.payload(dev.as_ref()));
        }
        self.bus.event("device_interview", data);
    }

    /// `<friendly_name>`: the device state with `last_seen`, retained if configured.
    fn publish_device_state(&self, ieee: &str, mut message: Map<String, Json>) {
        let (topic, retain, homeassistant) = self.controller.read(|v| {
            let last_seen = &v.config.settings.advanced.last_seen;
            if let Some(ts) = v.db.by_ieee(ieee).and_then(|d| d.last_seen)
                && let Some(value) = format_last_seen(ts, last_seen)
            {
                message.set("last_seen", value);
            }
            (
                v.config.friendly_name(ieee),
                v.config.device(ieee).retain.unwrap_or(false),
                v.config.settings.homeassistant.enabled,
            )
        });
        if homeassistant {
            let supports_ota = self
                .controller
                .device(ieee)
                .and_then(|d| self.controller.definition_for(&d))
                .is_some_and(|def| def.ota.is_some());
            crate::services::homeassistant::adjust_message(&mut message, supports_ota);
        }
        self.bus
            .publish(&topic, Json::Object(message).to_string(), retain);
    }

    /// Device states sent to a newly connected WebSocket client.
    pub fn all_states(&self) -> Vec<(String, Json)> {
        self.controller.read(|v| {
            let last_seen = &v.config.settings.advanced.last_seen;
            v.db.devices()
                .iter()
                .filter(|d| !d.is_coordinator())
                .map(|d| {
                    let mut s = v.states.get(&d.ieee_addr).cloned().unwrap_or_default();
                    if let Some(value) = d.last_seen.and_then(|ts| format_last_seen(ts, last_seen))
                    {
                        s.set("last_seen", value);
                    }
                    (v.config.friendly_name(&d.ieee_addr), Json::Object(s))
                })
                .chain(v.config.settings.groups.iter().filter_map(|(id, g)| {
                    let state = v.states.get(id)?;
                    let name = g.friendly_name.clone().unwrap_or_else(|| id.clone());
                    Some((name, Json::Object(state.clone())))
                }))
                .collect()
        })
    }

    pub fn publish_state(&self, online: bool) {
        self.bus.publish(
            "bridge/state",
            json!({"state": if online { "online" } else { "offline" }}).to_string(),
            true,
        );
    }

    pub fn publish_info(&self) {
        let network = self.controller.network();
        let mut payload = self.controller.read(|v| {
            json!({
                "os": { "version": std::env::consts::OS, "node_version": env!("RUSTC_VERSION"), "cpus": self.cpus, "memory_mb": self.memory_mb },
                "mqtt": { "server": v.config.settings.mqtt.server, "version": 4 },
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
                "log_level": v.config.settings.advanced.log_level,
                "permit_join": v.permit_join_end.is_some(),
                "permit_join_end": v.permit_join_end,
                "restart_required": v.restart_required,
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
        let devices: Vec<(DeviceRecord, DeviceSettings, String)> = self.controller.read(|v| {
            v.db.devices()
                .iter()
                .map(|d| {
                    (
                        d.clone(),
                        v.config.device(&d.ieee_addr),
                        v.config.friendly_name(&d.ieee_addr),
                    )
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
        let definition = self.controller.definition_for(d);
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
                (id.clone(), Json::Object(endpoint))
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

    pub fn publish_devices(&self) {
        self.bus
            .publish("bridge/devices", self.devices_json().to_string(), true);
    }

    /// `bridge/groups`: `[{id, friendly_name, description?, scenes, members: [{ieee_address, endpoint}]}]`.
    pub fn groups_json(&self) -> Json {
        let groups = self.controller.groups();
        Json::Array(
            groups
                .into_iter()
                .map(|g| {
                    let mut entry = json!({
                        "id": g.id,
                        "friendly_name": g.settings.friendly_name.unwrap_or_else(|| g.id.to_string()),
                        "description": g.settings.description,
                        "scenes": self.controller.group_scenes(g.id),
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

    pub fn publish_groups(&self) {
        self.bus
            .publish("bridge/groups", self.groups_json().to_string(), true);
    }

    /// `<group friendly_name>`: the group state, retained if configured.
    fn publish_group_state(&self, id: u16, mut message: Map<String, Json>) {
        let settings = self.controller.group_settings(id);
        if self
            .controller
            .read(|v| v.config.settings.homeassistant.enabled)
        {
            crate::services::homeassistant::adjust_message(&mut message, false);
        }
        let topic = settings
            .friendly_name
            .clone()
            .unwrap_or_else(|| id.to_string());
        self.bus.publish(
            &topic,
            Json::Object(message).to_string(),
            settings.retain.unwrap_or(false),
        );
    }

    /// herdsman's cluster table, the custom clusters of the devices (by IEEE address) and the
    /// action names, as zigbee2mqtt publishes them.
    pub fn publish_definitions(&self) {
        let mut custom = Map::new();
        for d in self.controller.devices() {
            let Some(def) = self.controller.definition_for(&d) else {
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
            custom.insert(d.ieee_addr.clone(), Json::Object(clusters));
        }
        self.bus
            .publish("bridge/definitions", definitions_payload(&custom), true);
    }

    pub fn publish_extensions(&self) {
        self.bus.publish("bridge/extensions", "[]".into(), true);
        self.bus.publish("bridge/converters", "[]".into(), true);
    }

    pub fn publish_all(&self) {
        self.publish_state(true);
        self.publish_info();
        self.publish_devices();
        self.publish_groups();
        self.publish_definitions();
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
            serde_json::from_str(include_str!("../protocol/zcl/herdsman_clusters.json"))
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
