//! Sending frames the way zigbee-herdsman's zstack adapter does (`sendZclFrameToEndpoint`,
//! `sendZdo`, `sendZclFrameToGroup`): a ZCL frame waits for its `AF_DATA_CONFIRM` and is sent
//! again, after a pause or a recovery step, while the confirm reports a recoverable failure.
//!
//! zigbee-znp has no `UTIL_ASSOC_GET_WITH_ADDRESS` / `UTIL_ASSOC_REMOVE` / `UTIL_ASSOC_ADD`,
//! `ZDO_EXT_ROUTE_DISC` or `ZDO_NWK_ADDR_REQ`, so herdsman's association table rewrite, its
//! route discovery and its network address check are left out: a route discovery is only its
//! settling pause, the network address check does nothing.

use std::collections::HashMap;
use std::fmt;
use std::future::Future;
use std::sync::Arc;
use std::time::Duration;

use anyhow::{Context, Result, bail};
use parking_lot::Mutex;
use tokio::sync::oneshot;
use zigbee_znp::Request;
use zigbee_znp::ids::addr_mode;

use super::{DEFAULT_RADIUS, MAX_AF_DATA, ZnpAdapter, startup, status};
use crate::{Destination, Multicast, Unicast, ZIGBEE_DIRECT_CLUSTER};
use protocol::zdo;

/// The data confirm of a frame to a device: herdsman waits as long as for the response.
const DATA_CONFIRM_TIMEOUT: Duration = Duration::from_secs(10);
/// herdsman `sendZclFrameToGroup`: `dataRequestExtended(.., 3000, true)`
const GROUP_CONFIRM_TIMEOUT: Duration = Duration::from_secs(3);
/// herdsman `dataRequestExtended`'s `attemptsLeft`
const GROUP_RETRIES: u8 = 5;
/// The pause before sending again.
const RETRY_WAIT: Duration = Duration::from_secs(2);
/// herdsman `discoverRoute(.., waitSettled)`: the pause for a discovered route to settle.
const ROUTE_SETTLE: Duration = Duration::from_secs(3);
/// herdsman `sendZclFrameToGroup`: a group frame keeps its place in the queue this long.
const MULTICAST_HOLD: Duration = Duration::from_millis(200);
/// `AF_DATA_REQUEST` option `AF_EN_SECURITY` (APS encryption)
const EN_SECURITY: u8 = 0x40;

const SUCCESS: u8 = 0x00;
const BUFFER_FULL: u8 = 0x11;
const MAC_NO_RESOURCES: u8 = 0x1a;
const NWK_NO_ROUTE: u8 = 0xcd;
const MAC_CHANNEL_ACCESS_FAILURE: u8 = 0xe1;
const MAC_NO_ACK: u8 = 0xe9;
const MAC_TRANSACTION_EXPIRED: u8 = 0xf0;

/// The confirm statuses herdsman recovers from.
const RECOVERABLE: [u8; 6] = [
    NWK_NO_ROUTE,
    MAC_NO_ACK,
    MAC_CHANNEL_ACCESS_FAILURE,
    MAC_TRANSACTION_EXPIRED,
    BUFFER_FULL,
    MAC_NO_RESOURCES,
];

/// The `AF_DATA_CONFIRM`s awaited, by transaction id (herdsman `znp.waitFor(AREQ, AF,
/// "dataConfirm", undefined, transid)`).
#[derive(Clone, Default)]
pub(super) struct Confirms(Arc<Mutex<HashMap<u8, oneshot::Sender<u8>>>>);

/// A data request waiting for its confirm; dropping it forgets the request.
struct Confirm<'a> {
    confirms: &'a Confirms,
    trans_id: u8,
    rx: oneshot::Receiver<u8>,
}

