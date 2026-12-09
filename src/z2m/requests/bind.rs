//! `bridge/request/device/bind`, `unbind` and `binds/clear` (zigbee2mqtt's bind extension).

use std::sync::Arc;

use serde_json::Value as Json;

use serde::{Deserialize, Serialize};

use super::Result;
use super::payload::{Loose, lenient};
use super::router::Request;
use crate::database::DeviceRecord;
use crate::types::{DEFAULT_BIND_GROUP_ID, DeviceType, Ieee};
use crate::z2m::Bridge;
use crate::z2m::error::ApiError;

/// Clusters bound when a request names none (zigbee2mqtt `CLUSTER_CANDIDATES`).
const CLUSTER_CANDIDATES: &[&str] = &[
    "genScenes",
    "genOnOff",
    "genLevelCtrl",
    "lightingColorCtrl",
    "closuresWindowCovering",
    "hvacThermostat",
    "msIlluminanceMeasurement",
    "msTemperatureMeasurement",
    "msRelativeHumidity",
    "msSoilMoisture",
    "msCO2",
];

/// zigbee2mqtt's default bind group (a group number, not a configured group).
const DEFAULT_BIND_GROUP: &str = "default_bind_group";

/// What a cluster is bound to.
enum Target {
    Device {
        ieee: Ieee,
        record: Arc<DeviceRecord>,
        name: String,
        endpoint: u8,
    },
    Group {
        id: u16,
        name: String,
    },
}

/// `device/bind`.
#[derive(Deserialize)]
pub(super) struct BindRequest {
    from: Loose<String>,
    /// a device, the coordinator, a group name, or a group ID (a number)
    to: Json,
    #[serde(default)]
    from_endpoint: Option<Json>,
    #[serde(default)]
    to_endpoint: Option<Json>,
    #[serde(default)]
    clusters: Option<Vec<Json>>,
    #[serde(default, deserialize_with = "lenient")]
    skip_disable_reporting: bool,
}

/// `device/unbind`: the payload of `device/bind`.
#[derive(Deserialize)]
#[serde(transparent)]
pub(super) struct Unbind(BindRequest);

/// `device/binds/clear`: `{target, ieee_list?}`.
#[derive(Deserialize)]
pub(super) struct ClearBinds {
    target: String,
    #[serde(default)]
    ieee_list: Option<Vec<Json>>,
}

/// `device/bind`, `device/unbind`: the request's source and target as it named them, the clusters
/// bound and those that failed.
#[derive(Serialize)]
pub(super) struct BindResponse {
    from: String,
    from_endpoint: Json,
    to: Json,
    #[serde(skip_serializing_if = "Option::is_none")]
    to_endpoint: Option<Json>,
    clusters: Vec<String>,
    failed: Vec<String>,
}

impl BindResponse {
    /// zigbee2mqtt answers with the request's keys, `from_endpoint` `default` when not given.
    fn new(r: BindRequest, clusters: Vec<String>, failed: Vec<String>) -> Self {
        Self {
            from: r.from.0,
            from_endpoint: r.from_endpoint.unwrap_or_else(|| Json::from("default")),
            to: r.to,
            to_endpoint: r.to_endpoint,
            clusters,
            failed,
        }
    }
}

#[derive(Serialize)]
pub(super) struct ClearedBinds {
    target: String,
    ieee_list: Vec<String>,
}

/// A string or number as text (cluster names, a bind target).
fn text(v: &Json) -> Option<String> {
    match v {
        Json::String(s) => Some(s.clone()),
        Json::Number(n) => Some(n.to_string()),
        _ => None,
    }
}

fn supports(dev: &DeviceRecord, endpoint: u8, cluster: u16, input: bool) -> bool {
    dev.endpoint(endpoint).is_some_and(|e| {
        if input {
            e.in_cluster_list.contains(&cluster)
        } else {
            e.out_cluster_list.contains(&cluster)
        }
    })
}

/// zigbee2mqtt: a cluster is bound when the source has it and the target is a group (`None`) or
/// the coordinator, or the target endpoint has the matching cluster on the other side.
fn should_bind(
    source: &DeviceRecord,
    source_ep: u8,
    target: Option<(&DeviceRecord, u8)>,
    cluster: u16,
) -> bool {
    let source_valid =
        supports(source, source_ep, cluster, true) || supports(source, source_ep, cluster, false);
    let Some((target, target_ep)) = target else {
        return source_valid;
    };
    let any_cluster_valid = target.device_type == DeviceType::Coordinator;
    let matching = (supports(target, target_ep, cluster, true)
        && supports(source, source_ep, cluster, false))
        || (supports(source, source_ep, cluster, true)
            && supports(target, target_ep, cluster, false));
    source_valid && (any_cluster_valid || matching)
}

