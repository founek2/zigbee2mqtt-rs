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

pub mod adapter;
pub mod app;
pub mod bus;
pub mod config;
pub mod database;
pub mod devices;
pub mod herdsman;
pub mod protocol;
pub mod services;
pub mod transport;
pub mod types;
pub mod util;
pub mod z2m;
