//! ZCL requests: read / write / command / bind / configure reporting / cached attributes.

use std::sync::Arc;

use anyhow::{Result, anyhow, bail};
use serde_json::{Map, Value as Json};

use super::Target;
use crate::Zigbee;
use crate::request::ZclRequest;
use adapter::{COORDINATOR_ENDPOINT, Destination};
use devices::{
    Answer, Definition, ReportingItem, ZclAction, ZclCommand, ZclOptions, encode_response,
};
use model::database::{BindRecord, BindTarget, Change, DeviceRecord, ReportingRecord};
use protocol::types::Ieee;
use protocol::zcl::{self, Clusters, Frame, cmd};
use resolve::{RecordCommand, resolve_command, resolve_read, resolve_records, resolve_reporting};

mod resolve;
mod structured;

/// The device, cluster and endpoint a [`ZclAction`] addresses.
struct ZclTarget<'a> {
    ieee: Ieee,
    dev: Arc<DeviceRecord>,
    def: Option<Arc<Definition>>,
    cluster: u16,
    cluster_name: &'a str,
    endpoint: u8,
    options: ZclOptions,
}

impl ZclTarget<'_> {
    /// A global request to this target with its manufacturer code, and the request's options.
    fn global(&self, command: u8, payload: Vec<u8>, manufacturer_code: Option<u16>) -> ZclRequest {
        ZclRequest::global(
            self.dev.nwk_addr,
            self.endpoint,
            self.cluster,
            command,
            payload,
        )
        .manufacturer(manufacturer_code)
        .options(&self.options)
    }

    /// The request of a write or a report: the attribute records with their data types.
    fn records(&self, command: RecordCommand, r: &Records<'_>) -> Result<ZclRequest> {
        let (attrs, manufacturer_code) = resolve_records(
            &self.clusters(),
            self.cluster,
            r.attributes,
            r.manufacturer_code,
            command,
        )?;
        // herdsman's `disableResponse` still sends the command: only its response isn't
        // waited for
        let payload = zcl::encode_write(&attrs)?;
        Ok(self
            .global(command.id(), payload, manufacturer_code)
            .wait(!r.disable_response && command != RecordCommand::WriteUndivided))
    }

    /// Cluster / attribute names known to the device (its custom clusters first).
    fn clusters(&self) -> Clusters<'_> {
        self.def
            .as_deref()
            .map(Definition::clusters)
            .unwrap_or_default()
    }

    /// The parameters of a cluster specific command this target answered with.
    fn decode_answer(&self, f: &Frame) -> Option<Map<String, Json>> {
        let h = &f.header;
        let (_, data) = self.clusters().decode_command(
            self.cluster,
            h.manufacturer_code,
            h.server_to_client,
            h.command,
            &f.payload,
        )?;
        Some(data)
    }

    /// The unicast request of `c` to this target: it waits for the command's response command,
    /// else for the default response unless the frame asks for none ([`resolve_command`]).
    fn command_request(&self, c: &ZclCommand) -> Result<ZclRequest> {
        let r = resolve_command(&self.clusters(), self.cluster, c)?;
        let req = ZclRequest::specific(
            self.dev.nwk_addr,
            self.endpoint,
            self.cluster,
            r.id,
            r.payload,
        );
        Ok(ZclRequest {
            response: r.response,
            disable_default_response: Some(r.disable_default_response),
            ..req
                .manufacturer(r.manufacturer_code)
                .wait(r.wait)
                .options(&self.options)
        })
    }
}

impl Zigbee {
    /// A ZCL request for a device (unicast) or a group (one multicast frame).
    pub(super) async fn zcl_for(
        self: &Arc<Self>,
        target: &Target,
        action: &ZclAction,
        options: &ZclOptions,
    ) -> Result<()> {
        match target {
            Target::Device(ieee) | Target::Received(ieee) => {
                self.execute_zcl(*ieee, action, options).await.map(drop)
            }
            Target::Group { id, member } => {
                self.group_zcl(*id, &member.definition, action, options)
                    .await
            }
        }
    }

