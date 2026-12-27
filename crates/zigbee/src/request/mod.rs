//! Request / response correlation: ZDO and ZCL requests are matched to their responses by
//! (network address, [cluster,] sequence number). Frames go out through the request queue
//! ([`Link`]).

mod link;
mod pending;
mod queue;

pub use link::Link;
pub(super) use pending::{POLL_CTRL, PendingRequests};

use parking_lot::Mutex;
use std::collections::HashMap;
use std::hash::Hash;
use std::sync::atomic::{AtomicU8, Ordering};
use std::time::Duration;

use anyhow::{Result, bail};
use tokio::sync::oneshot;

use super::{CoreResult, Zigbee};
use adapter::{COORDINATOR_ENDPOINT, Destination, HA_PROFILE, Multicast, Unicast};
use devices::ZclOptions;
use protocol::types::Ieee;
use protocol::zcl::specific::{ClusterCommand, WithResponse};
use protocol::zcl::{self, Frame, SendPolicy, cmd};
use protocol::zdo;

const RESPONSE_TIMEOUT: Duration = Duration::from_secs(10);

/// No response came in time (herdsman's response timeout); [`Link::request`] may recover and
/// ask once more.
#[derive(Debug, thiserror::Error)]
#[error("{what}: timeout after {}s", timeout.as_secs_f64())]
struct ResponseTimeout {
    what: String,
    timeout: Duration,
}

/// A ZDO request waiting for its response (the response cluster has bit 15 set).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct ZdoKey {
    nwk: u16,
    cluster: u16,
    seq: u8,
}

/// A ZCL request waiting for its response.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct ZclKey {
    nwk: u16,
    seq: u8,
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

/// An inter-PAN frame answering a request (herdsman's `ZclPayload` from an IEEE address).
#[derive(Debug, Clone)]
pub struct InterPanReply {
    pub frame: Frame,
    pub source: Ieee,
    pub cluster: u16,
    pub lqi: u8,
}

/// Requests of one kind waiting for their responses of type `V`, each with `E` (what else the
/// response must match).
struct Pending<K, V, E = ()> {
    waiters: Mutex<HashMap<K, (oneshot::Sender<V>, E)>>,
}

/// A request waiting for its response; dropping it (answered, timed out or cancelled) forgets
/// the request.
struct Waiter<'a, K: Eq + Hash, V, E> {
    pending: &'a Pending<K, V, E>,
    key: K,
    rx: oneshot::Receiver<V>,
}

impl<K: Eq + Hash, V, E> Drop for Waiter<'_, K, V, E> {
    fn drop(&mut self) {
        self.pending.forget(&self.key);
    }
}

impl<K, V, E> Default for Pending<K, V, E> {
    fn default() -> Self {
        Self {
            waiters: Mutex::default(),
        }
    }
}

impl<K: Eq + Hash + Clone, V, E> Pending<K, V, E> {
    fn register(&self, key: K, expects: E) -> Waiter<'_, K, V, E> {
        let (tx, rx) = oneshot::channel();
        self.waiters.lock().insert(key.clone(), (tx, expects));
        Waiter {
            pending: self,
            key,
            rx,
        }
    }
}

impl<K: Eq + Hash, V, E> Pending<K, V, E> {
    fn forget(&self, key: &K) {
        self.waiters.lock().remove(key);
    }

    /// Hands `response` to the request `key` when `accept` takes what that request expects.
    fn resolve_if(&self, key: &K, accept: impl FnOnce(&E) -> bool, response: V) -> bool {
        let mut waiters = self.waiters.lock();
        if !waiters.get(key).is_some_and(|(_, e)| accept(e)) {
            return false;
        }
        waiters
            .remove(key)
            .is_some_and(|(tx, _)| tx.send(response).is_ok())
    }

    #[cfg(test)]
    fn is_empty(&self) -> bool {
        self.waiters.lock().is_empty()
    }
}

/// Outstanding requests and the sequence number counters.
pub(super) struct Requests {
    zdo: Pending<ZdoKey, Vec<u8>>,
    /// For a command with a cluster specific response (genGroups `add` -> `addRsp`, ...): the
    /// `(cluster, command)` of that response.
    zcl: Pending<ZclKey, ZclReply, Option<(u16, u8)>>,
    /// An inter-PAN (Touchlink) request, by the `(cluster, command)` of its response.
    inter_pan: Pending<(u16, u8), InterPanReply>,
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
            zdo: Pending::default(),
            zcl: Pending::default(),
            inter_pan: Pending::default(),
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

