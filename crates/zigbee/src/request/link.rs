//! The coordinator behind zigbee-herdsman's adapter queue: every frame the core sends, and
//! every other queued adapter call, goes through [`Link`].
//!
//! As in herdsman's EmberZNet and Z-Stack adapters, a frame to a device is a job keyed by the
//! device's network address, and a request holds its place through the wait for its
//! response (and, on Z-Stack, through the recovery when none came). Group frames, permit
//! join, install codes, backups and inter-PAN (Touchlink) calls are jobs without a key.

use std::future::Future;

use anyhow::Result;

use super::ResponseTimeout;
use super::queue::RequestQueue;
use adapter::{
    Adapter, AdapterError, AdapterResult, BoxFuture, CoordinatorBackup, JoinScope, Multicast,
    Unicast,
};
use protocol::types::Ieee;

/// The coordinator adapter and its request queue.
pub struct Link {
    adapter: Box<dyn Adapter>,
    queue: RequestQueue,
}

impl Link {
    /// `concurrent` is `advanced.adapter_concurrent`: requests running at once. Like herdsman's
    /// `concurrent || <default>`, none or 0 is the adapter's default
    /// ([`Adapter::default_concurrent`]).
    pub fn new(adapter: Box<dyn Adapter>, concurrent: Option<u8>) -> Self {
        let concurrent = concurrent
            .filter(|c| *c != 0)
            .unwrap_or_else(|| adapter.default_concurrent());
        tracing::debug!("Adapter concurrent: {concurrent}");
        Self {
            adapter,
            queue: RequestQueue::new(concurrent),
        }
    }

    /// Whether the coordinator has `endpoint` ([`Adapter::has_endpoint`]).
    pub(crate) fn has_endpoint(&self, endpoint: u8) -> bool {
        self.adapter.has_endpoint(endpoint)
    }

    /// Sends a frame to a device, after the requests to it that came before.
    pub(crate) async fn send(&self, frame: Unicast<'_>) -> Result<()> {
        let key = Some(frame.nwk);
        self.queue
            .execute(key, self.adapter.send_unicast(frame))
            .await
            .map_err(AdapterError::into_anyhow)?;
        // nobody waits for a response, so a delivery that fails later changes nothing
        Ok(())
    }

    /// Sends a frame to a device and waits for the response `response()` waits for (it is
    /// called before the frame goes out, so it may register the request first), holding the
    /// device's place in the queue until the response came or the wait failed. A delivery the
    /// coordinator reports as failed meanwhile ends the wait at once. When the response times
    /// out, the adapter may recover ([`Adapter::recover_unanswered`]) and the frame is sent and
    /// waited for once more (herdsman's `responseAttempt`).
    pub(crate) async fn request<T, F: Future<Output = Result<T>>>(
        &self,
        frame: Unicast<'_>,
        mut response: impl FnMut() -> F,
    ) -> Result<T> {
        let job = async {
            let mut recovered = false;
            loop {
                let answer = response();
                let sent = self.adapter.send_unicast(frame).await;
                let delivery = sent.map_err(AdapterError::into_anyhow)?;
                let answer = tokio::select! {
                    // a device may answer a frame whose acknowledgement got lost
                    biased;
                    answer = answer => answer,
                    e = delivery.failed() => Err(e.into_anyhow()),
                };
                match answer {
                    Err(e)
                        if e.is::<ResponseTimeout>() && !recovered && !frame.disable_recovery =>
                    {
                        recovered = true;
                        let recover = self.adapter.recover_unanswered(frame).await;
                        if !recover.map_err(AdapterError::into_anyhow)? {
                            return Err(e);
                        }
                    }
                    answer => return answer,
                }
            }
        };
        self.queue.execute(Some(frame.nwk), job).await
    }

    /// Sends a frame to a group (destination endpoint 0xff) or a broadcast address
    /// (herdsman `sendZclFrameToGroup` / `sendZclFrameToAll`).
    pub(crate) async fn multicast(&self, frame: Multicast<'_>) -> Result<()> {
        self.unkeyed(self.adapter.send_multicast(frame)).await
    }

    pub(crate) async fn permit_join(&self, seconds: u8, scope: JoinScope) -> Result<()> {
        self.unkeyed(self.adapter.permit_join(seconds, scope)).await
    }

    pub(crate) async fn add_install_code(
        &self,
        ieee: Ieee,
        key: Vec<u8>,
        hashed: bool,
    ) -> Result<()> {
        (self.unkeyed(self.adapter.add_install_code(ieee, key, hashed))).await
    }

    pub(crate) async fn backup(&self, in_database: Vec<Ieee>) -> Result<CoordinatorBackup> {
        self.unkeyed(self.adapter.backup(in_database)).await
    }

    /// herdsman `setChannelInterPAN`, see [`Adapter::set_channel_inter_pan`].
    pub(crate) async fn set_channel_inter_pan(&self, channel: u8) -> Result<()> {
        (self.unkeyed(self.adapter.set_channel_inter_pan(channel))).await
    }

    /// herdsman `restoreChannelInterPAN`.
    pub(crate) async fn restore_channel_inter_pan(&self) -> Result<()> {
        self.unkeyed(self.adapter.restore_channel_inter_pan()).await
    }

    /// herdsman `sendZclFrameInterPANToIeeeAddr`.
    pub(crate) async fn inter_pan_unicast(&self, to: Ieee, cluster: u16, zcl: &[u8]) -> Result<()> {
        (self.unkeyed(self.adapter.send_inter_pan_unicast(to, cluster, zcl))).await
    }

    /// herdsman `sendZclFrameInterPANBroadcast` with `disableResponse`.
    pub(crate) async fn inter_pan_broadcast(&self, cluster: u16, zcl: &[u8]) -> Result<()> {
        (self.unkeyed(self.adapter.send_inter_pan_broadcast(cluster, zcl))).await
    }

    /// herdsman `sendZclFrameInterPANBroadcast`: broadcasts an inter-PAN frame and waits for
    /// `response` (made before the frame goes out, so the waiter is registered first),
    /// holding its place in the queue meanwhile.
    pub(crate) async fn inter_pan_request<T>(
        &self,
        cluster: u16,
        zcl: &[u8],
        response: impl Future<Output = Result<T>>,
    ) -> Result<T> {
        let job = async {
            (self.adapter.send_inter_pan_broadcast(cluster, zcl).await)
                .map_err(AdapterError::into_anyhow)?;
            response.await
        };
        self.queue.execute(None, job).await
    }

    /// An adapter call as a job without a key.
    async fn unkeyed<T>(&self, call: BoxFuture<'_, AdapterResult<T>>) -> Result<T> {
        (self.queue.execute(None, call).await).map_err(AdapterError::into_anyhow)
    }
}

#[cfg(test)]
mod tests;
