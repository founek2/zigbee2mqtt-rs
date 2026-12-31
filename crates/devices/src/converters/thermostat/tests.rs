use super::*;

/// herdsman's `new Date(2000, 0, 1)` + `setSeconds(s)` + `toLocalISOString`, run in Node with
/// `TZ=Europe/Prague` (S2 of docs/notes/hardening-plan.md).
#[test]
fn setpoint_change_timestamps_are_wall_clock_seconds_from_2000() {
    let tz = chrono_tz::Europe::Prague;
    for (seconds, expected) in [
        (0, "2000-01-01T00:00:00+01:00"),
        // summer time: midnight stays midnight
        (15_552_000, "2000-06-29T00:00:00+02:00"),
        // in the gap of the spring change, moved forward
        (7_353_000, "2000-03-26T03:30:00+02:00"),
        (4_294_967_294, "2136-02-07T06:28:14+01:00"),
        (-2_147_483_648, "1931-12-13T20:45:52+01:00"),
        // the year as `getFullYear()`, local mean time's offset in minutes
        (-1_099_511_627_776, "-32843-11-11T23:23:44+00:57"),
    ] {
        assert_eq!(
            local_iso(seconds, &tz).as_deref(),
            Some(expected),
            "{seconds}"
        );
    }
    // herdsman's Invalid Date (`NaN-NaN-..`), and a year beyond chrono's range
    for seconds in [
        (1 << 47) - 1,
        -(1 << 47),
        i64::MIN,
        i64::MAX,
        8_300_000_000_000,
    ] {
        assert_eq!(local_iso(seconds, &tz), None, "{seconds}");
    }
}
