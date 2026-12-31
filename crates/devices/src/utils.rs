//! Port of zigbee-herdsman-converters `lib/utils.ts` helpers that converters share, with
//! herdsman's exact behaviour and error messages (they reach users as `/set` errors).

use std::borrow::Cow;

use anyhow::{Result, anyhow, bail};
use serde_json::{Value as Json, json};

use protocol::js;

/// A key of a lookup table. JavaScript objects index by property name, so every key is compared
/// by its string form (`1` and `"1"` are the same key).
pub trait LookupKey {
    fn property(&self) -> Cow<'_, str>;
}

impl LookupKey for String {
    fn property(&self) -> Cow<'_, str> {
        Cow::Borrowed(self)
    }
}

impl LookupKey for &str {
    fn property(&self) -> Cow<'_, str> {
        Cow::Borrowed(self)
    }
}

impl LookupKey for i64 {
    fn property(&self) -> Cow<'_, str> {
        Cow::Owned(self.to_string())
    }
}

/// `Object.keys(lookup).join(", ")`: integer keys first (ascending), then the others in order.
fn keys<K: LookupKey, V>(lookup: &[(K, V)]) -> String {
    let props: Vec<Cow<str>> = lookup.iter().map(|(k, _)| k.property()).collect();
    let index = |p: &str| {
        (p == "0" || !p.starts_with('0'))
            .then(|| p.parse::<u32>().ok())
            .flatten()
            .filter(|i| *i < u32::MAX)
    };
    let mut integers: Vec<(u32, &str)> = props
        .iter()
        .filter_map(|p| index(p).map(|i| (i, p.as_ref())))
        .collect();
    integers.sort_unstable_by_key(|(i, _)| *i);
    integers
        .into_iter()
        .map(|(_, p)| p)
        .chain(
            props
                .iter()
                .map(AsRef::as_ref)
                .filter(|p| index(p).is_none()),
        )
        .collect::<Vec<_>>()
        .join(", ")
}

/// `utils.getFromLookup(key, lookup)`: a string key also matches in lower / upper case, a
/// number key by its JavaScript string form.
pub fn get_from_lookup<'a, K: LookupKey, V>(key: &Json, lookup: &'a [(K, V)]) -> Result<&'a V> {
    let find = |p: &str| {
        lookup
            .iter()
            .find(|(k, _)| k.property() == p)
            .map(|(_, v)| v)
    };
    let found = match key {
        Json::String(s) => [s.clone(), s.to_lowercase(), s.to_uppercase()]
            .iter()
            .find_map(|k| find(k)),
        Json::Number(_) => find(&js::string(key)),
        other => bail!("Expected string or number, got: {}", js::type_of(other)),
    };
    found.ok_or_else(|| not_found(&js::string(key), &keys(lookup)))
}

/// The error of [`get_from_lookup`] for a lookup written as a `match` over its `keys` (in the
/// order of herdsman's object): `match s { "on" => .., _ => return Err(lookup_error(s, &[..])) }`.
pub fn lookup_error(key: &str, keys_in_order: &[&str]) -> anyhow::Error {
    let lookup: Vec<(&str, ())> = keys_in_order.iter().map(|k| (*k, ())).collect();
    not_found(key, &keys(&lookup))
}

fn not_found(key: &str, keys: &str) -> anyhow::Error {
    anyhow!("Key '{key}' not found in: [{keys}]")
}

/// `utils.getFromLookupByValue(value, lookup, default)`: the first key whose value is `===`
/// `value` (`None` where herdsman returns the default).
pub fn get_from_lookup_by_value<'a, K>(value: &Json, lookup: &'a [(K, Json)]) -> Option<&'a K> {
    lookup
        .iter()
        .find(|(_, v)| js::strict_eq(v, value))
        .map(|(k, _)| k)
}

/// The error of `utils.getFromLookupByValue` without a default.
pub fn value_lookup_error<K>(value: &Json, lookup: &[(K, Json)]) -> anyhow::Error {
    let values: Vec<String> = lookup.iter().map(|(_, v)| js::string(v)).collect();
    let got = js::string(value);
    anyhow!("Expected one of: {}, got: '{got}'", values.join(", "))
}