impl Request for BindRequest {
    type Response = BindResponse;

    async fn handle(self, b: &Bridge) -> Result<BindResponse> {
        b.bind_request(self, false).await
    }
}

impl Request for Unbind {
    type Response = BindResponse;

    async fn handle(self, b: &Bridge) -> Result<BindResponse> {
        b.bind_request(self.0, true).await
    }
}

impl Request for ClearBinds {
    type Response = ClearedBinds;

    async fn handle(self, b: &Bridge) -> Result<ClearedBinds> {
        let ieee = b.device_by_name(&self.target)?;
        let list: Vec<String> = match self.ieee_list.as_deref() {
            Some(l) if !l.is_empty() => l
                .iter()
                .filter_map(|e| e.as_str().map(String::from))
                .collect(),
            _ => vec!["0xffffffffffffffff".into()],
        };
        b.app.zigbee().clear_binds(ieee, &list).await?;
        b.app.zigbee().notify_devices_changed();
        Ok(ClearedBinds {
            target: self.target,
            ieee_list: list,
        })
    }
}

impl Bridge {
    /// `device/bind` / `device/unbind`.
    async fn bind_request(&self, r: BindRequest, unbind: bool) -> Result<BindResponse> {
        let c = &self.app;
        let verb = if unbind { "unbind" } else { "bind" };
        let from = r.from.as_str();
        let to_text = text(&r.to).ok_or(ApiError::InvalidPayload)?;
        let source = self
            .device_ref(from, r.from_endpoint.as_ref())
            .map_err(|e| match e {
                ApiError::DeviceNotFound(_) => ApiError::SourceNotFound(from.into()),
                e => e,
            })?;
        let (source_ieee, source_name, source_ep) = (source.ieee, &source.name, source.endpoint);
        let source = &source.record;
        let target = self.bind_target(&r.to, &to_text, r.to_endpoint.as_ref())?;
        let target_name = match &target {
            Target::Device { name, .. } | Target::Group { name, .. } => name.clone(),
        };
        let requested: Vec<String> = match &r.clusters {
            Some(list) => list.iter().filter_map(text).collect(),
            None => CLUSTER_CANDIDATES.iter().map(ToString::to_string).collect(),
        };
        let (mut bound, mut failed) = (vec![], vec![]);
        for name in &requested {
            let Some(cluster) = c.zigbee().resolve_cluster_of(source, name) else {
                failed.push(name.clone());
                continue;
            };
            let result = match &target {
                Target::Device {
                    ieee,
                    record,
                    endpoint,
                    ..
                } => {
                    if !should_bind(source, source_ep, Some((record, *endpoint)), cluster) {
                        continue;
                    }
                    c.zigbee()
                        .bind_endpoint(source_ieee, source_ep, cluster, *ieee, *endpoint, unbind)
                        .await
                }
                Target::Group { id, .. } => {
                    if !should_bind(source, source_ep, None, cluster) {
                        continue;
                    }
                    c.zigbee()
                        .bind_group(source_ieee, source_ep, cluster, *id, unbind)
                        .await
                }
            };
            match result {
                Ok(()) => {
                    tracing::info!(
                        "Successfully {} cluster '{name}' from '{source_name}' to '{target_name}'",
                        if unbind { "unbound" } else { "bound" }
                    );
                    bound.push(name.clone());
                }
                Err(e) => {
                    tracing::error!(
                        "Failed to {verb} cluster '{name}' from '{source_name}' to '{target_name}' ({e:#})"
                    );
                    failed.push(name.clone());
                }
            }
        }
        let to_coordinator =
            matches!(&target, Target::Device { record, .. } if record.is_coordinator());
        if unbind && to_coordinator && !r.skip_disable_reporting {
            self.disable_reportings(source_ieee, source_ep, &bound)
                .await;
        }
        c.zigbee().notify_devices_changed();
        if bound.is_empty() {
            if failed.is_empty() {
                return Err(ApiError::NothingToBind(verb));
            }
            return Err(ApiError::BindFailed(verb));
        }
        Ok(BindResponse::new(r, bound, failed))
    }

