//! Requests from MQTT / WebSocket: `bridge/request/*` and the device `set` / `get` topics.

use anyhow::{Result, anyhow, bail};
use serde_json::{Map, Value as Json, json};

use super::Bridge;
use crate::bus::Inbound;

/// Settings `bridge/request/options` applies without a restart (read where they are used).
const LIVE_SETTINGS: &[&str] = &["advanced.log_level", "advanced.last_seen"];

fn response(request: &Json, result: Result<Json>) -> Json {
    let mut r = match result {
        Ok(data) => json!({"data": data, "status": "ok"}),
        Err(e) => json!({"data": {}, "status": "error", "error": format!("{e:#}")}),
    };
    if let Some(t) = request.get("transaction") {
        r["transaction"] = t.clone();
    }
    r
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

/// The device of a request: the payload itself (a string) or its `id`.
fn id_field(p: &Json) -> Result<String> {
    match p {
        Json::String(s) => Ok(s.trim().to_string()),
        _ => str_field(p, "id")
            .map(String::from)
            .ok_or_else(|| anyhow!("Invalid payload")),
    }
}

impl Bridge {
    pub(super) async fn handle_inbound(&self, msg: Inbound) {
        if let Some(name) = msg.topic.strip_prefix("bridge/request/") {
            let result = self.handle_request(name, &msg.payload).await;
            if let Err(e) = &result {
                tracing::error!("Request 'bridge/request/{name}' failed with error: '{e:#}'");
            }
            self.bus.publish(
                &format!("bridge/response/{name}"),
                response(&msg.payload, result).to_string(),
                false,
            );
            return;
        }
        // <friendly_name>/set, <friendly_name>/set/<attr>, <friendly_name>/get, <friendly_name>/get/<attr>
        let Some((device, verb, attr)) = parse_device_topic(&msg.topic) else {
            return;
        };
        // zigbee2mqtt `resolveEntity`: a device first, then a group
        let group = self
            .controller
            .resolve_device(device)
            .is_err()
            .then(|| self.controller.resolve_group(device).ok())
            .flatten();
        if let Some(id) = group {
            self.group_set_get(id, device, verb, attr, &msg.payload)
                .await;
            return;
        }
        // zigbee2mqtt `resolveEntityAndEndpoint`: the exact name first, then `<name>/<endpoint>`
        let (ieee, endpoint) = match self.controller.resolve_device(device) {
            Ok(ieee) => (ieee, None),
            Err(_) => match device.rsplit_once('/') {
                Some((name, ep)) if !ep.is_empty() => match self.controller.resolve_device(name) {
                    Ok(ieee) => (ieee, Some(ep)),
                    Err(_) => {
                        tracing::error!("Entity '{name}' is unknown");
                        return;
                    }
                },
                _ => {
                    tracing::error!("Entity '{device}' is unknown");
                    return;
                }
            },
        };
        let values: Map<String, Json> = match (attr, &msg.payload) {
            (Some(a), v) => Map::from_iter([(a.to_string(), v.clone())]),
            (None, Json::Object(m)) => m.clone(),
            (None, Json::String(s)) if verb == "set" => {
                Map::from_iter([("state".to_string(), json!(s))])
            }
            (None, other) => {
                tracing::error!("Invalid message '{other}' for '{device}'");
                return;
            }
        };
        let result = if verb == "set" {
            self.controller.set_on(&ieee, endpoint, values).await
        } else {
            self.controller
                .get_on(&ieee, endpoint, values.keys().cloned().collect())
                .await
        };
        if let Err(e) = result {
            tracing::error!("Publish '{verb}' to '{device}' failed: '{e:#}'");
        }
    }

    /// `<group>/set`, `<group>/get` (and `/<attr>`).
    async fn group_set_get(
        &self,
        id: u16,
        name: &str,
        verb: &str,
        attr: Option<&str>,
        payload: &Json,
    ) {
        let values: Map<String, Json> = match (attr, payload) {
            (Some(a), v) => Map::from_iter([(a.to_string(), v.clone())]),
            (None, Json::Object(m)) => m.clone(),
            (None, Json::String(s)) if verb == "set" => {
                Map::from_iter([("state".to_string(), json!(s))])
            }
            (None, other) => {
                tracing::error!("Invalid message '{other}' for '{name}'");
                return;
            }
        };
        let result = if verb == "set" {
            self.controller.set_group(id, values).await
        } else {
            self.controller
                .get_group(id, values.keys().cloned().collect())
                .await
        };
        if let Err(e) = result {
            tracing::error!("Publish '{verb}' to '{name}' failed: '{e:#}'");
        }
    }

    /// The group of a request: the payload itself (a name or ID) or its `key` field.
    fn group_field(&self, p: &Json, key: &str) -> Result<(u16, String)> {
        let id = match p {
            Json::String(s) => s.trim().to_string(),
            Json::Number(n) => n.to_string(),
            _ => match p.get(key) {
                Some(Json::String(s)) => s.clone(),
                Some(Json::Number(n)) => n.to_string(),
                _ => bail!("Invalid payload"),
            },
        };
        Ok((self.controller.resolve_group(&id)?, id))
    }

    /// The device and endpoint of a group member request (`device` may be `<name>/<endpoint>`).
    fn member_field(&self, p: &Json) -> Result<(String, u8, String)> {
        let device = str_field(p, "device").ok_or_else(|| anyhow!("Invalid payload"))?;
        let c = &self.controller;
        let (ieee, mut endpoint_key) = match c.resolve_device(device) {
            Ok(ieee) => (ieee, None),
            Err(e) => match device.rsplit_once('/') {
                Some((name, ep)) => (
                    c.resolve_device(name)
                        .map_err(|_| anyhow!("Device '{device}' does not exist"))?,
                    Some(json!(ep)),
                ),
                None => return Err(e),
            },
        };
        if let Some(ep) = p.get("endpoint").filter(|e| !e.is_null()) {
            endpoint_key = Some(ep.clone());
        }
        let dev = c
            .device(&ieee)
            .ok_or_else(|| anyhow!("Device '{device}' does not exist"))?;
        let name = c.friendly_name(&ieee);
        let endpoint = self.resolve_endpoint(&dev, &name, endpoint_key.as_ref())?;
        Ok((ieee, endpoint, device.to_string()))
    }

    async fn group_request(&self, name: &str, p: &Json) -> Result<Json> {
        let c = &self.controller;
        match name {
            "group/add" => {
                let (friendly_name, id) = match p {
                    Json::String(s) => (s.trim().to_string(), None),
                    _ => (
                        str_field(p, "friendly_name")
                            .ok_or_else(|| anyhow!("Invalid payload"))?
                            .trim()
                            .to_string(),
                        match p.get("id") {
                            None | Some(Json::Null) => None,
                            Some(Json::Number(n)) => Some(
                                n.as_u64()
                                    .and_then(|n| u16::try_from(n).ok())
                                    .ok_or_else(|| anyhow!("Invalid group ID"))?,
                            ),
                            Some(Json::String(s)) => {
                                Some(s.parse().map_err(|_| anyhow!("Invalid group ID"))?)
                            }
                            _ => bail!("Invalid payload"),
                        },
                    ),
                };
                let id = c.add_group(&friendly_name, id)?;
                tracing::info!("Successfully added group '{friendly_name}'");
                Ok(json!({"friendly_name": friendly_name, "id": id}))
            }
            "group/remove" => {
                let (id, key) = self.group_field(p, "id")?;
                let force = p.get("force").and_then(Json::as_bool).unwrap_or(false);
                let name = c.group_name(id);
                c.remove_group(id, force).await?;
                tracing::info!("Successfully removed group '{name}'");
                Ok(json!({"id": key, "force": force}))
            }
            "group/rename" => {
                let (id, _) = self.group_field(p, "from")?;
                let to = str_field(p, "to")
                    .ok_or_else(|| anyhow!("Invalid payload"))?
                    .trim()
                    .to_string();
                let homeassistant_rename = p
                    .get("homeassistant_rename")
                    .and_then(Json::as_bool)
                    .unwrap_or(false);
                let from = c.rename_group(id, &to, homeassistant_rename)?;
                Ok(json!({"from": from, "to": to, "homeassistant_rename": homeassistant_rename}))
            }
            "group/options" => {
                let (id, key) = self.group_field(p, "id")?;
                let options = p
                    .get("options")
                    .and_then(Json::as_object)
                    .ok_or_else(|| anyhow!("Invalid payload"))?;
                let (from, to) = c.set_group_options(id, options)?;
                Ok(json!({"from": from, "to": to, "restart_required": false, "id": key}))
            }
            "group/members/add" | "group/members/remove" => {
                let (id, group) = self.group_field(p, "group")?;
                let (ieee, endpoint, device) = self.member_field(p)?;
                let (device_name, group_name) = (c.friendly_name(&ieee), c.group_name(id));
                if name == "group/members/add" {
                    c.add_group_member(id, &ieee, endpoint).await?;
                    tracing::info!("Successfully added '{device_name}' to '{group_name}'");
                } else {
                    c.remove_group_member(id, &ieee, endpoint).await?;
                    tracing::info!("Successfully removed '{device_name}' from '{group_name}'");
                }
                let mut data = json!({"group": group, "device": device});
                if let Some(ep) = p.get("endpoint").filter(|e| !e.is_null()) {
                    data["endpoint"] = ep.clone();
                }
                Ok(data)
            }
            "group/members/remove_all" => {
                let (ieee, endpoint, device) = self.member_field(p)?;
                c.remove_from_all_groups(&ieee, endpoint).await?;
                tracing::info!(
                    "Successfully removed '{}' from all groups",
                    c.friendly_name(&ieee)
                );
                let mut data = json!({"device": device});
                if let Some(ep) = p.get("endpoint").filter(|e| !e.is_null()) {
                    data["endpoint"] = ep.clone();
                }
                Ok(data)
            }
            other => bail!("Request '{other}' is not supported by zigbee2mqtt-rs yet"),
        }
    }

    async fn handle_request(&self, name: &str, p: &Json) -> Result<Json> {
        let c = &self.controller;
        match name.to_lowercase().as_str() {
            "permit_join" => {
                let time = match p {
                    Json::Object(_) => p.get("time").and_then(|t| {
                        t.as_u64()
                            .or_else(|| t.as_str().and_then(|s| s.parse().ok()))
                    }),
                    Json::Number(n) => n.as_u64(),
                    Json::String(s) => s.parse().ok(),
                    _ => None,
                }
                .ok_or_else(|| anyhow!("Invalid payload"))?;
                c.permit_join(time).await?;
                Ok(json!({"time": time}))
            }
            "health_check" => Ok(json!({"healthy": true})),
            "options" => {
                let options = p
                    .get("options")
                    .and_then(Json::as_object)
                    .ok_or_else(|| anyhow!("Invalid payload"))?;
                let changed = c.apply_options(options, LIVE_SETTINGS)?;
                if changed.iter().any(|c| c == "advanced.log_level") {
                    let level = c.read(|v| v.config.settings.advanced.log_level.clone());
                    crate::transport::log_layer::set_log_level(&level);
                }
                tracing::info!("Successfully changed options");
                let restart_required = c.read(|v| v.restart_required);
                Ok(json!({"restart_required": restart_required}))
            }
            "restart" => {
                // after 500 ms, so the response can be sent
                let restart = self.restart_requested();
                tokio::spawn(async move {
                    tokio::time::sleep(std::time::Duration::from_millis(500)).await;
                    restart.notify_one();
                });
                tracing::info!("Restarting Zigbee2MQTT");
                Ok(json!({}))
            }
            "backup" => {
                c.backup().await;
                let dir = c.data_dir().to_path_buf();
                let zip =
                    tokio::task::spawn_blocking(move || super::backup::data_zip(&dir)).await??;
                Ok(json!({"zip": super::backup::base64(&zip)}))
            }
            "networkmap" => {
                let (map_type, routes) = match p {
                    Json::String(s) => (s.as_str(), false),
                    _ => (
                        str_field(p, "type").ok_or_else(|| anyhow!("Invalid payload"))?,
                        p.get("routes").and_then(Json::as_bool).unwrap_or(false),
                    ),
                };
                self.networkmap(map_type, routes).await
            }
            "coordinator_check" => {
                let missing: Vec<Json> = c
                    .coordinator_check()
                    .await?
                    .into_iter()
                    .map(|(ieee, name)| json!({"ieee_address": ieee, "friendly_name": name}))
                    .collect();
                Ok(json!({"missing_routers": missing}))
            }
            "device/rename" => {
                let to = str_field(p, "to")
                    .ok_or_else(|| anyhow!("Invalid payload"))?
                    .trim()
                    .to_string();
                let from = if p.get("last").and_then(Json::as_bool) == Some(true) {
                    c.last_joined()
                        .ok_or_else(|| anyhow!("No device has joined since start"))?
                } else {
                    str_field(p, "from")
                        .ok_or_else(|| anyhow!("Invalid payload"))?
                        .to_string()
                };
                let ieee = c.resolve_device(&from)?;
                let homeassistant_rename = p
                    .get("homeassistant_rename")
                    .and_then(Json::as_bool)
                    .unwrap_or(false);
                let old = c.rename_device(&ieee, &to, homeassistant_rename)?;
                Ok(json!({"from": old, "to": to, "homeassistant_rename": homeassistant_rename}))
            }
            "device/remove" => {
                let id = id_field(p)?;
                let force = p.get("force").and_then(Json::as_bool).unwrap_or(false);
                let block = p.get("block").and_then(Json::as_bool).unwrap_or(false);
                let ieee = c.resolve_device(&id)?;
                let name = c.friendly_name(&ieee);
                c.remove_device(&ieee, force).await?;
                tracing::info!("Successfully removed device '{name}'");
                Ok(json!({"id": id, "block": block, "force": force}))
            }
            n if n.starts_with("device/ota_update/") => {
                let id = id_field(p)?;
                let ieee = c.resolve_device(&id)?;
                self.ota.handle_request(n, &ieee, &id, p).await
            }
            "device/options" => {
                let id = str_field(p, "id").ok_or_else(|| anyhow!("Invalid payload"))?;
                let options = p
                    .get("options")
                    .and_then(Json::as_object)
                    .ok_or_else(|| anyhow!("Invalid payload"))?;
                let ieee = c.resolve_device(id)?;
                let (from, to) = c.set_device_options(&ieee, options)?;
                Ok(json!({"from": from, "to": to, "restart_required": false, "id": id}))
            }
            "device/generate_external_definition" => {
                // zigbee2mqtt: an object with `id`; the source is a zigbee2mqtt-rs device script
                let id = str_field(p, "id").ok_or_else(|| anyhow!("Invalid payload"))?;
                let ieee = c.resolve_device(id)?;
                let dev = c
                    .device(&ieee)
                    .ok_or_else(|| anyhow!("Device '{id}' does not exist"))?;
                let source = crate::devices::generate::generate_source(&dev);
                Ok(json!({"id": id, "source": source}))
            }
            "device/interview" => {
                let id = str_field(p, "id").ok_or_else(|| anyhow!("Invalid payload"))?;
                let ieee = c.resolve_device(id)?;
                c.interview(&ieee).await;
                if c.device(&ieee).is_none_or(|d| !d.is_interviewed()) {
                    bail!("interview of '{id}' failed");
                }
                Ok(json!({"id": id}))
            }
            n if n.starts_with("group/") => self.group_request(n, p).await,
            "device/bind" => self.bind_request(p, false).await,
            "device/unbind" => self.bind_request(p, true).await,
            "device/binds/clear" => self.clear_binds_request(p).await,
            "device/reporting/configure" => self.configure_reporting_request(p).await,
            "device/reporting/read" => self.read_reporting_request(p).await,
            "device/configure" => {
                let id = id_field(p)?;
                let ieee = c.resolve_device(&id)?;
                let dev = c
                    .device(&ieee)
                    .ok_or_else(|| anyhow!("Device '{id}' does not exist"))?;
                let def = c
                    .definition_for(&dev)
                    .ok_or_else(|| anyhow!("Device '{id}' is not supported"))?;
                c.configure(&ieee, &def).await;
                Ok(json!({"id": id}))
            }
            other => bail!("Request '{other}' is not supported by zigbee2mqtt-rs yet"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn response_envelope_matches_zigbee2mqtt() {
        let req = json!({"time": 254, "transaction": "abc-1"});
        assert_eq!(
            response(&req, Ok(json!({"time": 254}))),
            json!({"data": {"time": 254}, "status": "ok", "transaction": "abc-1"})
        );
        assert_eq!(
            response(&json!(10), Err(anyhow!("boom"))),
            json!({"data": {}, "status": "error", "error": "boom"})
        );
    }

    #[test]
    fn device_topics() {
        assert_eq!(parse_device_topic("plug/set"), Some(("plug", "set", None)));
        assert_eq!(
            parse_device_topic("living/plug/set/state"),
            Some(("living/plug", "set", Some("state")))
        );
        assert_eq!(parse_device_topic("door/get"), Some(("door", "get", None)));
        assert_eq!(parse_device_topic("door"), None);
        assert_eq!(parse_device_topic("bridge/state"), None);
    }
}