impl Confirms {
    /// Waits for the confirm of `trans_id`, registered before the request goes out.
    fn expect(&self, trans_id: u8) -> Confirm<'_> {
        let (tx, rx) = oneshot::channel();
        self.0.lock().insert(trans_id, tx);
        Confirm {
            confirms: self,
            trans_id,
            rx,
        }
    }

    /// Hands a confirm to the request waiting for it; false when none does.
    pub(super) fn resolve(&self, trans_id: u8, status: u8) -> bool {
        let waiter = self.0.lock().remove(&trans_id);
        waiter.is_some_and(|tx| tx.send(status).is_ok())
    }
}

impl Confirm<'_> {
    /// The confirm's status, `None` when none came within `timeout`.
    async fn wait(mut self, timeout: Duration) -> Option<u8> {
        tokio::time::timeout(timeout, &mut self.rx).await.ok()?.ok()
    }
}

impl Drop for Confirm<'_> {
    fn drop(&mut self) {
        self.confirms.0.lock().remove(&self.trans_id);
    }
}

/// herdsman `DataConfirmError`: a data request whose confirm reported a failure (`None`: no
/// confirm in time).
#[derive(Debug)]
pub(super) struct DataConfirmError(Option<u8>);

impl fmt::Display for DataConfirmError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Some(code) = self.0 else {
            return f.write_str("Data request failed with error: 'TIMEOUT'");
        };
        let name = status::name(code).unwrap_or("undefined");
        write!(f, "Data request failed with error: '{name}' ({code:#x})")
    }
}

impl std::error::Error for DataConfirmError {}

/// What is done before a frame is sent again.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Step {
    Wait(Duration),
    DiscoverRoute,
    CheckNetworkAddress,
}

/// herdsman `sendZclFrameToEndpointInternal`'s recovery state across the attempts of one frame.
#[derive(Debug, Default)]
struct Recovery {
    /// attempts made so far
    attempts: u8,
    discovered_route: bool,
    checked_network_address: bool,
}

impl Recovery {
    /// An attempt failed with the confirm `status` (`None`: no confirm in time): the step
    /// before the next attempt, or `None` to give up. Five attempts at most.
    fn next(&mut self, status: Option<u8>, disable_recovery: bool) -> Option<Step> {
        let attempt = self.attempts;
        self.attempts += 1;
        let status = status?;
        if attempt >= 4 || !RECOVERABLE.contains(&status) || disable_recovery {
            return None;
        }
        if matches!(
            status,
            MAC_CHANNEL_ACCESS_FAILURE | BUFFER_FULL | MAC_NO_RESOURCES
        ) {
            return Some(Step::Wait(RETRY_WAIT));
        }
        // (herdsman first removes a device that isn't the coordinator's child any more from
        // the association table on MAC_TRANSACTION_EXPIRED; needs UTIL_ASSOC_*)
        if attempt >= 1 && !self.discovered_route {
            self.discovered_route = true;
            return Some(Step::DiscoverRoute);
        }
        if attempt >= 1 && !self.checked_network_address {
            self.checked_network_address = true;
            return Some(Step::CheckNetworkAddress);
        }
        Some(Step::Wait(RETRY_WAIT))
    }
}

/// Sends a frame with `send` (which returns its confirm status, `None` for none in time) until
/// it is confirmed, taking `step` between attempts as [`Recovery`] decides.
async fn with_recovery<S, R>(
    nwk: u16,
    disable_recovery: bool,
    mut send: impl FnMut() -> S,
    mut step: impl FnMut(Step) -> R,
) -> Result<()>
where
    S: Future<Output = Result<Option<u8>>>,
    R: Future<Output = Result<()>>,
{
    let mut recovery = Recovery::default();
    loop {
        let status = send().await?;
        if status == Some(SUCCESS) {
            return Ok(());
        }
        let attempt = recovery.attempts;
        tracing::debug!("Data confirm error ({nwk:#06x},{status:?},{attempt})");
        match recovery.next(status, disable_recovery) {
            None => return Err(DataConfirmError(status).into()),
            Some(Step::Wait(wait)) => {
                tracing::debug!("Wait {}ms", wait.as_millis());
                tokio::time::sleep(wait).await;
            }
            Some(s) => step(s).await?,
        }
    }
}

