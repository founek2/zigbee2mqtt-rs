//! The delays of Node's timers.

use std::time::Duration;

/// `setTimeout` / `setInterval`'s upper bound (2^31 − 1 ms, about 24.8 days).
pub const MAX_TIMER_MS: f64 = 2_147_483_647.0;

/// The delay of a zigbee2mqtt `setTimeout(f, ms)` / `setInterval(f, ms)`: clamped to
/// `0..=`[`MAX_TIMER_MS`], NaN as 0. Node takes 1 ms for a delay beyond the bound (with a
/// `TimeoutOverflowWarning`); keeping the bound is closer to what a setting that large means,
/// and a delay from a setting or a device never overflows a `Duration` or an `Instant`.
#[must_use]
pub fn timer_delay(ms: f64) -> Duration {
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "clamped to 0..=MAX_TIMER_MS first, NaN converts to 0"
    )]
    let ms = ms.clamp(0.0, MAX_TIMER_MS) as u64;
    Duration::from_millis(ms)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn delays_are_clamped_to_the_timer_range() {
        let max = Duration::from_millis(2_147_483_647);
        for (ms, expected) in [
            (1500.0, Duration::from_millis(1500)),
            (-5.0, Duration::ZERO),
            (f64::NAN, Duration::ZERO),
            (1e300, max),
            (f64::INFINITY, max),
        ] {
            assert_eq!(timer_delay(ms), expected, "{ms}");
        }
    }
}