/// `utils.getKey(object, value)` of a table of names: the first key (integer keys ascending, as
/// the table is written) whose name is `=== value` (`None` where herdsman returns the fallback).
pub fn get_key<'a, K>(lookup: &'a [(K, &str)], value: &Json) -> Option<&'a K> {
    let value = value.as_str()?;
    lookup.iter().find(|(_, n)| *n == value).map(|(k, _)| k)
}

/// A lookup table with string keys and number values (`{off: 0, on: 1}`).
pub fn table(pairs: &[(&str, i64)]) -> Vec<(String, Json)> {
    pairs
        .iter()
        .map(|(k, v)| ((*k).to_string(), json!(v)))
        .collect()
}

/// The error of `assertNumber` / `toNumber` for a value of `type_of`, shown as `shown`.
pub fn not_a_number(type_of: &str, shown: &str, property: Option<&str>) -> anyhow::Error {
    let subject = property.map_or_else(|| "Value".to_string(), |p| format!("'{p}'"));
    anyhow!("{subject} is not a number, got {type_of} ({shown})")
}

/// [`not_a_number`] for a JSON value (`value?.toString()`: `null` shows as `undefined`).
fn value_not_a_number(value: &Json, property: Option<&str>) -> anyhow::Error {
    let shown = if value.is_null() {
        "undefined".to_string()
    } else {
        js::string(value)
    };
    not_a_number(js::type_of(value), &shown, property)
}

/// `utils.assertNumber(value, property)`: the value must already be a number.
pub fn assert_number(value: &Json, property: Option<&str>) -> Result<f64> {
    value
        .as_f64()
        .ok_or_else(|| value_not_a_number(value, property))
}

/// `utils.assertString(value, property)`: the value must be a string.
pub fn assert_string<'a>(value: &'a Json, property: Option<&str>) -> Result<&'a str> {
    value.as_str().ok_or_else(|| {
        let subject = property.map_or_else(|| "Value".to_string(), |p| format!("'{p}'"));
        anyhow!(
            "{subject} is not a string, got {} ({})",
            js::type_of(value),
            js::string(value)
        )
    })
}

/// `utils.assertArray(value, property)`: the value must be an array.
pub fn assert_array<'a>(value: &'a Json, property: Option<&str>) -> Result<&'a Vec<Json>> {
    value.as_array().ok_or_else(|| {
        let subject = property.map_or_else(|| "Value".to_string(), |p| format!("'{p}'"));
        anyhow!(
            "{subject} is not an array, got {} ({})",
            js::type_of(value),
            js::string(value)
        )
    })
}

/// `utils.validateValue(value, allowed)`: `value` must be one of `allowed` (`includes`, so
/// strict equality).
pub fn validate_value(value: &Json, allowed: &[&str]) -> Result<()> {
    if value.as_str().is_some_and(|v| allowed.contains(&v)) {
        return Ok(());
    }
    bail!(
        "'{}' not allowed, choose between: {}",
        js::string(value),
        allowed.join(",")
    )
}

/// `utils.assertObject(value, property)`: the value must be an object (not null, not an array).
/// Without a property herdsman's message starts with `undefined`.
pub fn assert_object<'a>(
    value: &'a Json,
    property: Option<&str>,
) -> Result<&'a serde_json::Map<String, Json>> {
    value.as_object().ok_or_else(|| {
        anyhow!(
            "{} is not a object, got {} ({value})",
            property.unwrap_or("undefined"),
            js::type_of(value)
        )
    })
}

/// JavaScript `Date.now()`: milliseconds since the Unix epoch (in tests, the time
/// [`freeze_clock`] set, if any, plus what [`advance_clock`] added on this thread).
pub fn date_now() -> u64 {
    #[cfg(test)]
    if let Some(frozen) = FROZEN_MS.get() {
        return frozen + CLOCK_OFFSET_MS.get();
    }
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| u64::try_from(d.as_millis()).unwrap_or(u64::MAX));
    #[cfg(test)]
    let now = now + CLOCK_OFFSET_MS.get();
    now
}

