//! Requests about the bridge itself: `permit_join`, `install_code/add`, `health_check`,
//! `options`, `restart`, `backup`, `networkmap`, `coordinator_check`.

use serde::Deserialize;
use serde_json::{Map, Value as Json, json};

use super::payload::{Loose, lenient, parse, parse_or};
use super::{Result, unsupported};
use crate::z2m::Bridge;
use crate::z2m::networkmap::MapType;

/// Settings `bridge/request/options` applies without a restart (read where they are used): those
/// zigbee2mqtt's settings schema doesn't mark `requiresRestart` and that are read live here too.
/// A section stands for all its settings.
const LIVE_SETTINGS: &[&str] = &[
    "advanced.log_level",
    "advanced.last_seen",
    "advanced.output",
    "advanced.cache_state",
    "advanced.cache_state_persistent",
    "advanced.cache_state_send_on_startup",
    "advanced.elapsed",
    "mqtt.include_device_information",
    "device_options",
];

#[derive(Deserialize)]
struct PermitJoin {
    time: Loose<u64>,
    /// joining through this router only
    #[serde(default)]
    device: Option<Loose<String>>,
}

#[derive(Deserialize)]
struct InstallCode {
    value: String,
}

#[derive(Deserialize)]
struct Options {
    options: Map<String, Json>,
}

#[derive(Deserialize)]
struct NetworkMap {
    #[serde(rename = "type")]
    map_type: String,
    #[serde(default, deserialize_with = "lenient")]
    routes: bool,
}

impl Bridge {
    pub(super) async fn bridge_request(&self, name: &str, p: &Json) -> Result<Json> {
        let c = &self.controller;
        match name {
            "permit_join" => {
                let r: PermitJoin = parse_or(p, "time")?;
                let time = r.time.0;
                // `if (message.device)`: an empty name is no device
                let device = match r.device.as_ref().map(|d| d.as_str().trim()) {
                    Some(id) if !id.is_empty() => Some(self.device_by_name(id)?),
                    _ => None,
                };
                c.permit_join(time, device).await?;
                let mut response = json!({"time": time});
                if let Some(dev) = device.and_then(|ieee| c.device(ieee)) {
                    response["device"] = json!(c.display_name(&dev));
                }
                Ok(response)
            }
            "install_code/add" => {
                let InstallCode { value } = parse_or(p, "value")?;
                c.add_install_code(&value).await?;
                tracing::info!("Successfully added new install code");
                Ok(json!({"value": value}))
            }
            "health_check" => Ok(json!({"healthy": true})),
            "action" => self.action_request(p).await,
            "options" => {
                let Options { options } = parse(p)?;
                let changed = c.apply_options(&options, LIVE_SETTINGS)?;
                if changed.iter().any(|c| c == "advanced.log_level") {
                    let level = c.read(|v| v.config.settings.advanced.log_level.clone());
                    crate::transport::log_layer::set_log_level(&level);
                }
                tracing::info!("Successfully changed options");
                let restart_required = c.read(|v| v.restart_required);
                Ok(json!({"restart_required": restart_required}))
            }
            "restart" => {
                // after 500 ms, so the response can be sent
                let restart = self.restart_requested();
                tokio::spawn(async move {
                    tokio::time::sleep(std::time::Duration::from_millis(500)).await;
                    restart.notify_one();
                });
                tracing::info!("Restarting Zigbee2MQTT");
                Ok(json!({}))
            }
            "backup" => {
                c.backup().await;
                let dir = c.data_dir().to_path_buf();
                let zip = tokio::task::spawn_blocking(move || crate::z2m::backup::data_zip(&dir))
                    .await
                    .map_err(anyhow::Error::from)??;
                Ok(json!({"zip": crate::js::buffer::base64(&zip)}))
            }
            "networkmap" => {
                let r: NetworkMap = parse_or(p, "type")?;
                let map_type: MapType = r.map_type.parse()?;
                Ok(self.networkmap(map_type, r.routes).await?)
            }
            "coordinator_check" => {
                let missing: Vec<Json> = c
                    .coordinator_check()
                    .await?
                    .into_iter()
                    .map(|(ieee, name)| json!({"ieee_address": ieee, "friendly_name": name}))
                    .collect();
                Ok(json!({"missing_routers": missing}))
            }
            other => Err(unsupported(other)),
        }
    }
}
