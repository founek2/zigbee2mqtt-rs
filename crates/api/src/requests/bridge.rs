//! Requests about the bridge itself: `permit_join`, `install_code/add`, `health_check`,
//! `options`, `restart`, `backup`, `networkmap`, `coordinator_check`.

use serde::de::IgnoredAny;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value as Json};

use super::action::Action;
use super::payload::{Loose, lenient};
use super::router::{Request, Routes, route};
use super::{Empty, Result};
use crate::Bridge;
use crate::networkmap::{MapType, NetworkMapResponse};
use protocol::types::Ieee;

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

#[derive(Serialize)]
struct PermitJoinResponse {
    time: u64,
    /// the router joining goes through, by name
    #[serde(skip_serializing_if = "Option::is_none")]
    device: Option<String>,
}

#[derive(Serialize)]
struct InstallCodeResponse {
    value: String,
}

#[derive(Serialize)]
struct HealthCheckResponse {
    healthy: bool,
}

#[derive(Serialize)]
struct OptionsResponse {
    restart_required: bool,
}

#[derive(Serialize)]
struct BackupResponse {
    /// `data.zip` of the data directory, base64
    zip: String,
}

#[derive(Serialize)]
struct CoordinatorCheckResponse {
    missing_routers: Vec<MissingRouter>,
}

#[derive(Serialize)]
struct MissingRouter {
    ieee_address: Ieee,
    friendly_name: String,
}

impl Request for PermitJoin {
    const BARE: Option<&'static str> = Some("time");
    type Response = PermitJoinResponse;

    async fn handle(self, b: &Bridge) -> Result<PermitJoinResponse> {
        let c = &b.app;
        let time = self.time.0;
        // `if (message.device)`: an empty name is no device
        let device = match self.device.as_ref().map(|d| d.as_str().trim()) {
            Some(id) if !id.is_empty() => Some(b.device_by_name(id)?),
            _ => None,
        };
        let device = device.and_then(|ieee| c.zigbee().device(ieee));
        let name = device.as_ref().map(|dev| c.display_name(dev));
        // zigbee2mqtt `Zigbee.permitJoin`
        if time > 0 {
            let via = name
                .as_ref()
                .map(|n| format!(" via {n}"))
                .unwrap_or_default();
            tracing::info!("Zigbee: allowing new devices to join{via}.");
        } else {
            tracing::info!("Zigbee: disabling joining new devices.");
        }
        c.zigbee()
            .permit_join(time, device.as_ref().map(|d| d.ieee_addr))
            .await?;
        Ok(PermitJoinResponse { time, device: name })
    }
}

impl Request for InstallCode {
    const BARE: Option<&'static str> = Some("value");
    type Response = InstallCodeResponse;

    async fn handle(self, b: &Bridge) -> Result<InstallCodeResponse> {
        b.app.zigbee().add_install_code(&self.value).await?;
        tracing::info!("Successfully added new install code");
        Ok(InstallCodeResponse { value: self.value })
    }
}

impl Request for HealthCheck {
    type Response = HealthCheckResponse;

    async fn handle(self, _: &Bridge) -> Result<HealthCheckResponse> {
        Ok(HealthCheckResponse { healthy: true })
    }
}

impl Request for Options {
    type Response = OptionsResponse;

    async fn handle(self, b: &Bridge) -> Result<OptionsResponse> {
        let c = &b.app;
        // settings take effect where they are read (the log level: `log_layer`)
        if c.apply_options(&self.options).await? {
            tracing::info!("Changes require restart to take effect");
        } else {
            tracing::info!("Successfully changed options");
        }
        let restart_required = c.read(|v| v.config.restart_required());
        Ok(OptionsResponse { restart_required })
    }
}

impl Request for Restart {
    type Response = Empty;

    async fn handle(self, b: &Bridge) -> Result<Empty> {
        // after 500 ms, so the response can be sent
        let restart = b.restart_requested();
        b.requests.spawn(async move {
            tokio::time::sleep(std::time::Duration::from_millis(500)).await;
            restart.notify_one();
        });
        tracing::info!("Restarting Zigbee2MQTT");
        Ok(Empty {})
    }
}

impl Request for Backup {
    type Response = BackupResponse;

    async fn handle(self, b: &Bridge) -> Result<BackupResponse> {
        b.app.backup().await;
        let dir = b.app.zigbee().data_dir().to_path_buf();
        let zip = tokio::task::spawn_blocking(move || crate::backup::data_zip(&dir))
            .await
            .map_err(anyhow::Error::from)??;
        Ok(BackupResponse {
            zip: protocol::js::buffer::base64(&zip),
        })
    }
}

impl Request for NetworkMap {
    const BARE: Option<&'static str> = Some("type");
    type Response = NetworkMapResponse;

    async fn handle(self, b: &Bridge) -> Result<NetworkMapResponse> {
        let map_type: MapType = self.map_type.parse()?;
        Ok(b.networkmap(map_type, self.routes).await?)
    }
}

impl Request for CoordinatorCheck {
    type Response = CoordinatorCheckResponse;

    async fn handle(self, b: &Bridge) -> Result<CoordinatorCheckResponse> {
        let missing = (b.app.zigbee().coordinator_check().await?.into_iter())
            .map(|(ieee_address, friendly_name)| MissingRouter {
                ieee_address,
                friendly_name,
            })
            .collect();
        Ok(CoordinatorCheckResponse {
            missing_routers: missing,
        })
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;
    use tokio::sync::mpsc;
    use tracing_subscriber::layer::SubscriberExt;

    use crate::log_layer::BusLogLayer;
    use app::config::LogLevel;

    /// zigbee2mqtt logs "Zigbee: disabling joining new devices." for a `permit_join` request
    /// (`Zigbee.permitJoin`); closing joining at a stop is herdsman's and logs only at debug.
    #[tokio::test]
    async fn only_the_request_logs_the_closed_join() {
        let (bridge, _bus, dir) = crate::bridge::test_support::test_bridge(
            "permit-join-log",
            "homeassistant:\n  enabled: false\n",
        );
        let (tx, mut rx) = mpsc::unbounded_channel();
        let subscriber =
            tracing_subscriber::registry().with(BusLogLayer::new(tx, LogLevel::Info, false));
        let _default = tracing::subscriber::set_default(subscriber);
        // without an adapter both fail after their log lines
        let _ = bridge.app.zigbee().permit_join(0, None).await;
        assert!(rx.try_recv().is_err(), "the core logs nothing at info");
        let _ = bridge
            .handle_request("permit_join", &json!({"time": 0}))
            .await;
        let (level, message) = rx.try_recv().expect("logged");
        assert_eq!(level, "info");
        assert!(
            message.ends_with(": Zigbee: disabling joining new devices."),
            "{message}"
        );
        let _ = std::fs::remove_dir_all(dir);
    }
}
