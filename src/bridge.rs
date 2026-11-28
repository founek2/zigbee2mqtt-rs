//! zigbee2mqtt `bridge/*` API: published bridge topics, requests/responses and device
//! `set`/`get` topics. Transport independent — MQTT and WebSocket both go through [`Bus`].

use std::sync::{Arc, Mutex};

use indexmap::IndexMap;
use serde_json::{Map, Value as Json, json};
use tokio::sync::{broadcast, mpsc};

use crate::controller::Controller;
use crate::zcl;

/// Emulated zigbee2mqtt version (the frontend uses it to enable features).
pub const Z2M_VERSION: &str = "2.14.3";

/// A message published by the bridge (topic without `base_topic`).
#[derive(Debug, Clone)]
pub struct Published {
    pub topic: String,
    pub payload: String,
    pub retain: bool,
    /// MQTT QoS (0 or 1)
    pub qos: u8,
}

/// A message received from MQTT or the WebSocket (topic without `base_topic`).
#[derive(Debug, Clone)]
pub struct Inbound {
    pub topic: String,
    pub payload: Json,
}

pub struct Bus {
    /// topic -> (payload, QoS)
    retained: Mutex<IndexMap<String, (String, u8)>>,
    tx: broadcast::Sender<Published>,
}

impl Bus {
    pub fn new() -> Arc<Self> {
        let (tx, _) = broadcast::channel(1024);
        Arc::new(Self { retained: Mutex::new(IndexMap::new()), tx })
    }

    pub fn subscribe(&self) -> broadcast::Receiver<Published> {
        self.tx.subscribe()
    }

    pub fn publish(&self, topic: &str, payload: String, retain: bool) {
        self.publish_qos(topic, payload, retain, 0);
    }

    /// Like [`Self::publish`] with an MQTT QoS (zigbee2mqtt uses QoS 1 for availability).
    pub fn publish_qos(&self, topic: &str, payload: String, retain: bool, qos: u8) {
        {
            let mut r = self.retained.lock().expect("poisoned");
            if retain && !payload.is_empty() {
                r.insert(topic.to_string(), (payload.clone(), qos));
            } else if retain {
                r.shift_remove(topic);
            }
        }
        let _ = self.tx.send(Published { topic: topic.to_string(), payload, retain, qos });
    }

    pub fn retained(&self) -> Vec<(String, String)> {
        self.retained.lock().expect("poisoned").iter().map(|(k, (v, _))| (k.clone(), v.clone())).collect()
    }

    /// Retained messages with their QoS (republished to MQTT after a reconnect).
    pub fn retained_with_qos(&self) -> Vec<(String, String, u8)> {
        self.retained.lock().expect("poisoned").iter().map(|(k, (v, q))| (k.clone(), v.clone(), *q)).collect()
    }

    pub fn event(&self, kind: &str, data: Json) {
        self.publish("bridge/event", json!({"type": kind, "data": data}).to_string(), false);
    }

    pub fn log(&self, level: &str, message: &str) {
        self.publish("bridge/logging", json!({"level": level, "message": message, "namespace": "z2m"}).to_string(), false);
    }
}

// --- published bridge topics ------------------------------------------------------------------

pub fn publish_state(c: &Controller, online: bool) {
    c.bus.publish("bridge/state", json!({"state": if online { "online" } else { "offline" }}).to_string(), true);
}

