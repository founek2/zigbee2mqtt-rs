//! Bindings and reporting requested through the bridge API (`device/bind`, `device/unbind`,
//! `device/binds/clear`, `device/reporting/*`).

use std::sync::Arc;

use anyhow::{Context, Result, anyhow, bail};
use serde_json::{Value as Json, json};

use super::Controller;
use super::request::ZclRequest;
use crate::database::DeviceRecord;
use crate::devices::{Action, Definition, ZclAction};
use crate::protocol::zcl::{self, cmd};
use crate::protocol::zdo;
use crate::types::Ieee;

/// The database record of a binding to a device endpoint (zigbee-herdsman's format).
fn bind_record(cluster: u16, target_ieee: &str, target_endpoint: u8) -> Json {
    json!({"cluster": cluster, "type": "endpoint", "deviceIeeeAddress": target_ieee, "endpointID": target_endpoint})
}

impl Controller {
    /// Cluster id of a cluster name (or number) of a device, its custom clusters included.
    pub fn resolve_cluster_of(&self, dev: &DeviceRecord, cluster: &str) -> Option<u16> {
        if let Ok(id) = cluster.parse::<u16>() {
            return Some(id);
        }
        let def = self.definition_for(dev);
        def.as_deref()
            .map(Definition::clusters)
            .unwrap_or_default()
            .resolve_cluster(cluster)
    }

    /// Binds (or unbinds) `endpoint/cluster` of a device to the endpoint of another device (or
    /// the coordinator) and records it in the database.
    pub async fn bind_endpoint(
        &self,
        ieee: &str,
        endpoint: u8,
        cluster: u16,
        target_ieee: &str,
        target_endpoint: u8,
        unbind: bool,
    ) -> Result<()> {
        let dev = self.device_snapshot(ieee)?;
        let source = dev.ieee()?;
        let target: Ieee = target_ieee.parse().context("target IEEE address")?;
        let zdo_cluster = if unbind {
            zdo::cluster::UNBIND_REQ
        } else {
            zdo::cluster::BIND_REQ
        };
        let rsp = self
            .zdo_request(dev.nwk_addr, zdo_cluster, |seq| {
                // bind and unbind requests share the layout
                zdo::bind_req(seq, source, endpoint, cluster, target, target_endpoint)
            })
            .await?;
        zdo::parse_status_rsp(&rsp).context(if unbind { "unbind" } else { "bind" })?;
        let record = bind_record(cluster, target_ieee, target_endpoint);
        self.update_device(ieee, |d| {
            let ep = d.endpoint_mut(endpoint);
            ep.binds.retain(|b| *b != record);
            if !unbind {
                ep.binds.push(record);
            }
        });
        Ok(())
    }

    /// Binds (or unbinds) `endpoint/cluster` of a device to a group and records it.
    pub async fn bind_group(
        &self,
        ieee: &str,
        endpoint: u8,
        cluster: u16,
        group: u16,
        unbind: bool,
    ) -> Result<()> {
        let dev = self.device_snapshot(ieee)?;
        let source = dev.ieee()?;
        let zdo_cluster = if unbind {
            zdo::cluster::UNBIND_REQ
        } else {
            zdo::cluster::BIND_REQ
        };
        let rsp = self
            .zdo_request(dev.nwk_addr, zdo_cluster, |seq| {
                zdo::bind_req_group(seq, source, endpoint, cluster, group)
            })
            .await?;
        zdo::parse_status_rsp(&rsp).context(if unbind { "unbind" } else { "bind" })?;
        let record = json!({"cluster": cluster, "type": "group", "groupID": group});
        self.update_device(ieee, |d| {
            let ep = d.endpoint_mut(endpoint);
            ep.binds.retain(|b| *b != record);
            if !unbind {
                ep.binds.push(record);
            }
        });
        Ok(())
    }

    /// Clear_All_Bindings_req: removes the bindings of a device to `eui64s`
    /// (`0xffffffffffffffff` = all) and forgets them in the database.
    pub async fn clear_binds(&self, ieee: &str, eui64s: &[String]) -> Result<()> {
        let dev = self.device_snapshot(ieee)?;
        let list = eui64s
            .iter()
            .map(|e| {
                e.parse::<Ieee>()
                    .map_err(|_| anyhow!("Invalid IEEE address '{e}'"))
            })
            .collect::<Result<Vec<_>>>()?;
        let rsp = self
            .zdo_request(dev.nwk_addr, zdo::cluster::CLEAR_ALL_BINDINGS_REQ, |seq| {
                zdo::clear_all_bindings_req(seq, &list)
            })
            .await?;
        zdo::parse_status_rsp(&rsp).context("clear all bindings")?;
        let all = list.iter().any(|e| e.0 == u64::MAX);
        self.update_device(ieee, |d| {
            for ep in d.endpoints.values_mut() {
                ep.binds.retain(|b| {
                    !all && !eui64s
                        .iter()
                        .any(|e| b["deviceIeeeAddress"].as_str() == Some(e.as_str()))
                });
            }
        });
        Ok(())
    }

