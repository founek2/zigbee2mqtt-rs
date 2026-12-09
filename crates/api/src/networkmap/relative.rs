//! zigbee2mqtt `formatDate(time, "relative")`: `humanizeDuration(Date.now() - time,
//! {language: "en", largest: 2, round: true}) + " ago"` (humanize-duration 3.x).

/// humanize-duration's default units, largest first: (singular word, length in ms).
const UNITS: [(&str, f64); 7] = [
    ("year", 31_557_600_000.0),
    ("month", 2_629_800_000.0),
    ("week", 604_800_000.0),
    ("day", 86_400_000.0),
    ("hour", 3_600_000.0),
    ("minute", 60_000.0),
    ("second", 1000.0),
];

/// `largest` of zigbee2mqtt's call
const LARGEST: usize = 2;

/// How long ago `time` (ms since the epoch) was, seen at `now`: `2 hours, 5 minutes ago`.
pub(super) fn ago(time: i64, now: i64) -> String {
    #[expect(
        clippy::cast_precision_loss,
        reason = "time differences in ms are far below 2^52"
    )]
    let ms = (now - time).unsigned_abs() as f64;
    format!("{} ago", humanize(ms))
}

/// humanize-duration's `getPieces` with `round` and `largest`, then `formatPieces`.
fn humanize(ms: f64) -> String {
    let last = UNITS.len() - 1;
    // the counts of each unit, the smallest keeps the fraction
    let mut counts = [0.0; UNITS.len()];
    let mut rest = ms;
    for (i, (_, unit)) in UNITS.iter().enumerate() {
        counts[i] = if i == last {
            rest / unit
        } else {
            (rest / unit).floor()
        };
        rest -= counts[i] * unit;
    }
    // the `largest`th non-zero unit takes the smaller ones as its fraction
    let mut remaining = LARGEST;
    for i in 0..UNITS.len() {
        if counts[i] == 0.0 {
            continue;
        }
        remaining -= 1;
        if remaining == 0 {
            let smaller: f64 = (i + 1..UNITS.len())
                .map(|j| std::mem::take(&mut counts[j]) * UNITS[j].1)
                .sum();
            counts[i] += smaller / UNITS[i].1;
            break;
        }
    }
    // round the last piece, carrying into larger units ("6 days, 23.99 hours" is "1 week")
    for i in (0..UNITS.len()).rev() {
        if counts[i] == 0.0 {
            continue;
        }
        let rounded = js_round(counts[i]);
        counts[i] = rounded;
        if i == 0 {
            break;
        }
        let carry = (rounded * UNITS[i].1 / UNITS[i - 1].1).floor();
        if carry == 0.0 {
            break;
        }
        counts[i - 1] += carry;
        counts[i] = 0.0;
    }
    let pieces: Vec<String> = UNITS
        .iter()
        .zip(counts)
        .filter(|(_, count)| *count != 0.0)
        .take(LARGEST)
        .map(|((word, _), count)| piece(word, count))
        .collect();
    if pieces.is_empty() {
        return piece("second", 0.0);
    }
    pieces.join(", ")
}

/// `Math.round`: halves round up.
fn js_round(v: f64) -> f64 {
    (v + 0.5).floor()
}

/// One rendered unit; counts are whole after rounding.
fn piece(word: &str, count: f64) -> String {
    let plural = if count == 1.0 { "" } else { "s" };
    format!("{count:.0} {word}{plural}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn like_humanize_duration() {
        // expected: humanize-duration 3.36.1 with zigbee2mqtt's options
        let cases: [(f64, &str); 11] = [
            (0.0, "0 seconds"),
            (1_000.0, "1 second"),
            (1_499.0, "1 second"),
            (1_500.0, "2 seconds"),
            (61_000.0, "1 minute, 1 second"),
            (7_530_000.0, "2 hours, 6 minutes"),
            (604_799_000.0, "1 week"),
            (90_061_000.0, "1 day, 1 hour"),
            (40_000_000_000.0, "1 year, 3 months"),
            // the rounded hours carry into a day, the minutes into an hour
            (86_399_999.0, "1 day"),
            (3_599_500.0, "1 hour"),
        ];
        for (ms, expected) in cases {
            assert_eq!(humanize(ms), expected, "{ms}");
        }
        assert_eq!(ago(1_000, 62_000), "1 minute, 1 second ago");
    }
}