    /// The target of a bind request: a group (its ID, name, or `default_bind_group`), the
    /// coordinator or a device endpoint.
    fn bind_target(&self, to: &Json, to_text: &str, to_endpoint: Option<&Json>) -> Result<Target> {
        let c = &self.app;
        let missing = || ApiError::TargetNotFound(to_text.into());
        if to_text == DEFAULT_BIND_GROUP {
            return Ok(Target::Group {
                id: DEFAULT_BIND_GROUP_ID,
                name: DEFAULT_BIND_GROUP.into(),
            });
        }
        // a number is a group ID, configured or not (zigbee2mqtt `group_number`)
        if let Some(id) = to.as_u64() {
            let id = u16::try_from(id).map_err(|_| missing())?;
            return Ok(Target::Group {
                id,
                name: c.group_name(id),
            });
        }
        let ieee = if to_text.eq_ignore_ascii_case("coordinator") {
            c.zigbee()
                .devices()
                .into_iter()
                .find(|d| d.is_coordinator())
                .map(|d| d.ieee_addr)
        } else {
            c.resolve_device(to_text)
        };
        let Some(ieee) = ieee else {
            let id = c.resolve_group(to_text).ok_or_else(missing)?;
            return Ok(Target::Group {
                id,
                name: c.group_name(id),
            });
        };
        let record = c.zigbee().device(ieee).ok_or_else(missing)?;
        let name = c.display_name(&record);
        let endpoint = self.resolve_endpoint(&record, &name, to_endpoint)?;
        Ok(Target::Device {
            ieee,
            record,
            name,
            endpoint,
        })
    }

    /// After unbinding from the coordinator: reports of the unbound clusters are not needed any
    /// more (maximum interval 0xffff disables them).
    async fn disable_reportings(&self, ieee: Ieee, endpoint: u8, clusters: &[String]) {
        let c = &self.app;
        let Some(dev) = c.zigbee().device(ieee) else {
            return;
        };
        for name in clusters {
            let Some(cluster) = c.zigbee().resolve_cluster_of(&dev, name) else {
                continue;
            };
            let attributes: Vec<String> = dev
                .endpoint(endpoint)
                .into_iter()
                .flat_map(|e| &e.configured_reportings)
                .filter(|r| r.cluster == cluster)
                .map(|r| crate::protocol::zcl::attribute_name(cluster, r.attribute))
                .collect();
            for attribute in attributes {
                let report = crate::devices::ZclAction::ConfigureReporting {
                    endpoint: Some(endpoint),
                    cluster: name.clone(),
                    attribute: attribute.clone(),
                    min: 0,
                    max: 0xffff,
                    change: Json::from(0),
                };
                if let Err(e) = c
                    .zigbee()
                    .execute(ieee, &crate::devices::Action::Zcl(report))
                    .await
                {
                    tracing::warn!("Failed to disable reporting of '{name}/{attribute}': {e:#}");
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::database::EndpointRecord;
    use crate::z2m::requests::payload::parse;

    /// zigbee2mqtt bind.ts: `from` / `to` as the request gave them, `to_endpoint` left out when
    /// not given.
    #[test]
    fn bind_response_echoes_the_request() {
        let r: BindRequest = parse(&json!({"from": "0x00124b0000000001", "to": 5})).unwrap();
        let response = BindResponse::new(r, vec!["genOnOff".into()], vec!["genLevelCtrl".into()]);
        assert_eq!(
            serde_json::to_value(response).unwrap(),
            json!({"from": "0x00124b0000000001", "from_endpoint": "default", "to": 5,
                   "clusters": ["genOnOff"], "failed": ["genLevelCtrl"]})
        );
    }

    fn device(device_type: DeviceType, input: &[u16], output: &[u16]) -> DeviceRecord {
        let mut d = DeviceRecord {
            device_type,
            ep_list: vec![1],
            ..Default::default()
        };
        d.endpoints.insert(
            1,
            EndpointRecord {
                ep_id: 1,
                in_cluster_list: input.to_vec(),
                out_cluster_list: output.to_vec(),
                ..Default::default()
            },
        );
        d
    }

    #[test]
    fn clusters_bound_like_zigbee2mqtt() {
        let remote = device(DeviceType::EndDevice, &[0x0000], &[0x0006, 0x0008]);
        let bulb = device(DeviceType::Router, &[0x0006, 0x0300], &[]);
        let coordinator = device(DeviceType::Coordinator, &[], &[]);
        let (bulb, coordinator) = (Some((&bulb, 1)), Some((&coordinator, 1)));
        assert!(
            should_bind(&remote, 1, bulb, 0x0006),
            "matching output -> input"
        );
        assert!(
            !should_bind(&remote, 1, bulb, 0x0008),
            "target lacks the cluster"
        );
        assert!(
            !should_bind(&remote, 1, bulb, 0x0300),
            "source lacks the cluster"
        );
        assert!(
            should_bind(&remote, 1, coordinator, 0x0008),
            "any cluster to the coordinator"
        );
        assert!(!should_bind(&remote, 1, coordinator, 0x0300));
        assert!(
            should_bind(&remote, 1, None, 0x0008),
            "any cluster of the source to a group"
        );
        assert!(!should_bind(&remote, 1, None, 0x0300));
    }
}