#[cfg(test)]
thread_local! {
    /// How far tests moved [`date_now`] on (libtest runs each test on a thread of its own).
    static CLOCK_OFFSET_MS: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
    /// The time [`date_now`] stands still at, for a test that compares times to the millisecond.
    static FROZEN_MS: std::cell::Cell<Option<u64>> = const { std::cell::Cell::new(None) };
}

/// Stops [`date_now`] at `ms` for this test; [`advance_clock`] still moves it on.
#[cfg(test)]
pub(crate) fn freeze_clock(ms: u64) {
    FROZEN_MS.set(Some(ms));
    CLOCK_OFFSET_MS.set(0);
}

/// Moves [`date_now`] `ms` on for this test (scripts that compare stored times with it).
#[cfg(test)]
pub(crate) fn advance_clock(ms: u64) {
    CLOCK_OFFSET_MS.set(CLOCK_OFFSET_MS.get() + ms);
}

/// Undoes [`advance_clock`] and [`freeze_clock`].
#[cfg(test)]
pub(crate) fn rewind_clock() {
    CLOCK_OFFSET_MS.set(0);
    FROZEN_MS.set(None);
}

#[cfg(test)]
thread_local! {
    /// The next byte of the scripts' random bytes after [`seed_random`], counting up.
    static SEEDED: std::cell::Cell<Option<u8>> = const { std::cell::Cell::new(None) };
}

/// Makes `crypto::random_bytes` / `random_int` of this test give 0, 1, 2, .. (wrapping), as
/// the fixture recorder's `node:crypto` does (`js/lib/steps.js`).
#[cfg(test)]
pub(crate) fn seed_random() {
    SEEDED.set(Some(0));
}

/// The next `n` bytes after [`seed_random`], `None` without it.
#[cfg(test)]
pub(crate) fn seeded_bytes(n: usize) -> Option<Vec<u8>> {
    let mut next = SEEDED.get()?;
    let bytes = (0..n)
        .map(|_| {
            let b = next;
            next = next.wrapping_add(1);
            b
        })
        .collect();
    SEEDED.set(Some(next));
    Some(bytes)
}

/// `Date.toISOString()` of a UTC time: `2026-12-15T08:30:00.000Z`, a year outside 0..=9999
/// as six digits with its sign (`+010000-01-01T00:00:00.000Z`).
pub fn iso_string(t: chrono::DateTime<chrono::Utc>) -> String {
    use chrono::Datelike;
    let rest = t.format("-%m-%dT%H:%M:%S%.3fZ");
    match t.year() {
        y @ 0..=9999 => format!("{y:04}{rest}"),
        y => format!("{y:+07}{rest}"),
    }
}

/// JavaScript's resolution of a local wall-clock time (`new Date(y, m, d, ...)`, `setDate` &
/// co): a time in a DST gap moves forward, an ambiguous one takes the earlier instant.
pub(crate) fn local_to_utc(naive: chrono::NaiveDateTime) -> chrono::DateTime<chrono::Utc> {
    local_to_utc_in(naive, &chrono::Local)
}

/// [`local_to_utc`] in the time zone `tz`.
pub(crate) fn local_to_utc_in<Tz: chrono::TimeZone>(
    naive: chrono::NaiveDateTime,
    tz: &Tz,
) -> chrono::DateTime<chrono::Utc> {
    use chrono::{LocalResult, TimeZone, Utc};
    match tz.from_local_datetime(&naive) {
        LocalResult::Single(t) | LocalResult::Ambiguous(t, _) => t.with_timezone(&Utc),
        LocalResult::None => (naive.checked_add_signed(chrono::TimeDelta::hours(1)))
            .and_then(|later| tz.from_local_datetime(&later).earliest())
            .map_or_else(|| Utc.from_utc_datetime(&naive), |t| t.with_timezone(&Utc)),
    }
}

