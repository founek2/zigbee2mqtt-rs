//! Tuya thermostat datapoint value converters: day schedules and system mode / preset maps.

use anyhow::{Result, anyhow, bail};
use serde_json::{Map, Value as Json, json};

use super::value_converters::{DpValue, LookupValue};
use crate::number::number_json;
use crate::utils::assert_number;
use crate::{Payload, PayloadExt};
use protocol::js;
use protocol::types::OnOff;

/// The state of a reported mode (`fromMap[v]`): undefined fields are left out.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ModeState {
    pub running_mode: Option<String>,
    pub system_mode: Option<String>,
    pub preset: Option<String>,
}

/// `thermostatSystemModeAndPresetMap({fromMap, toMap})`: a reported mode as running mode, system
/// mode and preset; a written value through `toMap`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ModeMap {
    /// By the reported number as text (`fromMap` keys).
    pub from: Vec<(String, ModeState)>,
    pub to: Vec<(String, LookupValue)>,
}

impl ModeMap {
    /// `{running_mode, system_mode, preset}` of `fromMap[v]`; a mode outside the map is a
    /// TypeError in herdsman.
    pub(super) fn from(&self, v: &Json) -> Result<Json> {
        let n = assert_number(v, Some("system_mode"))?;
        let key = number_json(n).to_string();
        let (_, state) =
            self.from.iter().find(|(k, _)| *k == key).ok_or_else(|| {
                anyhow!("Cannot read properties of undefined (reading 'deviceMode')")
            })?;
        let mut out = Map::new();
        for (name, value) in [
            ("running_mode", &state.running_mode),
            ("system_mode", &state.system_mode),
            ("preset", &state.preset),
        ] {
            if let Some(value) = value {
                out.insert(name.into(), json!(value));
            }
        }
        Ok(Json::Object(out))
    }
}

/// `thermostatScheduleDayMultiDPWithTransitionCount(n).from`
pub(super) fn schedule_from(v: &[u8], transitions: usize) -> String {
    let at = |i: usize| v.get(i).map(|b| f64::from(*b));
    (0..transitions)
        .map(|k| {
            let i = 1 + 4 * k;
            let two = |x: Option<f64>| x.map_or_else(|| "NaN".to_string(), |n| format!("{n:02}"));
            let temp = match (at(i + 2), at(i + 3)) {
                (Some(h), Some(l)) => format!("{:.1}", (h * 256.0 + l) / 10.0),
                _ => "NaN".to_string(),
            };
            format!("{}:{}/{temp}", two(at(i)), two(at(i + 1)))
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// `thermostatScheduleDayMultiDPWithTransitionCount(n).to`: `[0, hour, minute, temp_hi, temp_lo] * n`
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "validated hours, minutes and temperatures (50..350)"
)]
pub(super) fn schedule_to(v: &str, transitions: usize) -> Result<Vec<u8>> {
    let parts: Vec<&str> = v.split(' ').collect();
    if parts.len() != transitions {
        bail!("Invalid schedule: there should be {transitions} transitions");
    }
    let mut payload = vec![0];
    for t in parts {
        let Some((time, temp)) = t.split_once('/').filter(|(_, b)| !b.contains('/')) else {
            bail!("Invalid schedule: wrong transition format: {t}");
        };
        let (hour, min) = time.split_once(':').unwrap_or((time, ""));
        let int = |s: &str| js::parse_float(&json!(s)).trunc();
        let (hour, min) = (int(hour), int(min));
        let temperature = (js::parse_float(&json!(temp)) * 10.0).floor();
        let bad = |x: f64, lo: f64, hi: f64| x.is_nan() || x < lo || x > hi;
        if bad(hour, 0.0, 24.0) || bad(min, 0.0, 60.0) || bad(temperature, 50.0, 350.0) {
            bail!("Invalid hour, minute or temperature of: {t}");
        }
        let temperature = temperature as u16;
        payload.extend([hour as u8, min as u8]);
        payload.extend(temperature.to_be_bytes());
    }
    Ok(payload)
}

/// `thermostatSystemModeAndPreset.from`: `{preset, system_mode}`; unknown values are left out.
pub(super) fn system_mode_and_preset_from(v: &Json) -> Result<Json> {
    let n = assert_number(v, Some("system_mode"))?;
    // a lookup by a non-integer index finds nothing
    let i = if n.fract() == 0.0 && n >= 0.0 {
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "checked above"
        )]
        let i = n as usize;
        i
    } else {
        usize::MAX
    };
    let preset = ["auto", "manual", "off", "on"].get(i);
    let system_mode = ["auto", "auto", "off", "heat"].get(i);
    let mut out = Map::new();
    if let Some(p) = preset {
        out.set("preset", json!(p));
    }
    if let Some(m) = system_mode {
        out.set("system_mode", json!(m));
    }
    Ok(Json::Object(out))
}