impl ZnpAdapter {
    /// herdsman `nextTransactionID`: 1 to 255.
    fn next_trans_id(&self) -> u8 {
        loop {
            let id = self
                .trans_id
                .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            if id != 0 {
                return id;
            }
        }
    }

    pub(super) async fn unicast(&self, f: Unicast<'_>) -> Result<()> {
        if f.profile == zdo::PROFILE {
            return self.zdo(f).await;
        }
        // AF_DATA_REQUEST has no profile: the frame carries the profile of the registered source
        // endpoint (zigbee-herdsman `selectSourceEndpoint`)
        let src_endpoint = startup::source_endpoint(f.src_endpoint, f.profile)?;
        let send = || self.data_request(f, src_endpoint);
        let step = |s| self.recovery_step(f.nwk, s);
        with_recovery(f.nwk, f.disable_recovery, send, step)
            .await
            .with_context(|| format!("unicast to {:#06x} failed", f.nwk))
    }

    /// herdsman `dataRequest`: sends the frame and waits for its confirm.
    async fn data_request(&self, f: Unicast<'_>, src_endpoint: u8) -> Result<Option<u8>> {
        let trans_id = self.next_trans_id();
        let options = if f.cluster == ZIGBEE_DIRECT_CLUSTER {
            EN_SECURITY
        } else {
            0
        };
        let request = if f.payload.len() <= MAX_AF_DATA {
            Request::AfDataRequest {
                destination: f.nwk,
                destination_endpoint: f.dst_endpoint,
                source_endpoint: src_endpoint,
                cluster: f.cluster,
                trans_id,
                options,
                radius: DEFAULT_RADIUS,
                data: f.payload.to_vec(),
            }
        } else {
            Request::AfDataRequestExt {
                addr_mode: addr_mode::SHORT,
                destination: u64::from(f.nwk),
                destination_endpoint: f.dst_endpoint,
                destination_pan: 0,
                source_endpoint: src_endpoint,
                cluster: f.cluster,
                trans_id,
                options,
                radius: DEFAULT_RADIUS,
                data: f.payload.to_vec(),
            }
        };
        let confirm = self.confirms.expect(trans_id);
        self.znp.request_ok(request).await?;
        Ok(confirm.wait(DATA_CONFIRM_TIMEOUT).await)
    }

    async fn recovery_step(&self, nwk: u16, step: Step) -> Result<()> {
        match step {
            Step::Wait(wait) => tokio::time::sleep(wait).await,
            Step::DiscoverRoute => self.discover_route(nwk).await,
            Step::CheckNetworkAddress => {
                tracing::debug!("Can't check the network address of {nwk:#06x} (no NWK_addr_req)");
            }
        }
        Ok(())
    }

    /// herdsman `discoverRoute`: `ZDO_EXT_ROUTE_DISC` (not in zigbee-znp, left out), then a
    /// pause for the route to settle.
    async fn discover_route(&self, nwk: u16) {
        tracing::debug!("Discovering route to {nwk}");
        tokio::time::sleep(ROUTE_SETTLE).await;
    }

    /// A ZDO frame as `ZDO_SEND_DATA`; a node descriptor request that fails is sent again once
    /// after a route discovery (herdsman `sendZdoInternal`).
    async fn zdo(&self, f: Unicast<'_>) -> Result<()> {
        let Some((&tsn, data)) = f.payload.split_first() else {
            bail!("empty ZDO frame")
        };
        let send = || {
            self.znp.request_ok(Request::ZdoSendData {
                destination: f.nwk,
                tsn,
                cluster: f.cluster,
                data: data.to_vec(),
            })
        };
        let mut sent = send().await;
        if sent.is_err() && f.cluster == zdo::cluster::NODE_DESCRIPTOR_REQ {
            tracing::debug!(
                "Discover route to '{}' because node descriptor request failed",
                f.nwk
            );
            self.discover_route(f.nwk).await;
            sent = send().await;
        }
        sent.with_context(|| format!("ZDO {:#06x} to {:#06x} failed", f.cluster, f.nwk))?;
        Ok(())
    }