/// herdsman `utils.toLocalISOString(date)`: the local time with its offset,
/// `2026-12-15T09:30:00+01:00`. The year is `getFullYear()` as text: neither padded nor signed
/// (`999-..`, `12345-..`, `-32843-..`); the offset's minutes are truncated (local mean time's
/// +0:57:44 is `+00:57`).
pub fn local_iso_string<Tz: chrono::TimeZone>(t: chrono::DateTime<Tz>) -> String {
    use chrono::{Datelike, Offset};
    let offset = t.offset().fix().local_minus_utc();
    let sign = if offset >= 0 { '+' } else { '-' };
    let (hours, minutes) = (
        offset.unsigned_abs() / 3600,
        offset.unsigned_abs() % 3600 / 60,
    );
    let local = t.naive_local().format("-%m-%dT%H:%M:%S");
    format!("{}{local}{sign}{hours:02}:{minutes:02}", t.year())
}

/// `utils.toLocalISOString(new Date(ms))`, with JavaScript's range as [`date_iso`]; the local
/// offset is [`model::util::local_utc_offset_at`]'s, which tests can fix.
pub fn date_local_iso(ms: f64) -> Result<String> {
    date_iso(ms)?;
    #[expect(
        clippy::cast_possible_truncation,
        reason = "checked against JavaScript's range by date_iso"
    )]
    let ms = ms.trunc() as i64;
    let t =
        chrono::DateTime::from_timestamp_millis(ms).ok_or_else(|| anyhow!("Invalid time value"))?;
    let offset = i32::try_from(model::util::local_utc_offset_at(t.timestamp()))
        .ok()
        .and_then(chrono::FixedOffset::east_opt)
        .ok_or_else(|| anyhow!("Invalid time value"))?;
    Ok(local_iso_string(t.with_timezone(&offset)))
}

/// [`date_local_iso`] in the IANA time zone `zone` (`Europe/Paris`), what JavaScript's
/// `{timeZone}` option of `toLocaleString` takes; an unknown zone is its `RangeError`.
pub fn date_zone_iso(ms: f64, zone: &str) -> Result<String> {
    date_iso(ms)?;
    let tz: chrono_tz::Tz = zone
        .parse()
        .map_err(|_| anyhow!("Invalid time zone specified: {zone}"))?;
    #[expect(
        clippy::cast_possible_truncation,
        reason = "checked against JavaScript's range by date_iso"
    )]
    let ms = ms.trunc() as i64;
    chrono::DateTime::from_timestamp_millis(ms)
        .map(|t| local_iso_string(t.with_timezone(&tz)))
        .ok_or_else(|| anyhow!("Invalid time value"))
}

/// `new Date(ms).toISOString()`: the fraction of a millisecond is dropped (JavaScript's
/// `TimeClip`); a time beyond JavaScript's range (±8.64e15 ms) or NaN throws its
/// `RangeError: Invalid time value`.
pub fn date_iso(ms: f64) -> Result<String> {
    const LIMIT: f64 = 8.64e15;
    if !ms.is_finite() || ms.abs() > LIMIT {
        bail!("Invalid time value");
    }
    #[expect(
        clippy::cast_possible_truncation,
        reason = "checked against JavaScript's range above"
    )]
    let ms = ms.trunc() as i64;
    chrono::DateTime::from_timestamp_millis(ms)
        .map(iso_string)
        .ok_or_else(|| anyhow!("Invalid time value"))
}

/// `utils.toNumber(value, property)`: `Number.parseFloat(value)`, which must not be NaN.
pub fn to_number(value: &Json, property: Option<&str>) -> Result<f64> {
    let n = js::parse_float(value);
    if n.is_nan() {
        return Err(value_not_a_number(value, property));
    }
    Ok(n)
}

