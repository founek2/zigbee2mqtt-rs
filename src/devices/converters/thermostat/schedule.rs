//! hvacThermostat weekly schedules: `fz.thermostat_weekly_schedule` and
//! `tz.thermostat_weekly_schedule`.

use std::sync::Arc;

use anyhow::{Result, bail};
use serde_json::{Map, Value as Json, json};

use super::CLUSTER;
use crate::devices::converters::{cluster_command, fz};
use crate::devices::number::number_json;
use crate::devices::utils::assert_object;
use crate::devices::{Fields, FromZigbee, Payload, SetResult, ToZigbee, command_types};
use crate::js;
use crate::protocol::zcl::specific::ThermoTransition;
use crate::protocol::zcl::specific::hvac_thermostat::{GetWeeklySchedule, SetWeeklySchedule};

/// `constants.thermostatDayOfWeek`: the bit of each day in `dayofweek`.
pub(crate) const DAYS_OF_WEEK: [&str; 8] = [
    "sunday",
    "monday",
    "tuesday",
    "wednesday",
    "thursday",
    "friday",
    "saturday",
    "away_or_vacation",
];

/// `fz.thermostat_weekly_schedule`: `{days, transitions: [{time, heating_setpoint,
/// cooling_setpoint}]}`.
pub fn fz_weekly_schedule() -> FromZigbee {
    fz(
        CLUSTER,
        command_types(["getWeeklyScheduleRsp"]),
        vec![],
        Arc::new(|msg, meta| {
            let days_bits = msg.data.get_u64("dayofweek").unwrap_or(0);
            let days: Vec<&str> = DAYS_OF_WEEK
                .iter()
                .enumerate()
                .filter(|(i, _)| days_bits & (1 << i) != 0)
                .map(|(_, d)| *d)
                .collect();
            let transitions: Vec<Json> = msg
                .data
                .get("transitions")
                .and_then(Json::as_array)
                .into_iter()
                .flatten()
                .map(schedule_entry)
                .collect();
            let key = meta.postfix("weekly_schedule", msg);
            Some(Payload::from_iter([(
                key,
                json!({"days": days, "transitions": transitions}),
            )]))
        }),
    )
}

fn schedule_entry(t: &Json) -> Json {
    let mut entry = Map::new();
    entry.insert("time".into(), t["transitionTime"].clone());
    for (from, to) in [
        ("heatSetpoint", "heating_setpoint"),
        ("coolSetpoint", "cooling_setpoint"),
    ] {
        if let Some(v) = t.get(from) {
            entry.insert(to.into(), number_json(js::number(v) / 100.0));
        }
    }
    Json::Object(entry)
}

/// `elem.heatSetpoint ?? elem.heat_setpoint`: in hundredths when a number, else as it is
/// (coerced by the buffer write).
fn transition_setpoint(elem: &Json, keys: [&str; 2]) -> Option<i16> {
    let v = keys
        .iter()
        .find_map(|k| elem.get(*k).filter(|v| !v.is_null()))?;
    let n = match v {
        Json::Number(_) => js::math_round(js::number(v) * 100.0),
        _ => js::number(v),
    };
    Some(i16::try_from(js::to_int32(n)).unwrap_or_default())
}

