//! Tuya thermostat datapoint value converters: day schedules and system mode / preset maps.

use anyhow::{Result, anyhow, bail};
use serde_json::{Map, Value as Json, json};

use super::value_converters::LookupValue;
use crate::devices::PayloadExt;
use crate::devices::number::number_json;
use crate::devices::utils::assert_number;
use protocol::js;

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
