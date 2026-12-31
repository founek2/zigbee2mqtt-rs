//! The MQTT publisher's place on the bus. The bus never waits (a `broadcast` channel overwrites
//! what a subscriber hasn't taken), and everything runs on one thread, so a producer of many
//! messages waits for the publisher with [`Bus::room`] instead (zigbee2mqtt awaits each
//! publish, `mqtt.ts`).

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

use tokio::sync::Notify;
use tokio::sync::broadcast::{self, error::RecvError, error::TryRecvError};

use super::{Bus, Published};

/// How far the MQTT publisher is behind what was published.
#[derive(Default)]
pub(super) struct Backlog {
    /// Messages published on the bus.
    sent: AtomicU64,
    /// Messages the MQTT publisher took (or lost, lagging).
    taken: AtomicU64,
    /// Whether an [`MqttFeed`] exists: without one nobody is waited for.
    feeding: AtomicBool,
    /// Notified when the publisher has caught up.
    room: Notify,
}

impl Backlog {
    /// A message was published.
    pub(super) fn sent(&self) {
        self.sent.fetch_add(1, Ordering::Relaxed);
    }

    fn behind(&self) -> u64 {
        let sent = self.sent.load(Ordering::Relaxed);
        sent.saturating_sub(self.taken.load(Ordering::Relaxed))
    }
}

/// The MQTT publisher's subscription to the bus ([`Bus::subscribe_mqtt`]): it counts what is
/// taken, so [`Bus::room`] knows how far behind it is. Dropping it releases whoever waits.
pub struct MqttFeed {
    rx: broadcast::Receiver<Arc<Published>>,
    bus: Arc<Bus>,
}

impl MqttFeed {
    /// The next message, as [`broadcast::Receiver::recv`].
    ///
    /// # Errors
    ///
    /// [`RecvError::Lagged`] when messages were overwritten before they were taken,
    /// [`RecvError::Closed`] when the bus is gone.
    pub async fn recv(&mut self) -> Result<Arc<Published>, RecvError> {
        let received = self.rx.recv().await;
        match &received {
            Ok(_) => self.took(1),
            Err(RecvError::Lagged(n)) => self.took(*n),
            Err(RecvError::Closed) => {}
        }
        received
    }

    /// The next message if there is one, as [`broadcast::Receiver::try_recv`].
    ///
    /// # Errors
    ///
    /// As [`broadcast::Receiver::try_recv`].
    pub fn try_recv(&mut self) -> Result<Arc<Published>, TryRecvError> {
        let received = self.rx.try_recv();
        match &received {
            Ok(_) => self.took(1),
            Err(TryRecvError::Lagged(n)) => self.took(*n),
            Err(TryRecvError::Empty | TryRecvError::Closed) => {}
        }
        received
    }

    fn took(&self, messages: u64) {
        let backlog = &self.bus.backlog;
        backlog.taken.fetch_add(messages, Ordering::Relaxed);
        if !self.bus.is_backed_up() {
            backlog.room.notify_waiters();
        }
    }
}

impl Drop for MqttFeed {
    fn drop(&mut self) {
        let backlog = &self.bus.backlog;
        backlog.feeding.store(false, Ordering::Relaxed);
        backlog.room.notify_waiters();
    }
}

impl Bus {
    /// The MQTT publisher's subscription (one per bus): what it hasn't taken yet holds back
    /// the producers that wait for [`Self::room`].
    pub fn subscribe_mqtt(self: &Arc<Self>) -> MqttFeed {
        let rx = self.tx.subscribe();
        let backlog = &self.backlog;
        let sent = backlog.sent.load(Ordering::Relaxed);
        backlog.taken.store(sent, Ordering::Relaxed);
        backlog.feeding.store(true, Ordering::Relaxed);
        MqttFeed {
            rx,
            bus: self.clone(),
        }
    }

    /// Waits until the MQTT publisher is at most half the bus's capacity behind, so what is
    /// published next doesn't overwrite what it hasn't taken. Returns at once without MQTT.
    /// For producers of many messages at once (Home Assistant's discovery, the cached states),
    /// between their messages; never in the MQTT transport itself, which it would wait for.
    pub async fn room(&self) {
        loop {
            let notified = self.backlog.room.notified();
            tokio::pin!(notified);
            notified.as_mut().enable();
            if !self.is_backed_up() {
                return;
            }
            notified.await;
        }
    }

    fn is_backed_up(&self) -> bool {
        let backlog = &self.backlog;
        let half = u64::try_from(self.capacity / 2).unwrap_or(u64::MAX);
        backlog.feeding.load(Ordering::Relaxed) && backlog.behind() > half
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;

    fn publish(bus: &Bus, n: usize) {
        for i in 0..n {
            bus.publish(&format!("lamp{i}"), "{}".into(), false);
        }
    }

    #[tokio::test]
    async fn without_mqtt_nothing_waits() {
        let bus = Arc::new(Bus::with_capacity(8));
        let _frontend = bus.subscribe();
        publish(&bus, 100);
        bus.room().await;
    }

    #[tokio::test(start_paused = true)]
    async fn a_producer_waits_until_the_publisher_caught_up() {
        let bus = Arc::new(Bus::with_capacity(8));
        let mut feed = bus.subscribe_mqtt();
        publish(&bus, 4);
        bus.room().await; // half the capacity is room enough
        publish(&bus, 1);
        let waiting = tokio::time::timeout(Duration::from_secs(1), bus.room()).await;
        assert!(waiting.is_err(), "5 of 8 behind");

        let room = tokio::spawn({
            let bus = bus.clone();
            async move { bus.room().await }
        });
        feed.recv().await.expect("a message");
        room.await.expect("returns once 4 are behind");
    }

    #[tokio::test]
    async fn messages_lost_by_lagging_count_as_taken() {
        let bus = Arc::new(Bus::with_capacity(8));
        let mut feed = bus.subscribe_mqtt();
        publish(&bus, 20);
        assert!(matches!(feed.try_recv(), Err(TryRecvError::Lagged(12))));
        for _ in 0..4 {
            feed.try_recv().expect("kept");
        }
        bus.room().await;
    }

    #[tokio::test]
    async fn a_dropped_feed_releases_the_producers() {
        let bus = Arc::new(Bus::with_capacity(8));
        let feed = bus.subscribe_mqtt();
        publish(&bus, 8);
        let room = tokio::spawn({
            let bus = bus.clone();
            async move { bus.room().await }
        });
        tokio::task::yield_now().await;
        drop(feed);
        room.await.expect("released");
    }
}
