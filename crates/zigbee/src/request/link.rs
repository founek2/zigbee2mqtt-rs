//! The coordinator behind zigbee-herdsman's adapter queue: every frame the core sends, and
//! every other queued adapter call, goes through [`Link`].
//!
//! As in herdsman's EmberZNet and Z-Stack adapters, a frame to a device is a job keyed by the
//! device's network address, and a request holds its place through the wait for its
//! response (and, on Z-Stack, through the recovery when none came). Group frames, permit
//! join, install codes and backups are jobs without a key.

use std::future::Future;

use anyhow::Result;

use super::ResponseTimeout;
use super::queue::RequestQueue;
use adapter::{Adapter, AdapterError, CoordinatorBackup, JoinScope, Unicast};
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

    /// Sends a frame to a device, after the requests to it that came before.
    pub(crate) async fn send(&self, frame: Unicast<'_>) -> Result<()> {
        let key = Some(frame.nwk);
        self.queue
            .execute(key, self.adapter.send_unicast(frame))
            .await
            .map_err(AdapterError::into_anyhow)
    }

    /// Sends a frame to a device and waits for the response `response()` waits for (it is
    /// called before the frame goes out, so it may register the request first), holding the
    /// device's place in the queue until the response came or the wait failed. When the
    /// response times out, the adapter may recover ([`Adapter::recover_unanswered`]) and the
    /// frame is sent and waited for once more (herdsman's `responseAttempt`).
    pub(crate) async fn request<T, F: Future<Output = Result<T>>>(
        &self,
        frame: Unicast<'_>,
        mut response: impl FnMut() -> F,
    ) -> Result<T> {
        let job = async {
            let mut recovered = false;
            loop {
                let answer = response();
                (self.adapter.send_unicast(frame).await).map_err(AdapterError::into_anyhow)?;
                match answer.await {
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

    /// Sends a frame to a group (destination endpoint 0xff).
    pub(crate) async fn multicast(
        &self,
        group: u16,
        profile: u16,
        cluster: u16,
        src_endpoint: u8,
        payload: &[u8],
    ) -> Result<()> {
        let send = (self.adapter).send_multicast(group, profile, cluster, src_endpoint, payload);
        self.queue
            .execute(None, send)
            .await
            .map_err(AdapterError::into_anyhow)
    }

    pub(crate) async fn permit_join(&self, seconds: u8, scope: JoinScope) -> Result<()> {
        let open = self.adapter.permit_join(seconds, scope);
        self.queue
            .execute(None, open)
            .await
            .map_err(AdapterError::into_anyhow)
    }

    pub(crate) async fn add_install_code(
        &self,
        ieee: Ieee,
        key: Vec<u8>,
        hashed: bool,
    ) -> Result<()> {
        let add = self.adapter.add_install_code(ieee, key, hashed);
        self.queue
            .execute(None, add)
            .await
            .map_err(AdapterError::into_anyhow)
    }

    pub(crate) async fn backup(&self) -> Result<CoordinatorBackup> {
        self.queue
            .execute(None, self.adapter.backup())
            .await
            .map_err(AdapterError::into_anyhow)
    }
}

#[cfg(test)]
mod tests;