/// `utils.calibrateAndPrecisionRoundOptions(number, options, type)`: adds the
/// `<type>_calibration` option (a percentage for the percentual types) and rounds to
/// `<type>_precision` decimals (default from `calibrateAndPrecisionRoundOptionsDefaultPrecision`,
/// else 0) with `Math.round`. Unset, `null` and `""` options take the default; anything
/// `parseFloat` can't read is an error.
pub fn calibrate_and_precision_round(
    number: f64,
    options: &serde_json::Map<String, Json>,
    kind: &str,
) -> Result<f64> {
    let option = |key: &str| {
        options
            .get(key)
            .filter(|v| !v.is_null() && v.as_str() != Some(""))
    };
    let calibration_key = format!("{kind}_calibration");
    let mut offset = match option(&calibration_key) {
        Some(v) => to_number(v, Some(&calibration_key))?,
        None => 0.0,
    };
    if crate::exposes::is_percentual(kind) {
        offset = number * offset / 100.0;
    }
    let precision_key = format!("{kind}_precision");
    let precision = match option(&precision_key) {
        Some(v) => to_number(v, Some(&precision_key))?,
        None => f64::from(crate::exposes::default_precision(kind).unwrap_or(0)),
    };
    Ok(crate::number::js_precision_round(
        number + offset,
        precision,
    ))
}

/// `value = Number(value); utils.assertNumber(value, property)` (light converters).
pub fn number(value: &Json, property: Option<&str>) -> Result<f64> {
    let n = js::number(value);
    if n.is_nan() {
        // `Number(value)` turned it into NaN
        return Err(not_a_number("number", "NaN", property));
    }
    Ok(n)
}

/// herdsman `utils.toCamelCase` of a key: `min_level` -> `minLevel`.
pub fn to_camel_case(key: &str) -> String {
    let mut out = String::with_capacity(key.len());
    let mut upper = false;
    for c in key.chars() {
        if c == '_' {
            upper = true;
        } else if upper {
            out.extend(c.to_uppercase());
            upper = false;
        } else {
            out.push(c);
        }
    }
    out
}

