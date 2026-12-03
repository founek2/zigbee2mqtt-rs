//! zigbee2mqtt compatibility: the `bridge/*` API, device state topics and requests, on top of
//! the controller events. Transport independent — MQTT and WebSocket both go through the bus.

mod backup;
mod bind;
mod bridge;
mod health;
mod networkmap;
mod requests;

pub use bridge::{Bridge, Z2M_VERSION};
