//! zigbee2mqtt compatibility: the `bridge/*` API, device state topics and requests, on top of
//! the controller events. Transport independent — MQTT and WebSocket both go through the bus.

mod backup;
mod bridge;
mod entity;
mod error;
mod health;
pub(crate) mod homeassistant;
mod networkmap;
mod requests;

pub use bridge::{Bridge, Z2M_VERSION};
#[cfg(test)]
pub(crate) use requests::ota_test_request;
