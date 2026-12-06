//! Request / response correlation: ZDO and ZCL requests are matched to their responses by
//! (network address, [cluster,] sequence number).

use parking_lot::Mutex;
use std::collections::HashMap;
use std::sync::atomic::{AtomicU8, Ordering};
use std::time::Duration;

use anyhow::{Result, bail};
use tokio::sync::oneshot;

use super::Controller;
use crate::adapter::{COORDINATOR_ENDPOINT, HA_PROFILE};
use crate::protocol::zcl::specific::ClusterCommand;
use crate::protocol::zcl::{self, Frame, cmd};
use crate::protocol::zdo;

const RESPONSE_TIMEOUT: Duration = Duration::from_secs(10);

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
enum PendingKey {
    Zdo { nwk: u16, cluster: u16, seq: u8 },
    Zcl { nwk: u16, seq: u8 },
}

#[derive(Debug)]
enum Response {
    Zdo(Vec<u8>),
    Zcl(ZclReply),
}

/// The ZCL frame answering a request, with where it came from.
#[derive(Debug, Clone)]
pub struct ZclReply {
    pub frame: Frame,
    pub nwk: u16,
    pub cluster: u16,
    pub endpoint: u8,
    pub lqi: u8,
    /// APS group, 0 for none
    pub group: u16,
}

/// A waiting request: where its response goes and, for a command with a cluster specific
/// response (genGroups `add` -> `addRsp`, ...), the `(cluster, command)` of that response.
struct Waiter {
    tx: oneshot::Sender<Response>,
    specific: Option<(u16, u8)>,
}

/// Outstanding requests and the sequence number counters.
pub(super) struct Requests {
    pending: Mutex<HashMap<PendingKey, Waiter>>,
    zcl_seq: AtomicU8,
    zdo_seq: AtomicU8,
    timeout: Duration,
}

impl Default for Requests {
    fn default() -> Self {
        Self::with_timeout(RESPONSE_TIMEOUT)
    }
}

impl Requests {
    fn with_timeout(timeout: Duration) -> Self {
        Self {
            pending: Mutex::default(),
            zcl_seq: AtomicU8::new(1),
            zdo_seq: AtomicU8::new(1),
            timeout,
        }
    }

    pub(super) fn next_zcl_seq(&self) -> u8 {
        self.zcl_seq.fetch_add(1, Ordering::Relaxed)
    }

    fn next_zdo_seq(&self) -> u8 {
        self.zdo_seq.fetch_add(1, Ordering::Relaxed)
    }

    fn register(&self, key: PendingKey) -> oneshot::Receiver<Response> {
        self.register_specific(key, None)
    }

    fn register_specific(
        &self,
        key: PendingKey,
        specific: Option<(u16, u8)>,
    ) -> oneshot::Receiver<Response> {
        let (tx, rx) = oneshot::channel();
        self.pending.lock().insert(key, Waiter { tx, specific });
        rx
    }

    async fn wait(
        &self,
        key: PendingKey,
        rx: oneshot::Receiver<Response>,
        what: &str,
    ) -> Result<Response> {
        let result = tokio::time::timeout(self.timeout, rx).await;
        self.pending.lock().remove(&key);
        match result {
            Ok(Ok(r)) => Ok(r),
            Ok(Err(_)) => bail!("{what}: request cancelled"),
            Err(_) => bail!("{what}: timeout after {}s", self.timeout.as_secs()),
        }
    }

    fn resolve(&self, key: &PendingKey, response: Response) -> bool {
        match self.pending.lock().remove(key) {
            Some(w) => w.tx.send(response).is_ok(),
            None => false,
        }
    }

    /// Hands a ZDO response (cluster with the response bit) to the request waiting for it.
    pub(super) fn resolve_zdo(&self, nwk: u16, cluster: u16, data: Vec<u8>) -> bool {
        let Some(seq) = zdo::response_seq(&data) else {
            return false;
        };
        cluster & 0x8000 != 0
            && self.resolve(&PendingKey::Zdo { nwk, cluster, seq }, Response::Zdo(data))
    }

