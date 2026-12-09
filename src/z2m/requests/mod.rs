//! Requests from MQTT / WebSocket: `bridge/request/*` and the device / group `set` / `get`
//! topics.
//!
//! Requests are handled by area: the bridge itself (`bridge.rs`), devices (`device.rs`),
//! bindings (`bind.rs`), reporting (`reporting.rs`), groups (`group.rs`) and OTA updates
//! (`ota.rs`). Each area lists its requests in a table (`router.rs`) with the type their payload
//! is parsed into (`payload.rs`).

mod action;
mod bind;
mod bridge;
mod device;
mod group;
mod ota;
#[cfg(test)]
pub(crate) use ota::ota_test_request;
mod payload;
mod reporting;
mod router;

use serde_json::{Map, Value as Json, json};

use super::Bridge;
use super::entity::Entity;
use super::error::ApiError;
use crate::app::EntityOptions;
use crate::bus::Inbound;
use crate::devices::Verb;
use bridge::BRIDGE_REQUESTS;
use device::DEVICE_REQUESTS;
use group::GROUP_REQUESTS;

type Result<T, E = ApiError> = std::result::Result<T, E>;

fn response(request: &Json, result: Result<Json>) -> Json {
    let mut r = match result {
        // no data (JavaScript's `undefined`) is left out
        Ok(Json::Null) => json!({"status": "ok"}),
        Ok(data) => json!({"data": data, "status": "ok"}),
        Err(e) => json!({"data": {}, "status": "error", "error": format!("{e:#}")}),
    };
    if let Some(t) = request.get("transaction") {
        r["transaction"] = t.clone();
    }
    r
}

/// Splits `<friendly_name>/set`, `<friendly_name>/set/<attr>` (and `get`); friendly names may contain `/`.
fn parse_device_topic(topic: &str) -> Option<(&str, Verb, Option<&str>)> {
    for verb in [Verb::Set, Verb::Get] {
        let v = verb.as_str();
        if let Some(device) = topic.strip_suffix(&format!("/{v}")) {
            return Some((device, verb, None));
        }
        if let Some((device, attr)) = topic.rsplit_once(&format!("/{v}/"))
            && !attr.contains('/')
        {
            return Some((device, verb, Some(attr)));
        }
    }
    None
}

/// The values of a `set` / `get` message: `/<attr>` with the payload as value, an object, or
/// (for `set`) a plain string as `state`.
fn set_get_values(verb: Verb, attr: Option<&str>, payload: &Json) -> Option<Map<String, Json>> {
    match (attr, payload) {
        (Some(a), v) => Some(Map::from_iter([(a.to_string(), v.clone())])),
        (None, Json::Object(m)) => Some(m.clone()),
        (None, Json::String(s)) if verb == Verb::Set => {
            Some(Map::from_iter([("state".to_string(), json!(s))]))
        }
        (None, _) => None,
    }
}

impl Bridge {
    pub(super) async fn handle_inbound(&self, msg: Inbound) {
        if let Some(name) = msg.topic.strip_prefix("bridge/request/") {
            let result = self.handle_request(name, &msg.payload).await;
            if let Err(e) = &result {
                tracing::error!("Request 'bridge/request/{name}' failed with error: '{e:#}'");
            }
            // after the snapshots the request changed, like zigbee2mqtt
            self.publish_response(
                format!("bridge/response/{name}"),
                response(&msg.payload, result).to_string(),
            )
            .await;
            return;
        }
        if let Some((name, verb, attr)) = parse_device_topic(&msg.topic) {
            self.set_get(name, verb, attr, &msg.payload).await;
        }
    }

    /// `<entity>/set`, `<entity>/get` (and `/<attr>`) for a device, `<device>/<endpoint>` or a
    /// group.
    async fn set_get(&self, name: &str, verb: Verb, attr: Option<&str>, payload: &Json) {
        let entity = match self.resolve_entity(name) {
            Ok(e) => e,
            Err(e) => {
                tracing::error!("{e}");
                return;
            }
        };
        let Some(values) = set_get_values(verb, attr, payload) else {
            tracing::error!("Invalid message '{payload}' for '{name}'");
            return;
        };
        let c = &self.app;
        let keys = || values.keys().cloned().collect();
        let result = match (&entity, verb) {
            (Entity::Device { ieee, endpoint }, Verb::Set) => {
                c.set_on(*ieee, *endpoint, values.clone()).await
            }
            (Entity::Device { ieee, endpoint }, Verb::Get) => {
                c.get_on(*ieee, *endpoint, keys()).await
            }
            (Entity::Group(id), Verb::Set) => c.set_group(*id, values.clone()).await,
            (Entity::Group(id), Verb::Get) => c.get_group(*id, keys()).await,
        };
        let Err(e) = result else { return };
        // zigbee2mqtt's `re.name`
        let entity_name = match entity {
            Entity::Device { ieee, .. } => c.zigbee().device(ieee).map(|d| c.display_name(&d)),
            Entity::Group(id) => Some(c.group_name(id)),
        };
        for e in ApiError::publish(e, verb, entity_name.as_deref().unwrap_or(name)) {
            tracing::error!("{e}");
        }
    }

