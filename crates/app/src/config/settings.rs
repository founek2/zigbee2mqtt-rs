//! The typed settings of `configuration.yaml` (zigbee2mqtt's settings schema and defaults).

use std::collections::BTreeMap;
use std::path::PathBuf;

use serde::Deserialize;
use serde::de::DeserializeOwned;
use serde_json::{Map, Value as Json};
use validator::Validate;
use zigbee2mqtt_rs_derive::{EnvOverride, FileOnly, RequiresRestart, SettingsDoc};

use super::{
    AdvancedSettings, AvailabilitySettings, HealthSettings, HomeAssistantSettings, OtaSettings,
};
use adapter::{AdapterKind, SerialConfig};
use protocol::types::Ieee;

/// `mqtt` (zigbee2mqtt settings).
#[derive(
    Debug, Clone, Deserialize, EnvOverride, RequiresRestart, FileOnly, SettingsDoc, Validate,
)]
#[serde(default)]
pub struct MqttSettings {
    /// The topic every message is published under: device states on `<base_topic>/<name>`,
    /// the bridge on `<base_topic>/bridge/...`.
    #[restart]
    pub base_topic: String,
    /// The MQTT broker: `mqtt://host:port`, or `mqtts://host:port` for TLS.
    #[restart]
    pub server: String,
    /// The user name for the broker.
    #[restart]
    pub user: Option<String>,
    /// The password for the broker; `'!secret password'` reads it from `secret.yaml` in the
    /// data directory. Never shown in `bridge/info`.
    #[restart]
    pub password: Option<String>,
    /// The client ID to connect with. Not set: `zigbee2mqtt_rs_` and a random number.
    #[restart]
    pub client_id: Option<String>,
    /// `false`: runs without an MQTT broker; the frontend's WebSocket is then the only API.
    #[restart]
    #[settings_doc(own)]
    pub enabled: bool,
    /// Seconds between keepalive packets to the broker; `0` sends none. With `version: 5` the
    /// keepalive can't be turned off: `0` becomes 65535 seconds, and less than 5 becomes 5.
    #[restart]
    pub keepalive: u64,
    /// The MQTT protocol version: `4` (MQTT 3.1.1) or `5` (MQTT 5). `3` (MQTT 3.1) isn't
    /// supported.
    #[restart]
    pub version: Option<u8>,
    /// MQTT 5: the largest packet, in bytes, the broker may send.
    #[restart]
    #[validate(range(min = 20, max = 268_435_456))]
    pub maximum_packet_size: u64,
    /// The CA certificate (a path) the broker's certificate is checked against, for
    /// `mqtts://`. Not set: the usual public CAs.
    #[restart]
    pub ca: Option<String>,
    /// The client's private key (a path), for brokers that authenticate clients by certificate.
    #[restart]
    pub key: Option<String>,
    /// The client's certificate (a path), with `key`.
    #[restart]
    pub cert: Option<String>,
    /// `false`: accepts any broker certificate (self-signed, expired, another name). Use `ca`
    /// instead where you can.
    #[restart]
    pub reject_unauthorized: bool,
    /// The name the broker's certificate is checked against. Not set: the host of `server`.
    #[restart]
    pub server_name: Option<String>,
    /// Adds a `device` object (IEEE address, model, vendor, ..) to every device state message.
    pub include_device_information: bool,
    /// Publishes every message with `retain: false`, for brokers that don't support retained
    /// messages.
    #[restart]
    pub force_disable_retain: bool,
}

impl Default for MqttSettings {
    fn default() -> Self {
        Self {
            base_topic: "zigbee2mqtt".into(),
            server: "mqtt://localhost:1883".into(),
            user: None,
            password: None,
            client_id: None,
            enabled: true,
            keepalive: 60,
            version: Some(4),
            maximum_packet_size: 1_048_576,
            ca: None,
            key: None,
            cert: None,
            reject_unauthorized: true,
            server_name: None,
            include_device_information: false,
            force_disable_retain: false,
        }
    }
}

/// `serial` (zigbee2mqtt settings): the coordinator.
#[derive(
    Debug,
    Clone,
    Deserialize,
    Default,
    EnvOverride,
    RequiresRestart,
    FileOnly,
    SettingsDoc,
    Validate,
)]
#[serde(default)]
#[restart]
#[settings_doc(unsupported("disable_led"))]
pub struct SerialSettings {
    /// The coordinator's serial port (`/dev/serial/by-id/usb-...`, steadier than
    /// `/dev/ttyUSB0`), or `tcp://host:port` for a network coordinator. Required.
    pub port: Option<String>,
    /// The coordinator's firmware: `ember` (EmberZNet, e.g. Sonoff ZBDongle-E), `zstack`
    /// (Z-Stack, e.g. Sonoff ZBDongle-P, CC2652) or `deconz` (ConBee, RaspBee).
    #[settings_doc(default = "ember")]
    #[validate(custom(function = "super::schema::adapter"))]
    pub adapter: Option<String>,
    /// The serial port's speed.
    #[settings_doc(default = "115200")]
    pub baudrate: Option<u32>,
    /// Hardware flow control (RTS / CTS) on the serial port.
    #[settings_doc(default = "false")]
    pub rtscts: Option<bool>,
}

