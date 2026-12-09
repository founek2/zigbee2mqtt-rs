//! The network's runtime that isn't stored: interviews and configures in progress, permit join
//! and the last joined device.

use std::collections::{HashMap, HashSet};

use protocol::types::Ieee;

#[derive(Default)]
pub(super) struct Session {
    interviewing: HashSet<Ieee>,
    /// configures running (zigbee2mqtt configure extension `configuring`)
    configuring: HashSet<Ieee>,
    /// failed configures per device (zigbee2mqtt configure extension `attempts`)
    attempts: HashMap<Ieee, u8>,
    /// end of the current permit join (epoch ms)
    permit_join_end: Option<i64>,
    last_joined: Option<Ieee>,
}

impl Session {
    /// Marks an interview of `ieee` as running; `false` when one already is.
    pub(super) fn start_interview(&mut self, ieee: Ieee) -> bool {
        self.interviewing.insert(ieee)
    }

    pub(super) fn end_interview(&mut self, ieee: Ieee) {
        self.interviewing.remove(&ieee);
    }

    pub(super) fn is_interviewing(&self, ieee: Ieee) -> bool {
        self.interviewing.contains(&ieee)
    }

    /// Marks a configure of `ieee` as running, unless one is or `max_attempts` failed already
    /// (any number with `force`).
    pub(super) fn start_configure(&mut self, ieee: Ieee, max_attempts: u8, force: bool) -> bool {
        let attempts = self.configure_attempts(ieee);
        if self.configuring.contains(&ieee) || (attempts >= max_attempts && !force) {
            return false;
        }
        self.configuring.insert(ieee)
    }

    /// The configure of `ieee` ended; a failure counts as an attempt. Returns the attempts.
    pub(super) fn end_configure(&mut self, ieee: Ieee, succeeded: bool) -> u8 {
        self.configuring.remove(&ieee);
        let attempts = self.attempts.entry(ieee).or_default();
        if !succeeded {
            *attempts = attempts.saturating_add(1);
        }
        *attempts
    }

    pub(super) fn configure_attempts(&self, ieee: Ieee) -> u8 {
        self.attempts.get(&ieee).copied().unwrap_or(0)
    }

    /// End of the current permit join (epoch ms).
    pub(super) fn permit_join_end(&self) -> Option<i64> {
        self.permit_join_end
    }

    pub(super) fn permit_join_until(&mut self, end: Option<i64>) {
        self.permit_join_end = end;
    }

    /// Ends the permit join if it is over at `now`; whether it did.
    pub(super) fn expire_permit_join(&mut self, now: i64) -> bool {
        let expired = self.permit_join_end.is_some_and(|end| end <= now);
        if expired {
            self.permit_join_end = None;
        }
        expired
    }

    pub(super) fn joined(&mut self, ieee: Ieee) {
        self.last_joined = Some(ieee);
    }

    /// The device that joined last (`device/rename` with `last`). Like zigbee2mqtt, it is kept
    /// when the device is removed.
    pub(super) fn last_joined(&self) -> Option<Ieee> {
        self.last_joined
    }

    /// Forgets the interview and configures of a device that left or was removed.
    pub(super) fn forget(&mut self, ieee: Ieee) {
        self.interviewing.remove(&ieee);
        self.configuring.remove(&ieee);
        self.attempts.remove(&ieee);
    }

    #[cfg(test)]
    pub(super) fn knows(&self, ieee: Ieee) -> bool {
        self.interviewing.contains(&ieee)
            || self.configuring.contains(&ieee)
            || self.attempts.contains_key(&ieee)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const A: Ieee = Ieee(0x0012_4b00_0000_0001);

    #[test]
    fn one_interview_at_a_time() {
        let mut s = Session::default();
        assert!(s.start_interview(A));
        assert!(!s.start_interview(A), "already running");
        assert!(s.is_interviewing(A));
        s.end_interview(A);
        assert!(!s.is_interviewing(A));
        assert!(s.start_interview(A));
    }

    /// zigbee2mqtt's configure extension: one configure at a time, at most 3 failed attempts
    /// unless forced.
    #[test]
    fn configures_count_failed_attempts() {
        let mut s = Session::default();
        for n in 1..=3 {
            assert!(s.start_configure(A, 3, false));
            assert!(!s.start_configure(A, 3, false), "running");
            assert_eq!(s.end_configure(A, false), n);
        }
        assert!(!s.start_configure(A, 3, false), "gave up");
        assert!(s.start_configure(A, 3, true), "forced");
        assert_eq!(s.end_configure(A, true), 3, "a success adds no attempt");
        s.forget(A);
        assert!(!s.knows(A));
    }

    #[test]
    fn permit_join_expires_at_its_end() {
        let mut s = Session::default();
        s.permit_join_until(Some(1000));
        assert!(!s.expire_permit_join(999));
        assert_eq!(s.permit_join_end(), Some(1000));
        assert!(s.expire_permit_join(1000));
        assert_eq!(s.permit_join_end(), None);
    }

    #[test]
    fn the_last_joined_device_outlives_forget() {
        let mut s = Session::default();
        s.joined(A);
        s.start_interview(A);
        s.forget(A);
        assert_eq!(s.last_joined(), Some(A));
        assert!(!s.knows(A));
    }
}
