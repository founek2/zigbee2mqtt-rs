//! Pending [`devices::Action::Timer`]s and running polls (key `#poll<n>`), per device or
//! group and key.

use parking_lot::{Mutex, MutexGuard};
use std::collections::HashMap;

use tokio::task::AbortHandle;

use protocol::types::EntityId;

/// device or group -> key -> pending timers
#[derive(Default)]
pub(super) struct Timers {
    devices: Mutex<HashMap<EntityId, HashMap<String, Vec<AbortHandle>>>>,
}

impl Timers {
    fn lock(&self) -> MutexGuard<'_, HashMap<EntityId, HashMap<String, Vec<AbortHandle>>>> {
        self.devices.lock()
    }

    /// Adds a pending timer; timers of the owner that already ran are forgotten.
    pub(super) fn add(&self, owner: EntityId, key: &str, handle: AbortHandle) {
        let mut devices = self.lock();
        let keys = devices.entry(owner).or_default();
        for handles in keys.values_mut() {
            handles.retain(|h| !h.is_finished());
        }
        keys.retain(|_, handles| !handles.is_empty());
        keys.entry(key.to_string()).or_default().push(handle);
    }

    /// Cancels the pending timers of the owner with this key.
    pub(super) fn cancel(&self, owner: EntityId, key: &str) {
        let mut devices = self.lock();
        let Some(keys) = devices.get_mut(&owner) else {
            return;
        };
        for h in keys.remove(key).unwrap_or_default() {
            h.abort();
        }
        if keys.is_empty() {
            devices.remove(&owner);
        }
    }

    /// Cancels every pending timer of the owner (it left or was removed).
    pub(super) fn clear(&self, owner: EntityId) {
        let keys = self.lock().remove(&owner).unwrap_or_default();
        for h in keys.into_values().flatten() {
            h.abort();
        }
    }

    #[cfg(any(test, feature = "test-support"))]
    pub(super) fn pending(&self, owner: EntityId) -> usize {
        self.lock()
            .get(&owner)
            .map_or(0, |keys| keys.values().map(Vec::len).sum())
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;
    use protocol::types::Ieee;

    const A: EntityId = EntityId::Device(Ieee(1));
    const B: EntityId = EntityId::Group(1);

    fn sleeping() -> AbortHandle {
        tokio::spawn(tokio::time::sleep(Duration::from_secs(3600))).abort_handle()
    }

    #[tokio::test]
    async fn cancel_and_clear_abort_the_pending_timers() {
        let timers = Timers::default();
        let (a, b, c) = (sleeping(), sleeping(), sleeping());
        timers.add(A, "no_occupancy_since", a.clone());
        timers.add(A, "other", b.clone());
        timers.add(B, "no_occupancy_since", c.clone());
        timers.cancel(A, "no_occupancy_since");
        tokio::task::yield_now().await;
        assert!(a.is_finished() && !b.is_finished());
        assert_eq!(timers.pending(A), 1);

        timers.clear(A);
        tokio::task::yield_now().await;
        assert!(b.is_finished(), "cleared with the device");
        assert_eq!(timers.pending(A), 0);
        assert!(!c.is_finished(), "other owners keep their timers");
    }

    #[tokio::test]
    async fn finished_timers_are_forgotten() {
        let timers = Timers::default();
        let done = tokio::spawn(async {});
        let handle = done.abort_handle();
        done.await.unwrap();
        timers.add(A, "a", handle);
        timers.add(A, "b", sleeping());
        assert_eq!(timers.pending(A), 1);
    }
}