/// `thermostatHolidayStartStop.from`: `YYYYMMDDHHMMYYYYMMDDHHMM` as
/// `YYYY/MM/DD HH:MM | YYYY/MM/DD HH:MM` (`slice`: a short value gives empty parts).
pub(super) fn holiday_start_stop_from(v: &Json) -> String {
    let units: Vec<u16> = js::string(v).encode_utf16().collect();
    let part = |from: usize, to: usize| {
        String::from_utf16_lossy(&units[from.min(units.len())..to.min(units.len())])
    };
    let date = |at: usize| {
        format!(
            "{}/{}/{} {}:{}",
            part(at, at + 4),
            part(at + 4, at + 6),
            part(at + 6, at + 8),
            part(at + 8, at + 10),
            part(at + 10, at + 12),
        )
    };
    format!("{} | {}", date(0), date(12))
}

/// `thermostatHolidayStartStop.to`: the digits of the text (`v.match(/\d+/g).join([])`), with
/// JavaScript's errors for a value that isn't text or has no digits.
pub(super) fn holiday_start_stop_to(v: &Json) -> Result<String> {
    let Some(text) = v.as_str() else {
        bail!("v.match is not a function");
    };
    let digits: String = text.chars().filter(char::is_ascii_digit).collect();
    if digits.is_empty() {
        bail!("Cannot read properties of null (reading 'join')");
    }
    Ok(digits)
}

/// The datapoints TV02's `to`s send themselves (`sendDataPointBool` / `sendDataPointEnum`).
const TV02_FROST_PROTECTION_DP: u8 = 10;
const TV02_SYSTEM_MODE_DP: u8 = 107;
const TV02_PRESET_DP: u8 = 2;
/// The preset `manual`, which TV02 sends to leave heating stop or frost protection.
const TV02_MANUAL: DpValue = DpValue::Enum(1);

/// `TV02SystemMode.from`: `false` is heating, anything else the heating stop.
pub(super) fn tv02_system_mode_from(v: &Json) -> Json {
    let heating = *v == Json::Bool(false);
    json!({
        "system_mode": if heating { "heat" } else { "off" },
        "heating_stop": OnOff::from(!heating).as_str(),
    })
}

/// `TV02SystemMode.to`: `system_mode` of the message decides when it is given (also for the key
/// `heating_stop`), `heating_stop` otherwise; off / `ON` is the heating stop, anything else the
/// preset `manual`.
pub(super) fn tv02_system_mode_to(message: &Payload) -> Option<DpValue> {
    let stop = if let Some(mode) = message.get("system_mode").filter(|v| js::truthy(v)) {
        mode.as_str() == Some("off")
    } else {
        let stop = message.get("heating_stop").filter(|v| js::truthy(v))?;
        stop.as_str() == Some(OnOff::On.as_str())
    };
    Some(if stop {
        DpValue::Bool(true)
    } else {
        TV02_MANUAL
    })
}

/// `TV02FrostProtection.from`: `false` is `OFF`, anything else `ON`.
pub(super) fn tv02_frost_protection_from(v: &Json) -> Json {
    json!({ "frost_protection": OnOff::from(*v != Json::Bool(false)).as_str() })
}

