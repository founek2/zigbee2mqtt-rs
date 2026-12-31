//! Settings that take effect only after a restart (zigbee2mqtt's settings schema
//! `requiresRestart`). The schema can't be embedded (it is GPL-3.0 and fetched at deploy time),
//! so the flags are declared on the settings structs: `#[derive(RequiresRestart)]` with
//! `#[restart]` (crate `zigbee2mqtt-rs-derive`).
//!
//! Like zigbee2mqtt, a flag on an object covers everything below it (`availability.active`
//! covers `availability.active.backoff`). Unlike zigbee2mqtt (decision D1 of the migration plan),
//! a restart is required only when a flagged setting's value changes, not whenever a request
//! contains it.

use std::collections::BTreeMap;
use std::path::PathBuf;

use serde_json::Value as Json;

/// A setting, or a struct of settings, that knows which of its settings need a restart.
pub(crate) trait RequiresRestart {
    /// Whether changing the setting at `path` (keys relative to this one; empty: all of it)
    /// needs a restart.
    fn requires_restart(path: &[&str]) -> bool;
}

/// Values: nothing below them, and no flag of their own (that is on the field holding them).
/// [`super::FileOnly`] too, so a value type is listed once.
macro_rules! values {
    ($($t:ty),* $(,)?) => {$(
        impl RequiresRestart for $t {
            fn requires_restart(_: &[&str]) -> bool {
                false
            }
        }

        impl super::FileOnly for $t {
            fn file_only(_: &[&str]) -> bool {
                false
            }
        }
    )*};
}

values!(
    String,
    PathBuf,
    bool,
    u8,
    u16,
    u32,
    u64,
    i8,
    f64,
    Json,
    Vec<String>,
    serde_json::Map<String, Json>,
    super::Output,
    super::LogLevel,
    super::LastSeen,
    Vec<super::LogOutput>,
);

impl<T: RequiresRestart> RequiresRestart for Option<T> {
    fn requires_restart(path: &[&str]) -> bool {
        T::requires_restart(path)
    }
}

/// `devices.<ieee>`, `groups.<id>`: the key, then the entry's settings.
impl<T: RequiresRestart> RequiresRestart for BTreeMap<String, T> {
    fn requires_restart(path: &[&str]) -> bool {
        T::requires_restart(path.get(1..).unwrap_or_default())
    }
}

#[cfg(test)]
mod tests {
    use super::super::{DeviceSettings, GroupSettings, Settings};
    use super::RequiresRestart;

    fn flagged<T: RequiresRestart>(path: &str) -> bool {
        T::requires_restart(&path.split('.').collect::<Vec<_>>())
    }

    /// Every setting zigbee2mqtt 2.14.4's `util/settings.schema.json` flags `requiresRestart`
    /// (an object's flag covers its settings).
    const Z2M_RESTART: &[&str] = &[
        "homeassistant.enabled",
        "homeassistant.discovery_topic",
        "homeassistant.status_topic",
        "homeassistant.legacy_action_sensor",
        "homeassistant.experimental_event_entities",
        "availability.enabled",
        "availability.active",
        "availability.passive",
        "mqtt.base_topic",
        "mqtt.server",
        "mqtt.keepalive",
        "mqtt.ca",
        "mqtt.key",
        "mqtt.cert",
        "mqtt.user",
        "mqtt.password",
        "mqtt.client_id",
        "mqtt.reject_unauthorized",
        "mqtt.server_name",
        "mqtt.version",
        "mqtt.force_disable_retain",
        "mqtt.maximum_packet_size",
        "serial.port",
        "serial.disable_led",
        "serial.adapter",
        "serial.baudrate",
        "serial.rtscts",
        "blocklist",
        "passlist",
        "ota.zigbee_ota_override_index_location",
        "frontend.enabled",
        "frontend.package",
        "frontend.port",
        "frontend.host",
        "frontend.auth_token",
        "frontend.url",
        "frontend.ssl_cert",
        "frontend.ssl_key",
        "frontend.base_url",
        "frontend.disable_ui_serving",
        "frontend.websocket_ping_interval",
        "advanced.log_rotation",
        "advanced.log_console_json",
        "advanced.log_symlink_current",
        "advanced.log_output",
        "advanced.log_directory",
        "advanced.log_file",
        "advanced.log_debug_to_mqtt_frontend",
        "advanced.log_syslog",
        "advanced.pan_id",
        "advanced.ext_pan_id",
        "advanced.channel",
        "advanced.adapter_concurrent",
        "advanced.adapter_delay",
        "advanced.network_key",
        "advanced.timestamp_format",
        "advanced.transmit_power",
        "advanced.enable_external_js",
        "health.interval",
        // `definitions.device` / `definitions.group`, below `devices.<ieee>` / `groups.<id>`
        "devices.0x00124b0000000001.disabled",
        "devices.0x00124b0000000001.throttle",
        "devices.0x00124b0000000001.debounce",
        "groups.1.off_state",
    ];

    /// The settings of the same schema without the flag.
    const Z2M_LIVE: &[&str] = &[
        "advanced.cache_state",
        "advanced.cache_state_persistent",
        "advanced.cache_state_send_on_startup",
        "advanced.elapsed",
        "advanced.last_seen",
        "advanced.log_level",
        "advanced.log_namespaced_levels",
        "advanced.log_debug_namespace_ignore",
        "advanced.log_directories_to_keep",
        "advanced.output",
        "device_options.qos",
        "devices.0x00124b0000000001.friendly_name",
        "devices.0x00124b0000000001.retain",
        "devices.0x00124b0000000001.measurement_poll_interval",
        "groups.1.friendly_name",
        "groups.1.optimistic",
        "frontend.notification_filter",
        "health.reset_on_check",
        "map_options.graphviz.colors.fill.router",
        "mqtt.include_device_information",
        "ota.default_maximum_data_size",
        "ota.disable_automatic_update_check",
        "ota.image_block_request_timeout",
        "ota.image_block_response_delay",
        "ota.update_check_interval",
    ];

    #[test]
    fn flags_are_zigbee2mqtt_s() {
        for path in Z2M_RESTART {
            assert!(flagged::<Settings>(path), "{path} needs a restart");
        }
        for path in Z2M_LIVE {
            assert!(!flagged::<Settings>(path), "{path} is live");
        }
        assert!(
            flagged::<Settings>("availability.active.backoff"),
            "a flag covers what is below it"
        );
        assert!(flagged::<Settings>("availability"), "a section with flags");
        assert!(!flagged::<Settings>("map_options"));
    }

    /// `device/options` and `group/options` (zigbee2mqtt validates them against
    /// `definitions.device` / `definitions.group`).
    #[test]
    fn device_and_group_option_flags_are_zigbee2mqtt_s() {
        for key in ["disabled", "throttle", "debounce"] {
            assert!(flagged::<DeviceSettings>(key), "{key}");
        }
        for key in [
            "friendly_name",
            "retain",
            "qos",
            "measurement_poll_interval",
        ] {
            assert!(!flagged::<DeviceSettings>(key), "{key}");
        }
        assert!(flagged::<GroupSettings>("off_state"));
        assert!(!flagged::<GroupSettings>("optimistic"));
    }

    /// Settings of zigbee2mqtt-rs only.
    #[test]
    fn own_settings_declare_their_flag() {
        assert!(flagged::<Settings>("mqtt.enabled"));
        assert!(flagged::<Settings>("frontend.package_dir"));
        assert!(flagged::<Settings>("advanced.cache_state_save_interval"));
    }
}
