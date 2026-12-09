//! `bridge/request/device/reporting/configure` and `reporting/read`.

use serde::{Deserialize, Serialize};
use serde_json::Value as Json;

use super::Result;
use super::payload::{Loose, lenient};
use super::router::Request;
use crate::z2m::Bridge;

/// `device/reporting/configure`.
#[derive(Deserialize)]
pub(super) struct Configure {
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
/// manufacturer_code?}`.
#[derive(Deserialize)]
pub(super) struct Read {
    id: Loose<String>,
    #[serde(default)]
    endpoint: Option<Json>,
    cluster: Loose<String>,
    configs: Vec<ReadConfig>,
    #[serde(default, deserialize_with = "lenient")]
    manufacturer_code: Option<u16>,
}

#[derive(Deserialize)]
struct ReadConfig {
    attribute: Loose<String>,
    #[serde(default, deserialize_with = "lenient")]
    direction: u8,
}

/// `device/reporting/configure`: the request's values (`endpoint` and `reportable_change` when it
/// gave them).
#[derive(Serialize)]
pub(super) struct Configured {
    id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    endpoint: Option<Json>,
    cluster: String,
    attribute: String,
    minimum_report_interval: u16,
    maximum_report_interval: u16,
    #[serde(skip_serializing_if = "Option::is_none")]
    reportable_change: Option<Json>,
}

/// `device/reporting/read`: the configurations read.
#[derive(Serialize)]
pub(super) struct ReadResponse {
    id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    endpoint: Option<Json>,
    cluster: String,
    configs: Vec<Json>,
    #[serde(skip_serializing_if = "Option::is_none")]
    manufacturer_code: Option<u16>,
}

impl Request for Configure {
    type Response = Configured;

    async fn handle(self, b: &Bridge) -> Result<Configured> {
        let (c, r) = (&b.app, self);
        let device = b.device_ref(r.id.as_str(), r.endpoint.as_ref())?;
        let (cluster, attribute) = (r.cluster.as_str(), r.attribute.as_str());
        let (min, max) = (r.minimum_report_interval, r.maximum_report_interval);
        let change = r.reportable_change.clone().unwrap_or_else(|| Json::from(0));
        c.zigbee()
            .configure_reporting(
                device.ieee,
                device.endpoint,
                cluster,
                attribute,
                min,
                max,
                change,
            )
            .await?;
        tracing::info!(
            "Configured reporting for '{}', '{cluster}.{attribute}'",
            device.name
        );
        c.zigbee().notify_devices_changed();
        Ok(r.into())
    }
}

impl From<Configure> for Configured {
    fn from(r: Configure) -> Self {
        Self {
            id: r.id.0,
            endpoint: r.endpoint,
            cluster: r.cluster.0,
            attribute: r.attribute.0,
            minimum_report_interval: r.minimum_report_interval,
            maximum_report_interval: r.maximum_report_interval,
            reportable_change: r.reportable_change,
        }
    }
}

impl Request for Read {
    type Response = ReadResponse;

    async fn handle(self, b: &Bridge) -> Result<ReadResponse> {
        let (c, r) = (&b.app, self);
        let device = b.device_ref(r.id.as_str(), r.endpoint.as_ref())?;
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
        Ok(ReadResponse {
            id: r.id.0,
            endpoint: r.endpoint,
            cluster: r.cluster.0,
            configs,
            // `if (message.manufacturer_code)`
            manufacturer_code: r.manufacturer_code.filter(|code| *code != 0),
        })
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::z2m::requests::payload::parse;

    /// zigbee2mqtt bridge.ts `deviceReportingConfigure`: the request's values, `undefined` ones
    /// left out.
    #[test]
    fn configure_response_echoes_the_request() {
        let r: Configure = parse(
            &json!({"id": "plug", "cluster": "genOnOff", "attribute": "onOff",
            "minimum_report_interval": 0, "maximum_report_interval": 3600}),
        )
        .unwrap();
        assert_eq!(
            serde_json::to_value(Configured::from(r)).unwrap(),
            json!({"id": "plug", "cluster": "genOnOff", "attribute": "onOff",
                   "minimum_report_interval": 0, "maximum_report_interval": 3600})
        );
    }

    /// zigbee2mqtt reads `message.manufacturer_code`, not `manufacturerCode`.
    #[test]
    fn read_takes_the_manufacturer_code() {
        let read = |key: &str| -> Read {
            parse(&json!({"id": "plug", "endpoint": 1, "cluster": "genOnOff",
                "configs": [{"attribute": "onOff"}], key: 4447}))
            .unwrap()
        };
        assert_eq!(read("manufacturer_code").manufacturer_code, Some(4447));
        assert_eq!(read("manufacturerCode").manufacturer_code, None);
    }
}