    /// Hands a global ZCL response, or the cluster specific response a request waits for, to
    /// that request.
    pub(super) fn resolve_zcl(&self, reply: &ZclReply) -> bool {
        let h = &reply.frame.header;
        let key = PendingKey::Zcl {
            nwk: reply.nwk,
            seq: h.seq,
        };
        if h.cluster_specific && h.server_to_client {
            let expected = self
                .pending
                .lock()
                .get(&key)
                .is_some_and(|w| w.specific == Some((reply.cluster, h.command)));
            return expected && self.resolve(&key, Response::Zcl(reply.clone()));
        }
        let is_response = !h.cluster_specific
            && matches!(
                h.command,
                cmd::READ_RSP
                    | cmd::WRITE_RSP
                    | cmd::CONFIGURE_REPORTING_RSP
                    | cmd::READ_REPORTING_CONFIG_RSP
                    | cmd::DEFAULT_RSP
            );
        is_response && self.resolve(&key, Response::Zcl(reply.clone()))
    }
}

/// A ZCL request to one endpoint / cluster of a device.
#[derive(Debug, Clone)]
pub(super) struct ZclRequest {
    pub nwk: u16,
    pub endpoint: u8,
    pub cluster: u16,
    pub cluster_specific: bool,
    pub command: u8,
    pub manufacturer_code: Option<u16>,
    pub payload: Vec<u8>,
    /// Wait for the response (default response for cluster specific commands).
    pub wait: bool,
    /// Application profile (Home Automation unless a cluster needs another one).
    pub profile: u16,
    /// The cluster specific response command the request is answered with (instead of a
    /// default response).
    pub response: Option<u8>,
    /// Sent server -> client (herdsman `commandResponse` answering a client request).
    pub server_to_client: bool,
    /// The sequence number of the request this answers (`None`: a new one).
    pub tsn: Option<u8>,
    /// The coordinator endpoint it is sent from.
    pub src_endpoint: u8,
    /// The frame's disable default response flag (`None`: a default response is asked for
    /// when waiting for a cluster specific command).
    pub disable_default_response: Option<bool>,
}

impl ZclRequest {
    /// A global (profile wide) command, waiting for its response.
    pub fn global(nwk: u16, endpoint: u8, cluster: u16, command: u8, payload: Vec<u8>) -> Self {
        Self {
            nwk,
            endpoint,
            cluster,
            cluster_specific: false,
            command,
            manufacturer_code: None,
            payload,
            wait: true,
            profile: HA_PROFILE,
            response: None,
            server_to_client: false,
            tsn: None,
            src_endpoint: COORDINATOR_ENDPOINT,
            disable_default_response: None,
        }
    }

    /// A cluster specific command, waiting for the default response.
    pub fn specific(nwk: u16, endpoint: u8, cluster: u16, command: u8, payload: Vec<u8>) -> Self {
        Self {
            cluster_specific: true,
            ..Self::global(nwk, endpoint, cluster, command, payload)
        }
    }

    /// A command of herdsman's cluster table, waiting for its `response` command when herdsman
    /// lists one (else for the default response), like herdsman's `endpoint.command`.
    pub fn command<C: ClusterCommand>(nwk: u16, endpoint: u8, command: &C) -> Self {
        Self {
            response: C::response(),
            ..Self::specific(nwk, endpoint, C::CLUSTER_ID, C::ID, command.payload())
        }
    }

    pub fn manufacturer(self, manufacturer_code: Option<u16>) -> Self {
        Self {
            manufacturer_code,
            ..self
        }
    }

    pub fn wait(self, wait: bool) -> Self {
        Self { wait, ..self }
    }

    pub fn profile(self, profile: u16) -> Self {
        Self { profile, ..self }
    }

    /// An answer to a request of the device (herdsman `endpoint.commandResponse`): sent in this
    /// direction with the request's sequence number (`None`: a new one).
    pub fn reply(self, server_to_client: bool, tsn: Option<u8>) -> Self {
        Self {
            server_to_client,
            tsn,
            ..self
        }
    }
}

impl Controller {
    pub(super) async fn zdo_request(
        &self,
        nwk: u16,
        cluster: u16,
        build: impl FnOnce(u8) -> Vec<u8>,
    ) -> Result<Vec<u8>> {
        let seq = self.requests.next_zdo_seq();
        let key = PendingKey::Zdo {
            nwk,
            cluster: cluster | 0x8000,
            seq,
        };
        let rx = self.requests.register(key.clone());
        self.require_adapter()?
            .send_unicast(nwk, zdo::PROFILE, cluster, 0, 0, &build(seq))
            .await?;
        match self
            .requests
            .wait(key, rx, &format!("ZDO {cluster:#06x} to {nwk:#06x}"))
            .await?
        {
            Response::Zdo(d) => Ok(d),
            Response::Zcl(_) => unreachable!("responses are keyed by kind"),
        }
    }

