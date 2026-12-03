//! `bridge/request/device/bind`, `unbind`, `binds/clear` and `reporting/*` (zigbee2mqtt's bind
//! extension and bridge requests).

use anyhow::{Result, anyhow, bail};
use serde_json::{Value as Json, json};

use super::Bridge;
use crate::database::DeviceRecord;
use crate::types::DeviceType;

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
const DEFAULT_BIND_GROUP_ID: u16 = 901;

/// What a cluster is bound to.
enum Target {
    Device {
        ieee: String,
        record: Box<DeviceRecord>,
        name: String,
        endpoint: u8,
    },
    Group {
        id: u16,
        name: String,
    },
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

/// A string or number field as text.
fn text(v: &Json) -> Option<String> {
    match v {
        Json::String(s) => Some(s.clone()),
        Json::Number(n) => Some(n.to_string()),
        _ => None,
    }
}

impl Bridge {
    /// Resolves an endpoint key (number, number as text, endpoint name, `default` or none) of a device.
    pub(super) fn resolve_endpoint(
        &self,
        dev: &DeviceRecord,
        name: &str,
        key: Option<&Json>,
    ) -> Result<u8> {
        let key = key.filter(|k| !k.is_null()).and_then(text);
        let def = self.controller.definition_for(dev);
        let named = |n: &str| {
            def.as_ref().and_then(|d| {
                d.endpoints
                    .map
                    .iter()
                    .find(|(k, _)| k == n)
                    .map(|(_, e)| *e)
            })
        };
        let endpoint = match key.as_deref() {
            None | Some("default") => named("default").or_else(|| dev.ep_list.first().copied()),
            Some(k) => k.parse::<u8>().ok().or_else(|| named(k)),
        };
        endpoint
            .filter(|e| dev.ep_list.contains(e) || dev.endpoint(*e).is_some())
            .ok_or_else(|| {
                anyhow!(
                    "Device '{name}' does not have endpoint '{}'",
                    key.as_deref().unwrap_or("default")
                )
            })
    }