/// The minutes of `transitionTime` / `transition_time` / `time`: a number, `"19:30"` or
/// `{"hour": 19, "minute": 30}`.
fn transition_time(elem: &Json) -> Result<u16> {
    let time = ["transitionTime", "transition_time", "time"]
        .iter()
        .find_map(|k| elem.get(*k).filter(|v| !v.is_null()))
        .unwrap_or(&Json::Null);
    let minutes = match time {
        Json::String(s) => {
            let parts: Vec<&str> = s.split(':').collect();
            let hour = parts.first().map_or(f64::NAN, |h| js::parse_int(&json!(h)));
            let minute = parts.get(1).map_or(f64::NAN, |m| js::parse_int(&json!(m)));
            if parts.len() != 2 || hour.is_nan() || minute.is_nan() {
                tracing::warn!(
                    "weekly_schedule: expected 24h time notation (e.g. 19:30) but got '{s}'!"
                );
                // written as the string: NaN, 0
                0.0
            } else {
                hour * 60.0 + minute
            }
        }
        Json::Object(o) => {
            let (Some(hour), Some(minute)) = (
                o.get("hour").filter(|v| !v.is_null()),
                o.get("minute").filter(|v| !v.is_null()),
            ) else {
                bail!(
                    "weekly_schedule: expected 24h time object (e.g. {{\"hour\": 19, \"minute\": 30}}), but got '{time}'!"
                );
            };
            js::parse_int(hour) * 60.0 + js::parse_int(minute)
        }
        other => js::number(other),
    };
    Ok(u16::try_from(js::to_int32(minutes)).unwrap_or_default())
}

/// The `dayofweek` bit of a day: `{"day": ".."}` or its name, else the value as a bit number.
fn day_bit(d: &Json) -> Result<u32> {
    let d = match d {
        Json::Object(o) => match o.get("day").filter(|v| !v.is_null()) {
            Some(day) => day,
            None => bail!(
                "weekly_schedule: expected dayofweek to be string or {{\"day\": \"str\"}}, but got '{d}'!"
            ),
        },
        other => other,
    };
    let Some(name) = d.as_str() else {
        bail!("d.toLowerCase is not a function");
    };
    let lower = name.to_lowercase();
    Ok(match DAYS_OF_WEEK.iter().position(|day| *day == lower) {
        Some(bit) => u32::try_from(bit)?,
        // `1 << d` of the name itself
        None => js::to_int32(js::number(&Json::from(name))).cast_unsigned() & 31,
    })
}

/// `tz.thermostat_weekly_schedule`: `{dayofweek, transitions}`; the mode and the number of
/// transitions follow from the transitions.
fn set_weekly_schedule(key: &str, value: &Json) -> Result<SetResult> {
    let value = assert_object(value, Some(key))?;
    let Some(entries) = value.get("transitions").and_then(Json::as_array) else {
        tracing::error!("weekly_schedule: transitions is not an array!");
        return Ok(SetResult::default());
    };
    let mut transitions = vec![];
    let (mut heat, mut cool) = (false, false);
    for elem in entries {
        let transition = ThermoTransition {
            transition_time: transition_time(elem)?,
            heat_setpoint: transition_setpoint(elem, ["heatSetpoint", "heat_setpoint"]),
            cool_setpoint: transition_setpoint(elem, ["coolSetpoint", "cool_setpoint"]),
        };
        heat |= transition.heat_setpoint.is_some();
        cool |= transition.cool_setpoint.is_some();
        transitions.push(transition);
    }
    let days: Vec<Json> = match value.get("dayofweek") {
        Some(Json::String(s)) => vec![json!(s)],
        Some(Json::Array(a)) => a.clone(),
        _ => vec![],
    };
    let mut dayofweek = 0u32;
    for d in &days {
        dayofweek |= 1 << day_bit(d)?;
    }
    let command = SetWeeklySchedule {
        numoftrans: u8::try_from(transitions.len()).unwrap_or(u8::MAX),
        // the byte of `dayofweek` (a bitmap8)
        dayofweek: dayofweek.to_le_bytes()[0],
        mode: u8::from(heat) | (u8::from(cool) << 1),
        transitions,
    };
    Ok(SetResult {
        actions: vec![cluster_command(command)],
        state: Payload::new(),
    })
}

/// `tz.thermostat_weekly_schedule`; its get asks for every day and both modes.
pub fn tz_weekly_schedule() -> ToZigbee {
    ToZigbee::new(["weekly_schedule"])
        .on_set(|key, value, _| set_weekly_schedule(key, value))
        .get_actions(vec![cluster_command(GetWeeklySchedule {
            daystoreturn: 0xff,
            modetoreturn: 3,
        })])
}
