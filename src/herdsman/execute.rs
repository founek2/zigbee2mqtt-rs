//! Executes the [`Action`]s produced by converters, configure steps and polls.

use std::sync::Arc;
use std::time::Duration;

use anyhow::{Context, Result, anyhow, bail};
use futures::future::BoxFuture;
use serde_json::{Value as Json, json};

use super::Controller;
use super::request::ZclRequest;
use crate::adapter::COORDINATOR_ENDPOINT;
use crate::devices::{Action, Definition, ZclAction};
use crate::protocol::zcl::{self, cmd};
use crate::protocol::zdo;
use crate::types::Ieee;

impl Controller {
    /// Executes one action produced by a converter / configure / poll.
    pub async fn execute(self: &Arc<Self>, ieee: &str, action: &Action) -> Result<()> {
        self.execute_boxed(ieee, action).await
    }

    /// [`Self::execute`] as a named boxed future: `Optional` / `Delayed` recurse.
    fn execute_boxed<'a>(
        self: &'a Arc<Self>,
        ieee: &'a str,
        action: &'a Action,
    ) -> BoxFuture<'a, Result<()>> {
        Box::pin(async move {
            match action {
                Action::Zcl(zcl) => self.execute_zcl(ieee, zcl).await,
                Action::Optional(inner) => {
                    if let Err(e) = self.execute_boxed(ieee, inner).await {
                        tracing::debug!("{ieee}: optional step failed: {e:#}");
                    }
                    Ok(())
                }
                Action::Delayed { ms, action } => {
                    let (this, ieee, action, ms) =
                        (self.clone(), ieee.to_string(), (**action).clone(), *ms);
                    tokio::spawn(async move {
                        tokio::time::sleep(Duration::from_millis(ms)).await;
                        if let Err(e) = this.execute_boxed(&ieee, &action).await {
                            tracing::warn!("{ieee}: delayed step failed: {e:#}");
                        }
                    });
                    Ok(())
                }
                Action::SetDeviceField {
                    field,
                    value,
                    only_if,
                } => self
                    .update_device(ieee, |d| {
                        if field == "powerSource" {
                            let current =
                                d.power_source.clone().unwrap_or_else(|| "Unknown".into());
                            if only_if
                                .as_ref()
                                .is_none_or(|o| o.as_str() == Some(current.as_str()))
                            {
                                d.power_source = value.as_str().map(String::from);
                            }
                        } else {
                            let current = d.extra.get(field).cloned().unwrap_or(Json::Null);
                            if only_if.as_ref().is_none_or(|o| *o == current) {
                                d.extra.insert(field.clone(), value.clone());
                            }
                        }
                    })
                    .ok_or_else(|| anyhow!("device {ieee} not found")),
            }
        })
    }

    async fn execute_zcl(self: &Arc<Self>, ieee: &str, action: &ZclAction) -> Result<()> {
        let dev = self.device_snapshot(ieee)?;
        let (cluster_name, endpoint) = action.target();
        let def = self.definition_for(&dev);
        let clusters = def.as_deref().map(Definition::clusters).unwrap_or_default();
        let cluster = clusters
            .resolve_cluster(cluster_name)
            .ok_or_else(|| anyhow!("unknown cluster '{cluster_name}'"))?;
        let endpoint = endpoint
            .or_else(|| dev.endpoint_with_input_cluster(cluster))
            .or_else(|| dev.ep_list.first().copied())
            .unwrap_or(1);
        let nwk = dev.nwk_addr;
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
                    nwk,
                    endpoint,
                    cluster,
                    cluster_specific: *cluster_specific,
                    command: *command,
                    manufacturer_code: *manufacturer_code,
                    payload: payload.clone(),
                    wait: !disable_response,
                };
                self.zcl_request(req).await?;
            }
            ZclAction::SaveAttributes { data, .. } => {
                self.update_device(ieee, |d| {
                    d.endpoint_mut(endpoint)
                        .cache_attributes(cluster_name, data)
                });
            }
            ZclAction::Read {
                attributes,
                manufacturer_code,
                ..
            } => {
                let resolved = attributes
                    .iter()
                    .map(|a| {
                        clusters
                            .resolve_attribute(cluster, a)
                            .ok_or_else(|| anyhow!("unknown attribute '{a}'"))
                    })
                    .collect::<Result<Vec<_>>>()?;
                let ids: Vec<u16> = resolved.iter().map(|r| r.0).collect();
                let manufacturer_code =
                    manufacturer_code.or_else(|| resolved.iter().find_map(|r| r.2));
                let req =
                    ZclRequest::global(nwk, endpoint, cluster, cmd::READ, zcl::encode_read(&ids))
                        .manufacturer(manufacturer_code);
                if let Some(f) = self.zcl_request(req).await? {
                    // read responses are processed as messages by the incoming path; report failures here
                    let failed: Vec<_> = zcl::parse_read_response(&f.payload)
                        .into_iter()
                        .filter_map(|(id, r)| {
                            r.err().map(|s| {
                                format!(
                                    "{}={s:#04x}",
                                    clusters.attribute_name(cluster, id, manufacturer_code)
                                )
                            })
                        })
                        .collect();
                    if !failed.is_empty() && failed.len() == ids.len() {
                        bail!("read {cluster_name} failed: {}", failed.join(", "));
                    }
                }
            }
            ZclAction::Write {
                attributes,
                manufacturer_code,
                disable_response,
                ..
            } => {
                let mut attribute_manufacturer = None;
                let attrs = attributes
                    .iter()
                    .map(|(name, dt, value)| {
                        let (id, known_type, manuf) = clusters
                            .resolve_attribute(cluster, name)
                            .ok_or_else(|| anyhow!("unknown attribute '{name}'"))?;
                        attribute_manufacturer = attribute_manufacturer.or(manuf);
                        let dt = dt
                            .or(known_type)
                            .ok_or_else(|| anyhow!("data type of attribute '{name}' unknown"))?;
                        Ok((id, dt, value.clone()))
                    })
                    .collect::<Result<Vec<_>>>()?;
                let command = if *disable_response {
                    cmd::WRITE_NO_RSP
                } else {
                    cmd::WRITE
                };
                let req =
                    ZclRequest::global(nwk, endpoint, cluster, command, zcl::encode_write(&attrs)?)
                        .manufacturer(manufacturer_code.or(attribute_manufacturer))
                        .wait(!disable_response);
                if let Some(f) = self.zcl_request(req).await?
                    && f.header.command == cmd::WRITE_RSP
                    && let Some(s) = zcl::parse_status_records(&f.payload)
                        .into_iter()
                        .find(|s| *s != 0)
                {
                    bail!("write {cluster_name} failed with status {s:#04x}");
                }
            }
            ZclAction::Bind { .. } => {
                let coordinator: Ieee = self
                    .network
                    .ieee
                    .parse()
                    .context("coordinator IEEE address")?;
                let device = dev.ieee()?;
                let rsp = self
                    .zdo_request(nwk, zdo::cluster::BIND_REQ, |seq| {
                        zdo::bind_req(
                            seq,
                            device,
                            endpoint,
                            cluster,
                            coordinator,
                            COORDINATOR_ENDPOINT,
                        )
                    })
                    .await?;
                zdo::parse_status_rsp(&rsp).context("bind")?;
                let bind = json!({"cluster": cluster, "type": "endpoint", "deviceIeeeAddress": self.network.ieee, "endpointID": COORDINATOR_ENDPOINT});
                self.update_device(ieee, |d| {
                    let ep = d.endpoint_mut(endpoint);
                    if !ep.binds.contains(&bind) {
                        ep.binds.push(bind);
                    }
                });
            }
            ZclAction::ConfigureReporting {
                attribute,
                min,
                max,
                change,
                ..
            } => {
                let (id, dt, manuf) = clusters
                    .resolve_attribute(cluster, attribute)
                    .ok_or_else(|| anyhow!("unknown attribute '{attribute}'"))?;
                let dt =
                    dt.ok_or_else(|| anyhow!("data type of attribute '{attribute}' unknown"))?;
                let payload = zcl::encode_configure_reporting(id, dt, *min, *max, change)?;
                let req =
                    ZclRequest::global(nwk, endpoint, cluster, cmd::CONFIGURE_REPORTING, payload)
                        .manufacturer(manuf);
                if let Some(f) = self.zcl_request(req).await?
                    && let Some(s) = zcl::parse_status_records(&f.payload)
                        .into_iter()
                        .find(|s| *s != 0)
                {
                    bail!(
                        "configure reporting {cluster_name}/{attribute} failed with status {s:#04x}"
                    );
                }
                self.update_device(ieee, |d| {
                    let ep = d.endpoint_mut(endpoint);
                    ep.configured_reportings.retain(|r| r["cluster"] != json!(cluster) || r["attrId"] != json!(id));
                    ep.configured_reportings.push(json!({"cluster": cluster, "attrId": id, "minRepIntval": min, "maxRepIntval": max, "repChange": change}));
                });
            }
        }
        Ok(())
    }
}
