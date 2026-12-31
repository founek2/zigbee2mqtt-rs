//! The acknowledgement timer, as zigbee-herdsman's `ash.ts` keeps it (`ackTimer`, `ackPeriod`,
//! `adjustAckPeriod`, `timeouts`).
//!
//! It runs while a data frame is unacknowledged. Its period starts at 800 ms, doubles each time
//! it expires and otherwise follows the measured acknowledgement time, within 400 to 2400 ms.
//! Six expiries in a row without an acknowledgement end the link.
//!
//! No clock is read here: the time is passed in, so the state machine stays testable without
//! one.

use std::time::Duration;

use tokio::time::Instant;

/// `CONFIG_ACK_TIME_INIT`, in milliseconds.
const ACK_TIME_INIT: u64 = 800;
/// `CONFIG_ACK_TIME_MIN`.
const ACK_TIME_MIN: u64 = 400;
/// `CONFIG_ACK_TIME_MAX`.
const ACK_TIME_MAX: u64 = 2400;

/// `ASH_MAX_TIMEOUTS`: expiries in a row after which the link is lost.
pub const MAX_TIMEOUTS: u8 = 6;

/// The timer and the count of its expiries.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct AckTimer {
    /// `ackPeriod`, in milliseconds.
    period: u64,
    /// When it was started (`ackTimer`); `None` while stopped.
    started: Option<Instant>,
    /// `timeouts`: expiries since the last acknowledgement that made progress.
    timeouts: u8,
}

impl AckTimer {
    /// A stopped timer with the initial period, as after a reset (`setAckPeriod(CONFIG_ACK_TIME_INIT)`).
    pub(super) const fn new() -> Self {
        Self {
            period: ACK_TIME_INIT,
            started: None,
            timeouts: 0,
        }
    }

    /// The current period.
    pub(super) const fn period(&self) -> Duration {
        Duration::from_millis(self.period)
    }

    /// When it expires, if it runs.
    pub(super) fn deadline(&self) -> Option<Instant> {
        self.started.map(|started| started + self.period())
    }

    /// Whether it runs and its period has passed at `now` (`ackTimerHasExpired`).
    pub(super) fn has_expired(&self, now: Instant) -> bool {
        self.deadline().is_some_and(|deadline| now >= deadline)
    }

    /// Starts it at `now` (`startAckTimer`), also when it already runs.
    pub(super) const fn start(&mut self, now: Instant) {
        self.started = Some(now);
    }

    /// Starts it at `now` unless it already runs (`ackTimerIsNotRunning`).
    pub(super) fn start_if_stopped(&mut self, now: Instant) {
        if self.started.is_none() {
            self.started = Some(now);
        }
    }

    /// Stops it (`stopAckTimer`).
    pub(super) const fn stop(&mut self) {
        self.started = None;
    }

    /// An acknowledgement that made progress: the count of expiries restarts, and the time it
    /// took is factored into the period (`adjustAckPeriod(false)`: seven eighths of the old
    /// period plus half the time measured). Leaves the timer stopped.
    pub(super) fn acknowledged(&mut self, now: Instant) {
        self.timeouts = 0;
        if let Some(started) = self.started {
            let took = u64::try_from(now.duration_since(started).as_millis()).unwrap_or(u64::MAX);
            let smoothed = (self.period.saturating_mul(7)).saturating_add(took.saturating_mul(4));
            self.period = smoothed >> 3;
        }
        self.clamp_and_stop();
    }

    /// The timer expired without an acknowledgement: the period doubles
    /// (`adjustAckPeriod(true)`) and the expiry is counted. Leaves the timer stopped and returns
    /// how many expiries came in a row.
    pub(super) fn expired(&mut self) -> u8 {
        self.period = self.period.saturating_mul(2);
        self.clamp_and_stop();
        self.timeouts = self.timeouts.saturating_add(1);
        self.timeouts
    }

    /// The end of `adjustAckPeriod`: the period is kept within its limits, the timer stopped.
    const fn clamp_and_stop(&mut self) {
        if self.period > ACK_TIME_MAX {
            self.period = ACK_TIME_MAX;
        } else if self.period < ACK_TIME_MIN {
            self.period = ACK_TIME_MIN;
        }
        self.started = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ms(n: u64) -> Duration {
        Duration::from_millis(n)
    }

    #[test]
    fn the_period_doubles_on_each_expiry_up_to_the_maximum() {
        let now = Instant::now();
        let mut timer = AckTimer::new();
        assert_eq!(timer.period(), ms(800));
        timer.start(now);
        assert!(!timer.has_expired(now + ms(799)));
        assert!(timer.has_expired(now + ms(800)));

        let periods: Vec<_> = (1..=MAX_TIMEOUTS)
            .map(|n| {
                assert_eq!(timer.expired(), n);
                timer.period()
            })
            .collect();
        assert_eq!(
            periods,
            [ms(1600), ms(2400), ms(2400), ms(2400), ms(2400), ms(2400)]
        );
        assert_eq!(timer.deadline(), None, "an expiry stops it");
    }

    #[test]
    fn the_period_follows_the_measured_time_within_its_limits() {
        // (7 x 800 + 4 x 100) / 8 = 750, then (7 x 750 + 4 x 100) / 8 = 706 (truncated)
        let now = Instant::now();
        let mut timer = AckTimer::new();
        timer.start(now);
        timer.acknowledged(now + ms(100));
        assert_eq!(timer.period(), ms(750));
        timer.start(now);
        timer.acknowledged(now + ms(100));
        assert_eq!(timer.period(), ms(706));
        assert_eq!(timer.deadline(), None, "an acknowledgement stops it");

        // a quick NCP brings it down to 400, never below
        for _ in 0..50 {
            timer.start(now);
            timer.acknowledged(now);
        }
        assert_eq!(timer.period(), ms(400));
    }

    #[test]
    fn an_acknowledgement_restarts_the_count_of_expiries() {
        let now = Instant::now();
        let mut timer = AckTimer::new();
        timer.expired();
        timer.expired();
        timer.acknowledged(now);
        assert_eq!(timer.expired(), 1);
    }
}
