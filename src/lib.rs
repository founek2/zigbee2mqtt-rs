//! zigbee2mqtt-rs — a Rust proof of concept of zigbee2mqtt for EmberZNet and Z-Stack adapters.
//!
//! Layers, from the wire up (each one only depends on the ones above it):
//!
//! * `protocol` (the `zigbee2mqtt-rs-protocol` crate) — pure ZCL / ZDO / OTA codecs, shared
//!   domain types (`protocol::types`), JavaScript semantics (`protocol::js`)
//! * `model` (the `zigbee2mqtt-rs-model` crate) — the zigbee-herdsman `database.db` records
//!   (`model::database`) and shared helpers (`model::util`)
//! * `adapter` (the `zigbee2mqtt-rs-adapter` crate) — the coordinator: the `Adapter` trait,
//!   EmberZNet (EZSP) and Z-Stack (ZNP)
//! * `devices` (the `zigbee2mqtt-rs-devices` crate in `devices/`) — device definitions and
//!   converters (Rhai scripts + native converters)
//! * `zigbee` (the `zigbee2mqtt-rs-zigbee` crate) — the Zigbee core (`Zigbee`): the device
//!   database, interview, requests, converter dispatch, groups, timers; it emits
//!   `zigbee::CoreEvent`s through its host
//! * `app` (the `zigbee2mqtt-rs-app` crate) — the application (`App`): names, options,
//!   settings (`app::config`), state, persistence; it implements the core's `Host`, emits the
//!   `app::Event`s and hosts the extensions
//! * `api` (the `zigbee2mqtt-rs-api` crate) — the zigbee2mqtt `bridge/*` API and Home Assistant
//!   discovery on the message bus (`api::bus`)
//! * `transport` (the `zigbee2mqtt-rs-transport` crate) — MQTT and the frontend WebSocket
//! * [`runtime`] — wiring it all together

pub mod failure;
pub mod runtime;

/// Validating device definition scripts (the `validate-converters` binary).
pub use devices::validate;

/// The definition payload of devices (the `print-definition` binary).
pub use devices::print as print_definition;
