//! zigbee2mqtt-rs — a Rust proof of concept of zigbee2mqtt for EmberZNet and Z-Stack adapters.
//!
//! Layers, from the wire up (each one only depends on the ones above it):
//!
//! * [`protocol`] — pure ZCL / ZDO / OTA codecs, [`types`] — shared domain types
//! * [`database`] — the zigbee-herdsman `database.db` records
//! * [`adapter`] — the coordinator: the `Adapter` trait, EmberZNet (EZSP) and Z-Stack (ZNP)
//! * [`devices`] — device definitions and converters (Rhai scripts + native converters)
//! * [`core`] — the Zigbee core (`Zigbee`): the device database, interview, requests,
//!   converter dispatch, groups, timers; it emits [`core::CoreEvent`]s through its host
//! * [`app`] — the application (`App`): names, options, settings, state, persistence; it
//!   implements the core's `Host`, emits the [`app::Event`]s and hosts the extensions
//! * [`services`] — availability, OTA and Home Assistant discovery, reacting to events
//! * [`z2m`] — the zigbee2mqtt `bridge/*` API on the [`bus`]
//! * [`transport`] — MQTT and the frontend WebSocket
//! * [`runtime`] — wiring it all together

pub(crate) mod adapter;
pub(crate) mod app;
pub(crate) mod bus;
pub(crate) mod config;
pub(crate) mod core;
pub(crate) mod database;
pub(crate) mod devices;
pub(crate) mod js;
pub(crate) mod protocol;
pub mod runtime;
pub(crate) mod services;
pub(crate) mod sysinfo;
pub(crate) mod tasks;
pub(crate) mod transport;
pub(crate) mod types;
pub(crate) mod util;
pub(crate) mod z2m;

/// Validating device definition scripts (the `validate-converters` binary).
pub use devices::validate;

/// The definition payload of devices (the `print-definition` binary).
pub use devices::print as print_definition;
