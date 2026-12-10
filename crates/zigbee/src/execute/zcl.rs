//! ZCL requests: read / write / command / bind / configure reporting / cached attributes.

use std::sync::Arc;

use anyhow::{Result, anyhow, bail};
use serde_json::{Map, Value as Json};

use super::Target;
use crate::Zigbee;
use crate::request::ZclRequest;
use adapter::COORDINATOR_ENDPOINT;
use devices::{Answer, Definition, ZclAction, ZclCommand, ZclOptions};
use model::database::{BindTarget, Change, DeviceRecord, ReportingRecord};
use protocol::types::Ieee;
use protocol::zcl::{self, Clusters, cmd};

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
    /// A global request to this target, with the request's options.
    fn global(&self, command: u8, payload: Vec<u8>) -> ZclRequest {
        ZclRequest::global(
            self.dev.nwk_addr,
            self.endpoint,
            self.cluster,
            command,
            payload,
        )
        .options(&self.options)
    }

    /// Cluster / attribute names known to the device (its custom clusters first).
    fn clusters(&self) -> Clusters<'_> {
        self.def
            .as_deref()
            .map(Definition::clusters)
            .unwrap_or_default()
    }

    /// The unicast request of `c` to this target (waiting for the default response unless
    /// `disable_response`).
    fn command_request(&self, c: &ZclCommand) -> ZclRequest {
        ZclRequest::specific(
            self.dev.nwk_addr,
            self.endpoint,
            self.cluster,
            c.command,
            c.payload.clone(),
        )
        .manufacturer(
            self.clusters()
                .request_manufacturer(self.cluster, c.manufacturer_code),
        )
        .wait(!c.disable_response)
        .options(&self.options)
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
            Target::Device(ieee) => self.execute_zcl(*ieee, action, options).await.map(drop),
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
            .ok_or_else(|| anyhow!("unknown cluster '{cluster_name}'"))?;
        let (cluster_specific, command, manufacturer_code, payload) = match action {
            ZclAction::Command(c) => (
                true,
                c.command,
                clusters.request_manufacturer(cluster, c.manufacturer_code),
                c.payload.clone(),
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
            | ZclAction::SaveAttributes { .. }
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
        self.zcl_multicast(id, &req).await
    }
    /// Sends one request with herdsman's `options`; a read returns the values it got (by
    /// attribute name).
    pub(crate) async fn execute_zcl(
        self: &Arc<Self>,
        ieee: Ieee,
        action: &ZclAction,
        options: &ZclOptions,
    ) -> Result<Map<String, Json>> {
        let t = self.zcl_target(ieee, action.target(), options)?;
        match action {
            ZclAction::Command(c) => {
                self.zcl_request(t.command_request(c)).await?;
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
            ZclAction::Bind { to, .. } => self.zcl_bind(&t, to.as_ref(), false).await?,
            ZclAction::Unbind { .. } => {
                let bound = t
                    .dev
                    .endpoints
                    .get(&t.endpoint)
                    .is_some_and(|ep| ep.is_bound(t.cluster));
                if bound {
                    self.zcl_bind(&t, None, true).await?;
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
                let payload = payload.clone();
                let policy = t.options.send_policy;
                self.send_zcl_response(nwk, endpoint, cluster, *command, *tsn, payload, policy)
                    .await?;
            }
            Answer::Default {
                command,
                status,
                tsn,
            } => {
                self.send_default_response(nwk, endpoint, cluster, *command, *tsn, *status)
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
            ..t.command_request(command)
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
            .ok_or_else(|| anyhow!("unknown cluster '{cluster_name}'"))?;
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
    async fn zcl_read(
        &self,
        t: &ZclTarget<'_>,
        attributes: &[String],
        manufacturer_code: Option<u16>,
    ) -> Result<Map<String, Json>> {
        let clusters = t.clusters();
        let (ids, manufacturer_code) =
            resolve_read(&clusters, t.cluster, attributes, manufacturer_code)?;
        let req = t
            .global(cmd::READ, zcl::encode_read(&ids))
            .manufacturer(manufacturer_code);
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
        // herdsman's `disableResponse` still sends a Write: only its response isn't waited for
        let req = t
            .global(cmd::WRITE, zcl::encode_write(&attrs)?)
            .manufacturer(manufacturer_code)
            .wait(!disable_response);
        if let Some(f) = self.zcl_request(req).await?
            && f.header.command == cmd::WRITE_RSP
        {
            zcl::ZclStatusError::check(zcl::parse_status_records(&f.payload), || {
                format!("write {}", t.cluster_name)
            })?;
        }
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
                (self.bind_group(t.ieee, endpoint, cluster, *id, unbind)).await?;
            }
        }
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
        let clusters = t.clusters();
        let (id, dt, manuf) = clusters
            .resolve_attribute(t.cluster, attribute)
            .ok_or_else(|| anyhow!("unknown attribute '{attribute}'"))?;
        let dt = dt.ok_or_else(|| anyhow!("data type of attribute '{attribute}' unknown"))?;
        let payload = zcl::encode_configure_reporting(id, dt, min, max, change)?;
        let req = t
            .global(cmd::CONFIGURE_REPORTING, payload)
            .manufacturer(clusters.request_manufacturer(t.cluster, manuf));
        if let Some(f) = self.zcl_request(req).await? {
            zcl::ZclStatusError::check(zcl::parse_status_records(&f.payload), || {
                format!("configure reporting {}/{attribute}", t.cluster_name)
            })?;
        }
        let cluster = t.cluster;
        let record = ReportingRecord::new(cluster, id, min, max, change.clone());
        self.update_device(t.ieee, Change::Structural, |d| {
            d.endpoint_mut(t.endpoint).record_reporting(record);
        });
        Ok(())
    }
}

/// The attribute IDs of a read and its manufacturer code: given, that of a manufacturer
/// specific attribute, or the cluster's (herdsman's `getOptionsWithDefaults(..,
/// cluster.manufacturerCode)`).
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
    let manufacturer_code = clusters.request_manufacturer(
        cluster,
        manufacturer_code.or_else(|| resolved.iter().find_map(|r| r.2)),
    );
    Ok((resolved.iter().map(|r| r.0).collect(), manufacturer_code))
}

/// One attribute of a write: `(id, data type, value)`.
type WriteRecord = (u16, u8, Json);

/// The records of a write and its manufacturer code (like [`resolve_read`]).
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
    let manufacturer_code =
        clusters.request_manufacturer(cluster, manufacturer_code.or(attribute_manufacturer));
    Ok((attrs, manufacturer_code))
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::{resolve_read, resolve_write};
    use crate::test_support::{Sleepy, test_core_on};
    use devices::{Answer, CustomCluster, ZclAction, ZclOptions};
    use protocol::types::Ieee;
    use protocol::zcl::{Clusters, cmd, dt};

    /// herdsman's `write(.., {disableResponse: true})` sends a Write (`writeUndiv` aside, never a
    /// Write No Response) and doesn't wait for its response; `disableDefaultResponse` changes
    /// nothing in a write (the frame asks for no default response anyway).
    #[tokio::test]
    async fn a_write_without_response_is_still_a_write() {
        const IEEE: Ieee = Ieee(0x0015_8d00_0123_4567);
        let record = json!({
            "id": 2, "type": "Router", "ieeeAddr": IEEE, "nwkAddr": 0x1234, "epList": [1],
            "endpoints": {"1": {"epId": 1, "inClusterList": [0, 6], "outClusterList": []}},
            "interviewCompleted": true, "meta": {}
        });
        let sleepy = Sleepy::default();
        let (c, _host) = test_core_on("write-no-response", &[record], Some(sleepy.link()));
        sleepy.wake(true);
        let on_time = || ZclAction::write("genOnOff", vec![("onTime".into(), None, json!(10))]);
        let options = ZclOptions::default();
        // returns without an answer from the device
        c.execute_zcl(IEEE, &on_time().disable_response(true), &options)
            .await
            .unwrap();
        let without_ddr = on_time().disable_default_response(true);
        assert_eq!(without_ddr, on_time(), "a no-op for a write");
        let frames = sleepy.take_delivered();
        assert_eq!(frames.len(), 1);
        // global, client to server, disable default response; Write; onTime (0x4001) uint16 10
        assert_eq!(frames[0][0], 0x10);
        assert_eq!(frames[0][2..], [cmd::WRITE, 0x01, 0x40, dt::UINT16, 10, 0]);
    }

    /// herdsman's `commandResponse(cluster, command, payload, {}, tsn)` and
    /// `defaultResponse(command, status, cluster, tsn)`: server to client, no default response
    /// asked for, the device's transaction number, not waited for.
    #[tokio::test]
    async fn responses_answer_with_the_devices_transaction() {
        const IEEE: Ieee = Ieee(0x0015_8d00_0123_4567);
        let record = json!({
            "id": 2, "type": "EndDevice", "ieeeAddr": IEEE, "nwkAddr": 0x1234, "epList": [1],
            "endpoints": {"1": {"epId": 1, "inClusterList": [0, 0x0501], "outClusterList": []}},
            "interviewCompleted": true, "meta": {}
        });
        let sleepy = Sleepy::default();
        let (c, _host) = test_core_on("responses", &[record], Some(sleepy.link()));
        sleepy.wake(true);
        let response = |answer| ZclAction::Response {
            endpoint: None,
            cluster: "ssIasAce".into(),
            answer,
        };
        let options = ZclOptions::default();
        // getPanelStatusRsp: exit delay, 30 s left, audible notification 1
        let panel = Answer::Command {
            command: 0x05,
            payload: vec![4, 30, 1, 0],
            tsn: Some(42),
        };
        c.execute_zcl(IEEE, &response(panel), &options)
            .await
            .unwrap();
        let arm = Answer::Default {
            command: 0x00,
            status: 0,
            tsn: 7,
        };
        c.execute_zcl(IEEE, &response(arm), &options).await.unwrap();
        assert_eq!(
            sleepy.take_delivered_to(),
            [
                // cluster specific, server to client, disable default response
                (1, vec![0x19, 42, 0x05, 4, 30, 1, 0]),
                // global defaultRsp to command 0 with SUCCESS
                (1, vec![0x18, 7, cmd::DEFAULT_RSP, 0x00, 0]),
            ]
        );
    }

    /// herdsman's `manuSpecificLumi` (lib/lumi.ts): `manufacturerCode` on the cluster only.
    fn lumi() -> CustomCluster {
        CustomCluster::new(
            0xfcc0,
            "manuSpecificLumi",
            &[(0x0009, "mode", dt::UINT8)],
            None,
        )
        .manufacturer(0x115f)
    }

    /// herdsman's `Endpoint.read` / `write`: the attribute's `manufacturerCode`, else the
    /// caller's, else the cluster's (also for attribute IDs the cluster doesn't name).
    #[test]
    fn manufacturer_code_falls_back_to_the_cluster() {
        let custom = [lumi()];
        let clusters = Clusters::new(&custom);
        let read = |attribute: &str, code| {
            resolve_read(&clusters, 0xfcc0, &[attribute.into()], code).unwrap()
        };
        assert_eq!(read("mode", None), (vec![0x0009], Some(0x115f)));
        assert_eq!(read("322", None), (vec![322], Some(0x115f)));
        assert_eq!(read("322", Some(0x1234)), (vec![322], Some(0x1234)));

        let write = vec![("322".to_string(), Some(dt::BOOL), json!(true))];
        let (_, code) = resolve_write(&clusters, 0xfcc0, &write, None).unwrap();
        assert_eq!(code, Some(0x115f));

        // a standard cluster of a device without custom clusters has none
        let none = Clusters::new(&[]);
        let (_, code) = resolve_read(&none, 0x0006, &["onOff".into()], None).unwrap();
        assert_eq!(code, None);
    }
}
