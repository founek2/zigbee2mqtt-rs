//! Requests about the bridge itself: `permit_join`, `install_code/add`, `health_check`,
//! `options`, `restart`, `backup`, `networkmap`, `coordinator_check`.

use serde::Deserialize;
use serde::de::IgnoredAny;
use serde_json::{Map, Value as Json, json};

use super::Result;
use super::action::Action;
use super::payload::{Loose, lenient};
use super::router::{Request, Routes, route};
use crate::z2m::Bridge;
use crate::z2m::networkmap::MapType;

/// The bridge's own requests (zigbee2mqtt's bridge extension and its networkmap extension).
pub(super) const BRIDGE_REQUESTS: Routes = &[
    ("permit_join", route::<PermitJoin>),
    ("install_code/add", route::<InstallCode>),
    ("health_check", route::<HealthCheck>),
    ("action", route::<Action>),
    ("options", route::<Options>),
    ("restart", route::<Restart>),
    ("backup", route::<Backup>),
    ("networkmap", route::<NetworkMap>),
    ("coordinator_check", route::<CoordinatorCheck>),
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

/// Requests whose payload is not read.
#[derive(Deserialize)]
struct HealthCheck(IgnoredAny);

#[derive(Deserialize)]
struct Restart(IgnoredAny);

#[derive(Deserialize)]
struct Backup(IgnoredAny);

#[derive(Deserialize)]
struct CoordinatorCheck(IgnoredAny);

#[derive(Deserialize)]
struct NetworkMap {
    #[serde(rename = "type")]
    map_type: String,
    #[serde(default, deserialize_with = "lenient")]
    routes: bool,
}

impl Request for PermitJoin {
    const BARE: Option<&'static str> = Some("time");
    type Response = Json;

    async fn handle(self, b: &Bridge) -> Result<Json> {
        let c = &b.app;
        let time = self.time.0;
        // `if (message.device)`: an empty name is no device
        let device = match self.device.as_ref().map(|d| d.as_str().trim()) {
            Some(id) if !id.is_empty() => Some(b.device_by_name(id)?),
            _ => None,
        };
        c.zigbee().permit_join(time, device).await?;
        let mut response = json!({"time": time});
        if let Some(dev) = device.and_then(|ieee| c.zigbee().device(ieee)) {
            response["device"] = json!(c.display_name(&dev));
        }
        Ok(response)
    }
}

impl Request for InstallCode {
    const BARE: Option<&'static str> = Some("value");
    type Response = Json;

    async fn handle(self, b: &Bridge) -> Result<Json> {
        b.app.zigbee().add_install_code(&self.value).await?;
        tracing::info!("Successfully added new install code");
        Ok(json!({"value": self.value}))
    }
}

impl Request for HealthCheck {
    type Response = Json;

    async fn handle(self, _: &Bridge) -> Result<Json> {
        Ok(json!({"healthy": true}))
    }
}

impl Request for Options {
    type Response = Json;

    async fn handle(self, b: &Bridge) -> Result<Json> {
        let c = &b.app;
        // settings take effect where they are read (the log level: `log_layer`)
        if c.apply_options(&self.options).await? {
            tracing::info!("Changes require restart to take effect");
        } else {
            tracing::info!("Successfully changed options");
        }
        let restart_required = c.read(|v| v.config.restart_required());
        Ok(json!({"restart_required": restart_required}))
    }
}

impl Request for Restart {
    type Response = Json;

    async fn handle(self, b: &Bridge) -> Result<Json> {
        // after 500 ms, so the response can be sent
        let restart = b.restart_requested();
        b.requests.spawn(async move {
            tokio::time::sleep(std::time::Duration::from_millis(500)).await;
            restart.notify_one();
        });
        tracing::info!("Restarting Zigbee2MQTT");
        Ok(json!({}))
    }
}

impl Request for Backup {
    type Response = Json;

    async fn handle(self, b: &Bridge) -> Result<Json> {
        b.app.backup().await;
        let dir = b.app.zigbee().data_dir().to_path_buf();
        let zip = tokio::task::spawn_blocking(move || crate::z2m::backup::data_zip(&dir))
            .await
            .map_err(anyhow::Error::from)??;
        Ok(json!({"zip": crate::js::buffer::base64(&zip)}))
    }
}

impl Request for NetworkMap {
    const BARE: Option<&'static str> = Some("type");
    type Response = Json;

    async fn handle(self, b: &Bridge) -> Result<Json> {
        let map_type: MapType = self.map_type.parse()?;
        Ok(b.networkmap(map_type, self.routes).await?)
    }
}

impl Request for CoordinatorCheck {
    type Response = Json;

    async fn handle(self, b: &Bridge) -> Result<Json> {
        let missing: Vec<Json> = b
            .app
            .zigbee()
            .coordinator_check()
            .await?
            .into_iter()
            .map(|(ieee, name)| json!({"ieee_address": ieee, "friendly_name": name}))
            .collect();
        Ok(json!({"missing_routers": missing}))
    }
}