    /// The response `waiter` waits for, or a timeout (counted from the first poll: after the
    /// request was sent).
    async fn wait<K: Eq + Hash, V, E>(&self, waiter: Waiter<'_, K, V, E>, what: &str) -> Result<V> {
        self.wait_for(waiter, what, None).await
    }

    /// [`Self::wait`] for `timeout` (herdsman's `{timeout}` of the request; `None`: the default
    /// of 10 s).
    async fn wait_for<K: Eq + Hash, V, E>(
        &self,
        mut waiter: Waiter<'_, K, V, E>,
        what: &str,
        timeout: Option<Duration>,
    ) -> Result<V> {
        let timeout = timeout.unwrap_or(self.timeout);
        match tokio::time::timeout(timeout, &mut waiter.rx).await {
            Ok(Ok(r)) => Ok(r),
            Ok(Err(_)) => bail!("{what}: request cancelled"),
            Err(_) => Err(ResponseTimeout {
                what: what.to_string(),
                timeout,
            }
            .into()),
        }
    }

    /// Hands a ZDO response (cluster with the response bit) to the request waiting for it.
    pub(super) fn resolve_zdo(&self, nwk: u16, cluster: u16, data: Vec<u8>) -> bool {
        let Some(seq) = zdo::response_seq(&data) else {
            return false;
        };
        cluster & 0x8000 != 0
            && self
                .zdo
                .resolve_if(&ZdoKey { nwk, cluster, seq }, |()| true, data)
    }

    /// Hands an inter-PAN frame to the request waiting for it: a cluster specific response
    /// (server to client) of the same cluster and command, as herdsman's waitress matches it.
    pub(super) fn resolve_inter_pan(&self, reply: InterPanReply) -> bool {
        let h = &reply.frame.header;
        let key = (reply.cluster, h.command);
        h.cluster_specific
            && h.server_to_client
            && (self.inter_pan).resolve_if(&key, |()| true, reply)
    }