/// `TV02FrostProtection.to`: `ON` turns it on, anything else sets the preset `manual`.
pub(super) fn tv02_frost_protection_to(v: &Json) -> DpValue {
    if v.as_str() == Some(OnOff::On.as_str()) {
        DpValue::Bool(true)
    } else {
        TV02_MANUAL
    }
}

/// The datapoint a TV02 value goes to: the preset's for `manual`, the converter's own otherwise.
pub(super) fn tv02_datapoint(frost_protection: bool, v: &DpValue) -> u8 {
    match v {
        DpValue::Enum(_) => TV02_PRESET_DP,
        _ if frost_protection => TV02_FROST_PROTECTION_DP,
        _ => TV02_SYSTEM_MODE_DP,
    }
}

/// The datapoint `ZWT198_schedule.to` sends to, whichever its entry has (Moes ZHT-S03 maps it
/// to 67 and 68).
pub(super) const ZWT198_SCHEDULE_DP: u8 = 109;

/// `ZWT198_schedule.from`: 8 transitions `[hour, minute, temp * 10 (u16 BE)]`, 6 weekday
/// and 2 holiday ones, as `hh:mm/t.t°C`.
pub(super) fn zwt198_schedule_from(v: &[u8]) -> Result<Json> {
    let transitions = (0..8)
        .map(|i| {
            let at = |j: usize| {
                v.get(i * 4 + j).map(|b| f64::from(*b)).ok_or_else(|| {
                    anyhow!("Cannot read properties of undefined (reading 'toString')")
                })
            };
            let (hour, minute) = (at(0)?, at(1)?);
            // `undefined * 256` is NaN
            let temp = match (at(2), at(3)) {
                (Ok(h), Ok(l)) => (h * 256.0 + l) / 10.0,
                _ => f64::NAN,
            };
            Ok(format!("{hour:02}:{minute:02}/{}°C", js::to_fixed(temp, 1)))
        })
        .collect::<Result<Vec<String>>>()?;
    Ok(json!({
        "schedule_weekday": transitions[..6].join(" "),
        "schedule_holiday": transitions[6..].join(" "),
    }))
}

/// `ZWT198_schedule.to`: the value set and the other schedule from the state, as the raw
/// datapoint [`ZWT198_SCHEDULE_DP`].
pub(super) fn zwt198_schedule_to(v: &Json, message: &Payload, state: &Payload) -> Result<Vec<u8>> {
    let (weekday, holiday) = if message
        .get("schedule_weekday")
        .is_some_and(|w| !w.is_null())
    {
        (Some(v), state.get("schedule_holiday"))
    } else {
        (state.get("schedule_weekday"), Some(v))
    };
    let mut payload = schedule_to_raw("schedule_weekday", weekday, 6)?;
    payload.extend(schedule_to_raw("schedule_holiday", holiday, 2)?);
    Ok(payload)
}

