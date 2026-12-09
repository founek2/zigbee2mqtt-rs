//! The coordinator behind zigbee-herdsman's adapter queue: every frame the core sends, and
//! every other queued adapter call, goes through [`Link`].
//!
//! As in herdsman's EmberZNet and Z-Stack adapters, a frame to a device is a job keyed by the
//! device's network address, and a request holds its place through the wait for its
//! response. Group frames, permit join, install codes and backups are jobs without a key.

use std::future::Future;

use anyhow::Result;

use super::queue::RequestQueue;
use adapter::{Adapter, CoordinatorBackup, JoinScope};
use protocol::types::Ieee;

/// The coordinator adapter and its request queue.
pub struct Link {
    adapter: Box<dyn Adapter>,
    queue: RequestQueue,
}

/// An APS frame to one device.
pub(crate) struct Unicast<'a> {
    pub nwk: u16,
    pub profile: u16,
    pub cluster: u16,
    pub src_endpoint: u8,
    pub dst_endpoint: u8,
    pub payload: &'a [u8],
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
        self.queue.execute(key, self.send_unicast(&frame)).await
    }

    /// Sends a frame to a device and waits for `response`, holding the device's place in the
    /// queue until the response came (or `response` failed).
    pub(crate) async fn request<T>(
        &self,
        frame: Unicast<'_>,
        response: impl Future<Output = Result<T>>,
    ) -> Result<T> {
        let job = async {
            self.send_unicast(&frame).await?;
            response.await
        };
        self.queue.execute(Some(frame.nwk), job).await
    }

    fn send_unicast<'a>(&'a self, f: &'a Unicast<'a>) -> impl Future<Output = Result<()>> + 'a {
        let Unicast {
            nwk,
            profile,
            cluster,
            src_endpoint,
            dst_endpoint,
            payload,
        } = *f;
        (self.adapter).send_unicast(nwk, profile, cluster, src_endpoint, dst_endpoint, payload)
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
        self.queue.execute(None, send).await
    }

    pub(crate) async fn permit_join(&self, seconds: u8, scope: JoinScope) -> Result<()> {
        let open = self.adapter.permit_join(seconds, scope);
        self.queue.execute(None, open).await
    }

    pub(crate) async fn add_install_code(
        &self,
        ieee: Ieee,
        key: Vec<u8>,
        hashed: bool,
    ) -> Result<()> {
        let add = self.adapter.add_install_code(ieee, key, hashed);
        self.queue.execute(None, add).await
    }

    pub(crate) async fn backup(&self) -> Result<CoordinatorBackup> {
        self.queue.execute(None, self.adapter.backup()).await
    }
}

#[cfg(test)]
mod tests;
