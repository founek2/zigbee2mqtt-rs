//! Entities of the bridge itself (connection state, permit join, log level, ...).

use serde_json::json;

use super::{Config, state_value_template};

use crate::config::LastSeen;
use protocol::types::Ieee;

/// `settings.LOG_LEVELS`
const LOG_LEVELS: [&str; 4] = ["error", "warning", "info", "debug"];

/// The bridge's own entities (`getBridgeEntity`); `bridge_topic` is `<base_topic>/bridge`.
pub fn bridge_configs(bridge_topic: &str) -> Vec<Config> {
    vec![
        Config::new(
            "binary_sensor",
            "connection_state",
            json!({
                "name": "Connection state",
                "device_class": "connectivity",
                "entity_category": "diagnostic",
                "state_topic": true,
                "state_topic_postfix": "state",
                "value_template": "{{ value_json.state }}",
                "payload_on": "online",
                "payload_off": "offline",
                "availability": false,
            }),
        ),
        Config::new(
            "binary_sensor",
            "restart_required",
            json!({
                "name": "Restart required",
                "device_class": "problem",
                "entity_category": "diagnostic",
                "enabled_by_default": false,
                "state_topic": true,
                "state_topic_postfix": "info",
                "value_template": "{{ value_json.restart_required }}",
                "payload_on": true,
                "payload_off": false,
            }),
        ),
        Config::new(
            "button",
            "restart",
            json!({
                "name": "Restart",
                "device_class": "restart",
                "state_topic": false,
                "command_topic": format!("{bridge_topic}/request/restart"),
                "payload_press": "",
            }),
        ),
        Config::new(
            "select",
            "log_level",
            json!({
                "name": "Log level",
                "entity_category": "config",
                "state_topic": true,
                "state_topic_postfix": "info",
                "value_template": "{{ value_json.log_level | lower }}",
                "command_topic": format!("{bridge_topic}/request/options"),
                "command_template": "{\"options\": {\"advanced\": {\"log_level\": \"{{ value }}\" } } }",
                "options": LOG_LEVELS,
            }),
        ),
        Config::new(
            "sensor",
            "version",
            json!({
                "name": "Version",
                "icon": "mdi:zigbee",
                "entity_category": "diagnostic",
                "state_topic": true,
                "state_topic_postfix": "info",
                "value_template": "{{ value_json.version }}",
            }),
        ),
        Config::new(
            "sensor",
            "coordinator_version",
            json!({
                "name": "Coordinator version",
                "icon": "mdi:chip",
                "entity_category": "diagnostic",
                "enabled_by_default": false,
                "state_topic": true,
                "state_topic_postfix": "info",
                "value_template": "{{ value_json.coordinator.meta.revision }}",
            }),
        ),
        Config::new(
            "sensor",
            "network_map",
            json!({
                "name": "Network map",
                "entity_category": "diagnostic",
                "enabled_by_default": false,
                "state_topic": true,
                "state_topic_postfix": "response/networkmap",
                "value_template": "{{ now().strftime('%Y-%m-%d %H:%M:%S') }}",
                "json_attributes_topic": format!("{bridge_topic}/response/networkmap"),
                "json_attributes_template": "{{ value_json.data.value | tojson }}",
            }),
        ),
        Config::new(
            "switch",
            "permit_join",
            json!({
                "name": "Permit join",
                "icon": "mdi:human-greeting-proximity",
                "state_topic": true,
                "state_topic_postfix": "info",
                "value_template": "{{ value_json.permit_join | lower }}",
                "command_topic": format!("{bridge_topic}/request/permit_join"),
                "state_on": "true",
                "state_off": "false",
                "payload_on": "{\"time\": 254}",
                "payload_off": "{\"time\": 0}",
            }),
        ),
    ]
}

/// The `last_seen` diagnostic sensor (when `advanced.last_seen` is not `disable`).
pub fn last_seen_config(last_seen: LastSeen) -> Config {
    let mut c = Config::new(
        "sensor",
        "last_seen",
        json!({
            "name": "Last seen",
            "value_template": state_value_template("last_seen", None),
            "icon": "mdi:clock",
            "enabled_by_default": false,
            "entity_category": "diagnostic",
        }),
    );
    if matches!(last_seen, LastSeen::Iso8601 | LastSeen::Iso8601Local) {
        c.set("device_class", "timestamp");
    }
    c
}

/// The firmware `update` entity of devices that support OTA.
pub fn update_config(base_topic: &str, ieee: Ieee) -> Config {
    Config::new(
        "update",
        "update",
        json!({
            "name": null,
            "entity_picture": "https://github.com/Koenkk/zigbee2mqtt/raw/master/images/logo.png",
            "state_topic": true,
            "device_class": "firmware",
            "entity_category": "config",
            "command_topic": format!("{base_topic}/bridge/request/device/ota_update/update"),
            "payload_install": format!("{{\"id\": \"{ieee}\"}}"),
            "value_template": state_value_template("update", Some("{\"latest_version\":\"{{ value_json['update']['latest_version'] }}\",\"installed_version\":\"{{ value_json['update']['installed_version'] }}\",\"update_percentage\":{{ value_json['update'].get('progress', 'null') }},\"in_progress\":{{ (value_json['update'].get('state') == 'updating')|lower }}}")),
        }),
    )
}

/// A scene of a device endpoint or a group, recalled by its button.
pub fn scene_config(scene: &model::database::SceneInfo) -> Config {
    let postfix = super::super::publish::whitespace_to_underscore(&scene.name).to_lowercase();
    Config::new(
        "scene",
        format!("scene_{}", scene.id),
        json!({
            "name": scene.name,
            "state_topic": false,
            "command_topic": true,
            "payload_on": format!("{{ \"scene_recall\": {} }}", scene.id),
            "object_id_postfix": format!("_{postfix}"),
        }),
    )
}