    /// `device/reporting/configure`: binds the cluster to the coordinator, then configures
    /// reporting of the attribute (like zigbee2mqtt).
    #[expect(clippy::too_many_arguments, reason = "the fields of the request")]
    pub async fn configure_reporting(
        self: &Arc<Self>,
        ieee: &str,
        endpoint: u8,
        cluster: &str,
        attribute: &str,
        min: u16,
        max: u16,
        change: Json,
    ) -> Result<()> {
        let bind = ZclAction::Bind {
            endpoint: Some(endpoint),
            cluster: cluster.to_string(),
        };
        self.execute(ieee, &Action::Zcl(bind)).await?;
        let report = ZclAction::ConfigureReporting {
            endpoint: Some(endpoint),
            cluster: cluster.to_string(),
            attribute: attribute.to_string(),
            min,
            max,
            change,
        };
        self.execute(ieee, &Action::Zcl(report)).await
    }

    /// `device/reporting/read`: reads the reporting configuration of attributes and updates the
    /// configured reportings in the database. Returns the records (zigbee-herdsman's names).
    pub async fn read_reporting_config(
        &self,
        ieee: &str,
        endpoint: u8,
        cluster: &str,
        attributes: &[(String, u8)],
        manufacturer_code: Option<u16>,
    ) -> Result<Vec<Json>> {
        let dev = self.device_snapshot(ieee)?;
        let def = self.definition_for(&dev);
        let clusters = def.as_deref().map(Definition::clusters).unwrap_or_default();
        let cluster_id = clusters
            .resolve_cluster(cluster)
            .or_else(|| cluster.parse().ok())
            .ok_or_else(|| anyhow!("unknown cluster '{cluster}'"))?;
        let mut attribute_manufacturer = None;
        let records = attributes
            .iter()
            .map(|(name, direction)| {
                let id = match name.parse::<u16>() {
                    Ok(id) => id,
                    Err(_) => {
                        let (id, _, manuf) = clusters
                            .resolve_attribute(cluster_id, name)
                            .ok_or_else(|| anyhow!("unknown attribute '{name}'"))?;
                        attribute_manufacturer = attribute_manufacturer.or(manuf);
                        id
                    }
                };
                Ok((*direction, id))
            })
            .collect::<Result<Vec<_>>>()?;
        let manufacturer_code = manufacturer_code.or(attribute_manufacturer);
        let req = ZclRequest::global(
            dev.nwk_addr,
            endpoint,
            cluster_id,
            cmd::READ_REPORTING_CONFIG,
            zcl::encode_read_reporting_config(&records),
        )
        .manufacturer(manufacturer_code);
        let Some(f) = self.zcl_request(req).await? else {
            bail!("no response");
        };
        if f.header.command != cmd::READ_REPORTING_CONFIG_RSP {
            bail!(
                "read reporting configuration of {} failed",
                zcl::cluster_name(cluster_id)
            );
        }
        let configs = zcl::parse_read_reporting_config_response(&f.payload);
        self.update_device(ieee, |d| {
            let ep = d.endpoint_mut(endpoint);
            for c in configs.iter().filter(|c| c.status == 0 && c.direction == 0) {
                ep.configured_reportings.retain(|r| {
                    r["cluster"] != json!(cluster_id) || r["attrId"] != json!(c.attr_id)
                });
                if c.max.is_some_and(|m| m != 0xffff) {
                    ep.configured_reportings.push(json!({
                        "cluster": cluster_id, "attrId": c.attr_id, "minRepIntval": c.min,
                        "maxRepIntval": c.max, "repChange": c.change.clone().unwrap_or(json!(0)),
                    }));
                }
            }
        });
        Ok(configs
            .iter()
            .map(|c| {
                let mut v = json!({
                    "status": c.status, "direction": c.direction, "attrId": c.attr_id,
                    "dataType": c.data_type, "minRepIntval": c.min, "maxRepIntval": c.max,
                    "repChange": c.change, "timeout": c.timeout,
                });
                if let Some(m) = v.as_object_mut() {
                    m.retain(|_, v| !v.is_null());
                }
                v
            })
            .collect())
    }
}
