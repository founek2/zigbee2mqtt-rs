//! zigbee-herdsman's `timeService.getTimeClusterAttributes()`: the genTime attributes the
//! coordinator answers read requests with (time since 2000-01-01 UTC, time zone and DST of the
//! local time zone).

use chrono::{DateTime, Datelike, Local, Offset, TimeZone, Utc};

/// `OneJanuary2000` in Unix seconds.
const ONE_JANUARY_2000: i64 = 946_684_800;
const NO_DST: i64 = 0xffff_ffff;

/// The genTime attribute values, by attribute name.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct TimeAttributes {
    pub time: i64,
    pub time_status: i64,
    pub time_zone: i64,
    pub dst_start: i64,
    pub dst_end: i64,
    pub dst_shift: i64,
    pub standard_time: i64,
    pub local_time: i64,
    pub last_set_time: i64,
    pub valid_until_time: i64,
}

/// `timestampToZigbeeUtcTime`: seconds since 2000 (0xffffffff stays).
fn zigbee_time(unix: i64) -> i64 {
    if unix == NO_DST {
        NO_DST
    } else {
        unix - ONE_JANUARY_2000
    }
}

/// A UTC offset change of the local time zone (`tzScan`): when, by how many minutes, and the
/// offset after it in minutes.
#[derive(Debug, Clone, Copy)]
struct Change {
    unix: i64,
    change: i64,
    offset: i64,
}

fn offset_minutes<Tz: TimeZone>(tz: &Tz, unix: i64) -> i64 {
    let utc = DateTime::<Utc>::from_timestamp(unix, 0).unwrap_or_default();
    i64::from(
        tz.offset_from_utc_datetime(&utc.naive_utc())
            .fix()
            .local_minus_utc(),
    ) / 60
}

/// The offset changes between `new Date(year, 1)` (February 1st) and `new Date(year, 12)`
/// (January 1st of the next year), local time.
fn scan<Tz: TimeZone>(tz: &Tz, year: i32) -> Vec<Change> {
    let local = |y: i32, m: u32| {
        tz.with_ymd_and_hms(y, m, 1, 0, 0, 0)
            .earliest()
            .map_or(0, |d| d.timestamp())
    };
    let (start, end) = (local(year, 2), local(year + 1, 1));
    let mut changes = vec![];
    let mut t = start;
    let mut before = offset_minutes(tz, t);
    while t < end {
        let next = (t + 3600).min(end);
        let after = offset_minutes(tz, next);
        if after != before {
            // the first second with the new offset
            let (mut lo, mut hi) = (t, next);
            while hi - lo > 1 {
                let mid = (lo + hi) / 2;
                if offset_minutes(tz, mid) == before {
                    lo = mid;
                } else {
                    hi = mid;
                }
            }
            changes.push(Change {
                unix: hi,
                change: after - before,
                offset: after,
            });
            before = after;
        }
        t = next;
    }
    changes
}

/// `(timeZone, dstStart, dstEnd, dstShift)` in seconds (Unix times for the DST bounds) for `now`.
fn time_data<Tz: TimeZone>(tz: &Tz, now: i64) -> (i64, i64, i64, i64) {
    let year = DateTime::<Utc>::from_timestamp(now, 0)
        .unwrap_or_default()
        .year();
    let mut zone = offset_minutes(tz, now) * 60;
    let (mut start, mut end, mut shift) = (NO_DST, NO_DST, 0);
    let this = scan(tz, year);
    if this.len() == 2 {
        if this[0].change > 0 {
            // northern hemisphere
            zone = this[1].offset * 60;
            start = this[0].unix;
            end = this[1].unix - 1;
            shift = this[0].change * 60;
        } else if now < this[0].unix {
            let last = scan(tz, year - 1);
            if last.len() == 2 {
                zone = this[0].offset * 60;
                start = last[1].unix;
                end = this[0].unix - 1;
                shift = last[1].change * 60;
            }
        } else {
            let next = scan(tz, year + 1);
            if next.len() == 2 {
                zone = this[0].offset * 60;
                start = this[1].unix;
                end = next[0].unix - 1;
                shift = this[1].change * 60;
            }
        }
    }
    (zone, start, end, shift)
}

