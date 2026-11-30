//! Executes the [`Action`]s produced by converters, configure steps and polls.

use std::sync::Arc;
use std::time::Duration;

use anyhow::{Context, Result, anyhow, bail};
use futures::future::BoxFuture;
use serde_json::{Map, Value as Json, json};

use super::Controller;
use super::request::ZclRequest;
use crate::adapter::{COORDINATOR_ENDPOINT, HA_PROFILE};
use crate::database::DeviceRecord;
use crate::devices::{Action, Definition, EndpointSelector, ZclAction};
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
                Action::Zcl(zcl) => self.execute_zcl(ieee, zcl, HA_PROFILE).await.map(drop),
                Action::WithProfile { profile, action } => {
                    self.execute_zcl(ieee, action, *profile).await.map(drop)
                }
                Action::ExpectRead {
                    action,
                    attribute,
                    value,
                    error,
                } => {
                    let values = self.execute_zcl(ieee, action, HA_PROFILE).await?;
                    if values.get(attribute) != Some(value) {
                        bail!("{error}");
                    }
                    Ok(())
                }
                Action::ScaledReporting {
                    divisor,
                    multiplier,
                    action,
                } => {
                    let ZclAction::ConfigureReporting {
                        endpoint,
                        cluster,
                        attribute,
                        min,
                        max,
                        change,
                    } = &**action
                    else {
                        bail!("scaled reporting needs a configure reporting action");
                    };
                    let dev = self.device_snapshot(ieee)?;
                    let cached = |attr: &str| {
                        dev.endpoints
                            .values()
                            .filter(|e| endpoint.is_none_or(|ep| e.ep_id == ep))
                            .find_map(|e| e.cached_attribute(cluster, attr))
                            .and_then(serde_json::Value::as_f64)
                            .ok_or_else(|| anyhow!("{cluster}/{attr} unknown, read it first"))
                    };
                    let change = scaled_change(change, cached(divisor)?, cached(multiplier)?);
                    let scaled = ZclAction::ConfigureReporting {
                        endpoint: *endpoint,
                        cluster: cluster.clone(),
                        attribute: attribute.clone(),
                        min: *min,
                        max: *max,
                        change,
                    };
                    self.execute_zcl(ieee, &scaled, HA_PROFILE).await.map(drop)
                }
                Action::ForEachEndpoint { endpoints, actions } => {
                    for ep in self.select_endpoints(ieee, endpoints)? {
                        for a in actions {
                            self.execute_boxed(ieee, &a.clone().with_default_endpoint(ep))
                                .await?;
                        }
                    }
                    Ok(())
                }
                Action::Optional(inner) => {
                    if let Err(e) = self.execute_boxed(ieee, inner).await {
                        tracing::debug!("{ieee}: optional step failed: {e:#}");
                    }
                    Ok(())
                }
                Action::IfFirmware {
                    version,
                    higher,
                    model_id,
                    actions,
                    otherwise,
                } => {
                    let dev = self.device_snapshot(ieee)?;
                    let supported = dev.firmware_supports(version, *higher, model_id.as_deref());
                    for a in if supported { actions } else { otherwise } {
                        self.execute_boxed(ieee, a).await?;
                    }
                    Ok(())
                }
                Action::IfDevice {
                    condition,
                    actions,
                    otherwise,
                } => {
                    let dev = self.device_snapshot(ieee)?;
                    let branch = if condition.matches(&dev) {
                        actions
                    } else {
                        otherwise
                    };
                    for a in branch {
                        self.execute_boxed(ieee, a).await?;
                    }
                    Ok(())
                }
                Action::AttachOutputCluster { endpoint, cluster } => {
                    let dev = self.device_snapshot(ieee)?;
                    let def = self.definition_for(&dev);
                    let clusters = def.as_deref().map(Definition::clusters).unwrap_or_default();
                    let id = clusters
                        .resolve_cluster(cluster)
                        .ok_or_else(|| anyhow!("unknown cluster '{cluster}'"))?;
                    self.update_device(ieee, |d| {
                        if d.ep_list.contains(endpoint) {
                            let ep = d.endpoint_mut(*endpoint);
                            if !ep.out_cluster_list.contains(&id) {
                                ep.out_cluster_list.push(id);
                            }
                        }
                    });
                    Ok(())
                }
                Action::PublishState(payload) | Action::PublishBefore(payload) => {
                    self.publish_state(ieee, payload.clone());
                    Ok(())
                }
                Action::ReadInBatches {
                    endpoint,
                    cluster,
                    attributes,
                } => {
                    let read = |attributes: &[String]| ZclAction::Read {
                        endpoint: *endpoint,
                        cluster: cluster.clone(),
                        attributes: attributes.to_vec(),
                        manufacturer_code: None,
                    };
                    for batch in attributes.chunks(4) {
                        let ok = self
                            .execute_zcl(ieee, &read(batch), HA_PROFILE)
                            .await
                            .is_ok_and(|values| values.len() == batch.len());
                        if ok {
                            continue;
                        }
                        let singles: Vec<&[String]> = if batch.len() == 1 {
                            vec![batch]
                        } else {
                            batch.chunks(1).collect()
                        };
                        for single in singles {
                            let r = self.execute_zcl(ieee, &read(single), HA_PROFILE).await;
                            if !r.as_ref().is_ok_and(|v| v.len() == 1) {
                                let e = r
                                    .err()
                                    .map_or_else(|| "not read".into(), |e| format!("{e:#}"));
                                tracing::error!(
                                    "Failed to read cluster {cluster} attribute {}: {e}",
                                    single[0]
                                );
                            }
                        }
                    }
                    Ok(())
                }
                Action::Try { actions, fallback } => {
                    for a in actions {
                        if let Err(e) = self.execute_boxed(ieee, a).await {
                            let error = format!("{e:#}");
                            for f in fallback {
                                let f = match f {
                                    Action::PublishState(p) => {
                                        Action::PublishState(substitute_error(p, &error))
                                    }
                                    other => other.clone(),
                                };
                                if let Err(e) = self.execute_boxed(ieee, &f).await {
                                    tracing::warn!("{ieee}: fallback failed: {e:#}");
                                }
                            }
                            return Ok(());
                        }
                    }
                    Ok(())
                }
                Action::Timer { key, ms, action } => {
                    let (this, id, action, ms) =
                        (self.clone(), ieee.to_string(), (**action).clone(), *ms);
                    let handle = tokio::spawn(async move {
                        tokio::time::sleep(Duration::from_millis(ms)).await;
                        if let Err(e) = this.execute_boxed(&id, &action).await {
                            tracing::warn!("{id}: timer failed: {e:#}");
                        }
                    });
                    self.timers.add(ieee, key, handle.abort_handle());
                    Ok(())
                }
                Action::ForDevice(f) => {
                    let dev = self.device_snapshot(ieee)?;
                    for a in (f.0)(&dev) {
                        self.execute_boxed(ieee, &a).await?;
                    }
                    Ok(())
                }
                Action::BrightnessMoveStep(step) => match self.brightness_move_step(ieee, step) {
                    Some(next) => self.execute_boxed(ieee, &next).await,
                    None => Ok(()),
                },
                Action::CancelTimers { key } => {
                    self.timers.cancel(ieee, key);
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
                        if field == "swBuildId" {
                            if only_if.as_ref().is_none_or(|o| {
                                *o == d.sw_build_id.clone().map_or(Json::Null, Json::String)
                            }) {
                                d.sw_build_id = value.as_str().map(String::from);
                            }
                        } else if let Some(key) = field.strip_prefix("meta.") {
                            let current = d.meta.get(key).cloned().unwrap_or(Json::Null);
                            if only_if.as_ref().is_none_or(|o| *o == current) {
                                d.meta.insert(key.to_string(), value.clone());
                            }
                        } else if field == "powerSource" {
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
                    .ok_or_else(|| anyhow!("device {ieee} not found"))
                    .map(|()| {
                        // bridge/devices shows the software build ID
                        if field == "swBuildId" {
                            self.emit(super::ControllerEvent::DevicesChanged);
                        }
                    }),
            }
        })
    }

    /// The endpoints of the device an [`Action::ForEachEndpoint`] runs on, in endpoint order.
    fn select_endpoints(&self, ieee: &str, selector: &EndpointSelector) -> Result<Vec<u8>> {
        let dev = self.device_snapshot(ieee)?;
        let def = self.definition_for(&dev);
        let clusters = def.as_deref().map(Definition::clusters).unwrap_or_default();
        let with_cluster = |cluster: &str, input: bool| -> Result<Vec<u8>> {
            let id = clusters
                .resolve_cluster(cluster)
                .ok_or_else(|| anyhow!("unknown cluster '{cluster}'"))?;
            let eps: Vec<u8> = dev
                .ep_list
                .iter()
                .copied()
                .filter(|ep| {
                    dev.endpoint(*ep).is_some_and(|e| {
                        if input {
                            e.in_cluster_list.contains(&id)
                        } else {
                            e.out_cluster_list.contains(&id)
                        }
                    })
                })
                .collect();
            if eps.is_empty() {
                // herdsman `getEndpointsWithCluster`
                let kind = if input { "input" } else { "output" };
                bail!("Device {ieee} has no {kind} cluster {cluster}");
            }
            Ok(eps)
        };
        Ok(match selector {
            EndpointSelector::InputCluster(c) => with_cluster(c, true)?,
            EndpointSelector::OutputCluster(c) => with_cluster(c, false)?,
            EndpointSelector::Names(names) => {
                let ids: Vec<u8> = names
                    .iter()
                    .filter_map(|n| {
                        def.as_deref()
                            .and_then(|d| d.endpoints.id_of(Some(&dev), n))
                    })
                    .collect();
                dev.ep_list
                    .iter()
                    .copied()
                    .filter(|ep| ids.contains(ep))
                    .collect()
            }
            EndpointSelector::Ids(ids) => dev
                .ep_list
                .iter()
                .copied()
                .filter(|ep| ids.contains(ep))
                .collect(),
        })
    }

    /// Sends one request; a read returns the values it got (by attribute name).
    async fn execute_zcl(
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

/// herdsman `genericMeter`: `change * divisor / multiplier`, truncated to an integer like the
/// integer attribute encoders do.
#[expect(
    clippy::cast_possible_truncation,
    reason = "the reportable change is sent as an integer of the attribute type"
)]
fn scaled_change(change: &Json, divisor: f64, multiplier: f64) -> Json {
    match change.as_f64() {
        Some(c) if multiplier != 0.0 => json!((c * divisor / multiplier).trunc() as i64),
        _ => change.clone(),
    }
}

