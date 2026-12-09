//! `advanced.adapter_concurrent`: at most that many frames handed to the coordinator at once
//! (zigbee-herdsman's adapter `Queue(concurrent)`), for every adapter family; without the
//! setting, the family's default.

use anyhow::{Context, Result};
use tokio::sync::Semaphore;

use super::{Adapter, BoxFuture, CoordinatorBackup, JoinScope, NetworkInfo, StartResult};
use protocol::types::Ieee;

/// An adapter whose sends wait for one of `concurrent` permits.
pub(super) struct Queued {
    inner: Box<dyn Adapter>,
    permits: Semaphore,
}

impl Queued {
    /// herdsman: `concurrent || <default>`, a queue of 0 would never run anything.
    pub(super) fn new(inner: Box<dyn Adapter>, concurrent: Option<u8>) -> Self {
        let concurrent = concurrent
            .filter(|c| *c != 0)
            .unwrap_or_else(|| inner.default_concurrent());
        tracing::debug!("Adapter concurrent: {concurrent}");
        Self {
            inner,
            permits: Semaphore::new(usize::from(concurrent)),
        }
    }

    async fn queued<T>(&self, f: BoxFuture<'_, Result<T>>) -> Result<T> {
        let _permit = self.permits.acquire().await.context("adapter stopped")?;
        f.await
    }
}

impl Adapter for Queued {
    fn info(&self) -> &NetworkInfo {
        self.inner.info()
    }

    fn start_result(&self) -> StartResult {
        self.inner.start_result()
    }

    fn send_unicast<'a>(
        &'a self,
        nwk: u16,
        profile: u16,
        cluster: u16,
        src_endpoint: u8,
        dst_endpoint: u8,
        payload: &'a [u8],
    ) -> BoxFuture<'a, Result<()>> {
        let send =
            (self.inner).send_unicast(nwk, profile, cluster, src_endpoint, dst_endpoint, payload);
        Box::pin(self.queued(send))
    }

    fn send_multicast<'a>(
        &'a self,
        group: u16,
        profile: u16,
        cluster: u16,
        src_endpoint: u8,
        payload: &'a [u8],
    ) -> BoxFuture<'a, Result<()>> {
        let send = (self.inner).send_multicast(group, profile, cluster, src_endpoint, payload);
        Box::pin(self.queued(send))
    }

    fn permit_join(&self, seconds: u8, scope: JoinScope) -> BoxFuture<'_, Result<()>> {
        Box::pin(self.queued(self.inner.permit_join(seconds, scope)))
    }

    fn add_install_code(
        &self,
        ieee: Ieee,
        key: Vec<u8>,
        hashed: bool,
    ) -> BoxFuture<'_, Result<()>> {
        Box::pin(self.queued(self.inner.add_install_code(ieee, key, hashed)))
    }

    fn backup(&self) -> BoxFuture<'_, Result<CoordinatorBackup>> {
        Box::pin(self.queued(self.inner.backup()))
    }

    fn default_concurrent(&self) -> u8 {
        self.inner.default_concurrent()
    }

    fn set_transmit_power(&self, dbm: i8) -> BoxFuture<'_, Result<()>> {
        self.inner.set_transmit_power(dbm)
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::time::Duration;

    use super::*;

    /// Counts the sends in flight; each takes 10 ms.
    struct Slow {
        info: NetworkInfo,
        in_flight: Arc<AtomicUsize>,
        max: Arc<AtomicUsize>,
        /// the family's default concurrency
        default: u8,
    }

    impl Adapter for Slow {
        fn info(&self) -> &NetworkInfo {
            &self.info
        }
        fn start_result(&self) -> StartResult {
            StartResult::Resumed
        }
        fn send_unicast<'a>(
            &'a self,
            _: u16,
            _: u16,
            _: u16,
            _: u8,
            _: u8,
            _: &'a [u8],
        ) -> BoxFuture<'a, Result<()>> {
            Box::pin(async move {
                let now = self.in_flight.fetch_add(1, Ordering::SeqCst) + 1;
                self.max.fetch_max(now, Ordering::SeqCst);
                tokio::time::sleep(Duration::from_millis(10)).await;
                self.in_flight.fetch_sub(1, Ordering::SeqCst);
                Ok(())
            })
        }
        fn permit_join(&self, _: u8, _: JoinScope) -> BoxFuture<'_, Result<()>> {
            Box::pin(async { Ok(()) })
        }
        fn add_install_code(&self, _: Ieee, _: Vec<u8>, _: bool) -> BoxFuture<'_, Result<()>> {
            Box::pin(async { Ok(()) })
        }
        fn backup(&self) -> BoxFuture<'_, Result<CoordinatorBackup>> {
            Box::pin(async { anyhow::bail!("no backup") })
        }
        fn default_concurrent(&self) -> u8 {
            self.default
        }
    }

    /// The most sends in flight at once when 10 are started with `concurrent` on an adapter
    /// whose default is 3.
    async fn max_in_flight(concurrent: Option<u8>) -> usize {
        let max = Arc::new(AtomicUsize::new(0));
        let slow = Slow {
            info: NetworkInfo {
                pan_id: 0,
                extended_pan_id: String::new(),
                channel: 11,
                ieee: Ieee::default(),
                firmware: String::new(),
                coordinator_type: "test",
            },
            in_flight: Arc::default(),
            max: max.clone(),
            default: 3,
        };
        let queued = Queued::new(Box::new(slow), concurrent);
        let sends = (0..10).map(|_| queued.send_unicast(1, 0x0104, 6, 1, 1, &[]));
        for r in futures::future::join_all(sends).await {
            r.unwrap();
        }
        max.load(Ordering::SeqCst)
    }

    /// herdsman `new Queue(concurrent || <default>)`: the setting, else (also for 0) the
    /// adapter family's default.
    #[tokio::test(start_paused = true)]
    async fn at_most_concurrent_sends() {
        assert_eq!(max_in_flight(Some(2)).await, 2);
        assert_eq!(max_in_flight(None).await, 3);
        assert_eq!(max_in_flight(Some(0)).await, 3);
    }
}
