//! zigbee-herdsman's `database.db` records and the helpers shared by the crates of
//! zigbee2mqtt-rs.
//!
//! <div class="warning">
//!
//! This crate is internal to [zigbee2mqtt-rs](https://github.com/founek2/zigbee2mqtt-rs) and
//! is published only as a part of it. Its API can have breaking changes in any release, and its
//! versions don't follow semantic versioning. Don't depend on it directly.
//!
//! </div>
//!
//! # Role in zigbee2mqtt-rs
//!
//! zigbee2mqtt-rs is built in layers, each a crate that depends only on the ones before it:
//! `protocol` → `model` → `adapter` → `devices` → `zigbee` → `app` → `api` → `transport`.
//!
//! It holds what the layers above all read: device definitions, the Zigbee core and the
//! application each use the device records, so the records sit below all of them. Beyond
//! reading and writing the records, there is no logic here.
//!
//! * [`database`]: typed records of `database.db` (devices, endpoints, groups, bindings,
//!   configured reportings). Fields it doesn't know are kept and written back unchanged, so the
//!   database can be handed back to zigbee2mqtt.
//! * [`util`]: writing a file atomically (through `<path>.tmp`), time, catching a panic.
//! * [`tasks`]: tracked tasks. Each component spawns through its own, so the shutdown can cancel
//!   them and wait for them in zigbee2mqtt's order.
//! * [`time_service`]: herdsman's `getTimeClusterAttributes()`, the genTime attributes of the
//!   local time.
//! * [`VERSION`]: the version of zigbee2mqtt-rs.

pub mod database;
pub mod tasks;
pub mod time_service;
pub mod util;

/// The version of zigbee2mqtt-rs: the root package's (the workspace's crates have their own).
pub const VERSION: &str = env!("ZIGBEE2MQTT_RS_VERSION");

zigbee2mqtt_rs_derive::log_modules!();
