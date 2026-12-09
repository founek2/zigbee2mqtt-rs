//! Requests from MQTT / WebSocket: `bridge/request/*` and the device / group `set` / `get`
//! topics.
//!
//! Requests are handled by area: the bridge itself (`bridge.rs`), devices (`device.rs`),
//! bindings (`bind.rs`), reporting (`reporting.rs`) and groups (`group.rs`). Payloads are parsed
//! into typed structs (`payload.rs`).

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

use serde_json::{Map, Value as Json, json};

use super::Bridge;
use super::entity::Entity;
use super::error::ApiError;
use crate::app::EntityOptions;
use crate::bus::Inbound;
use crate::devices::Verb;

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
        match name.as_str() {
            n if n.starts_with("group/") => self.group_request(n, p).await,
            n if n.starts_with("device/") => self.device_request(n, p).await,
            n => self.bridge_request(n, p).await,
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

/// zigbee2mqtt's answer to a request it doesn't know.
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
