//! Time helpers of herdsman's `lib/sonoff.ts`: SONOFF devices count local seconds since 2000,
//! and records are shown as ISO 8601 times with an offset.

use chrono::{DateTime, Datelike, NaiveDate};

/// `YEAR_2000_IN_UTC`: Unix time of 2000-01-01T00:00:00Z.
pub(super) const YEAR_2000: i64 = 946_684_800;

/// `formatUtcSecondsToIsoWithOffset(utcSeconds, offsetSeconds)`
pub(super) fn format_utc(utc: i64, offset: i64) -> String {
    #[expect(
        clippy::cast_possible_truncation,
        reason = "an offset in minutes, like Math.floor(offset / 60)"
    )]
    let minutes = (offset as f64 / 60.0).floor().abs() as i64;
    let local = DateTime::from_timestamp(utc + offset, 0).unwrap_or_default();
    format!(
        "{}{}{:02}:{:02}",
        local.format("%Y-%m-%dT%H:%M:%S"),
        if offset >= 0 { '+' } else { '-' },
        minutes / 60,
        minutes % 60
    )
}

/// `formatUtcSecondsToIsoWithOffset(deviceLocal2000ToUTCSeconds(seconds, offset), offset)`
pub(super) fn format_device_time(device_seconds: i64, offset: i64) -> String {
    format_utc(device_seconds - offset + YEAR_2000, offset)
}

/// `parseIsoWithOffsetToUtcSeconds`: an ISO 8601 time ending in `Z` or `±HH:MM`, not before 1970.
pub(super) fn parse_iso_with_offset(value: &str) -> Option<i64> {
    let t = DateTime::parse_from_rfc3339(value)
        .or_else(|_| DateTime::parse_from_str(value, "%Y-%m-%dT%H:%M%:z"))
        .or_else(|_| DateTime::parse_from_str(&value.replace('Z', "+00:00"), "%Y-%m-%dT%H:%M%:z"))
        .ok()?;
    let seconds = t.timestamp_millis().div_euclid(1000);
    (seconds >= 0).then_some(seconds)
}

/// The offset an ISO time is written with: `Z` is 0, otherwise a trailing `±HH:MM` (herdsman's
/// `getSonoff*TemperatureControlHistoryDisplayOffsetSeconds`; `None` without one).
pub(super) fn iso_offset(value: &str) -> Option<i64> {
    if value.ends_with('Z') {
        return Some(0);
    }
    let b = value.as_bytes();
    let &[sign, h1, h2, b':', m1, m2] = b.get(b.len().checked_sub(6)?..)? else {
        return None;
    };
    if !(sign == b'+' || sign == b'-') || ![h1, h2, m1, m2].iter().all(u8::is_ascii_digit) {
        return None;
    }
    let digits = |a: u8, b: u8| i64::from(a - b'0') * 10 + i64::from(b - b'0');
    let sign = if sign == b'-' { -1 } else { 1 };
    Some(sign * (digits(h1, h2) * 3600 + digits(m1, m2) * 60))
}

/// The first day of the month `months` months after `date`'s month.
pub(super) fn month_start(date: NaiveDate, months: i64) -> NaiveDate {
    let total = i64::from(date.year()) * 12 + i64::from(date.month0()) + months;
    let year = i32::try_from(total.div_euclid(12)).unwrap_or(date.year());
    let month = u32::try_from(total.rem_euclid(12)).unwrap_or(0) + 1;
    NaiveDate::from_ymd_opt(year, month, 1).unwrap_or(date)
}

/// `getMonthStartUtcSeconds(utcSeconds, monthOffset, offsetSeconds)`
pub(super) fn month_start_utc(utc: i64, months: i64, offset: i64) -> i64 {
    let local = DateTime::from_timestamp(utc + offset, 0).unwrap_or_default();
    month_start(local.date_naive(), months)
        .and_hms_opt(0, 0, 0)
        .unwrap_or_default()
        .and_utc()
        .timestamp()
        - offset
}

/// `shiftUtcSecondsByOffsetMonths(utcSeconds, monthDelta, offsetSeconds)`
pub(super) fn shift_months(utc: i64, months: i64, offset: i64) -> i64 {
    let local = DateTime::from_timestamp(utc + offset, 0).unwrap_or_default();
    // `Date.UTC` rolls a day past the end of the month into the next one
    (month_start(local.date_naive(), months) + chrono::Days::new(u64::from(local.day0())))
        .and_time(local.time())
        .and_utc()
        .timestamp()
        - offset
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn like_lib_sonoff() {
        assert_eq!(
            format_utc(1_779_278_400, 8 * 3600),
            "2026-05-20T20:00:00+08:00"
        );
        assert_eq!(
            format_utc(1_779_278_400, -5400),
            "2026-05-20T10:30:00-01:30"
        );
        assert_eq!(
            parse_iso_with_offset("2026-05-20T12:00:00+08:00"),
            Some(1_779_249_600)
        );
        assert_eq!(
            parse_iso_with_offset("2026-05-20T12:00:00Z"),
            Some(1_779_278_400)
        );
        assert_eq!(iso_offset("2026-05-20T12:00:00-02:30"), Some(-9000));
        assert_eq!(iso_offset("2026-05-20T12:00:00"), None);
        // Date.UTC(2026, 1, 31) is March 3rd
        assert_eq!(
            shift_months(1_769_817_600, 1, 0),
            1_772_496_000,
            "2026-01-31 + 1 month"
        );
    }
}
