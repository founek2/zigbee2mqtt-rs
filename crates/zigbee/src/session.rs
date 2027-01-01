//! The network's runtime that isn't stored: interviews and configures in progress, permit join,
//! the last joined device and the Touchlink operation.

use std::collections::{HashMap, HashSet};
use std::time::{Duration, Instant};

use protocol::types::Ieee;

/// zigbee-herdsman `DEFAULT_RESPONSE_DUPLICATE_WINDOW`: a frame with the transaction sequence
/// number answered last is a duplicate only this long.
const DEFAULT_RESPONSE_DUPLICATE_WINDOW: Duration = Duration::from_secs(8);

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
    /// per device: the transaction sequence number of the frame it got a default response to
    /// last, and when (herdsman `_lastDefaultResponseSequenceNumber` / `Time`)
    default_responses: HashMap<Ieee, (u8, Instant)>,
    /// a Touchlink operation runs, and the radio may be off the network's channel until it
    /// ends (herdsman `Touchlink.locked`)
    touchlink: bool,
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

    /// The configure of `ieee` ended; a failure counts as an attempt, a success clears them
    /// (zigbee2mqtt `this.attempts.delete(..)`). Returns the attempts.
    pub(super) fn end_configure(&mut self, ieee: Ieee, succeeded: bool) -> u8 {
        self.configuring.remove(&ieee);
        if succeeded {
            self.attempts.remove(&ieee);
            return 0;
        }
        let attempts = self.attempts.entry(ieee).or_default();
        *attempts = attempts.saturating_add(1);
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

    /// herdsman `sendDefaultResponse`: whether a frame of `ieee` with sequence number `seq` gets
    /// a default response at `now`, i.e. it isn't the frame answered last, received again
    /// within [`DEFAULT_RESPONSE_DUPLICATE_WINDOW`]. Records the answer.
    pub(super) fn answer_default_response(&mut self, ieee: Ieee, seq: u8, now: Instant) -> bool {
        let duplicate = self.default_responses.get(&ieee).is_some_and(|(last, at)| {
            *last == seq && now.duration_since(*at) < DEFAULT_RESPONSE_DUPLICATE_WINDOW
        });
        if !duplicate {
            self.default_responses.insert(ieee, (seq, now));
        }
        !duplicate
    }

    /// herdsman `Touchlink.lock(true)`: starts a Touchlink operation; `false` when one runs.
    pub(super) fn start_touchlink(&mut self) -> bool {
        !std::mem::replace(&mut self.touchlink, true)
    }

    /// The Touchlink operation ended (its channel restored, or the restore failed).
    pub(super) fn end_touchlink(&mut self) {
        self.touchlink = false;
    }

    pub(super) fn touchlink_running(&self) -> bool {
        self.touchlink
    }

    /// herdsman `resetTransient` (on a device announce or join).
    pub(super) fn reset_transient(&mut self, ieee: Ieee) {
        self.default_responses.remove(&ieee);
    }

    /// Forgets the interview and configures of a device that left or was removed.
    pub(super) fn forget(&mut self, ieee: Ieee) {
        self.interviewing.remove(&ieee);
        self.configuring.remove(&ieee);
        self.attempts.remove(&ieee);
        self.default_responses.remove(&ieee);
    }

    #[cfg(test)]
    pub(super) fn knows(&self, ieee: Ieee) -> bool {
        self.interviewing.contains(&ieee)
            || self.configuring.contains(&ieee)
            || self.attempts.contains_key(&ieee)
            || self.default_responses.contains_key(&ieee)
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
    /// unless forced; a success clears the attempts, so they count failures in a row.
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
        assert_eq!(s.end_configure(A, true), 0, "a success clears the attempts");
        assert!(
            s.start_configure(A, 3, false),
            "not forced once it succeeded"
        );
        assert_eq!(s.end_configure(A, false), 1);
        s.forget(A);
        assert!(!s.knows(A));
    }

    #[test]
    fn one_touchlink_operation_at_a_time() {
        let mut s = Session::default();
        assert!(s.start_touchlink());
        assert!(s.touchlink_running());
        assert!(!s.start_touchlink(), "already running");
        s.end_touchlink();
        assert!(!s.touchlink_running());
        assert!(s.start_touchlink());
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

    #[test]
    fn a_repeated_frame_is_answered_once_within_the_window() {
        let mut s = Session::default();
        let t = Instant::now();
        assert!(s.answer_default_response(A, 7, t));
        assert!(!s.answer_default_response(A, 7, t + Duration::from_millis(7999)));
        assert!(
            s.answer_default_response(A, 8, t),
            "another sequence number"
        );
        assert!(!s.answer_default_response(A, 8, t + Duration::from_secs(1)));
        let later = t + Duration::from_secs(9);
        assert!(
            s.answer_default_response(A, 8, later),
            "the window has passed"
        );
        s.reset_transient(A);
        assert!(
            s.answer_default_response(A, 8, later),
            "an announce resets it"
        );
        assert!(s.knows(A));
        s.forget(A);
        assert!(!s.knows(A));
    }
}
