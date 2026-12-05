//! ZCL requests: read / write / command / bind / configure reporting / cached attributes.

use std::sync::Arc;

use anyhow::{Result, anyhow, bail};
use serde_json::{Map, Value as Json};

use super::Target;
use crate::adapter::{COORDINATOR_ENDPOINT, HA_PROFILE};
use crate::database::{DeviceRecord, ReportingRecord};
use crate::devices::{Definition, ZclAction};
use crate::herdsman::Controller;
use crate::herdsman::request::ZclRequest;
use crate::protocol::zcl::{self, Clusters, Frame, cmd};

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
    /// A ZCL request for a device (unicast) or a group (one multicast frame).
    pub(super) async fn zcl_for(
        self: &Arc<Self>,
        target: &Target,
        action: &ZclAction,
        profile: u16,
    ) -> Result<()> {
        match target {
            Target::Device(ieee) => self.execute_zcl(ieee, action, profile).await.map(drop),
            Target::Group { id, member } => {
                self.group_zcl(*id, &member.definition, action, profile)
                    .await
            }
        }
    }

    /// One ZCL request to a group (destination endpoint 0xff, no response); cluster and
    /// attribute names are resolved with the definition of the member that built it. Requests
    /// for one device (bind, reporting, cached attributes) are skipped.
    async fn group_zcl(
        &self,
        id: u16,
        def: &Definition,
        action: &ZclAction,
        profile: u16,
    ) -> Result<()> {
        let clusters = def.clusters();
        let (cluster_name, _) = action.target();
        let cluster = clusters
            .resolve_cluster(cluster_name)
            .ok_or_else(|| anyhow!("unknown cluster '{cluster_name}'"))?;
        let (cluster_specific, command, manufacturer_code, payload) = match action {
            ZclAction::Command {
                command,
                cluster_specific,
                payload,
                manufacturer_code,
                ..
            } => (
                *cluster_specific,
                *command,
                *manufacturer_code,
                payload.clone(),
            ),
            ZclAction::Write {
                attributes,
                manufacturer_code,
                ..
            } => {
                let (attrs, manufacturer_code) =
                    resolve_write(&clusters, cluster, attributes, *manufacturer_code)?;
                (
                    false,
                    cmd::WRITE,
                    manufacturer_code,
                    zcl::encode_write(&attrs)?,
                )
            }
            ZclAction::Read {
                attributes,
                manufacturer_code,
                ..
            } => {
                let (ids, manufacturer_code) =
                    resolve_read(&clusters, cluster, attributes, *manufacturer_code)?;
                (false, cmd::READ, manufacturer_code, zcl::encode_read(&ids))
            }
            ZclAction::Bind { .. }
            | ZclAction::Unbind { .. }
            | ZclAction::ConfigureReporting { .. }
            | ZclAction::SaveAttributes { .. } => {
                tracing::debug!("group {id}: skipping device specific request {action:?}");
                return Ok(());
            }
        };
        let seq = self.requests.next_zcl_seq();
        let frame = Frame::request(cluster_specific, command, seq, manufacturer_code, payload);
        self.require_adapter()?
            .send_multicast(id, profile, cluster, COORDINATOR_ENDPOINT, &frame.encode())
            .await
    }
    /// Sends one request; a read returns the values it got (by attribute name).
    pub(in crate::herdsman) async fn execute_zcl(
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
                    response: None,
                    server_to_client: false,
                    tsn: None,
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
            ZclAction::Bind { .. } => self.zcl_bind(&t, false).await?,
            ZclAction::Unbind { .. } => {
                let bound = t
                    .dev
                    .endpoints
                    .get(&t.endpoint.to_string())
                    .is_some_and(|ep| ep.is_bound(t.cluster));
                if bound {
                    self.zcl_bind(&t, true).await?;
                }
            }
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

    /// [`crate::devices::Action::ExpectStatus`]: sends the command, waits for its `response`
    /// command and fails with `{error} ('{status}')` unless its status (the first byte) is one of
    /// `accept`.
    pub(super) async fn expect_status(
        self: &Arc<Self>,
        ieee: &str,
        action: &ZclAction,
        response: u8,
        accept: &[u8],
        error: &str,
    ) -> Result<()> {
        let ZclAction::Command {
            command,
            cluster_specific,
            payload,
            manufacturer_code,
            ..
        } = action
        else {
            bail!("{ieee}: a status is only expected from a command, not {action:?}");
        };
        let t = self.zcl_target(ieee, action, HA_PROFILE)?;
        let req = ZclRequest {
            nwk: t.dev.nwk_addr,
            endpoint: t.endpoint,
            cluster: t.cluster,
            cluster_specific: *cluster_specific,
            command: *command,
            manufacturer_code: *manufacturer_code,
            payload: payload.clone(),
            wait: true,
            profile: t.profile,
            response: Some(response),
            server_to_client: false,
            tsn: None,
        };
        let answer = self.zcl_request(req).await?;
        // a default response (without an error) carries no status of the command
        let status = answer
            .filter(|f| f.header.cluster_specific && f.header.command == response)
            .and_then(|f| f.payload.first().copied());
        match status {
            Some(s) if accept.contains(&s) => Ok(()),
            Some(s) => bail!("{error} ('{}')", zcl::status_name(s)),
            None => bail!("{error} ('undefined')"),
        }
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
        let (ids, manufacturer_code) =
            resolve_read(&clusters, t.cluster, attributes, manufacturer_code)?;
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
        let (attrs, manufacturer_code) =
            resolve_write(&t.clusters(), t.cluster, attributes, manufacturer_code)?;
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
        .manufacturer(manufacturer_code)
        .wait(!disable_response)
        .profile(t.profile);
        if let Some(f) = self.zcl_request(req).await?
            && f.header.command == cmd::WRITE_RSP
        {
            zcl::ZclStatusError::check(zcl::parse_status_records(&f.payload), || {
                format!("write {}", t.cluster_name)
            })?;
        }
        Ok(())
    }

    /// Binds (or unbinds) the cluster to the coordinator and records it in the database.
    async fn zcl_bind(&self, t: &ZclTarget<'_>, unbind: bool) -> Result<()> {
        let coordinator = self.network.ieee.clone();
        self.bind_endpoint(
            t.ieee,
            t.endpoint,
            t.cluster,
            &coordinator,
            COORDINATOR_ENDPOINT,
            unbind,
        )
        .await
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
        if let Some(f) = self.zcl_request(req).await? {
            zcl::ZclStatusError::check(zcl::parse_status_records(&f.payload), || {
                format!("configure reporting {}/{attribute}", t.cluster_name)
            })?;
        }
        let cluster = t.cluster;
        let record = ReportingRecord::new(cluster, id, min, max, change.clone());
        self.update_device(t.ieee, |d| {
            d.endpoint_mut(t.endpoint).record_reporting(record);
        });
        Ok(())
    }
}

/// The attribute IDs of a read and its manufacturer code (given, or that of a manufacturer
/// specific attribute).
fn resolve_read(
    clusters: &Clusters<'_>,
    cluster: u16,
    attributes: &[String],
    manufacturer_code: Option<u16>,
) -> Result<(Vec<u16>, Option<u16>)> {
    let resolved = attributes
        .iter()
        .map(|a| {
            clusters
                .resolve_attribute(cluster, a)
                .ok_or_else(|| anyhow!("unknown attribute '{a}'"))
        })
        .collect::<Result<Vec<_>>>()?;
    let manufacturer_code = manufacturer_code.or_else(|| resolved.iter().find_map(|r| r.2));
    Ok((resolved.iter().map(|r| r.0).collect(), manufacturer_code))
}

/// One attribute of a write: `(id, data type, value)`.
type WriteRecord = (u16, u8, Json);

/// The records of a write and its manufacturer code.
fn resolve_write(
    clusters: &Clusters<'_>,
    cluster: u16,
    attributes: &[(String, Option<u8>, Json)],
    manufacturer_code: Option<u16>,
) -> Result<(Vec<WriteRecord>, Option<u16>)> {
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
    Ok((attrs, manufacturer_code.or(attribute_manufacturer)))
}