    /// Hands a global ZCL response, or the cluster specific response a request waits for, to
    /// that request.
    pub(super) fn resolve_zcl(&self, reply: &ZclReply) -> bool {
        let h = &reply.frame.header;
        let key = ZclKey {
            nwk: reply.nwk,
            seq: h.seq,
        };
        if h.cluster_specific && h.server_to_client {
            let wanted = Some((reply.cluster, h.command));
            return self
                .zcl
                .resolve_if(&key, |specific| *specific == wanted, reply.clone());
        }
        let is_response = !h.cluster_specific
            && matches!(
                h.command,
                cmd::READ_RSP
                    | cmd::WRITE_RSP
                    | cmd::WRITE_STRUCTURED_RSP
                    | cmd::CONFIGURE_REPORTING_RSP
                    | cmd::READ_REPORTING_CONFIG_RSP
                    | cmd::DEFAULT_RSP
            );
        is_response && self.zcl.resolve_if(&key, |_| true, reply.clone())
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
    /// herdsman `disableRecovery`: no second attempt, no recovery of a missing response.
    pub disable_recovery: bool,
    /// herdsman `sendPolicy` (`None`: [`SendPolicy::default_for`] the command).
    pub send_policy: Option<SendPolicy>,
    /// herdsman `{timeout}`: how long the response is waited for (`None`: 10 s).
    pub timeout: Option<Duration>,
    /// herdsman `{reservedBits}`: the frame control's reserved bits.
    pub reserved_bits: u8,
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
            disable_recovery: false,
            send_policy: None,
            timeout: None,
            reserved_bits: 0,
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
            server_to_client: C::SERVER_TO_CLIENT,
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

    pub fn send_policy(self, send_policy: Option<SendPolicy>) -> Self {
        Self {
            send_policy,
            ..self
        }
    }

    /// herdsman's options of the request: profile (else Home Automation), send policy,
    /// `disableRecovery`, source endpoint (else the coordinator's endpoint 1), timeout (else
    /// 10 s), `manufacturerCode: null` (after the manufacturer code is set: it drops the
    /// cluster's), `disableDefaultResponse: false` of a read or write.
    pub fn options(self, options: &ZclOptions) -> Self {
        Self {
            manufacturer_code: self
                .manufacturer_code
                .filter(|_| !options.no_manufacturer_code),
            profile: options.profile.unwrap_or(HA_PROFILE),
            src_endpoint: options.src_endpoint.unwrap_or(COORDINATOR_ENDPOINT),
            send_policy: options.send_policy,
            disable_recovery: options.disable_recovery,
            timeout: options
                .timeout_ms
                .map(|ms| Duration::from_millis(ms.into())),
            disable_default_response: if options.default_response {
                Some(false)
            } else {
                self.disable_default_response
            },
            tsn: options.tsn.or(self.tsn),
            reserved_bits: options.reserved_bits,
            server_to_client: options.server_to_client.unwrap_or(self.server_to_client),
            ..self
        }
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

/// The default response with `status` to the command `command` with sequence number `seq`, sent
/// `server_to_client` (the other direction than the command), asking for no response.
pub(super) fn default_response(
    command: u8,
    status: u8,
    seq: u8,
    server_to_client: bool,
    manufacturer_code: Option<u16>,
) -> Frame {
    Frame {
        header: zcl::Header {
            cluster_specific: false,
            reserved_frame_type: false,
            reserved_bits: 0,
            manufacturer_code,
            server_to_client,
            disable_default_response: true,
            seq,
            command: cmd::DEFAULT_RSP,
        },
        payload: vec![command, status],
    }
}

/// An inter-PAN ZCL frame as herdsman makes it (Touchlink, `sendRaw` with `interPan`):
/// cluster specific, client to server, sequence number 0, no default response.
pub(super) fn inter_pan_zcl(
    command: u8,
    manufacturer_code: Option<u16>,
    payload: Vec<u8>,
) -> Vec<u8> {
    Frame::request(true, command, 0, manufacturer_code, payload).encode()
}

/// [`inter_pan_zcl`] of a command of herdsman's table.
pub(super) fn inter_pan_frame<C: ClusterCommand>(command: &C) -> Vec<u8> {
    inter_pan_zcl(C::ID, None, command.payload())
}

impl Zigbee {
    /// Broadcasts an inter-PAN command (herdsman `sendZclFrameInterPANBroadcast`) and waits
    /// `timeout` for its response: the device that answered first.
    pub(super) async fn inter_pan_request<C: WithResponse>(
        &self,
        command: &C,
        timeout: Duration,
    ) -> Result<Ieee> {
        let zcl = inter_pan_frame(command);
        let response = (C::CLUSTER_ID, C::RESPONSE);
        let what = format!("Inter-PAN {} response", C::CLUSTER);
        let reply = self.inter_pan_exchange(&zcl, response, &what, timeout);
        Ok(reply.await?.source)
    }

    /// Broadcasts the inter-PAN frame `zcl` and waits `timeout` for the frame `response`
    /// (cluster, command) answering it.
    pub(super) async fn inter_pan_exchange(
        &self,
        zcl: &[u8],
        response: (u16, u8),
        what: &str,
        timeout: Duration,
    ) -> Result<InterPanReply> {
        let link = self.link()?;
        let waiter = (self.requests.inter_pan).register(response, ());
        let reply = self.requests.wait_for(waiter, what, Some(timeout));
        link.inter_pan_request(response.0, zcl, reply).await
    }

    pub(super) async fn zdo_request(
        &self,
        nwk: u16,
        cluster: u16,
        build: impl FnOnce(u8) -> Vec<u8>,
    ) -> Result<Vec<u8>> {
        let seq = self.requests.next_zdo_seq();
        let key = ZdoKey {
            nwk,
            cluster: cluster | 0x8000,
            seq,
        };
        let link = self.link()?;
        let payload = build(seq);
        let frame = Unicast {
            nwk,
            profile: zdo::PROFILE,
            cluster,
            src_endpoint: 0,
            dst_endpoint: 0,
            payload: &payload,
            expects_response: true,
            disable_recovery: false,
        };
        let what = format!("ZDO {cluster:#06x} to {nwk:#06x}");
        let response = || {
            let waiter = self.requests.zdo.register(key.clone(), ());
            self.requests.wait(waiter, &what)
        };
        link.request(frame, response).await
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
        frame.header.reserved_bits = req.reserved_bits;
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

    /// Sends a ZCL frame now and, when `req.wait`, returns the response as it came: one attempt
    /// of [`Self::zcl_exchange`].
    pub(super) async fn zcl_transmit(&self, req: ZclRequest) -> Result<Option<ZclReply>> {
        let frame = self.zcl_frame(&req);
        let ZclRequest {
            nwk,
            endpoint,
            cluster,
            wait,
            profile,
            response,
            src_endpoint,
            disable_recovery,
            timeout,
            ..
        } = req;
        let link = self.link()?;
        let payload = frame.encode();
        let unicast = Unicast {
            nwk,
            profile,
            cluster,
            src_endpoint,
            dst_endpoint: endpoint,
            payload: &payload,
            expects_response: wait || !frame.header.disable_default_response,
            disable_recovery,
        };
        if !wait {
            link.send(unicast).await?;
            return Ok(None);
        }
        let key = ZclKey {
            nwk,
            seq: frame.header.seq,
        };
        let what = format!("ZCL {} to {nwk:#06x}", zcl::cluster_name(cluster));
        let expects = response.map(|c| (cluster, c));
        let response = || {
            let waiter = self.requests.zcl.register(key.clone(), expects);
            self.requests.wait_for(waiter, &what, timeout)
        };
        let reply = link.request(unicast, response).await?;
        Ok(Some(reply))
    }

    /// Sends a request to a group (destination endpoint 0xff) or a broadcast address, without
    /// a response.
    pub(super) async fn zcl_multicast(
        &self,
        destination: Destination,
        req: &ZclRequest,
    ) -> Result<()> {
        let payload = self.zcl_frame(req).encode();
        let frame = Multicast {
            destination,
            profile: req.profile,
            cluster: req.cluster,
            src_endpoint: req.src_endpoint,
            payload: &payload,
        };
        self.link()?.multicast(frame).await
    }

    /// herdsman `endpoint.commandResponse`: a cluster specific server -> client command (with the
    /// sequence number of the request it answers), no default response requested.
    #[expect(
        clippy::too_many_arguments,
        reason = "herdsman's commandResponse(cluster, command, payload, {sendPolicy}, tsn) and the address"
    )]
    pub async fn send_zcl_response(
        &self,
        nwk: u16,
        endpoint: u8,
        cluster: u16,
        command: u8,
        tsn: Option<u8>,
        payload: Vec<u8>,
        send_policy: Option<SendPolicy>,
    ) -> CoreResult<()> {
        let req = ZclRequest::specific(nwk, endpoint, cluster, command, payload)
            .wait(false)
            .reply(true, tsn)
            .send_policy(send_policy);
        self.zcl_request(req).await?;
        Ok(())
    }

    /// A default response with `status` (herdsman `endpoint.defaultResponse`) to a client ->
    /// server command.
    pub async fn send_default_response(
        &self,
        nwk: u16,
        endpoint: u8,
        cluster: u16,
        command: u8,
        tsn: u8,
        status: u8,
    ) -> CoreResult<()> {
        let f = default_response(command, status, tsn, true, None);
        self.send_frame(nwk, endpoint, cluster, &f).await?;
        Ok(())
    }

    /// Sends a ready-made frame (an answer to the device: default or read response) from the
    /// coordinator endpoint, after the requests to the device that came before.
    pub(super) async fn send_frame(
        &self,
        nwk: u16,
        endpoint: u8,
        cluster: u16,
        frame: &Frame,
    ) -> Result<()> {
        let from = (COORDINATOR_ENDPOINT, HA_PROFILE);
        self.send_frame_from(from, nwk, endpoint, cluster, frame)
            .await
    }

    /// [`Self::send_frame`] from the coordinator's `src_endpoint`, on `profile`.
    pub(super) async fn send_frame_from(
        &self,
        (src_endpoint, profile): (u8, u16),
        nwk: u16,
        endpoint: u8,
        cluster: u16,
        frame: &Frame,
    ) -> Result<()> {
        let payload = frame.encode();
        self.link()?
            .send(Unicast {
                nwk,
                profile,
                cluster,
                src_endpoint,
                dst_endpoint: endpoint,
                payload: &payload,
                expects_response: !frame.header.disable_default_response,
                disable_recovery: false,
            })
            .await
    }
}

#[cfg(test)]
mod tests;
