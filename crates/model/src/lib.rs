//! The records of zigbee2mqtt-rs: zigbee-herdsman's `database.db` ([`database`], unknown fields
//! kept for round-tripping) and the small helpers every layer above shares ([`util`]: atomic
//! file writes, time; [`tasks`]: the tracked tasks of a component). No Zigbee logic, nothing
//! above it.

pub mod database;
pub mod tasks;
pub mod util;

/// The version of zigbee2mqtt-rs: the root package's (the workspace's crates have their own).
pub const VERSION: &str = env!("ZIGBEE2MQTT_RS_VERSION");
