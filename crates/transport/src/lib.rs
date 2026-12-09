//! Transports: the frontend WebSocket API (+ static frontend files) and MQTT.
//! Both carry exactly the zigbee2mqtt topics; the WebSocket strips `base_topic`.

pub mod mqtt;
pub mod websocket;
