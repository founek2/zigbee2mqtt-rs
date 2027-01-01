//! The `config` of `bridge/info`: the settings in effect.

use serde_json::{Value as Json, json};

use super::{Config, Settings, env};

impl Config {
    /// `config` of `bridge/info`: the settings merged over zigbee2mqtt defaults, secrets removed.
    pub fn info_json(&self) -> Json {
        let mut config = defaults(&self.settings, &self.log_directory());
        // zigbee2mqtt's `settings.get()`: the references resolved (the secrets removed below)
        let resolved = super::refs::resolved(&self.raw, &self.path, &self.refs);
        let mut raw: Json =
            serde_json::to_value(resolved.as_ref().unwrap_or(&self.raw)).unwrap_or_default();
        // zigbee2mqtt applies the variables to the persisted settings (a section's replaces the
        // file's), then merges the defaults under them
        for a in &self.applied {
            env::set_path(&mut raw, &a.path, a.value.clone());
        }
        merge(&mut config, &raw);
        unsupported_in_effect(&mut config);
        if let Some(m) = config.get_mut("advanced").and_then(Json::as_object_mut) {
            m.remove("network_key");
        }
        if let Some(m) = config.get_mut("mqtt").and_then(Json::as_object_mut) {
            m.remove("password");
        }
        config["ota"] = serde_json::to_value(&self.settings.ota).unwrap_or_default();
        // the availability settings in effect, with their defaults
        config["availability"] =
            serde_json::to_value(&self.settings.availability).unwrap_or_default();
        match config.get_mut("frontend") {
            Some(Json::Object(m)) => {
                m.remove("auth_token");
                m.remove("package_dir");
            }
            Some(f @ Json::Bool(_)) => *f = json!({ "enabled": self.settings.frontend.enabled }),
            _ => {}
        }
        config
    }
}

fn merge(base: &mut Json, over: &Json) {
    match (base, over) {
        (Json::Object(b), Json::Object(o)) => {
            for (k, v) in o {
                merge(b.entry(k.clone()).or_insert(Json::Null), v);
            }
        }
        (b, o) => *b = o.clone(),
    }
}

fn defaults(s: &Settings, log_directory: &str) -> Json {
    let m = &s.mqtt;
    let a = &s.advanced;
    let mut config = json!({
        "homeassistant": s.homeassistant,
        "availability": s.availability,
        "mqtt": {
            "base_topic": m.base_topic, "include_device_information": m.include_device_information,
            "force_disable_retain": m.force_disable_retain, "maximum_packet_size": m.maximum_packet_size,
            "keepalive": m.keepalive, "reject_unauthorized": m.reject_unauthorized, "version": m.version,
        },
        "serial": { "adapter": s.serial.adapter.as_deref().unwrap_or("ember"), "disable_led": false },
        "frontend": {
            "enabled": s.frontend.enabled, "port": s.frontend.port, "base_url": s.frontend.base_url,
            "websocket_ping_interval": s.frontend.websocket_ping_interval,
        },
        "advanced": {
            "log_level": a.log_level, "log_output": a.log_output, "last_seen": a.last_seen,
            "log_directory": log_directory, "log_file": a.log_file, "log_rotation": a.log_rotation,
            "log_symlink_current": a.log_symlink_current, "log_syslog": a.log_syslog,
            "log_directories_to_keep": a.log_directories_to_keep,
            "elapsed": a.elapsed, "channel": a.channel, "cache_state": a.cache_state,
            "cache_state_persistent": a.cache_state_persistent,
            "cache_state_save_interval": a.cache_state_save_interval,
            "cache_state_send_on_startup": a.cache_state_send_on_startup, "output": a.output,
            "timestamp_format": "YYYY-MM-DD HH:mm:ss",
            "log_debug_to_mqtt_frontend": a.log_debug_to_mqtt_frontend,
            "log_namespaced_levels": a.log_namespaced_levels,
            "enable_external_js": a.enable_external_js,
        },
        "ota": s.ota,
        "health": s.health,
        "device_options": s.device_options,
        "devices": {},
        "groups": {},
        "blocklist": [],
        "passlist": [],
        "map_options": s.map_options,
        "version": 4,
    });
    // zigbee2mqtt leaves these out unless set
    for (key, value) in [
        ("adapter_concurrent", a.adapter_concurrent.map(Json::from)),
        ("transmit_power", a.transmit_power.map(Json::from)),
    ] {
        if let Some(value) = value {
            config["advanced"][key] = value;
        }
    }
    config
}

/// Settings zigbee2mqtt-rs doesn't support, shown in `bridge/info` as they are in effect whatever
/// the file says (logs are text).
fn unsupported_in_effect(config: &mut Json) {
    for (path, value) in [
        (&["advanced", "log_console_json"][..], json!(false)),
        (&["serial", "disable_led"], json!(false)),
    ] {
        env::set_path(config, path, value);
    }
}