    /// The frame of a request, with a new sequence number unless it answers one.
    fn zcl_frame(&self, req: &ZclRequest) -> Frame {
        let seq = req.tsn.unwrap_or_else(|| self.requests.next_zcl_seq());
        let mut frame = Frame::request(
            req.cluster_specific,
            req.command,
            seq,
            req.manufacturer_code,
            req.payload.clone(),
        );
        frame.header.server_to_client = req.server_to_client;
        // ask for a default response so command delivery can be confirmed
        frame.header.disable_default_response = req
            .disable_default_response
            .unwrap_or(!(req.wait && req.cluster_specific));
        frame
    }

    /// Sends a ZCL frame and optionally waits for the matching response (same sequence number).
    /// A default response with a failure status is an error.
    pub(super) async fn zcl_request(&self, req: ZclRequest) -> Result<Option<Frame>> {
        let cluster = req.cluster;
        let Some(reply) = self.zcl_exchange(req).await? else {
            return Ok(None);
        };
        let f = reply.frame;
        if !f.header.cluster_specific
            && f.header.command == cmd::DEFAULT_RSP
            && f.payload.get(1).is_some_and(|s| *s != 0)
        {
            let request = format!("{} command", zcl::cluster_name(cluster));
            return Err(zcl::ZclStatusError::new(request, f.payload[1]).into());
        }
        Ok(Some(f))
    }

    /// Sends a ZCL frame and, when `req.wait`, returns the response as it came.
    pub(super) async fn zcl_exchange(&self, req: ZclRequest) -> Result<Option<ZclReply>> {
        let frame = self.zcl_frame(&req);
        let ZclRequest {
            nwk,
            endpoint,
            cluster,
            wait,
            profile,
            response,
            src_endpoint,
            ..
        } = req;
        let key = PendingKey::Zcl {
            nwk,
            seq: frame.header.seq,
        };
        let rx = wait.then(|| {
            self.requests
                .register_specific(key.clone(), response.map(|c| (cluster, c)))
        });
        self.require_adapter()?
            .send_unicast(
                nwk,
                profile,
                cluster,
                src_endpoint,
                endpoint,
                &frame.encode(),
            )
            .await?;
        let Some(rx) = rx else { return Ok(None) };
        match self
            .requests
            .wait(
                key,
                rx,
                &format!("ZCL {} to {nwk:#06x}", zcl::cluster_name(cluster)),
            )
            .await?
        {
            Response::Zcl(reply) => Ok(Some(reply)),
            Response::Zdo(_) => unreachable!("responses are keyed by kind"),
        }
    }

    /// Sends a request to the group `group` (destination endpoint 0xff, no response).
    pub(super) async fn zcl_multicast(&self, group: u16, req: &ZclRequest) -> Result<()> {
        let frame = self.zcl_frame(req);
        self.require_adapter()?
            .send_multicast(
                group,
                req.profile,
                req.cluster,
                req.src_endpoint,
                &frame.encode(),
            )
            .await
    }

    /// herdsman `endpoint.commandResponse`: a cluster specific server -> client command (with the
    /// sequence number of the request it answers), no default response requested.
    pub async fn send_zcl_response(
        &self,
        nwk: u16,
        endpoint: u8,
        cluster: u16,
        command: u8,
        tsn: Option<u8>,
        payload: Vec<u8>,
    ) -> Result<()> {
        let req = ZclRequest::specific(nwk, endpoint, cluster, command, payload)
            .wait(false)
            .reply(true, tsn);
        self.zcl_request(req).await.map(drop)
    }

    /// A default response (success) to a client -> server command.
    pub async fn send_default_response(
        &self,
        nwk: u16,
        endpoint: u8,
        cluster: u16,
        command: u8,
        tsn: u8,
    ) -> Result<()> {
        let f = Frame {
            header: zcl::Header {
                cluster_specific: false,
                manufacturer_code: None,
                server_to_client: true,
                disable_default_response: true,
                seq: tsn,
                command: cmd::DEFAULT_RSP,
            },
            payload: vec![command, 0x00],
        };
        self.require_adapter()?
            .send_unicast(
                nwk,
                HA_PROFILE,
                cluster,
                COORDINATOR_ENDPOINT,
                endpoint,
                &f.encode(),
            )
            .await
    }
}

#[cfg(test)]
mod tests;