impl SerialSettings {
    /// What the adapter is started with: `port` is required, `adapter` must name a supported
    /// family, the others default to 115200 baud without flow control.
    pub fn adapter_config(&self) -> super::ConfigResult<SerialConfig> {
        let Some(port) = self.port.clone() else {
            let message = "serial.port is not set in configuration.yaml";
            return Err(super::ConfigError::invalid(message));
        };
        let adapter = AdapterKind::from_setting(self.adapter.as_deref())
            .map_err(|e| super::ConfigError::invalid(e.to_string()))?;
        Ok(SerialConfig {
            port,
            adapter,
            baudrate: self.baudrate.unwrap_or(115_200),
            rtscts: self.rtscts.unwrap_or(false),
        })
    }
}

/// `frontend` (zigbee2mqtt settings): the web UI and its WebSocket API.
#[derive(
    Debug, Clone, Deserialize, EnvOverride, RequiresRestart, FileOnly, SettingsDoc, Validate,
)]
#[serde(default)]
#[restart(keys("package", "ssl_cert", "ssl_key", "disable_ui_serving"))]
#[settings_doc(unsupported(
    "package",
    "ssl_cert",
    "ssl_key",
    "disable_ui_serving",
    "notification_filter"
))]
pub struct FrontendSettings {
    /// Serves the web UI and its WebSocket API. `frontend: true` is the same.
    #[restart]
    pub enabled: bool,
    /// The HTTP port.
    #[restart]
    pub port: u16,
    /// The address to listen on; `0.0.0.0` is every address.
    #[restart]
    #[settings_doc(default = "0.0.0.0")]
    pub host: Option<String>,
    /// A token the web UI asks for (as a password) before it shows anything. Not set: anyone
    /// who can reach the port can control the network.
    #[restart]
    pub auth_token: Option<String>,
    /// The path the web UI is served under, for a reverse proxy (`/zigbee2mqtt/`).
    #[restart]
    #[validate(custom(function = "super::schema::base_url"))]
    pub base_url: String,
    /// The web UI's public URL, linked from Home Assistant's device pages.
    #[restart]
    pub url: Option<String>,
    /// A directory with a built web UI (zigbee2mqtt-windfront's `dist`) instead of the one
    /// from `--assets`.
    #[restart]
    #[settings_doc(own)]
    #[file_only]
    pub package_dir: Option<PathBuf>,
    /// Seconds between WebSocket pings to the web UI; a client that didn't answer the previous
    /// ping is disconnected. `0` sends none.
    #[restart]
    #[validate(range(min = 0.0))]
    pub websocket_ping_interval: f64,
}

impl Default for FrontendSettings {
    fn default() -> Self {
        Self {
            enabled: false,
            port: 8080,
            host: None,
            auth_token: None,
            base_url: "/".into(),
            url: None,
            package_dir: None,
            websocket_ping_interval: 30.0,
        }
    }
}

/// `devices.<ieee>` (zigbee2mqtt settings).
#[derive(Debug, Clone, Deserialize, Default, RequiresRestart, FileOnly, SettingsDoc)]
#[serde(default)]
#[restart(keys("throttle", "debounce"))]
pub struct DeviceSettings {
    /// The device's name: its topic is `<base_topic>/<friendly_name>`. Not set: the IEEE
    /// address. Rename devices in the web UI or with `bridge/request/device/rename`.
    pub friendly_name: Option<String>,
    /// Publishes the device's state messages retained, so a client that subscribes later gets
    /// the last state.
    pub retain: Option<bool>,
    /// A description shown in the web UI and Home Assistant.
    pub description: Option<String>,
    /// Leaves the device out: it isn't pinged, configured or announced to Home Assistant, and
    /// its messages are ignored.
    #[restart]
    pub disabled: Option<bool>,
    /// A device option (the options of a device are listed on its page in the web UI): its
    /// definition's (`temperature_calibration`, `transition`, ..) and the general ones:
    /// `qos` (0, 1 or 2) of its state messages, `retention` (MQTT 5: seconds before a state
    /// message expires), `optimistic`, `debounce` (seconds to wait for more messages before
    /// publishing them merged as one) with `debounce_ignore` (keys whose change publishes what
    /// waits), `throttle` (seconds between published messages), `availability` (`false`, or
    /// an object with this device's `timeout`), `homeassistant` (overrides of its discovery).
    #[serde(flatten)]
    #[settings_doc(entry = "<option>")]
    pub options: Map<String, Json>,
}

