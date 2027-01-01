//! Requests from MQTT / WebSocket: `bridge/request/*` and the device / group `set` / `get`
//! topics.
//!
//! Requests are handled by area: the bridge itself (`bridge.rs`), devices (`device.rs`),
//! bindings (`bind.rs`), reporting (`reporting.rs`), groups (`group.rs`), OTA updates
//! (`ota.rs`) and Touchlink (`touchlink.rs`). Each area lists its requests in a table
//! (`router.rs`) with the type their payload is parsed into (`payload.rs`).

mod action;
mod bind;
mod bridge;
mod converter;
mod device;
mod group;
mod names;
mod ota;
#[cfg(test)]
mod ota_sim_tests;
#[cfg(test)]
use ota::ota_test_request;
mod payload;
mod reporting;
mod router;
mod touchlink;

use serde::Serialize;
use serde_json::{Map, Value as Json};

use super::Bridge;
use super::entity::Entity;
use super::error::ApiError;
use crate::bus::Inbound;
use app::EntityOptions;
use bridge::BRIDGE_REQUESTS;
use converter::CONVERTER_REQUESTS;
use device::DEVICE_REQUESTS;
use devices::Verb;
use group::GROUP_REQUESTS;
use touchlink::TOUCHLINK_REQUESTS;

type Result<T, E = ApiError> = std::result::Result<T, E>;

/// `bridge/response/*` (zigbee2mqtt `getResponse`): the data (`{}` on an error), the status, the
/// error and the request's `transaction`.
#[derive(Serialize)]
struct Envelope<'a> {
    #[serde(skip_serializing_if = "Option::is_none")]
    data: Option<Json>,
    status: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    error: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    transaction: Option<&'a Json>,
}

fn response(request: &Json, result: Result<Json>) -> String {
    let transaction = request.get("transaction");
    let envelope = match result {
        // no data (JavaScript's `undefined`) is left out
        Ok(data) => Envelope {
            data: (!data.is_null()).then_some(data),
            status: "ok",
            error: None,
            transaction,
        },
        Err(e) => Envelope {
            data: Some(Json::Object(Map::new())),
            status: "error",
            error: Some(format!("{e:#}")),
            transaction,
        },
    };
    serde_json::to_string(&envelope).expect("a response serializes")
}

/// `{}`
#[derive(Serialize)]
struct Empty {}

/// `{id}`: the device of the request, as the request named it.
#[derive(Serialize)]
struct IdResponse {
    id: String,
}

/// `device/rename`, `group/rename`.
#[derive(Serialize)]
struct Renamed {
    from: String,
    to: String,
    homeassistant_rename: bool,
}

/// `device/options`, `group/options` (zigbee2mqtt `changeEntityOptions`): the options before and
/// after.
#[derive(Serialize)]
struct EntityOptionsResponse {
    from: Json,
    to: Json,
    restart_required: bool,
    id: String,
}

/// Splits `<friendly_name>/set`, `<friendly_name>/set/<attr>` (and `get`); friendly names may contain `/`.
/// The `bridge/` namespace is not a device's, but a name may start with `bridge` (zigbee2mqtt
/// 2.14.4 `topicGetSetRegex`).
fn parse_device_topic(topic: &str) -> Option<(&str, Verb, Option<&str>)> {
    if topic.starts_with("bridge/") {
        return None;
    }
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
        (None, Json::String(s)) if verb == Verb::Set => Some(Map::from_iter([(
            "state".to_string(),
            Json::from(s.as_str()),
        )])),
        (None, _) => None,
    }
}