pub fn publish_info(c: &Controller) {
    let inner = c.lock();
    let schema = std::fs::read_to_string("assets/settings.schema.json")
        .ok()
        .and_then(|s| serde_json::from_str::<Json>(&s).ok())
        .unwrap_or_else(|| json!({}));
    let payload = json!({
        "os": { "version": std::env::consts::OS, "node_version": "n/a (zigbee2mqtt-rs)", "cpus": "", "memory_mb": 0 },
        "mqtt": { "server": inner.config.settings.mqtt.server, "version": 4 },
        "version": Z2M_VERSION,
        "commit": format!("zigbee2mqtt-rs {}", env!("CARGO_PKG_VERSION")),
        "zigbee_herdsman_converters": { "version": "rhai" },
        "zigbee_herdsman": { "version": "rust" },
        "coordinator": {
            "ieee_address": c.network.ieee,
            "type": "EmberZNet",
            "meta": { "revision": c.network.firmware },
        },
        "network": {
            "pan_id": c.network.pan_id,
            "extended_pan_id": c.network.extended_pan_id,
            "channel": c.network.channel,
        },
        "log_level": inner.config.settings.advanced.log_level,
        "permit_join": inner.permit_join_end.is_some(),
        "permit_join_end": inner.permit_join_end,
        "restart_required": false,
        "config": inner.config.info_json(),
        "config_schema": schema,
    });
    drop(inner);
    let mut payload = payload;
    if payload["permit_join_end"].is_null() {
        payload.as_object_mut().expect("object").remove("permit_join_end");
    }
    c.bus.publish("bridge/info", payload.to_string(), true);
}

pub fn devices_json(c: &Controller) -> Json {
    let inner = c.lock();
    let devices: Vec<Json> = inner
        .db
        .devices
        .iter()
        .map(|d| {
            let settings = inner.config.device(&d.ieee_addr);
            let definition = c.definition_for(d);
            let endpoints: Map<String, Json> = d
                .endpoints
                .iter()
                .map(|(id, ep)| {
                    let bindings: Vec<Json> = ep
                        .binds
                        .iter()
                        .map(|b| {
                            let cluster = b["cluster"].as_u64().map_or_else(|| b["cluster"].to_string(), |c| zcl::cluster_name(c as u16));
                            json!({"cluster": cluster, "target": {"type": "endpoint", "ieee_address": b["deviceIeeeAddress"], "endpoint": b["endpointID"]}})
                        })
                        .collect();
                    let reportings: Vec<Json> = ep
                        .configured_reportings
                        .iter()
                        .map(|r| {
                            let cluster = r["cluster"].as_u64().unwrap_or_default() as u16;
                            let attr = r["attrId"].as_u64().unwrap_or_default() as u16;
                            json!({
                                "cluster": zcl::cluster_name(cluster),
                                "attribute": zcl::attribute_name(cluster, attr),
                                "minimum_report_interval": r["minRepIntval"],
                                "maximum_report_interval": r["maxRepIntval"],
                                "reportable_change": r["repChange"],
                            })
                        })
                        .collect();
                    (
                        id.clone(),
                        json!({
                            "name": Json::Null,
                            "scenes": [],
                            "bindings": bindings,
                            "configured_reportings": reportings,
                            "clusters": {
                                "input": ep.in_cluster_list.iter().map(|c| zcl::cluster_name(*c)).collect::<Vec<_>>(),
                                "output": ep.out_cluster_list.iter().map(|c| zcl::cluster_name(*c)).collect::<Vec<_>>(),
                            },
                        }),
                    )
                })
                .collect();
            let state = d.interview_state();
            let mut entry = json!({
                "ieee_address": d.ieee_addr,
                "type": d.device_type,
                "network_address": d.nwk_addr,
                "supported": d.is_coordinator() || definition.is_some(),
                "friendly_name": if d.is_coordinator() { "Coordinator".to_string() } else { inner.config.friendly_name(&d.ieee_addr) },
                "disabled": settings.disabled.unwrap_or(false),
                "description": settings.description,
                "power_source": d.power_source,
                "software_build_id": d.sw_build_id,
                "date_code": d.date_code,
                "model_id": d.model_id,
                "interviewing": state == crate::database::interview::IN_PROGRESS,
                "interview_completed": state == crate::database::interview::SUCCESSFUL,
                "interview_state": state,
                "manufacturer": d.manuf_name,
                "endpoints": endpoints,
            });
            if let Some(def) = definition {
                entry["definition"] = def.payload(Some(d));
            }
            // zigbee2mqtt omits undefined values
            if let Some(m) = entry.as_object_mut() {
                m.retain(|_, v| !v.is_null());
            }
            entry
        })
        .collect();
    Json::Array(devices)
}