/// The settings of `configuration.yaml` (zigbee2mqtt's settings schema and defaults).
#[derive(
    Debug,
    Clone,
    Deserialize,
    Default,
    EnvOverride,
    RequiresRestart,
    FileOnly,
    SettingsDoc,
    Validate,
)]
#[serde(default)]
pub struct Settings {
    /// The MQTT broker.
    #[validate(nested)]
    pub mqtt: MqttSettings,
    /// The coordinator.
    #[validate(nested)]
    pub serial: SerialSettings,
    /// The web UI (zigbee2mqtt's frontend, served by zigbee2mqtt-rs) and its WebSocket API.
    #[serde(deserialize_with = "bool_or_object")]
    #[validate(nested)]
    pub frontend: FrontendSettings,
    /// The Zigbee network, logging and how state is kept and published.
    #[validate(nested)]
    pub advanced: AdvancedSettings,
    /// Whether devices and groups are online, published on their `availability` topic.
    #[serde(deserialize_with = "bool_or_object")]
    #[validate(nested)]
    pub availability: AvailabilitySettings,
    /// Firmware updates of the devices.
    #[validate(nested)]
    pub ota: OtaSettings,
    /// Home Assistant MQTT discovery.
    #[serde(deserialize_with = "bool_or_object")]
    pub homeassistant: HomeAssistantSettings,
    /// `bridge/health`: statistics of the process, MQTT and the devices.
    #[validate(nested)]
    pub health: HealthSettings,
    /// The settings of each device, by IEEE address (`'0x00158d0001234567'`). The web UI and
    /// the bridge requests (rename, options) write them.
    #[env(skip)]
    #[settings_doc(entry = "<ieee>")]
    pub devices: BTreeMap<String, DeviceSettings>,
    /// The settings of each group, by group ID (`'1'`). The web UI and the bridge requests
    /// (add, rename, options) write them.
    #[env(skip)]
    #[settings_doc(entry = "<id>")]
    pub groups: BTreeMap<String, GroupSettings>,
    /// IEEE addresses of devices that may not join; one already in the network is removed
    /// from it.
    #[restart]
    pub blocklist: Vec<String>,
    /// When not empty, the IEEE addresses of the only devices that may join; others are
    /// removed from the network.
    #[restart]
    pub passlist: Vec<String>,
    /// Options for every device, as under `devices.<ieee>`; a device's own options take
    /// precedence.
    pub device_options: Map<String, Json>,
    /// The colors of the network map (`bridge/request/networkmap` as graphviz).
    pub map_options: super::MapOptions,
}

/// How a device / group state is published (zigbee2mqtt entity options `retain`, `qos`,
/// `retention`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Delivery {
    pub retain: bool,
    /// MQTT QoS (0, 1 or 2)
    pub qos: u8,
    /// MQTT 5 message expiry interval in seconds
    pub expiry: Option<u32>,
}

impl Delivery {
    /// A retained message with MQTT QoS `qos`, no expiry.
    pub const fn retained(qos: u8) -> Self {
        Self {
            retain: true,
            qos,
            expiry: None,
        }
    }
}

/// zigbee2mqtt `publishEntityState`: an entity's state messages are published with its
/// `retain`, `qos` (0, 1 or 2; 0 by default) and `retention` (MQTT 5 message expiry, seconds).
fn delivery(retain: Option<bool>, options: &Map<String, Json>) -> Delivery {
    let qos = options.get("qos").and_then(Json::as_u64);
    Delivery {
        retain: retain.unwrap_or(false),
        qos: qos
            .and_then(|q| u8::try_from(q).ok())
            .filter(|q| *q <= 2)
            .unwrap_or(0),
        expiry: options
            .get("retention")
            .and_then(Json::as_u64)
            .map(|r| u32::try_from(r).unwrap_or(u32::MAX)),
    }
}

impl DeviceSettings {
    pub fn delivery(&self) -> Delivery {
        delivery(self.retain, &self.options)
    }

    /// Adds `defaults` (`device_options`) under the device's own options (zigbee2mqtt
    /// `{...device_options, ...deviceOptions}`). A device's name always comes from its own entry.
    pub(super) fn with_defaults(mut self, defaults: &Map<String, Json>) -> Self {
        for (key, value) in defaults {
            match key.as_str() {
                "friendly_name" => {}
                "retain" => self.retain = self.retain.or(value.as_bool()),
                "disabled" => self.disabled = self.disabled.or(value.as_bool()),
                "description" => {
                    if self.description.is_none() {
                        self.description = value.as_str().map(str::to_string);
                    }
                }
                _ => {
                    self.options.entry(key).or_insert_with(|| value.clone());
                }
            }
        }
        self
    }
}