/// `scheduleToRaw`: `hh:mm/t.t` transitions; herdsman's checks pass NaN (`typeof NaN` is
/// "number" and NaN compares false), which `Buffer.from` writes as 0.
fn schedule_to_raw(key: &str, input: Option<&Json>, number: usize) -> Result<Vec<u8>> {
    let input = match input {
        Some(Json::String(s)) => s,
        None => bail!("Cannot read properties of undefined (reading 'trim')"),
        Some(Json::Null) => bail!("Cannot read properties of null (reading 'trim')"),
        Some(_) => bail!("input.trim is not a function"),
    };
    // `trim().split(/\s+/)`: an empty string is one empty item
    let items: Vec<&str> = match input.trim() {
        "" => vec![""],
        s => s
            .split(char::is_whitespace)
            .filter(|s| !s.is_empty())
            .collect(),
    };
    if items.len() != number {
        bail!("Wrong number of items for {key} :{}", items.len());
    }
    let mut payload = vec![];
    for item in items {
        let parts: Vec<&str> = item.split('/').collect();
        let [time, temperature] = parts[..] else {
            bail!("Invalid schedule: wrong transition format: {item}");
        };
        let mut hour_minute = time.split(':');
        let mut int = || {
            hour_minute
                .next()
                .map_or(f64::NAN, |s| js::parse_int(&json!(s)))
        };
        let (hour, minute) = (int(), int());
        let temperature = js::parse_float(&json!(temperature));
        #[expect(
            clippy::manual_range_contains,
            reason = "NaN passes these comparisons, as in herdsman; `contains` would reject it"
        )]
        let invalid = hour < 0.0
            || hour >= 24.0
            || minute < 0.0
            || minute >= 60.0
            || temperature < 5.0
            || temperature >= 35.0;
        if invalid {
            bail!(
                "Invalid hour, minute or temperature (5<t<35) in {key} of: `{item}`; Format is `hh:m/cc.c` or `hh:mm/cc.c°C`"
            );
        }
        let temperature10 = js::to_int32(js::math_round(temperature * 10.0));
        let byte = |n: i32| u8::try_from(n & 0xff).unwrap_or_default();
        payload.extend([
            byte(js::to_int32(hour)),
            byte(js::to_int32(minute)),
            byte(temperature10 >> 8),
            byte(temperature10),
        ]);
    }
    Ok(payload)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn payload(j: Json) -> Payload {
        j.as_object().cloned().unwrap_or_default()
    }

    #[test]
    fn zwt198_schedules_are_8_transitions() {
        let raw: Vec<u8> = (0..8u8).flat_map(|i| [6 + i, i * 5, 0, 200 + i]).collect();
        assert_eq!(
            zwt198_schedule_from(&raw).unwrap(),
            json!({
                "schedule_weekday": "06:00/20.0°C 07:05/20.1°C 08:10/20.2°C 09:15/20.3°C 10:20/20.4°C 11:25/20.5°C",
                "schedule_holiday": "12:30/20.6°C 13:35/20.7°C",
            })
        );
        // a missing minute throws, a missing temperature is NaN
        assert!(zwt198_schedule_from(&raw[..29]).is_err());
        let short = zwt198_schedule_from(&raw[..30]).unwrap();
        assert_eq!(short["schedule_holiday"], "12:30/20.6°C 13:35/NaN°C");
    }

    #[test]
    fn zwt198_schedule_sets_take_the_other_schedule_from_the_state() {
        let weekday = "06:00/20 08:00/16.5°C 11:30/16 13:30/16 17:00/21 22:00/16";
        let state = payload(json!({"schedule_holiday": " 08:00/21.5   23:00/16 "}));
        let message = payload(json!({"schedule_weekday": weekday}));
        let raw = zwt198_schedule_to(&json!(weekday), &message, &state).unwrap();
        #[rustfmt::skip]
        assert_eq!(raw, [6, 0, 0, 200, 8, 0, 0, 165, 11, 30, 0, 160, 13, 30, 0, 160,
                         17, 0, 0, 210, 22, 0, 0, 160, 8, 0, 0, 215, 23, 0, 0, 160]);
        // the holiday set without a weekday schedule in the state
        let message = payload(json!({"schedule_holiday": "08:00/21 23:00/16"}));
        let err = zwt198_schedule_to(&json!("08:00/21 23:00/16"), &message, &Payload::new());
        assert_eq!(
            err.unwrap_err().to_string(),
            "Cannot read properties of undefined (reading 'trim')"
        );
        let err = |v: &str| {
            let message = payload(json!({"schedule_holiday": v}));
            let state = payload(json!({"schedule_weekday": weekday}));
            zwt198_schedule_to(&json!(v), &message, &state).map_err(|e| e.to_string())
        };
        assert_eq!(
            err("08:00/21").unwrap_err(),
            "Wrong number of items for schedule_holiday :1"
        );
        assert_eq!(
            err("08:00/21 23:00").unwrap_err(),
            "Invalid schedule: wrong transition format: 23:00"
        );
        assert_eq!(
            err("08:00/21 23:00/40").unwrap_err(),
            "Invalid hour, minute or temperature (5<t<35) in schedule_holiday of: `23:00/40`; Format is `hh:m/cc.c` or `hh:mm/cc.c°C`"
        );
        // NaN passes and is written as 0
        assert_eq!(&err("08:00/21 aa/16").unwrap()[28..], [0, 0, 0, 160]);
    }
}