    /// One ZCL request to a group (destination endpoint 0xff, no response); cluster and
    /// attribute names are resolved with the definition of the member that built it. Requests
    /// for one device (bind, reporting, cached attributes) are skipped. Of the options only the
    /// profile applies (herdsman sends group frames without its request queue).
    async fn group_zcl(
        &self,
        id: u16,
        def: &Definition,
        action: &ZclAction,
        options: &ZclOptions,
    ) -> Result<()> {
        let clusters = def.clusters();
        let (cluster_name, _) = action.target();
        let cluster = clusters
            .resolve_cluster(cluster_name)
            .ok_or_else(|| unsupported_cluster(cluster_name))?;
        let (cluster_specific, command, manufacturer_code, payload) = match action {
            ZclAction::Command(c) => {
                let r = resolve_command(&clusters, cluster, c)?;
                (true, r.id, r.manufacturer_code, r.payload)
            }
            ZclAction::Write {
                attributes,
                manufacturer_code,
                ..
            } => {
                let command = RecordCommand::write(options);
                let (attrs, manufacturer_code) =
                    resolve_records(&clusters, cluster, attributes, *manufacturer_code, command)?;
                (
                    false,
                    command.id(),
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
            | ZclAction::WriteStructured { .. }
            | ZclAction::ConfigureReporting { .. }
            | ZclAction::ReadReportingConfig { .. }
            | ZclAction::SaveAttributes { .. }
            | ZclAction::Report { .. }
            | ZclAction::Broadcast { .. }
            | ZclAction::Response { .. } => {
                tracing::debug!("group {id}: skipping device specific request {action:?}");
                return Ok(());
            }
        };
        let req = ZclRequest {
            cluster_specific,
            ..ZclRequest::global(0, 0xff, cluster, command, payload)
        }
        .manufacturer(manufacturer_code)
        .options(options)
        .wait(false);
        self.zcl_multicast(Destination::Group(id), &req).await
    }

    /// Sends one request with herdsman's `options`; a read returns the values it got (by
    /// attribute name), a command the parameters of the command that answered it.
    pub(crate) async fn execute_zcl(
        self: &Arc<Self>,
        ieee: Ieee,
        action: &ZclAction,
        options: &ZclOptions,
    ) -> Result<Map<String, Json>> {
        let t = self.zcl_target(ieee, action.target(), options)?;
        match action {
            ZclAction::Command(c) => {
                let answer = self.zcl_request(t.command_request(c)?).await?;
                return Ok(answer
                    .filter(|f| f.header.cluster_specific)
                    .and_then(|f| t.decode_answer(&f))
                    .unwrap_or_default());
            }
            ZclAction::Broadcast {
                command,
                address,
                endpoint,
            } => {
                // herdsman `zclCommandBroadcast`: always with disable-default-response set
                let destination = Destination::Broadcast {
                    address: *address,
                    endpoint: *endpoint,
                };
                let req = ZclRequest {
                    src_endpoint: t.options.src_endpoint.unwrap_or(t.endpoint),
                    disable_default_response: Some(true),
                    ..t.command_request(command)?
                };
                self.zcl_multicast(destination, &req).await?;
            }
            ZclAction::SaveAttributes { data, .. } => {
                // herdsman-converters `saveClusterAttributeKeyValue`: no `save()`
                self.update_device(ieee, Change::Volatile, |d| {
                    d.endpoint_mut(t.endpoint)
                        .cache_attributes(t.cluster_name, data);
                });
            }
            ZclAction::Read {
                attributes,
                manufacturer_code,
                disable_response,
                ..
            } => {
                return self
                    .zcl_read(&t, attributes, *manufacturer_code, *disable_response)
                    .await;
            }
            ZclAction::Write {
                attributes,
                manufacturer_code,
                disable_response,
                ..
            } => {
                let w = Records {
                    attributes,
                    manufacturer_code: *manufacturer_code,
                    disable_response: *disable_response,
                };
                self.zcl_write(&t, &w).await?;
            }
            ZclAction::WriteStructured {
                records,
                manufacturer_code,
                disable_response,
                ..
            } => {
                (self.zcl_write_structured(&t, records, *manufacturer_code, *disable_response))
                    .await?;
            }
            ZclAction::Report {
                attributes,
                manufacturer_code,
                server_to_client,
                disable_response,
                ..
            } => {
                let r = Records {
                    attributes,
                    manufacturer_code: *manufacturer_code,
                    disable_response: *disable_response,
                };
                self.zcl_report(&t, &r, *server_to_client).await?;
            }
            ZclAction::Bind { to, .. } => self.zcl_bind(&t, to.as_ref(), false).await?,
            ZclAction::Unbind { to, .. } => {
                // herdsman `unbind(cluster, target)`: skipped without a recorded binding to the
                // target ("no bind present, skipping")
                let record = BindRecord {
                    cluster: t.cluster,
                    target: to.clone().unwrap_or(BindTarget::Endpoint {
                        ieee: self.network.ieee,
                        endpoint: COORDINATOR_ENDPOINT,
                    }),
                };
                let bound =
                    (t.dev.endpoints.get(&t.endpoint)).is_some_and(|ep| ep.binds.contains(&record));
                if bound {
                    self.zcl_bind(&t, to.as_ref(), true).await?;
                }
            }
            ZclAction::ConfigureReporting {
                items,
                manufacturer_code,
                ..
            } => {
                self.zcl_configure_reporting(&t, items, *manufacturer_code)
                    .await?;
            }
            ZclAction::ReadReportingConfig { attributes, .. } => {
                // herdsman's default direction, attributes the device reports
                let attributes: Vec<_> = attributes.iter().map(|a| (a.clone(), 0)).collect();
                let cluster = t.cluster.to_string();
                let records =
                    (self.read_reporting_config(ieee, t.endpoint, &cluster, &attributes, None))
                        .await?;
                tracing::debug!("{ieee}: reporting configuration of {cluster}: {records:?}");
            }
            ZclAction::Response { answer, .. } => self.zcl_respond(&t, answer).await?,
        }
        Ok(Map::new())
    }

    /// [`ZclAction::Response`]: a response command or a default response to the device, not
    /// waited for.
    async fn zcl_respond(&self, t: &ZclTarget<'_>, answer: &Answer) -> Result<()> {
        let (nwk, endpoint, cluster) = (t.dev.nwk_addr, t.endpoint, t.cluster);
        match answer {
            Answer::Command {
                command,
                payload,
                tsn,
            } => {
                // herdsman `commandResponse`: the cluster's manufacturer code, the options given
                let clusters = t.clusters();
                let (id, payload) =
                    encode_response(&clusters, t.cluster_name, cluster, command, payload)?;
                let req = ZclRequest::specific(nwk, endpoint, cluster, id, payload)
                    .manufacturer(clusters.request_manufacturer(cluster, None))
                    .options(&t.options)
                    .wait(false)
                    .reply(true, *tsn);
                self.zcl_request(req).await?;
            }
            Answer::Default {
                command,
                status,
                tsn,
            } => {
                self.send_default_response(nwk, endpoint, cluster, *command, *tsn, *status)
                    .await?;
            }
            Answer::ReadResponse {
                tsn,
                attributes,
                manufacturer_code,
            } => {
                // herdsman `readResponse`: `{direction: SERVER_TO_CLIENT, disableDefaultResponse:
                // true, ...options, transactionSequenceNumber}`, every attribute a success
                let (records, manufacturer_code) = resolve_records(
                    &t.clusters(),
                    cluster,
                    attributes,
                    *manufacturer_code,
                    RecordCommand::Report,
                )?;
                let records: Vec<_> = (records.into_iter())
                    .map(|(id, data_type, value)| (id, Some((data_type, value))))
                    .collect();
                let payload = zcl::encode_read_response(&records)?;
                let req = ZclRequest::global(nwk, endpoint, cluster, cmd::READ_RSP, payload)
                    .manufacturer(manufacturer_code)
                    .reply(true, None)
                    .options(&t.options)
                    .wait(false);
                self.zcl_request(ZclRequest {
                    tsn: Some(*tsn),
                    ..req
                })
                .await?;
            }
        }
        Ok(())
    }

    /// [`devices::Action::ExpectStatus`]: sends the command, waits for its `response`
    /// command and fails with `{error} ('{status}')` unless its status (the first byte) is one of
    /// `accept`.
    pub(super) async fn expect_status(
        self: &Arc<Self>,
        ieee: Ieee,
        command: &ZclCommand,
        response: u8,
        accept: &[u8],
        error: &str,
    ) -> Result<()> {
        let options = ZclOptions::default();
        let t = self.zcl_target(ieee, (&command.cluster, command.endpoint), &options)?;
        let req = ZclRequest {
            wait: true,
            response: Some(response),
            ..t.command_request(command)?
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

    /// Resolves the device, cluster and endpoint of a request to `cluster_name` (on `endpoint`,
    /// else the first endpoint with the cluster).
    fn zcl_target<'a>(
        &self,
        ieee: Ieee,
        (cluster_name, endpoint): (&'a str, Option<u8>),
        options: &ZclOptions,
    ) -> Result<ZclTarget<'a>> {
        let dev = self.device_snapshot(ieee)?;
        let def = self.definition_for(&dev);
        let cluster = def
            .as_deref()
            .map(Definition::clusters)
            .unwrap_or_default()
            .resolve_cluster(cluster_name)
            .ok_or_else(|| unsupported_cluster(cluster_name))?;
        let endpoint = endpoint
            .or_else(|| dev.endpoint_with_input_cluster(cluster))
            .unwrap_or_else(|| dev.default_endpoint());
        Ok(ZclTarget {
            ieee,
            dev,
            def,
            cluster,
            cluster_name,
            endpoint,
            options: *options,
        })
    }

    /// Reads attributes; returns the values read (failures are reported only when all failed).
    /// With `disable_response` the read is only sent: nothing comes back (herdsman's `{}`).
    async fn zcl_read(
        &self,
        t: &ZclTarget<'_>,
        attributes: &[String],
        manufacturer_code: Option<u16>,
        disable_response: bool,
    ) -> Result<Map<String, Json>> {
        let clusters = t.clusters();
        let (ids, manufacturer_code) =
            resolve_read(&clusters, t.cluster, attributes, manufacturer_code)?;
        let req = t
            .global(cmd::READ, zcl::encode_read(&ids), manufacturer_code)
            .wait(!disable_response);
        let mut values = Map::new();
        let Some(f) = self.zcl_request(req).await? else {
            return Ok(values);
        };
        let mut failed = vec![];
        for (id, r) in zcl::parse_read_response(&f.payload) {
            match r {
                // herdsman's `Endpoint.read` returns its `attributeKeyValue`
                Ok(v) => match clusters.attribute_value(t.cluster, id, manufacturer_code, v) {
                    Ok((name, v)) => {
                        values.insert(name, v);
                    }
                    Err((name, e)) => crate::incoming::ignored(&name, &e),
                },
                Err(s) => {
                    let name = clusters.attribute_name(t.cluster, id, manufacturer_code);
                    failed.push((name, s));
                }
            }
        }
        // read responses are processed as messages by the incoming path; report failures here
        if let Some((_, status)) = failed.first()
            && failed.len() == ids.len()
        {
            let names: Vec<&str> = failed.iter().map(|(name, _)| name.as_str()).collect();
            let request = format!("read {} ({})", t.cluster_name, names.join(", "));
            return Err(zcl::ZclStatusError::new(request, *status).into());
        }
        Ok(values)
    }

    async fn zcl_write(&self, t: &ZclTarget<'_>, w: &Records<'_>) -> Result<()> {
        let req = t.records(RecordCommand::write(&t.options), w)?;
        let kind = zcl::StatusRecords::Write;
        if let Some(f) = self.zcl_request(req).await?
            && f.header.command == kind.command()
        {
            zcl::ZclStatusError::check(kind.statuses(&f.payload), || {
                format!("write {}", t.cluster_name)
            })?;
        }
        Ok(())
    }

    /// [`ZclAction::Report`]: herdsman `endpoint.report`, the attributes as a write's in a
    /// Report Attributes command (asking for no default response, herdsman's default for a
    /// global command).
    async fn zcl_report(
        &self,
        t: &ZclTarget<'_>,
        r: &Records<'_>,
        server_to_client: bool,
    ) -> Result<()> {
        let req = t
            .records(RecordCommand::Report, r)?
            .reply(server_to_client, None);
        self.zcl_request(req).await?;
        Ok(())
    }

    /// Binds (or unbinds) the cluster to `to` (`None`: the coordinator) and records it in the
    /// database.
    async fn zcl_bind(
        &self,
        t: &ZclTarget<'_>,
        to: Option<&BindTarget>,
        unbind: bool,
    ) -> Result<()> {
        let (endpoint, cluster) = (t.endpoint, t.cluster);
        match to {
            None => {
                let coordinator = self.network.ieee;
                let ep = COORDINATOR_ENDPOINT;
                (self.bind_endpoint(t.ieee, endpoint, cluster, coordinator, ep, unbind)).await?;
            }
            Some(BindTarget::Endpoint { ieee, endpoint: ep }) => {
                (self.bind_endpoint(t.ieee, endpoint, cluster, *ieee, *ep, unbind)).await?;
            }
            Some(BindTarget::Group { id }) => {
                if !unbind {
                    // herdsman `Group.byGroupID(target) || Group.create(target)`
                    self.add_group(*id);
                }
                (self.bind_group(t.ieee, endpoint, cluster, *id, unbind)).await?;
            }
        }
        Ok(())
    }

    /// Configures reporting of an attribute and records the configuration.
    /// [`ZclAction::ConfigureReporting`]: one frame with every item, recorded in the database
    /// with its manufacturer code (herdsman `Endpoint.configureReporting`).
    async fn zcl_configure_reporting(
        &self,
        t: &ZclTarget<'_>,
        items: &[ReportingItem],
        manufacturer_code: Option<u16>,
    ) -> Result<()> {
        let clusters = t.clusters();
        let (ids, manufacturer_code) = resolve_reporting(
            &clusters,
            t.cluster,
            t.cluster_name,
            items,
            manufacturer_code,
        )?;
        let mut payload = vec![];
        for (&(id, data_type), item) in ids.iter().zip(items) {
            payload.extend(zcl::encode_configure_reporting(
                id,
                data_type,
                item.min,
                item.max,
                &item.change,
            )?);
        }
        let req = t.global(cmd::CONFIGURE_REPORTING, payload, manufacturer_code);
        // herdsman's waitress also takes a default response, whose failure `zcl_request` reports
        let kind = zcl::StatusRecords::ConfigureReporting;
        if let Some(f) = self.zcl_request(req).await?
            && f.header.command == kind.command()
        {
            zcl::ZclStatusError::check(kind.statuses(&f.payload), || {
                let names: Vec<&str> = items.iter().map(|i| i.attribute.as_str()).collect();
                format!("configure reporting {}/{}", t.cluster_name, names.join(","))
            })?;
        }
        let records: Vec<ReportingRecord> = (ids.iter().zip(items))
            .map(|(&(id, _), item)| {
                ReportingRecord::new(t.cluster, id, item.min, item.max, item.change.clone())
                    .with_manufacturer_code(manufacturer_code)
            })
            .collect();
        self.update_device(t.ieee, Change::Structural, |d| {
            let endpoint = d.endpoint_mut(t.endpoint);
            records
                .into_iter()
                .for_each(|r| endpoint.record_reporting(r));
        });
        Ok(())
    }
}

/// The attributes of a [`ZclAction::Write`] or [`ZclAction::Report`].
struct Records<'a> {
    attributes: &'a [(String, Option<u8>, Json)],
    manufacturer_code: Option<u16>,
    disable_response: bool,
}

/// herdsman `getCluster(name)`'s error for a cluster neither the device nor the table knows.
fn unsupported_cluster(name: &str) -> anyhow::Error {
    anyhow!("Status '{}' {name}", zcl::status_name(UNSUPPORTED_CLUSTER))
}

/// `Zcl.Status.UNSUPPORTED_CLUSTER`
const UNSUPPORTED_CLUSTER: u8 = 0xc3;

#[cfg(test)]
mod tests;
