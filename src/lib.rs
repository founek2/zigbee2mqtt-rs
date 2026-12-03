//! zigbee2mqtt-rs — a Rust proof of concept of zigbee2mqtt for EmberZNet and Z-Stack adapters.
//!
//! Layers, from the wire up (each one only depends on the ones above it):
//!
//! * [`protocol`] — pure ZCL / ZDO / OTA codecs, [`types`] — shared domain types
//! * [`database`] — the zigbee-herdsman `database.db` records
//! * [`adapter`] — the coordinator: the `Adapter` trait, EmberZNet (EZSP) and Z-Stack (ZNP)
//! * [`devices`] — device definitions and converters (Rhai scripts + native converters)
//! * [`herdsman`] — the controller: database, interview, requests, converter dispatch, state;
//!   it emits [`herdsman::ControllerEvent`]s
//! * [`services`] — availability and OTA, reacting to controller events
//! * [`z2m`] — the zigbee2mqtt `bridge/*` API on the [`bus`]
//! * [`transport`] — MQTT and the frontend WebSocket
//! * [`app`] — wiring it all together

pub(crate) mod adapter;
pub mod app;
pub(crate) mod bus;
pub(crate) mod config;
pub(crate) mod database;
pub(crate) mod devices;
pub(crate) mod herdsman;
pub(crate) mod js;
pub(crate) mod protocol;
pub(crate) mod services;
pub(crate) mod sysinfo;
pub(crate) mod transport;
pub(crate) mod types;
pub(crate) mod util;
pub(crate) mod z2m;

/// Validating device definition scripts (the `validate-converters` binary).
pub use devices::validate;

/// The definition payload of devices (the `print-definition` binary).
pub use devices::print as print_definition;
