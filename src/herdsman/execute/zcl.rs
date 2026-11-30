//! ZCL requests: read / write / command / bind / configure reporting / cached attributes.

use std::sync::Arc;

use anyhow::{Context, Result, anyhow, bail};
use serde_json::{Map, Value as Json, json};

use crate::adapter::COORDINATOR_ENDPOINT;
use crate::database::DeviceRecord;
use crate::devices::{Definition, ZclAction};
use crate::herdsman::Controller;
use crate::herdsman::request::ZclRequest;
use crate::protocol::zcl::{self, Clusters, cmd};
use crate::protocol::zdo;
use crate::types::Ieee;

/// The device, cluster and endpoint a [`ZclAction`] addresses.
struct ZclTarget<'a> {
    ieee: &'a str,
    dev: DeviceRecord,
    def: Option<Arc<Definition>>,
    cluster: u16,
    cluster_name: &'a str,
    endpoint: u8,
    profile: u16,
}

impl ZclTarget<'_> {
    /// Cluster / attribute names known to the device (its custom clusters first).
    fn clusters(&self) -> Clusters<'_> {
        self.def
            .as_deref()
            .map(Definition::clusters)
            .unwrap_or_default()
    }
}

impl Controller {
    /// Sends one request; a read returns the values it got (by attribute name).
    pub(super) async fn execute_zcl(
        self: &Arc<Self>,
        ieee: &str,
        action: &ZclAction,
        profile: u16,
    ) -> Result<Map<String, Json>> {
        let t = self.zcl_target(ieee, action, profile)?;
        match action {
            ZclAction::Command {
                command,
                cluster_specific,
                payload,
                manufacturer_code,
                disable_response,
                ..
            } => {
                let req = ZclRequest {
                    nwk: t.dev.nwk_addr,
                    endpoint: t.endpoint,
                    cluster: t.cluster,
                    cluster_specific: *cluster_specific,
                    command: *command,
                    manufacturer_code: *manufacturer_code,
                    payload: payload.clone(),
                    wait: !disable_response,
                    profile,
                };
                self.zcl_request(req).await?;
            }
            ZclAction::SaveAttributes { data, .. } => {
                self.update_device(ieee, |d| {
                    d.endpoint_mut(t.endpoint)
                        .cache_attributes(t.cluster_name, data);
                });
            }
            ZclAction::Read {
                attributes,
                manufacturer_code,
                ..
            } => {
                return self.zcl_read(&t, attributes, *manufacturer_code).await;
            }
            ZclAction::Write {
                attributes,
                manufacturer_code,
                disable_response,
                ..
            } => {
                self.zcl_write(&t, attributes, *manufacturer_code, *disable_response)
                    .await?;
            }
            ZclAction::Bind { .. } => self.zcl_bind(&t).await?,
            ZclAction::ConfigureReporting {
                attribute,
                min,
                max,
                change,
                ..
            } => {
                self.zcl_configure_reporting(&t, attribute, *min, *max, change)
                    .await?;
            }
        }
        Ok(Map::new())
    }