pub fn publish_devices(c: &Controller) {
    let payload = devices_json(c).to_string();
    c.bus.publish("bridge/devices", payload, true);
}

pub fn publish_groups(c: &Controller) {
    let groups: Vec<Json> = c
        .lock()
        .db
        .groups()
        .map(|g| json!({"id": g["groupID"], "friendly_name": g["groupID"].to_string(), "scenes": [], "members": []}))
        .collect();
    c.bus.publish("bridge/groups", Json::Array(groups).to_string(), true);
}

pub fn publish_definitions(c: &Controller) {
    // zigbee2mqtt publishes herdsman's full cluster table here; the PoC publishes its subset.
    let clusters: Map<String, Json> = zcl::CLUSTERS
        .iter()
        .map(|cl| {
            let attributes: Map<String, Json> = cl
                .attributes
                .iter()
                .map(|a| (a.name.to_string(), json!({"ID": a.id, "type": a.data_type, "name": a.name})))
                .collect();
            (cl.name.to_string(), json!({"ID": cl.id, "name": cl.name, "attributes": attributes, "commands": {}, "commandsResponse": {}}))
        })
        .collect();
    c.bus.publish("bridge/definitions", json!({"clusters": clusters, "custom_clusters": {}, "actions": []}).to_string(), true);
}

pub fn publish_extensions(c: &Controller) {
    c.bus.publish("bridge/extensions", "[]".into(), true);
    c.bus.publish("bridge/converters", "[]".into(), true);
}

pub fn publish_all(c: &Controller) {
    publish_state(c, true);
    publish_info(c);
    publish_devices(c);
    publish_groups(c);
    publish_definitions(c);
    publish_extensions(c);
}

// --- inbound ----------------------------------------------------------------------------------

/// Consumes requests from MQTT / WebSocket.
pub fn spawn_inbound(c: Arc<Controller>, mut rx: mpsc::Receiver<Inbound>) {
    tokio::spawn(async move {
        while let Some(msg) = rx.recv().await {
            let c = c.clone();
            tokio::spawn(async move { handle_inbound(c, msg).await });
        }
    });
}

fn response(request: &Json, result: anyhow::Result<Json>) -> Json {
    let mut r = match result {
        Ok(data) => json!({"data": data, "status": "ok"}),
        Err(e) => json!({"data": {}, "status": "error", "error": format!("{e:#}")}),
    };
    if let Some(t) = request.get("transaction") {
        r["transaction"] = t.clone();
    }
    r
}

async fn handle_inbound(c: Arc<Controller>, msg: Inbound) {
    if let Some(name) = msg.topic.strip_prefix("bridge/request/") {
        let result = handle_request(&c, name, &msg.payload).await;
        if let Err(e) = &result {
            tracing::error!("Request 'bridge/request/{name}' failed with error: '{e:#}'");
        }
        c.bus.publish(&format!("bridge/response/{name}"), response(&msg.payload, result).to_string(), false);
        return;
    }
    // <friendly_name>/set, <friendly_name>/set/<attr>, <friendly_name>/get, <friendly_name>/get/<attr>
    let Some((device, verb, attr)) = parse_device_topic(&msg.topic) else { return };
    let Ok(ieee) = resolve_device(&c, device) else {
        tracing::error!("Entity '{device}' is unknown");
        return;
    };
    let values: Map<String, Json> = match (attr, &msg.payload) {
        (Some(a), v) => Map::from_iter([(a.to_string(), v.clone())]),
        (None, Json::Object(m)) => m.clone(),
        (None, Json::String(s)) if verb == "set" => Map::from_iter([("state".to_string(), json!(s))]),
        (None, other) => {
            tracing::error!("Invalid message '{other}' for '{device}'");
            return;
        }
    };
    let result = if verb == "set" { c.set(&ieee, values).await } else { c.get(&ieee, values.keys().cloned().collect()).await };
    if let Err(e) = result {
        tracing::error!("Publish '{verb}' to '{device}' failed: '{e:#}'");
    }
}

