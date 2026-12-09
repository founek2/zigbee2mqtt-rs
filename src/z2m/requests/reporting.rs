//! `bridge/request/device/reporting/configure` and `reporting/read`.

use serde::Deserialize;
use serde_json::{Value as Json, json};

use super::Result;
use super::payload::{Loose, lenient, parse};
use crate::z2m::Bridge;

#[derive(Deserialize)]
struct Configure {
    id: Loose<String>,
    #[serde(default)]
    endpoint: Option<Json>,
    cluster: Loose<String>,
    attribute: Loose<String>,
    minimum_report_interval: u16,
    maximum_report_interval: u16,
    #[serde(default)]
    reportable_change: Option<Json>,
}

/// `device/reporting/read`: `{id, endpoint, cluster, configs: [{attribute, direction?}],
/// manufacturerCode?}`.
#[derive(Deserialize)]
struct Read {
    id: Loose<String>,
    #[serde(default)]
    endpoint: Option<Json>,
    cluster: Loose<String>,
    configs: Vec<ReadConfig>,
    #[serde(rename = "manufacturerCode", default, deserialize_with = "lenient")]
    manufacturer_code: Option<u16>,
}

#[derive(Deserialize)]
struct ReadConfig {
    attribute: Loose<String>,
    #[serde(default, deserialize_with = "lenient")]
    direction: u8,
}

impl Bridge {
    /// `device/reporting/configure`.
    pub(super) async fn configure_reporting_request(&self, p: &Json) -> Result<Json> {
        let c = &self.app;
        let r: Configure = parse(p)?;
        let device = self.device_ref(r.id.as_str(), r.endpoint.as_ref())?;
        let (cluster, attribute) = (r.cluster.as_str(), r.attribute.as_str());
        let (min, max) = (r.minimum_report_interval, r.maximum_report_interval);
        let change = r.reportable_change.unwrap_or(json!(0));
        c.zigbee()
            .configure_reporting(
                device.ieee,
                device.endpoint,
                cluster,
                attribute,
                min,
                max,
                change.clone(),
            )
            .await?;
        tracing::info!(
            "Configured reporting for '{}', '{cluster}.{attribute}'",
            device.name
        );
        c.zigbee().notify_devices_changed();
        Ok(json!({
            "id": r.id.0,
            "endpoint": r.endpoint.unwrap_or(Json::Null),
            "cluster": cluster,
            "attribute": attribute,
            "minimum_report_interval": min,
            "maximum_report_interval": max,
            "reportable_change": change,
        }))
    }

    /// `device/reporting/read`.
    pub(super) async fn read_reporting_request(&self, p: &Json) -> Result<Json> {
        let c = &self.app;
        let r: Read = parse(p)?;
        let device = self.device_ref(r.id.as_str(), r.endpoint.as_ref())?;
        let attributes: Vec<(String, u8)> = r
            .configs
            .iter()
            .map(|cfg| (cfg.attribute.0.clone(), cfg.direction))
            .collect();
        let configs = c
            .zigbee()
            .read_reporting_config(
                device.ieee,
                device.endpoint,
                r.cluster.as_str(),
                &attributes,
                r.manufacturer_code,
            )
            .await?;
        c.zigbee().notify_devices_changed();
        Ok(json!({
            "id": r.id.0,
            "endpoint": r.endpoint.unwrap_or(Json::Null),
            "cluster": r.cluster.0,
            "configs": configs,
        }))
    }
}