    /// Resolves the device, cluster and endpoint a [`ZclAction`] is for.
    fn zcl_target<'a>(
        &self,
        ieee: &'a str,
        action: &'a ZclAction,
        profile: u16,
    ) -> Result<ZclTarget<'a>> {
        let dev = self.device_snapshot(ieee)?;
        let (cluster_name, endpoint) = action.target();
        let def = self.definition_for(&dev);
        let cluster = def
            .as_deref()
            .map(Definition::clusters)
            .unwrap_or_default()
            .resolve_cluster(cluster_name)
            .ok_or_else(|| anyhow!("unknown cluster '{cluster_name}'"))?;
        let endpoint = endpoint
            .or_else(|| dev.endpoint_with_input_cluster(cluster))
            .or_else(|| dev.ep_list.first().copied())
            .unwrap_or(1);
        Ok(ZclTarget {
            ieee,
            dev,
            def,
            cluster,
            cluster_name,
            endpoint,
            profile,
        })
    }

    /// Reads attributes; returns the values read (failures are reported only when all failed).
    async fn zcl_read(
        &self,
        t: &ZclTarget<'_>,
        attributes: &[String],
        manufacturer_code: Option<u16>,
    ) -> Result<Map<String, Json>> {
        let clusters = t.clusters();
        let resolved = attributes
            .iter()
            .map(|a| {
                clusters
                    .resolve_attribute(t.cluster, a)
                    .ok_or_else(|| anyhow!("unknown attribute '{a}'"))
            })
            .collect::<Result<Vec<_>>>()?;
        let ids: Vec<u16> = resolved.iter().map(|r| r.0).collect();
        let manufacturer_code = manufacturer_code.or_else(|| resolved.iter().find_map(|r| r.2));
        let req = ZclRequest::global(
            t.dev.nwk_addr,
            t.endpoint,
            t.cluster,
            cmd::READ,
            zcl::encode_read(&ids),
        )
        .manufacturer(manufacturer_code)
        .profile(t.profile);
        let mut values = Map::new();
        let Some(f) = self.zcl_request(req).await? else {
            return Ok(values);
        };
        let name = |id: u16| clusters.attribute_name(t.cluster, id, manufacturer_code);
        let mut failed = vec![];
        for (id, r) in zcl::parse_read_response(&f.payload) {
            match r {
                Ok(v) => {
                    values.insert(name(id), v);
                }
                Err(s) => failed.push(format!("{}={s:#04x}", name(id))),
            }
        }
        // read responses are processed as messages by the incoming path; report failures here
        if !failed.is_empty() && failed.len() == ids.len() {
            bail!("read {} failed: {}", t.cluster_name, failed.join(", "));
        }
        Ok(values)
    }

    async fn zcl_write(
        &self,
        t: &ZclTarget<'_>,
        attributes: &[(String, Option<u8>, Json)],
        manufacturer_code: Option<u16>,
        disable_response: bool,
    ) -> Result<()> {
        let clusters = t.clusters();
        let mut attribute_manufacturer = None;
        let attrs = attributes
            .iter()
            .map(|(name, dt, value)| {
                let (id, known_type, manuf) = clusters
                    .resolve_attribute(t.cluster, name)
                    .ok_or_else(|| anyhow!("unknown attribute '{name}'"))?;
                attribute_manufacturer = attribute_manufacturer.or(manuf);
                let dt = dt
                    .or(known_type)
                    .ok_or_else(|| anyhow!("data type of attribute '{name}' unknown"))?;
                Ok((id, dt, value.clone()))
            })
            .collect::<Result<Vec<_>>>()?;
        let command = if disable_response {
            cmd::WRITE_NO_RSP
        } else {
            cmd::WRITE
        };
        let req = ZclRequest::global(
            t.dev.nwk_addr,
            t.endpoint,
            t.cluster,
            command,
            zcl::encode_write(&attrs)?,
        )
        .manufacturer(manufacturer_code.or(attribute_manufacturer))
        .wait(!disable_response)
        .profile(t.profile);
        if let Some(f) = self.zcl_request(req).await?
            && f.header.command == cmd::WRITE_RSP
            && let Some(s) = zcl::parse_status_records(&f.payload)
                .into_iter()
                .find(|s| *s != 0)
        {
            bail!("write {} failed with status {s:#04x}", t.cluster_name);
        }
        Ok(())
    }

    /// Binds the cluster to the coordinator and records the binding.
    async fn zcl_bind(&self, t: &ZclTarget<'_>) -> Result<()> {
        let coordinator: Ieee = self
            .network
            .ieee
            .parse()
            .context("coordinator IEEE address")?;
        let device = t.dev.ieee()?;
        let rsp = self
            .zdo_request(t.dev.nwk_addr, zdo::cluster::BIND_REQ, |seq| {
                zdo::bind_req(
                    seq,
                    device,
                    t.endpoint,
                    t.cluster,
                    coordinator,
                    COORDINATOR_ENDPOINT,
                )
            })
            .await?;
        zdo::parse_status_rsp(&rsp).context("bind")?;
        let bind = json!({"cluster": t.cluster, "type": "endpoint", "deviceIeeeAddress": self.network.ieee, "endpointID": COORDINATOR_ENDPOINT});
        self.update_device(t.ieee, |d| {
            let ep = d.endpoint_mut(t.endpoint);
            if !ep.binds.contains(&bind) {
                ep.binds.push(bind);
            }
        });
        Ok(())
    }

    /// Configures reporting of an attribute and records the configuration.
    async fn zcl_configure_reporting(
        &self,
        t: &ZclTarget<'_>,
        attribute: &str,
        min: u16,
        max: u16,
        change: &Json,
    ) -> Result<()> {
        let (id, dt, manuf) = t
            .clusters()
            .resolve_attribute(t.cluster, attribute)
            .ok_or_else(|| anyhow!("unknown attribute '{attribute}'"))?;
        let dt = dt.ok_or_else(|| anyhow!("data type of attribute '{attribute}' unknown"))?;
        let payload = zcl::encode_configure_reporting(id, dt, min, max, change)?;
        let req = ZclRequest::global(
            t.dev.nwk_addr,
            t.endpoint,
            t.cluster,
            cmd::CONFIGURE_REPORTING,
            payload,
        )
        .manufacturer(manuf)
        .profile(t.profile);
        if let Some(f) = self.zcl_request(req).await?
            && let Some(s) = zcl::parse_status_records(&f.payload)
                .into_iter()
                .find(|s| *s != 0)
        {
            bail!(
                "configure reporting {}/{attribute} failed with status {s:#04x}",
                t.cluster_name
            );
        }
        let cluster = t.cluster;
        self.update_device(t.ieee, |d| {
            let ep = d.endpoint_mut(t.endpoint);
            ep.configured_reportings.retain(|r| r["cluster"] != json!(cluster) || r["attrId"] != json!(id));
            ep.configured_reportings.push(json!({"cluster": cluster, "attrId": id, "minRepIntval": min, "maxRepIntval": max, "repChange": change}));
        });
        Ok(())
    }
}