/// herdsman `utils.toSnakeCase` of a string: `ScreenWake` → `screen_wake`.
pub fn to_snake_case(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 4);
    for c in text.chars() {
        if c.is_ascii_uppercase() {
            // a dot before the capital goes
            if out.ends_with('.') {
                out.pop();
            }
            out.push('_');
            out.push(c.to_ascii_lowercase());
        } else {
            out.push(c);
        }
    }
    let out = out.strip_prefix('_').unwrap_or(&out);
    out.replacen("_i_d", "_id", 1)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `utils.getKey(object, value)`: the key of a `===` value, `undefined` (`None`) otherwise.
    #[test]
    fn get_key_like_herdsman() {
        let modes: &[(i64, &str)] = &[(0, "setpoint"), (1, "schedule"), (3, "eco")];
        assert_eq!(get_key(modes, &json!("eco")), Some(&3));
        assert_eq!(get_key(modes, &json!("ECO")), None);
        assert_eq!(get_key(modes, &json!(3)), None);
        // getFromLookup finds the name of a number key by its string form
        assert_eq!(get_from_lookup(&json!(3), modes).unwrap(), &"eco");
    }

    /// Values from herdsman-converters' `calibrateAndPrecisionRoundOptions` (utils.ts).
    #[test]
    fn calibration_and_precision_like_herdsman() {
        let round = |n: f64, options: Json, kind: &str| {
            calibrate_and_precision_round(n, options.as_object().unwrap(), kind)
        };
        // default precision of the type (2 for temperature, 0 for device_temperature)
        assert_eq!(round(21.456, json!({}), "temperature").unwrap(), 21.46);
        // options may be strings (`parseFloat`); null and "" take the defaults
        let options = json!({"temperature_calibration": "-1.5", "temperature_precision": ""});
        assert_eq!(round(21.456, options, "temperature").unwrap(), 19.96);
        let options = json!({"temperature_calibration": null, "temperature_precision": 0});
        assert_eq!(round(21.5, options, "temperature").unwrap(), 22.0);
        // Math.round: halves towards +infinity
        assert_eq!(round(-2.5, json!({}), "device_temperature").unwrap(), -2.0);
        // percentual types calibrate by a percentage
        let options = json!({"power_calibration": 10});
        assert_eq!(round(200.0, options, "power").unwrap(), 220.0);
        let err = round(
            1.0,
            json!({"temperature_calibration": "abc"}),
            "temperature",
        )
        .unwrap_err()
        .to_string();
        assert!(
            err.contains("'temperature_calibration' is not a number"),
            "{err}"
        );
    }

    #[test]
    fn lookups_like_herdsman() {
        let names = table(&[("off", 0), ("on", 1)]);
        assert_eq!(get_from_lookup(&json!("ON"), &names).unwrap(), &json!(1));
        assert_eq!(
            get_from_lookup(&json!("dim"), &names)
                .unwrap_err()
                .to_string(),
            "Key 'dim' not found in: [off, on]"
        );
        assert_eq!(
            get_from_lookup(&json!(true), &names)
                .unwrap_err()
                .to_string(),
            "Expected string or number, got: boolean"
        );
        let numbers: Vec<(i64, Json)> = vec![(2, json!("b")), (1, json!("a"))];
        assert_eq!(get_from_lookup(&json!(1.0), &numbers).unwrap(), &json!("a"));
        assert_eq!(get_from_lookup(&json!("2"), &numbers).unwrap(), &json!("b"));
        assert_eq!(
            get_from_lookup(&json!(3), &numbers)
                .unwrap_err()
                .to_string(),
            "Key '3' not found in: [1, 2]",
            "Object.keys orders integer keys"
        );
        let modes: &[(&str, i64)] = &[("single", 1), ("double", 2)];
        assert_eq!(
            get_from_lookup(&json!("Double"), modes).unwrap(),
            &2,
            "lower case variant"
        );
        assert_eq!(
            lookup_error("half", &["open", "close", "stop", "on", "off"]).to_string(),
            "Key 'half' not found in: [open, close, stop, on, off]"
        );
    }

    #[test]
    fn lookup_by_value_is_strict() {
        let names = table(&[("off", 0), ("on", 1)]);
        assert_eq!(
            get_from_lookup_by_value(&json!(1.0), &names).map(String::as_str),
            Some("on")
        );
        assert_eq!(get_from_lookup_by_value(&json!("1"), &names), None);
    }

    #[test]
    fn string_assertion_like_herdsman() {
        assert_eq!(assert_string(&json!("edge"), Some("mode")).unwrap(), "edge");
        assert_eq!(
            assert_string(&json!(1), Some("mode"))
                .unwrap_err()
                .to_string(),
            "'mode' is not a string, got number (1)"
        );
        assert_eq!(
            assert_string(&json!(true), None).unwrap_err().to_string(),
            "Value is not a string, got boolean (true)"
        );
    }

    #[test]
    fn number_assertions_like_herdsman() {
        assert_eq!(assert_number(&json!(5), Some("delay")).unwrap(), 5.0);
        assert_eq!(
            assert_number(&json!("5"), Some("delay"))
                .unwrap_err()
                .to_string(),
            "'delay' is not a number, got string (5)"
        );
        assert_eq!(
            assert_number(&json!(null), None).unwrap_err().to_string(),
            "Value is not a number, got object (undefined)"
        );
        assert_eq!(to_number(&json!("12.5 °C"), None).unwrap(), 12.5);
        assert_eq!(
            to_number(&json!("warm"), Some("temperature_threshold"))
                .unwrap_err()
                .to_string(),
            "'temperature_threshold' is not a number, got string (warm)"
        );
        assert_eq!(number(&json!("0x10"), Some("rate")).unwrap(), 16.0);
        assert_eq!(
            number(&json!("fast"), Some("rate"))
                .unwrap_err()
                .to_string(),
            "'rate' is not a number, got number (NaN)"
        );
    }

    #[test]
    fn camel_case_like_herdsman() {
        assert_eq!(to_camel_case("min_level"), "minLevel");
        assert_eq!(
            to_camel_case("lamp_burn_hours_trip_point"),
            "lampBurnHoursTripPoint"
        );
        assert_eq!(to_camel_case("minLevel"), "minLevel");
    }

    /// Results of herdsman-converters' `utils.toSnakeCase`.
    #[test]
    fn snake_case_like_herdsman() {
        for (text, snake) in [
            ("ScreenWake", "screen_wake"),
            ("zoneID", "zone_id"),
            ("a.B", "a_b"),
            ("plain", "plain"),
        ] {
            assert_eq!(to_snake_case(text), snake);
        }
    }
}