fn attributes_at<Tz: TimeZone>(tz: &Tz, now: i64) -> TimeAttributes {
    let (zone, start, end, shift) = time_data(tz, now);
    let (dst_start, dst_end) = (zigbee_time(start), zigbee_time(end));
    let time = zigbee_time(now);
    let standard_time = time + zone;
    let local_time = if time >= dst_start && time <= dst_end {
        standard_time + shift
    } else {
        standard_time
    };
    TimeAttributes {
        time,
        // master clock, not synchronized, master for time zone and DST, superseding
        time_status: 0b1101,
        time_zone: zone,
        dst_start,
        dst_end,
        dst_shift: shift,
        standard_time,
        local_time,
        last_set_time: time,
        valid_until_time: zigbee_time(now + 24 * 3600),
    }
}

/// `getTimeClusterAttributes()` now, in the local time zone.
pub(super) fn time_attributes() -> TimeAttributes {
    attributes_at(&Local, Utc::now().timestamp())
}

#[cfg(test)]
mod tests {
    use chrono::FixedOffset;

    use super::*;

    #[test]
    fn fixed_offset_zone_has_no_dst() {
        let tz = FixedOffset::east_opt(3600).unwrap();
        // 2024-06-01T00:00:00Z
        let a = attributes_at(&tz, 1_717_200_000);
        assert_eq!(a.time, 1_717_200_000 - ONE_JANUARY_2000);
        assert_eq!(
            (a.time_zone, a.dst_start, a.dst_end, a.dst_shift),
            (3600, NO_DST, NO_DST, 0)
        );
        assert_eq!(a.local_time, a.time + 3600);
        assert_eq!(a.valid_until_time, a.time + 86400);
    }

    /// A northern hemisphere zone switching to +2 h on 2024-03-31 01:00 UTC and back on
    /// 2024-10-27 01:00 UTC (central European time).
    #[derive(Clone, Copy)]
    struct Cet;

    impl TimeZone for Cet {
        type Offset = FixedOffset;
        fn from_offset(_: &FixedOffset) -> Self {
            Cet
        }
        fn offset_from_local_date(
            &self,
            d: &chrono::NaiveDate,
        ) -> chrono::LocalResult<FixedOffset> {
            let utc = d.and_hms_opt(12, 0, 0).unwrap();
            chrono::LocalResult::Single(self.offset_from_utc_datetime(&utc))
        }
        fn offset_from_local_datetime(
            &self,
            d: &chrono::NaiveDateTime,
        ) -> chrono::LocalResult<FixedOffset> {
            chrono::LocalResult::Single(self.offset_from_utc_datetime(d))
        }
        fn offset_from_utc_date(&self, d: &chrono::NaiveDate) -> FixedOffset {
            self.offset_from_utc_datetime(&d.and_hms_opt(0, 0, 0).unwrap())
        }
        fn offset_from_utc_datetime(&self, d: &chrono::NaiveDateTime) -> FixedOffset {
            let t = d.and_utc().timestamp();
            let summer = (1_711_846_800..1_729_990_800).contains(&t);
            FixedOffset::east_opt(if summer { 7200 } else { 3600 }).unwrap()
        }
    }

    #[test]
    fn northern_dst_bounds() {
        // 2024-06-01T00:00:00Z, during DST
        let a = attributes_at(&Cet, 1_717_200_000);
        assert_eq!(a.time_zone, 3600, "the standard offset");
        assert_eq!(a.dst_shift, 3600);
        assert_eq!(a.dst_start, 1_711_846_800 - ONE_JANUARY_2000);
        assert_eq!(a.dst_end, 1_729_990_800 - 1 - ONE_JANUARY_2000);
        assert_eq!(a.local_time, a.time + 7200);
    }
}
