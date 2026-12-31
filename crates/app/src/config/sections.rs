//! The settings of the extensions (zigbee2mqtt settings): `availability`, `ota`,
//! `homeassistant`, `health`.
//!
//! The doc comments of the fields are the settings reference of the documentation site
//! (`#[derive(SettingsDoc)]`): they are written for users.

use serde::{Deserialize, Serialize};
use validator::Validate;
use zigbee2mqtt_rs_derive::{EnvOverride, FileOnly, RequiresRestart, SettingsDoc};

/// `health` (zigbee2mqtt settings): how often `bridge/health` is published.
#[derive(
    Debug,
    Clone,
    Deserialize,
    Serialize,
    PartialEq,
    EnvOverride,
    RequiresRestart,
    FileOnly,
    SettingsDoc,
    Validate,
)]
#[serde(default)]
pub struct HealthSettings {
    /// Minutes between two `bridge/health` messages (process, MQTT and device statistics).
    #[restart]
    #[validate(range(min = 1.0))]
    pub interval: f64,
    /// Starts the message counters of `bridge/health` from 0 after each message.
    pub reset_on_check: bool,
}

impl Default for HealthSettings {
    fn default() -> Self {
        Self {
            interval: 10.0,
            reset_on_check: false,
        }
    }
}

/// `homeassistant` (zigbee2mqtt settings): MQTT discovery for Home Assistant.
#[derive(
    Debug,
    Clone,
    Deserialize,
    Serialize,
    PartialEq,
    EnvOverride,
    RequiresRestart,
    FileOnly,
    SettingsDoc,
)]
#[serde(default)]
#[restart]
pub struct HomeAssistantSettings {
    /// Publishes Home Assistant's MQTT discovery messages, so devices and groups show up there.
    /// `homeassistant: true` is the same.
    pub enabled: bool,
    /// The topic prefix of the discovery messages (Home Assistant's `discovery_prefix`).
    pub discovery_topic: String,
    /// The topic Home Assistant announces its start on: the discovery messages and states are
    /// published again when it comes online.
    pub status_topic: String,
    /// Also publishes the deprecated `action` sensor entities of remotes and buttons.
    pub legacy_action_sensor: bool,
    /// Publishes Home Assistant `event` entities for actions (experimental, as in zigbee2mqtt).
    pub experimental_event_entities: bool,
}

impl Default for HomeAssistantSettings {
    fn default() -> Self {
        Self {
            enabled: false,
            discovery_topic: "homeassistant".into(),
            status_topic: "homeassistant/status".into(),
            legacy_action_sensor: false,
            experimental_event_entities: false,
        }
    }
}

/// `ota` (zigbee2mqtt settings). Updates only run on request; the automatic update *check* when
/// a device asks for an image is off by default here (zigbee2mqtt: on).
#[derive(
    Debug,
    Clone,
    Deserialize,
    Serialize,
    PartialEq,
    EnvOverride,
    RequiresRestart,
    FileOnly,
    SettingsDoc,
    Validate,
)]
#[serde(default)]
pub struct OtaSettings {
    /// Minutes before a device that asks for an update is checked again (with
    /// `disable_automatic_update_check: false`).
    #[validate(range(min = 1.0))]
    pub update_check_interval: f64,
    /// `false`: a device that asks the coordinator for a new firmware triggers an update check
    /// (the update itself still runs only on request).
    ///
    /// **Differs from zigbee2mqtt:** `true` by default (zigbee2mqtt: `false`), so the firmware
    /// index isn't downloaded unless you check for updates.
    pub disable_automatic_update_check: bool,
    /// Your own OTA index: a URL, an absolute path or a path relative to the data directory. Its
    /// images take precedence over those of the zigbee-OTA index.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[restart]
    pub zigbee_ota_override_index_location: Option<String>,
    /// Milliseconds an update waits for the device's next block request before it fails.
    #[validate(range(min = 10_000, max = 2_147_483_647))]
    pub image_block_request_timeout: u64,
    /// Milliseconds between the device's block request and the answer: a larger value slows
    /// the update down and leaves the network more room.
    #[validate(range(min = 50))]
    pub image_block_response_delay: u64,
    /// The size of an image block in bytes, unless the device asks for less.
    #[validate(range(min = 10, max = 100))]
    pub default_maximum_data_size: u8,
}

impl Default for OtaSettings {
    fn default() -> Self {
        Self {
            update_check_interval: 1440.0,
            disable_automatic_update_check: true,
            zigbee_ota_override_index_location: None,
            image_block_request_timeout: 150_000,
            image_block_response_delay: 250,
            default_maximum_data_size: 50,
        }
    }
}

/// `availability` (zigbee2mqtt defaults; `availability: true` enables it with the defaults).
#[derive(
    Debug,
    Clone,
    Deserialize,
    Serialize,
    PartialEq,
    Default,
    EnvOverride,
    RequiresRestart,
    FileOnly,
    SettingsDoc,
    Validate,
)]
#[serde(default)]
#[restart]
pub struct AvailabilitySettings {
    /// Publishes `online` / `offline` on `<base_topic>/<name>/availability` for each device and
    /// group. `availability: true` is the same. A device's own `availability: false` (or an
    /// object with its own timeouts) overrides it.
    pub enabled: bool,
    /// Devices that are always awake (routers, mains powered).
    #[validate(nested)]
    pub active: ActiveAvailability,
    /// Devices that sleep (battery powered end devices).
    #[validate(nested)]
    pub passive: PassiveAvailability,
}

/// Routers / mains powered devices: pinged after `timeout` minutes without a message.
#[derive(
    Debug,
    Clone,
    Deserialize,
    Serialize,
    PartialEq,
    EnvOverride,
    RequiresRestart,
    FileOnly,
    SettingsDoc,
    Validate,
)]
#[serde(default)]
pub struct ActiveAvailability {
    /// Minutes without a message after which the device is pinged; it is offline when the
    /// ping fails.
    #[validate(range(min = 1.0))]
    pub timeout: f64,
    /// Up to this many milliseconds are added to each device's ping delay, so pings don't all
    /// go out at once.
    #[validate(range(min = 1000.0))]
    pub max_jitter: f64,
    /// Waits longer before pinging a device again after each failed ping.
    pub backoff: bool,
    /// With `backoff`: pinging an offline device stops once its delay has grown this many
    /// times, until it sends a message again; `0` never stops.
    #[validate(range(min = 0.0))]
    pub pause_on_backoff_gt: f64,
}

impl Default for ActiveAvailability {
    fn default() -> Self {
        Self {
            timeout: 10.0,
            max_jitter: 30000.0,
            backoff: true,
            pause_on_backoff_gt: 0.0,
        }
    }
}

/// End devices: offline after `timeout` minutes without a message.
#[derive(
    Debug,
    Clone,
    Deserialize,
    Serialize,
    PartialEq,
    EnvOverride,
    RequiresRestart,
    FileOnly,
    SettingsDoc,
    Validate,
)]
#[serde(default)]
pub struct PassiveAvailability {
    /// Minutes without a message after which the device is offline (sleeping devices can't be
    /// pinged).
    #[validate(range(min = 1.0))]
    pub timeout: f64,
}

impl Default for PassiveAvailability {
    fn default() -> Self {
        Self { timeout: 1500.0 }
    }
}