    /// `device/bind` / `device/unbind`.
    pub(super) async fn bind_request(&self, p: &Json, unbind: bool) -> Result<Json> {
        let c = &self.controller;
        let verb = if unbind { "unbind" } else { "bind" };
        let from = p
            .get("from")
            .and_then(text)
            .ok_or_else(|| anyhow!("Invalid payload"))?;
        let to = p.get("to").ok_or_else(|| anyhow!("Invalid payload"))?;
        let source_ieee = c
            .resolve_device(&from)
            .map_err(|_| anyhow!("Source device '{from}' does not exist"))?;
        let source = c
            .device(&source_ieee)
            .ok_or_else(|| anyhow!("Source device '{from}' does not exist"))?;
        let source_name = c.friendly_name(&source_ieee);
        let to_text = text(to).ok_or_else(|| anyhow!("Invalid payload"))?;
        let source_ep = self.resolve_endpoint(&source, &source_name, p.get("from_endpoint"))?;
        let target = self.bind_target(to, &to_text, p.get("to_endpoint"))?;
        let target_name = match &target {
            Target::Device { name, .. } | Target::Group { name, .. } => name.clone(),
        };
        let requested: Vec<String> = match p.get("clusters").and_then(Json::as_array) {
            Some(list) => list.iter().filter_map(text).collect(),
            None => CLUSTER_CANDIDATES.iter().map(ToString::to_string).collect(),
        };
        let skip_disable_reporting = p
            .get("skip_disable_reporting")
            .and_then(Json::as_bool)
            .unwrap_or(false);
        let (mut bound, mut failed) = (vec![], vec![]);
        for name in &requested {
            let Some(cluster) = c.resolve_cluster_of(&source, name) else {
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
                    if !should_bind(&source, source_ep, Some((record, *endpoint)), cluster) {
                        continue;
                    }
                    c.bind_endpoint(&source_ieee, source_ep, cluster, ieee, *endpoint, unbind)
                        .await
                }
                Target::Group { id, .. } => {
                    if !should_bind(&source, source_ep, None, cluster) {
                        continue;
                    }
                    c.bind_group(&source_ieee, source_ep, cluster, *id, unbind)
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
        if unbind && to_coordinator && !skip_disable_reporting {
            self.disable_reportings(&source_ieee, source_ep, &bound)
                .await;
        }
        c.notify_devices_changed();
        if bound.is_empty() {
            if failed.is_empty() {
                bail!("Nothing to {verb}");
            }
            bail!("Failed to {verb}");
        }
        Ok(json!({
            "from": source_name,
            "from_endpoint": p.get("from_endpoint").cloned().unwrap_or(json!("default")),
            "to": to,
            "to_endpoint": p.get("to_endpoint").cloned().unwrap_or(Json::Null),
            "clusters": bound,
            "failed": failed,
        }))
    }

    /// The target of a bind request: a group (its ID, name, or `default_bind_group`), the
    /// coordinator or a device endpoint.
    fn bind_target(&self, to: &Json, to_text: &str, to_endpoint: Option<&Json>) -> Result<Target> {
        let c = &self.controller;
        let missing = || anyhow!("Target device or group '{to_text}' does not exist");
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
            c.devices()
                .into_iter()
                .find(DeviceRecord::is_coordinator)
                .map(|d| d.ieee_addr)
        } else {
            c.resolve_device(to_text).ok()
        };
        let Some(ieee) = ieee else {
            let id = c.resolve_group(to_text).map_err(|_| missing())?;
            return Ok(Target::Group {
                id,
                name: c.group_name(id),
            });
        };
        let record = c.device(&ieee).ok_or_else(missing)?;
        let name = if record.is_coordinator() {
            "Coordinator".to_string()
        } else {
            c.friendly_name(&ieee)
        };
        let endpoint = self.resolve_endpoint(&record, &name, to_endpoint)?;
        Ok(Target::Device {
            ieee,
            record: Box::new(record),
            name,
            endpoint,
        })
    }

    /// After unbinding from the coordinator: reports of the unbound clusters are not needed any
    /// more (maximum interval 0xffff disables them).
    async fn disable_reportings(&self, ieee: &str, endpoint: u8, clusters: &[String]) {
        let c = &self.controller;
        let Some(dev) = c.device(ieee) else { return };
        for name in clusters {
            let Some(cluster) = c.resolve_cluster_of(&dev, name) else {
                continue;
            };
            let attributes: Vec<String> = dev
                .endpoint(endpoint)
                .into_iter()
                .flat_map(|e| &e.configured_reportings)
                .filter(|r| r["cluster"] == json!(cluster))
                .filter_map(|r| r["attrId"].as_u64().and_then(|a| u16::try_from(a).ok()))
                .map(|a| crate::protocol::zcl::attribute_name(cluster, a))
                .collect();
            for attribute in attributes {
                let report = crate::devices::ZclAction::ConfigureReporting {
                    endpoint: Some(endpoint),
                    cluster: name.clone(),
                    attribute: attribute.clone(),
                    min: 0,
                    max: 0xffff,
                    change: json!(0),
                };
                if let Err(e) = c.execute(ieee, &crate::devices::Action::Zcl(report)).await {
                    tracing::warn!("Failed to disable reporting of '{name}/{attribute}': {e:#}");
                }
            }
        }
    }

    /// `device/binds/clear`: `{target, ieee_list?}`.
    pub(super) async fn clear_binds_request(&self, p: &Json) -> Result<Json> {
        let c = &self.controller;
        let target = p
            .get("target")
            .and_then(Json::as_str)
            .ok_or_else(|| anyhow!("Invalid payload"))?;
        let ieee = c.resolve_device(target)?;
        let list: Vec<String> = match p.get("ieee_list").and_then(Json::as_array) {
            Some(l) if !l.is_empty() => l
                .iter()
                .filter_map(|e| e.as_str().map(String::from))
                .collect(),
            _ => vec!["0xffffffffffffffff".into()],
        };
        c.clear_binds(&ieee, &list).await?;
        c.notify_devices_changed();
        Ok(json!({"target": target, "ieee_list": list}))
    }

    /// `device/reporting/configure`.
    pub(super) async fn configure_reporting_request(&self, p: &Json) -> Result<Json> {
        let c = &self.controller;
        let id = p
            .get("id")
            .and_then(text)
            .ok_or_else(|| anyhow!("Invalid payload"))?;
        let ieee = c.resolve_device(&id)?;
        let dev = c
            .device(&ieee)
            .ok_or_else(|| anyhow!("Device '{id}' does not exist"))?;
        let name = c.friendly_name(&ieee);
        let endpoint = self.resolve_endpoint(&dev, &name, p.get("endpoint"))?;
        let cluster = p
            .get("cluster")
            .and_then(text)
            .ok_or_else(|| anyhow!("Invalid payload"))?;
        let attribute = p
            .get("attribute")
            .and_then(text)
            .ok_or_else(|| anyhow!("Invalid payload"))?;
        let interval = |key: &str| -> Result<u16> {
            p.get(key)
                .and_then(Json::as_u64)
                .and_then(|v| u16::try_from(v).ok())
                .ok_or_else(|| anyhow!("Invalid payload"))
        };
        let min = interval("minimum_report_interval")?;
        let max = interval("maximum_report_interval")?;
        let change = p.get("reportable_change").cloned().unwrap_or(json!(0));
        c.configure_reporting(
            &ieee,
            endpoint,
            &cluster,
            &attribute,
            min,
            max,
            change.clone(),
        )
        .await?;
        tracing::info!("Configured reporting for '{name}', '{cluster}.{attribute}'");
        c.notify_devices_changed();
        Ok(json!({
            "id": id,
            "endpoint": p["endpoint"],
            "cluster": cluster,
            "attribute": attribute,
            "minimum_report_interval": min,
            "maximum_report_interval": max,
            "reportable_change": change,
        }))
    }

    /// `device/reporting/read`: `{id, endpoint, cluster, configs: [{attribute, direction?}],
    /// manufacturerCode?}`.
    pub(super) async fn read_reporting_request(&self, p: &Json) -> Result<Json> {
        let c = &self.controller;
        let id = p
            .get("id")
            .and_then(text)
            .ok_or_else(|| anyhow!("Invalid payload"))?;
        let ieee = c.resolve_device(&id)?;
        let dev = c
            .device(&ieee)
            .ok_or_else(|| anyhow!("Device '{id}' does not exist"))?;
        let name = c.friendly_name(&ieee);
        let endpoint = self.resolve_endpoint(&dev, &name, p.get("endpoint"))?;
        let cluster = p
            .get("cluster")
            .and_then(text)
            .ok_or_else(|| anyhow!("Invalid payload"))?;
        let attributes: Vec<(String, u8)> = p
            .get("configs")
            .and_then(Json::as_array)
            .ok_or_else(|| anyhow!("Invalid payload"))?
            .iter()
            .map(|cfg| {
                let attribute = cfg
                    .get("attribute")
                    .and_then(text)
                    .ok_or_else(|| anyhow!("Invalid payload"))?;
                let direction = cfg
                    .get("direction")
                    .and_then(Json::as_u64)
                    .and_then(|d| u8::try_from(d).ok())
                    .unwrap_or(0);
                Ok((attribute, direction))
            })
            .collect::<Result<_>>()?;
        let manufacturer_code = p
            .get("manufacturerCode")
            .and_then(Json::as_u64)
            .and_then(|m| u16::try_from(m).ok());
        let configs = c
            .read_reporting_config(&ieee, endpoint, &cluster, &attributes, manufacturer_code)
            .await?;
        c.notify_devices_changed();
        Ok(json!({
            "id": id,
            "endpoint": p["endpoint"],
            "cluster": cluster,
            "configs": configs,
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::database::EndpointRecord;

    fn device(device_type: DeviceType, input: &[u16], output: &[u16]) -> DeviceRecord {
        let mut d = DeviceRecord {
            device_type,
            ep_list: vec![1],
            ..Default::default()
        };
        d.endpoints.insert(
            "1".into(),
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