impl Settings {
    /// zigbee2mqtt `acceptJoiningDeviceHandler`: whether the device may join. A passlist
    /// admits only its devices, else the blocklist keeps its devices out (entries are compared
    /// as strings).
    pub fn accepts_joining(&self, ieee: Ieee) -> bool {
        let ieee = ieee.to_string();
        if !self.passlist.is_empty() {
            let on = self.passlist.contains(&ieee);
            if on {
                tracing::info!("Accepting joining device which is on passlist '{ieee}'");
            } else {
                tracing::info!("Rejecting joining not in passlist device '{ieee}'");
            }
            return on;
        }
        if !self.blocklist.is_empty() {
            if self.blocklist.contains(&ieee) {
                tracing::info!("Rejecting joining device which is on blocklist '{ieee}'");
                return false;
            }
            tracing::info!("Accepting joining not in blocklist device '{ieee}'");
        }
        true
    }
}

/// `groups.<id>` (zigbee2mqtt settings).
#[derive(Debug, Clone, Deserialize, Default, RequiresRestart, FileOnly, SettingsDoc)]
#[serde(default)]
#[restart(keys("off_state"))]
pub struct GroupSettings {
    /// The group's name: its topic is `<base_topic>/<friendly_name>`.
    pub friendly_name: Option<String>,
    /// Publishes the group's state messages retained.
    pub retain: Option<bool>,
    /// A description shown in the web UI.
    pub description: Option<String>,
    /// A group option: `optimistic` (default `true`: the group's state follows its members'
    /// and the other way round), `off_state` (`all_members_off`, the default: the group is off
    /// when all its members are; `last_member_state`: as its last changed member), `qos`,
    /// `retention`, as for devices.
    #[serde(flatten)]
    #[settings_doc(entry = "<option>")]
    pub options: Map<String, Json>,
}

impl GroupSettings {
    pub fn delivery(&self) -> Delivery {
        delivery(self.retain, &self.options)
    }

    /// `optimistic` (default true): the group state follows its members and the other way round.
    pub fn optimistic(&self) -> bool {
        self.options
            .get("optimistic")
            .and_then(Json::as_bool)
            .unwrap_or(true)
    }

    /// `off_state` (default `all_members_off`): the group is off only when all members are.
    pub fn off_when_all_members_off(&self) -> bool {
        self.options.get("off_state").and_then(Json::as_str) != Some("last_member_state")
    }
}

/// A section that can be enabled with `true`: `<section>: true` / `false`, or an object.
trait Toggle: Default + DeserializeOwned {
    fn set_enabled(&mut self, enabled: bool);
}

impl Toggle for FrontendSettings {
    fn set_enabled(&mut self, enabled: bool) {
        self.enabled = enabled;
    }
}

impl Toggle for HomeAssistantSettings {
    fn set_enabled(&mut self, enabled: bool) {
        self.enabled = enabled;
    }
}

impl Toggle for AvailabilitySettings {
    fn set_enabled(&mut self, enabled: bool) {
        self.enabled = enabled;
    }
}

/// `<section>: true`, or an object; an object without `enabled` means enabled (zigbee2mqtt's
/// settings migration `changeToObject`), `enabled: false` stays.
fn bool_or_object<'de, D: serde::Deserializer<'de>, T: Toggle>(d: D) -> Result<T, D::Error> {
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum Section {
        Bool(bool),
        Object(serde_yaml::Mapping),
    }
    Ok(match Section::deserialize(d)? {
        Section::Bool(enabled) => {
            let mut t = T::default();
            t.set_enabled(enabled);
            t
        }
        Section::Object(mut m) => {
            let enabled = m
                .remove("enabled")
                .and_then(|v| v.as_bool())
                .unwrap_or(true);
            let mut t: T = serde_yaml::from_value(serde_yaml::Value::Mapping(m))
                .map_err(serde::de::Error::custom)?;
            t.set_enabled(enabled);
            t
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn settings(yaml: &str) -> Settings {
        serde_yaml::from_str(yaml).unwrap()
    }

    #[test]
    fn sections_enabled_by_true_or_an_object() {
        let s = settings("availability: true\nhomeassistant: false\nfrontend: {port: 8081}\n");
        assert!(s.availability.enabled);
        assert_eq!(s.availability.passive.timeout, 1500.0, "defaults");
        assert!(!s.homeassistant.enabled);
        assert!(s.frontend.enabled, "an object without `enabled`");
        assert_eq!(s.frontend.port, 8081);
        let s = settings("availability: {enabled: false, passive: {timeout: 60}}\n");
        assert!(!s.availability.enabled);
        assert_eq!(s.availability.passive.timeout, 60.0);
        let s = settings("availability: {active: {timeout: 5}}\n");
        assert!(
            s.availability.enabled,
            "an object without `enabled`, like the other sections"
        );
    }
}