impl Bridge {
    pub(super) async fn handle_inbound(&self, msg: Inbound) {
        if let Some(name) = msg.topic.strip_prefix("bridge/request/") {
            // zigbee2mqtt answers only the names its extensions take
            if names::response_topic(name, true).is_none() {
                return;
            }
            let result = self.handle_request(name, &msg.payload).await;
            if let Err(e) = &result {
                tracing::error!("Request 'bridge/request/{name}' failed with error: '{e:#}'");
            }
            let Some(topic) = names::response_topic(name, result.is_ok()) else {
                return;
            };
            // after the snapshots the request changed, like zigbee2mqtt
            self.publish_response(topic, response(&msg.payload, result))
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
        if let Some(ota) = names::OtaName::parse(&name) {
            return self.ota_update_request(&ota.request(), p).await;
        }
        let tables = [
            BRIDGE_REQUESTS,
            DEVICE_REQUESTS,
            GROUP_REQUESTS,
            CONVERTER_REQUESTS,
            TOUCHLINK_REQUESTS,
        ];
        match router::find(&tables, &name) {
            Some(handler) => handler(self, p).await,
            None => Err(unsupported(&name)),
        }
    }

    /// zigbee2mqtt `changeEntityOptions`: logs the change and answers with the options before
    /// and after; `kind` is `device` or `group`, `id` the request's.
    fn entity_options_response(
        &self,
        kind: &str,
        id: &str,
        change: EntityOptions,
    ) -> EntityOptionsResponse {
        if change.restart {
            tracing::info!("New config for {kind} {id} requires restart to take effect");
        } else {
            tracing::info!("Successfully changed config for {kind} {id}");
        }
        EntityOptionsResponse {
            from: change.from,
            to: change.to,
            restart_required: self.app.read(|v| v.config.restart_required()),
            id: id.into(),
        }
    }
}

/// zigbee2mqtt-rs's answer to a request zigbee2mqtt knows ([`names::response_topic`]) that is
/// in none of the tables. A name zigbee2mqtt doesn't know isn't answered at all.
fn unsupported(name: &str) -> ApiError {
    ApiError::UnsupportedRequest(name.into())
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn response_envelope_matches_zigbee2mqtt() {
        fn envelope(request: &Json, result: Result<Json>) -> Json {
            serde_json::from_str(&response(request, result)).unwrap()
        }
        let req = json!({"time": 254, "transaction": "abc-1"});
        assert_eq!(
            envelope(&req, Ok(json!({"time": 254}))),
            json!({"data": {"time": 254}, "status": "ok", "transaction": "abc-1"})
        );
        assert_eq!(
            envelope(&json!(10), Err(anyhow::anyhow!("boom").into())),
            json!({"data": {}, "status": "error", "error": "boom"})
        );
        // no data
        assert_eq!(
            envelope(&req, Ok(Json::Null)),
            json!({"status": "ok", "transaction": "abc-1"})
        );
    }

    #[test]
    fn request_tables_have_unique_lower_case_names() {
        let mut seen = std::collections::HashSet::new();
        for (name, _) in [
            BRIDGE_REQUESTS,
            DEVICE_REQUESTS,
            GROUP_REQUESTS,
            CONVERTER_REQUESTS,
            TOUCHLINK_REQUESTS,
        ]
        .concat()
        {
            assert_eq!(name, name.to_lowercase());
            assert!(seen.insert(name), "{name} routed twice");
        }
    }

    #[tokio::test]
    async fn requests_are_routed_by_name() {
        let (bridge, _bus, dir) = crate::bridge::test_support::test_bridge(
            "routes",
            "homeassistant:\n  enabled: false\n",
        );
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

    /// zigbee2mqtt answers only the names of its extensions: `device/nope` gets no response,
    /// `extension/save` (which zigbee2mqtt-rs doesn't support) an error.
    #[tokio::test]
    async fn unknown_names_get_no_response() {
        let (bridge, bus, dir) = crate::bridge::test_support::test_bridge(
            "unknown-names",
            "homeassistant:\n  enabled: false\n",
        );
        let mut published = bus.subscribe();
        for name in [
            "device/nope",
            "Device/Bind",
            "extension/save",
            "Health_Check",
        ] {
            bridge
                .handle_inbound(Inbound {
                    topic: format!("bridge/request/{name}"),
                    payload: json!({"transaction": 1}),
                })
                .await;
        }
        let topics: Vec<String> = std::iter::from_fn(|| published.try_recv().ok())
            .map(|p| p.topic.clone())
            .filter(|t| t.starts_with("bridge/response/"))
            .collect();
        assert_eq!(
            topics,
            [
                "bridge/response/extension/save",
                "bridge/response/Health_Check"
            ]
        );
        let _ = std::fs::remove_dir_all(dir);
    }

    /// zigbee2mqtt 2.14.4 answers these with `Invalid payload` (before, a payload that isn't JSON
    /// threw in `bind` / `groups`, a non-numeric `time` was `time: null` with `ok`, a `null`
    /// `device/configure` threw).
    #[tokio::test]
    async fn invalid_payloads_of_zigbee2mqtt_2_14_4() {
        let (bridge, _bus, dir) = crate::bridge::test_support::test_bridge(
            "invalid-2144",
            "homeassistant:\n  enabled: false\n",
        );
        let not_json = json!("not json");
        for (name, payload) in [
            ("device/bind", &not_json),
            ("device/binds/clear", &not_json),
            ("group/members/add", &not_json),
            ("permit_join", &json!({"time": "abc"})),
            ("permit_join", &json!("abc")),
            ("device/configure", &Json::Null),
            ("device/configure", &json!({"id": {}})),
        ] {
            let r = bridge.handle_request(name, payload).await;
            assert_eq!(
                serde_json::from_str::<Json>(&response(payload, r)).unwrap(),
                json!({"data": {}, "status": "error", "error": "Invalid payload"}),
                "{name} {payload}"
            );
        }
        let r =
            (bridge.handle_request("group/add", &json!({"friendly_name": "g", "id": "abc"}))).await;
        assert_eq!(r.unwrap_err().to_string(), "Group ID must be a number");
        let r = bridge
            .handle_request("networkmap", &json!({"type": "svg"}))
            .await;
        assert!(matches!(r, Err(ApiError::MapType(t)) if t == "svg"));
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
        assert_eq!(parse_device_topic("bridge/lamp/set"), None);
        assert_eq!(
            parse_device_topic("bridge_lamp/set"),
            Some(("bridge_lamp", Verb::Set, None))
        );
        assert_eq!(
            parse_device_topic("bridgeLamp/get/state"),
            Some(("bridgeLamp", Verb::Get, Some("state")))
        );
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
