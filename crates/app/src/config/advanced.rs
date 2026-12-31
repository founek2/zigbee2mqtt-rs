//! `advanced` (zigbee2mqtt settings): the network, logging and state settings.
//!
//! The doc comments of the fields are the settings reference of the documentation site
//! (`#[derive(SettingsDoc)]`): they are written for users.

use std::collections::BTreeMap;

use serde::Deserialize;
use serde_json::{Value as Json, json};
use validator::Validate;
use zigbee2mqtt_rs_derive::{EnvOverride, FileOnly, RequiresRestart, SettingsDoc};

use super::{LastSeen, LogLevel, LogOutput, Output, SyslogSettings};

#[derive(
    Debug, Clone, Deserialize, EnvOverride, RequiresRestart, FileOnly, SettingsDoc, Validate,
)]
#[serde(default)]
#[restart(keys("log_console_json", "adapter_delay", "timestamp_format"))]
#[settings_doc(unsupported(
    "log_console_json",
    "log_debug_namespace_ignore",
    "timestamp_format",
    "adapter_delay"
))]
pub struct AdvancedSettings {
    /// The network's PAN ID (`6754` = `0x1A62`), or `GENERATE` for a random one, which is
    /// written back to `configuration.yaml` at the first start. A change forms a new network:
    /// every device has to be paired again.
    #[restart]
    #[settings_doc(kind = "number or `GENERATE`")]
    #[validate(custom(function = "super::schema::pan_id"))]
    pub pan_id: Json,
    /// The network's extended PAN ID: 8 numbers, or `GENERATE` (see `pan_id`).
    #[restart]
    #[settings_doc(kind = "list of 8 numbers or `GENERATE`")]
    pub ext_pan_id: Json,
    /// The network key: 16 numbers, or `GENERATE` for a random one (written back to
    /// `configuration.yaml`). Keep it secret: it decrypts the network's traffic. Never shown in
    /// `bridge/info`.
    #[restart]
    #[settings_doc(kind = "list of 16 numbers or `GENERATE`")]
    pub network_key: Json,
    /// The Zigbee channel, 11 to 26. A change forms a new network (every device has to be
    /// paired again); channels 15, 20 and 25 overlap least with Wi-Fi.
    #[restart]
    #[validate(range(min = 11, max = 26))]
    pub channel: u8,
    /// Adds `last_seen` to every device state message: `ISO_8601` (UTC), `ISO_8601_local`
    /// (local time with its offset) or `epoch` (milliseconds); `disable` leaves it out.
    pub last_seen: LastSeen,
    /// The lowest level logged, on every output (`log_output`) and on `bridge/logging`. A
    /// change applies right away. The `RUST_LOG` variable (`RUST_LOG=zigbee2mqtt_rs=debug`)
    /// overrides it.
    pub log_level: LogLevel,
    /// The level of a log namespace instead of `log_level`, for example
    /// `z2m::transport::mqtt: warning`. The namespace is the module that writes a line, shown in
    /// front of it in `bridge/logging` (the web UI's logs) and syslog; it covers the modules
    /// below it, and the most specific one listed wins. A change applies right away. A
    /// namespace zigbee2mqtt-rs doesn't have is logged as a warning and ignored.
    ///
    /// **Differs from zigbee2mqtt:** the namespaces are zigbee2mqtt-rs's modules
    /// (`z2m::adapter::ezsp`), not zigbee2mqtt's (`z2m:mqtt`, `zh:ember`).
    #[settings_doc(kind = "object of namespace: level")]
    pub log_namespaced_levels: BTreeMap<String, LogLevel>,
    /// `bridge/logging` (MQTT and the frontend) also carries the debug lines when `log_level` is
    /// `debug`. Each received Zigbee frame is a debug line, so this means a lot of messages.
    #[restart]
    pub log_debug_to_mqtt_frontend: bool,
    /// Where the log goes: `console` (standard output, `docker logs`), `file` (see
    /// `log_directory`) and `syslog` (see `log_syslog`). An empty list logs nothing.
    ///
    /// **Differs from zigbee2mqtt:** the default is the console only (zigbee2mqtt: `console` and
    /// `file`), which spares an SD card. Add `file` for zigbee2mqtt's behaviour. The lines have
    /// the console's format, not zigbee2mqtt's `[timestamp] level: namespace: message`.
    #[restart]
    pub log_output: Vec<LogOutput>,
    /// The directory of the log file. `%TIMESTAMP%` is replaced by the local time of the start
    /// (`2026-12-15.09-30-05`), so each start has a directory of its own. `<data>` is the
    /// directory of `configuration.yaml`.
    #[restart]
    #[settings_doc(default = "<data>/log/%TIMESTAMP%")]
    pub log_directory: Option<String>,
    /// The name of the log file in `log_directory`; may contain `%TIMESTAMP%`.
    #[restart]
    pub log_file: String,
    /// Rotates the log file at 10 MB: `log.log` becomes `log1.log`, `log1.log` becomes
    /// `log2.log`, the older one is removed. `false`: the file grows without limit.
    #[restart]
    pub log_rotation: bool,
    /// Creates `current` in the directory of the log directories (`log_directory` with
    /// `current` for `%TIMESTAMP%`), a link to the directory of this start.
    #[restart]
    pub log_symlink_current: bool,
    /// How many log directories are kept (5 to 1000): older ones are removed at start. Only
    /// when `log_directory` contains `%TIMESTAMP%`.
    #[validate(range(min = 5, max = 1000))]
    pub log_directories_to_keep: u32,
    /// Where the `syslog` output sends the log; `null` and `{}` both use the defaults. Its
    /// variable takes the whole object as JSON (`{"host": "192.168.1.2"}`).
    #[restart]
    #[settings_doc(env_json)]
    pub log_syslog: Option<SyslogSettings>,
    /// How many requests to the adapter run at once. A request keeps its place until its
    /// response comes; requests to one device run one at a time, in order. Not set: 16 (2 on
    /// Z-Stack older than 3.x.0), as in zigbee-herdsman.
    #[restart]
    #[validate(range(min = 1, max = 64))]
    pub adapter_concurrent: Option<u8>,
    /// The coordinator's transmit power in dBm, set at start. Not set: the adapter's default.
    #[restart]
    #[validate(range(min = -128, max = 127))]
    pub transmit_power: Option<i8>,
    /// A state message carries every known property of the device or group, not only those of
    /// the update. `false`: only the update's (the last state is still kept, for converters and
    /// the settings below).
    pub cache_state: bool,
    /// Keeps the cached state across restarts, in `state-v2.json` in the data directory.
    pub cache_state_persistent: bool,
    /// Seconds between two writes of `state-v2.json` (zigbee2mqtt writes it every 5 minutes);
    /// `0` writes it only at shutdown. Fewer writes spare an SD card; a crash loses the state
    /// changed since the last write.
    #[restart]
    #[settings_doc(own)]
    pub cache_state_save_interval: u64,
    /// Publishes the cached state of every device at start, so retained topics are complete.
    pub cache_state_send_on_startup: bool,
    /// Adds `elapsed` to every device state message: the milliseconds since the device's
    /// previous message.
    pub elapsed: bool,
    /// How device state is published: `json` (one message with every property on
    /// `<base_topic>/<name>`), `attribute` (one message per property on
    /// `<base_topic>/<name>/<property>`) or `attribute_and_json` (both). Home Assistant
    /// discovery needs `json` or `attribute_and_json`.
    pub output: Output,
    /// Loads your own device definitions (`*.rhai` in `<data>/external_converters`, or the
    /// directory of `--external-devices`) and allows editing them in the frontend's Dev console
    /// (zigbee2mqtt's external converters).
    #[restart]
    pub enable_external_js: bool,
}

impl Default for AdvancedSettings {
    fn default() -> Self {
        Self {
            // zigbee2mqtt defaults for missing values (`GENERATE` has to be written explicitly)
            pan_id: json!(0x1a62),
            ext_pan_id: json!([0xdd_u8; 8].to_vec()),
            network_key: json!([1, 3, 5, 7, 9, 11, 13, 15, 0, 2, 4, 6, 8, 10, 12, 13]),
            channel: 11,
            last_seen: LastSeen::Disable,
            log_level: LogLevel::Info,
            log_namespaced_levels: BTreeMap::new(),
            log_debug_to_mqtt_frontend: false,
            log_output: vec![LogOutput::Console],
            log_directory: None,
            log_file: "log.log".into(),
            log_rotation: true,
            log_symlink_current: false,
            log_directories_to_keep: 10,
            log_syslog: Some(SyslogSettings::default()),
            adapter_concurrent: None,
            transmit_power: None,
            cache_state: true,
            cache_state_persistent: true,
            cache_state_save_interval: 300,
            cache_state_send_on_startup: true,
            elapsed: false,
            output: Output::Json,
            enable_external_js: true,
        }
    }
}