/// The `{error}` placeholders of a [`Action::Try`] fallback payload replaced by `error`.
fn substitute_error(payload: &crate::devices::Payload, error: &str) -> crate::devices::Payload {
    let quoted = serde_json::to_string(error).unwrap_or_default();
    // without the surrounding quotes (only those: the error may end in an escaped quote)
    let escaped = quoted
        .strip_prefix('"')
        .and_then(|s| s.strip_suffix('"'))
        .unwrap_or_default();
    payload
        .iter()
        .map(|(k, v)| {
            let v = match v {
                Json::String(s) => Json::String(s.replace("{error}", escaped)),
                other => other.clone(),
            };
            (k.clone(), v)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reporting_change_is_scaled_by_divisor_and_multiplier() {
        // 5 W with acPowerDivisor 10 / multiplier 1 -> 50 raw units
        assert_eq!(scaled_change(&json!(5.0), 10.0, 1.0), json!(50));
        // 0.1 kWh with divisor 1000 -> 100
        assert_eq!(scaled_change(&json!(0.1), 1000.0, 1.0), json!(100));
        // 0.05 A with divisor 1 -> truncated to 0
        assert_eq!(scaled_change(&json!(0.05), 1.0, 1.0), json!(0));
        assert_eq!(scaled_change(&json!(5), 10.0, 0.0), json!(5));
    }

    #[test]
    fn try_fallback_gets_the_error_json_escaped() {
        let p = crate::devices::Payload::from_iter([(
            "electricity_records".to_string(),
            json!(r#"{"type":"hour","status":"failed","error":"{error}"}"#),
        )]);
        let out = substitute_error(&p, r#"no "route""#);
        let v: Json = serde_json::from_str(out["electricity_records"].as_str().unwrap()).unwrap();
        assert_eq!(v["error"], json!(r#"no "route""#));
    }
}
