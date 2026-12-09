//! zigbee2mqtt compatibility: the `bridge/*` API, device state topics and requests, on top of
//! the application's events, and Home Assistant discovery ([`homeassistant`]). Transport
//! independent: MQTT and WebSocket both go through the [`bus`].

mod backup;
mod bridge;
pub mod bus;
mod entity;
mod error;
mod health;
pub mod homeassistant;
pub mod log_layer;
mod networkmap;
mod requests;
mod sysinfo;

pub use bridge::{Bridge, Z2M_VERSION};