    async fn handle_request(&self, name: &str, p: &Json) -> Result<Json> {
        let name = name.to_lowercase();
        // zigbee2mqtt's OTA extension matches its topics by a pattern of its own
        if let Some(kind) = name.strip_prefix("device/ota_update/") {
            return self.ota_update_request(kind, p).await;
        }
        let tables = [BRIDGE_REQUESTS, DEVICE_REQUESTS, GROUP_REQUESTS];
        match router::find(&tables, &name) {
            Some(handler) => handler(self, p).await,
            None => Err(unsupported(&name)),
        }
    }

    /// zigbee2mqtt `changeEntityOptions`: logs the change and answers with the options before
    /// and after; `kind` is `device` or `group`, `id` the request's.
    fn entity_options_response(&self, kind: &str, id: &str, change: EntityOptions) -> Json {
        if change.restart {
            tracing::info!("New config for {kind} {id} requires restart to take effect");
        } else {
            tracing::info!("Successfully changed config for {kind} {id}");
        }
        let restart_required = self.app.read(|v| v.config.restart_required());
        json!({"from": change.from, "to": change.to, "restart_required": restart_required, "id": id})
    }
}

/// zigbee2mqtt-rs's answer to a request in none of the tables. zigbee2mqtt answers nothing to
/// a name it doesn't know: see `docs/notes/unsupported-request.md`.
fn unsupported(name: &str) -> ApiError {
    ApiError::UnsupportedRequest(name.into())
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
            response(&json!(10), Err(anyhow::anyhow!("boom").into())),
            json!({"data": {}, "status": "error", "error": "boom"})
        );
    }

    #[test]
    fn request_tables_have_unique_lower_case_names() {
        let mut seen = std::collections::HashSet::new();
        for (name, _) in [BRIDGE_REQUESTS, DEVICE_REQUESTS, GROUP_REQUESTS].concat() {
            assert_eq!(name, name.to_lowercase());
            assert!(seen.insert(name), "{name} routed twice");
        }
    }

    #[tokio::test]
    async fn requests_are_routed_by_name() {
        let (bridge, _bus, dir) =
            crate::z2m::bridge::test_support::test_bridge("routes", "homeassistant: false\n");
        // any payload, names matched in any case
        let r = bridge.handle_request("Health_Check", &json!("")).await;
        assert_eq!(r.unwrap(), json!({"healthy": true}));
        // a bare payload where zigbee2mqtt allows one, and an older name
        let r = bridge.handle_request("device/remove", &json!("nope")).await;
        assert_eq!(r.unwrap_err().to_string(), "Device 'nope' does not exist");
        let r = bridge
            .handle_request("device/configure_reporting", &json!({"id": 1}))
            .await;
        assert_eq!(r.unwrap_err().to_string(), "Invalid payload");
        // not in a table
        let r = bridge.handle_request("device/nope", &json!({})).await;
        assert!(matches!(r, Err(ApiError::UnsupportedRequest(n)) if n == "device/nope"));
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn device_topics() {
        assert_eq!(
            parse_device_topic("plug/set"),
            Some(("plug", Verb::Set, None))
        );
        assert_eq!(
            parse_device_topic("living/plug/set/state"),
            Some(("living/plug", Verb::Set, Some("state")))
        );
        assert_eq!(
            parse_device_topic("door/get"),
            Some(("door", Verb::Get, None))
        );
        assert_eq!(parse_device_topic("door"), None);
        assert_eq!(parse_device_topic("bridge/state"), None);
    }

    #[test]
    fn set_get_payloads() {
        assert_eq!(
            set_get_values(Verb::Set, None, &json!("ON")),
            Some(Map::from_iter([("state".to_string(), json!("ON"))]))
        );
        assert_eq!(set_get_values(Verb::Get, None, &json!("ON")), None);
        assert_eq!(
            set_get_values(Verb::Get, Some("state"), &json!("")),
            Some(Map::from_iter([("state".to_string(), json!(""))]))
        );
    }
}
