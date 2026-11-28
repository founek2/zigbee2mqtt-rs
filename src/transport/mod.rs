//! Transports: the frontend WebSocket API (+ static frontend files) and MQTT.
//! Both carry exactly the zigbee2mqtt topics; the WebSocket strips `base_topic`.

pub mod log_layer;
pub mod mqtt;
pub mod websocket;

use serde_json::Value as Json;

/// A payload as JSON, or as a JSON string when it is not JSON.
pub(crate) fn parse_payload(payload: &str) -> Json {
    serde_json::from_str(payload).unwrap_or_else(|_| Json::String(payload.to_string()))
}
