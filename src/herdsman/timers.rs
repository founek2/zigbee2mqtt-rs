//! Pending [`crate::devices::Action::Timer`]s, per device and key.

use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard, PoisonError};

use tokio::task::AbortHandle;

/// device (IEEE address) -> key -> pending timers
#[derive(Default)]
pub(super) struct Timers {
    devices: Mutex<HashMap<String, HashMap<String, Vec<AbortHandle>>>>,
}

impl Timers {
    fn lock(&self) -> MutexGuard<'_, HashMap<String, HashMap<String, Vec<AbortHandle>>>> {
        self.devices.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Adds a pending timer; timers of the device that already ran are forgotten.
    pub(super) fn add(&self, ieee: &str, key: &str, handle: AbortHandle) {
        let mut devices = self.lock();
        let keys = devices.entry(ieee.to_string()).or_default();
        for handles in keys.values_mut() {
            handles.retain(|h| !h.is_finished());
        }
        keys.retain(|_, handles| !handles.is_empty());
        keys.entry(key.to_string()).or_default().push(handle);
    }

    /// Cancels the pending timers of the device with this key.
    pub(super) fn cancel(&self, ieee: &str, key: &str) {
        let mut devices = self.lock();
        let Some(keys) = devices.get_mut(ieee) else {
            return;
        };
        for h in keys.remove(key).unwrap_or_default() {
            h.abort();
        }
        if keys.is_empty() {
            devices.remove(ieee);
        }
    }

    /// Cancels every pending timer of the device (it left or was removed).
    pub(super) fn clear(&self, ieee: &str) {
        let keys = self.lock().remove(ieee).unwrap_or_default();
        for h in keys.into_values().flatten() {
            h.abort();
        }
    }

    #[cfg(test)]
    fn pending(&self, ieee: &str) -> usize {
        self.lock()
            .get(ieee)
            .map_or(0, |keys| keys.values().map(Vec::len).sum())
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;

    fn sleeping() -> AbortHandle {
        tokio::spawn(tokio::time::sleep(Duration::from_secs(3600))).abort_handle()
    }

    #[tokio::test]
    async fn cancel_and_clear_abort_the_pending_timers() {
        let timers = Timers::default();
        let (a, b, c) = (sleeping(), sleeping(), sleeping());
        timers.add("0x01", "no_occupancy_since", a.clone());
        timers.add("0x01", "other", b.clone());
        timers.add("0x02", "no_occupancy_since", c.clone());
        timers.cancel("0x01", "no_occupancy_since");
        tokio::task::yield_now().await;
        assert!(a.is_finished() && !b.is_finished());
        assert_eq!(timers.pending("0x01"), 1);

        timers.clear("0x01");
        tokio::task::yield_now().await;
        assert!(b.is_finished(), "cleared with the device");
        assert_eq!(timers.pending("0x01"), 0);
        assert!(!c.is_finished(), "other devices keep their timers");
    }

    #[tokio::test]
    async fn finished_timers_are_forgotten() {
        let timers = Timers::default();
        let done = tokio::spawn(async {});
        let handle = done.abort_handle();
        done.await.unwrap();
        timers.add("0x01", "a", handle);
        timers.add("0x01", "b", sleeping());
        assert_eq!(timers.pending("0x01"), 1);
    }
}