/// Splits `<friendly_name>/set`, `<friendly_name>/set/<attr>` (and `get`); friendly names may contain `/`.
fn parse_device_topic(topic: &str) -> Option<(&str, &'static str, Option<&str>)> {
    for verb in ["set", "get"] {
        if let Some(device) = topic.strip_suffix(&format!("/{verb}")) {
            return Some((device, verb, None));
        }
        if let Some((device, attr)) = topic.rsplit_once(&format!("/{verb}/"))
            && !attr.contains('/')
        {
            return Some((device, verb, Some(attr)));
        }
    }
    None
}

fn str_field<'a>(p: &'a Json, key: &str) -> Option<&'a str> {
    p.get(key).and_then(Json::as_str)
}

pub(crate) fn resolve_device(c: &Controller, id: &str) -> anyhow::Result<String> {
    let inner = c.lock();
    inner
        .config
        .resolve(id)
        .or_else(|| inner.db.by_ieee(id).map(|d| d.ieee_addr.clone()))
        .filter(|ieee| inner.db.by_ieee(ieee).is_some())
        .ok_or_else(|| anyhow::anyhow!("Device '{id}' does not exist"))
}

async fn handle_request(c: &Arc<Controller>, name: &str, p: &Json) -> anyhow::Result<Json> {
    match name.to_lowercase().as_str() {
        "permit_join" => {
            let time = match p {
                Json::Object(_) => p.get("time").and_then(|t| t.as_u64().or_else(|| t.as_str().and_then(|s| s.parse().ok()))),
                Json::Number(n) => n.as_u64(),
                Json::String(s) => s.parse().ok(),
                _ => None,
            }
            .ok_or_else(|| anyhow::anyhow!("Invalid payload"))?;
            c.permit_join(time).await?;
            Ok(json!({"time": time}))
        }
        "health_check" => Ok(json!({"healthy": true})),
        "device/rename" => {
            let to = str_field(p, "to").ok_or_else(|| anyhow::anyhow!("Invalid payload"))?.trim().to_string();
            let from = if p.get("last").and_then(Json::as_bool) == Some(true) {
                c.last_joined().ok_or_else(|| anyhow::anyhow!("No device has joined since start"))?
            } else {
                str_field(p, "from").ok_or_else(|| anyhow::anyhow!("Invalid payload"))?.to_string()
            };
            let ieee = resolve_device(c, &from)?;
            let old = c.lock().config.friendly_name(&ieee);
            c.lock().config.rename_device(&ieee, &to)?;
            c.bus.publish(&old, String::new(), true); // clear retained state of the old name
            crate::availability::on_renamed(c, &old, &ieee);
            publish_devices(c);
            c.publish_state(&ieee, Map::new());
            Ok(json!({"from": old, "to": to, "homeassistant_rename": p.get("homeassistant_rename").and_then(Json::as_bool).unwrap_or(false)}))
        }
        "device/remove" => {
            let id = match p {
                Json::String(s) => s.trim().to_string(),
                _ => str_field(p, "id").ok_or_else(|| anyhow::anyhow!("Invalid payload"))?.to_string(),
            };
            let force = p.get("force").and_then(Json::as_bool).unwrap_or(false);
            let block = p.get("block").and_then(Json::as_bool).unwrap_or(false);
            let ieee = resolve_device(c, &id)?;
            let name = c.lock().config.friendly_name(&ieee);
            c.remove_device(&ieee, force).await?;
            c.bus.publish(&name, String::new(), true);
            publish_devices(c);
            tracing::info!("Successfully removed device '{name}'");
            Ok(json!({"id": id, "block": block, "force": force}))
        }
        n if n.starts_with("device/ota_update/") => crate::ota::handle_request(c, n, p).await,
        "device/options" => {
            let id = str_field(p, "id").ok_or_else(|| anyhow::anyhow!("Invalid payload"))?;
            let options = p.get("options").and_then(Json::as_object).ok_or_else(|| anyhow::anyhow!("Invalid payload"))?;
            let ieee = resolve_device(c, id)?;
            let from = Json::Object(c.lock().config.device(&ieee).options);
            c.lock().config.set_device_options(&ieee, options)?;
            let to = Json::Object(c.lock().config.device(&ieee).options);
            publish_info(c);
            publish_devices(c);
            Ok(json!({"from": from, "to": to, "restart_required": false, "id": id}))
        }
        "device/interview" => {
            let id = str_field(p, "id").ok_or_else(|| anyhow::anyhow!("Invalid payload"))?;
            let ieee = resolve_device(c, id)?;
            c.interview(&ieee).await;
            let ok = c.lock().db.by_ieee(&ieee).is_some_and(|d| d.interview_state() == crate::database::interview::SUCCESSFUL);
            if !ok {
                anyhow::bail!("interview of '{id}' failed");
            }
            Ok(json!({"id": id}))
        }
        "device/configure" => {
            let id = match p {
                Json::String(s) => s.clone(),
                _ => str_field(p, "id").ok_or_else(|| anyhow::anyhow!("Invalid payload"))?.to_string(),
            };
            let ieee = resolve_device(c, &id)?;
            let dev = c.lock().db.by_ieee(&ieee).cloned().expect("resolved");
            let def = c.definition_for(&dev).ok_or_else(|| anyhow::anyhow!("Device '{id}' is not supported"))?;
            c.configure(&ieee, &def).await;
            Ok(json!({"id": id}))
        }
        other => anyhow::bail!("Request '{other}' is not supported by zigbee2mqtt-rs yet"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn response_envelope_matches_zigbee2mqtt() {
        let req = json!({"time": 254, "transaction": "abc-1"});
        assert_eq!(response(&req, Ok(json!({"time": 254}))), json!({"data": {"time": 254}, "status": "ok", "transaction": "abc-1"}));
        assert_eq!(
            response(&json!(10), Err(anyhow::anyhow!("boom"))),
            json!({"data": {}, "status": "error", "error": "boom"})
        );
    }

    #[test]
    fn device_topics() {
        assert_eq!(parse_device_topic("plug/set"), Some(("plug", "set", None)));
        assert_eq!(parse_device_topic("living/plug/set/state"), Some(("living/plug", "set", Some("state"))));
        assert_eq!(parse_device_topic("door/get"), Some(("door", "get", None)));
        assert_eq!(parse_device_topic("door"), None);
        assert_eq!(parse_device_topic("bridge/state"), None);
    }

    #[test]
    fn qos_is_kept_for_live_and_retained_messages() {
        let bus = Bus::new();
        let mut rx = bus.subscribe();
        bus.publish_qos("door/availability", r#"{"state":"online"}"#.into(), true, 1);
        bus.publish("door", "{}".into(), true);
        assert_eq!(rx.try_recv().unwrap().qos, 1);
        assert_eq!(rx.try_recv().unwrap().qos, 0);
        assert_eq!(
            bus.retained_with_qos(),
            vec![("door/availability".to_string(), r#"{"state":"online"}"#.to_string(), 1), ("door".to_string(), "{}".to_string(), 0)]
        );
    }

    #[test]
    fn retained_messages_are_cached_and_cleared() {
        let bus = Bus::new();
        bus.publish("bridge/state", "{}".into(), true);
        bus.publish("dev", "{\"a\":1}".into(), true);
        bus.publish("dev", String::new(), true);
        bus.publish("transient", "x".into(), false);
        assert_eq!(bus.retained(), vec![("bridge/state".to_string(), "{}".to_string())]);
    }
}