    /// herdsman `recoverUnanswered` part of `sendZclFrameToEndpointInternal`: no response
    /// may mean the device is asleep and the coordinator didn't flag the frame pending, or
    /// the route is wrong. herdsman rewrites the association table entry (needs UTIL_ASSOC_*,
    /// left out) and discovers the route; the frame is then sent once more.
    pub(super) async fn recover_unanswered(&self, f: Unicast<'_>) -> Result<bool> {
        if f.profile == zdo::PROFILE {
            return Ok(false);
        }
        tracing::debug!("Response timeout recovery ({:#06x})", f.nwk);
        self.discover_route(f.nwk).await;
        Ok(true)
    }

    /// herdsman `sendZclFrameToGroup` and `sendZclFrameToAll`, then a pause for the frame to
    /// settle in the network.
    pub(super) async fn multicast(&self, m: Multicast<'_>) -> Result<()> {
        let src_endpoint = startup::source_endpoint(m.src_endpoint, m.profile)?;
        match m.destination {
            Destination::Group(group) => {
                self.group_request(group, src_endpoint, m.cluster, m.payload)
                    .await?;
            }
            // `AF_DATA_REQUEST_EXT` to the 16 bit broadcast address, its confirm not waited for
            Destination::Broadcast { address, endpoint } => {
                (self.znp)
                    .request_ok(Request::AfDataRequestExt {
                        addr_mode: addr_mode::SHORT,
                        destination: u64::from(address),
                        destination_endpoint: endpoint,
                        destination_pan: 0,
                        source_endpoint: src_endpoint,
                        cluster: m.cluster,
                        trans_id: self.next_trans_id(),
                        options: 0,
                        radius: DEFAULT_RADIUS,
                        data: m.payload.to_vec(),
                    })
                    .await
                    .with_context(|| format!("broadcast to {address:#06x} failed"))?;
            }
        }
        tokio::time::sleep(MULTICAST_HOLD).await;
        Ok(())
    }

    /// `AF_DATA_REQUEST_EXT` with group addressing, sent again while the confirm reports a
    /// busy channel or full buffers.
    async fn group_request(
        &self,
        group: u16,
        src_endpoint: u8,
        cluster: u16,
        payload: &[u8],
    ) -> Result<()> {
        let mut retries = GROUP_RETRIES;
        loop {
            let trans_id = self.next_trans_id();
            let confirm = self.confirms.expect(trans_id);
            (self.znp)
                .request_ok(Request::AfDataRequestExt {
                    addr_mode: addr_mode::GROUP,
                    destination: u64::from(group),
                    destination_endpoint: 0xff,
                    destination_pan: 0,
                    source_endpoint: src_endpoint,
                    cluster,
                    trans_id,
                    options: 0,
                    radius: DEFAULT_RADIUS,
                    data: payload.to_vec(),
                })
                .await
                .with_context(|| format!("multicast to group {group} failed"))?;
            let Some(status) = confirm.wait(GROUP_CONFIRM_TIMEOUT).await else {
                bail!("AREQ - AF - dataConfirm after 3000ms");
            };
            match status {
                SUCCESS => break,
                MAC_CHANNEL_ACCESS_FAILURE | BUFFER_FULL if retries > 0 => {
                    retries -= 1;
                    tokio::time::sleep(RETRY_WAIT).await;
                }
                _ => return Err(DataConfirmError(Some(status)).into()),
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests;
