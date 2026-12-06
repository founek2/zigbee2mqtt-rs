//! `sonoffExtend.weeklySchedule()`: a heating schedule per weekday as "HH:mm/temperature" text
//! (TRVZB), written with hvacThermostat `setWeeklySchedule`, read back from
//! `getWeeklyScheduleRsp`.

use std::sync::Arc;

use anyhow::{Result, anyhow, bail};
use serde_json::{Value as Json, json};

use crate::devices::converters::thermostat::DAYS_OF_WEEK;
use crate::devices::converters::{cluster_command, fz};
use crate::devices::exposes::{Expose, access};
use crate::devices::utils::assert_string;
use crate::devices::{Extend, Payload, SetImpl, SetResult, ToZigbee, command_types};
use crate::protocol::zcl::specific::{ThermoTransition, hvac_thermostat};

/// `constants.thermostatDayOfWeek` without `away_or_vacation`
const DAYS: &[&str] = DAYS_OF_WEEK.split_last().expect("eight days").1;

const DESCRIPTION: &str = "The preset heating schedule to use when the system mode is set to \"auto\" (indicated with ⏲ on the TRV). Up to 6 transitions can be defined per day, where a transition is expressed in the format 'HH:mm/temperature', each separated by a space. The first transition for each day must start at 00:00 and the valid temperature range is 4-35°C (in 0.5°C steps). The temperature will be set at the time of the first transition until the time of the next transition, e.g. '04:00/20 10:00/25' will result in the temperature being set to 20°C at 04:00 until 10:00, when it will change to 25°C.";

/// The schedule text of a `getWeeklyScheduleRsp`: `HH:mm/temperature`, sorted.
fn schedule_text(transitions: &[Json]) -> String {
    let mut parts: Vec<String> = transitions
        .iter()
        .map(|t| {
            let minutes = t["transitionTime"].as_f64().unwrap_or(0.0);
            let hours = (minutes / 60.0).floor();
            let rest = (minutes - hours * 60.0).round();
            let heat =
                crate::devices::number_json(t["heatSetpoint"].as_f64().unwrap_or(f64::NAN) / 100.0);
            format!("{hours:02}:{rest:02}/{heat}")
        })
        .collect();
    parts.sort();
    parts.join(" ")
}

/// Validates "HH:mm/temperature" transitions: `(count, [(minutes, setpoint in hundredths)])`.
#[expect(
    clippy::cast_possible_truncation,
    reason = "validated hours, minutes and temperatures (4..35)"
)]
fn parse(value: &str, day: &str) -> Result<Vec<(u16, i16)>> {
    let mut raw: Vec<&str> = value.split(' ').collect();
    raw.sort_unstable();
    if raw.len() > 6 {
        bail!("Invalid schedule for {day}: days must have no more than 6 transitions");
    }
    let mut transitions = vec![];
    for t in raw {
        let invalid = || {
            anyhow!(
                "Invalid schedule for {day}: transitions must be in format HH:mm/temperature (e.g. 12:00/15.5), found: {t}"
            )
        };
        let (time, temp) = t.split_once('/').ok_or_else(invalid)?;
        let (h, m) = time.split_once(':').ok_or_else(invalid)?;
        let digits = |s: &str, n: usize| s.len() == n && s.bytes().all(|b| b.is_ascii_digit());
        let temp_ok = temp
            .split_once('.')
            .map_or(digits(temp, temp.len()) && !temp.is_empty(), |(i, f)| {
                !i.is_empty() && digits(i, i.len()) && f == "5"
            });
        if !digits(h, 2) || !digits(m, 2) || !temp_ok {
            return Err(invalid());
        }
        let (hour, min): (u16, u16) = (h.parse()?, m.parse()?);
        if hour > 23 || min > 59 {
            return Err(invalid());
        }
        let temp: f64 = temp.parse()?;
        if !(4.0..=35.0).contains(&temp) {
            bail!(
                "Invalid schedule for {day}: temperature value must be between 4-35 (inclusive), found: {temp}"
            );
        }
        transitions.push((hour * 60 + min, (temp * 100.0).round() as i16));
    }
    if transitions.first().map(|t| t.0) != Some(0) {
        bail!("Invalid schedule for {day}: the first transition of each day should start at 00:00");
    }
    Ok(transitions)
}

/// `setWeeklySchedule` (heat mode) for the days in `dayofweek`
#[expect(clippy::cast_possible_truncation, reason = "at most 6 transitions")]
fn set_weekly_schedule(dayofweek: u8, transitions: &[(u16, i16)]) -> crate::devices::Action {
    cluster_command(hvac_thermostat::SetWeeklySchedule {
        numoftrans: transitions.len() as u8,
        dayofweek,
        mode: 1,
        transitions: transitions
            .iter()
            .map(|&(transition_time, heat)| ThermoTransition {
                transition_time,
                heat_setpoint: Some(heat),
                cool_setpoint: None,
            })
            .collect(),
    })
}

fn day_bit(day: &str) -> Result<u8> {
    DAYS.iter()
        .position(|d| *d == day)
        .and_then(|b| u8::try_from(b).ok())
        .ok_or_else(|| anyhow!("Invalid schedule: invalid day name, found: {day}"))
}

/// One `/set` with several days: one command per distinct schedule, days with the same
/// schedule combined.
fn schedule_set(key: &str, value: &Json, message: &Payload) -> Result<SetResult> {
    assert_string(value, Some(key))?;
    let keys: Vec<&String> = message
        .keys()
        .filter(|k| {
            k.strip_prefix("weekly_schedule_")
                .is_some_and(|d| DAYS.contains(&d))
        })
        .collect();
    let mut groups: Vec<(String, Vec<String>)> = vec![];
    if keys.len() <= 1 {
        groups.push((
            value.as_str().unwrap_or_default().to_string(),
            vec![key.trim_start_matches("weekly_schedule_").to_string()],
        ));
    } else {
        for k in keys {
            let schedule = assert_string(&message[k], Some(k))?.to_string();
            let day = k.trim_start_matches("weekly_schedule_").to_string();
            match groups.iter_mut().find(|(s, _)| *s == schedule) {
                Some((_, days)) => days.push(day),
                None => groups.push((schedule, vec![day])),
            }
        }
    }
    let (mut actions, mut state) = (vec![], Payload::new());
    for (schedule, days) in groups {
        let transitions = parse(&schedule, &days.join(", "))?;
        let mut dayofweek = 0;
        for day in &days {
            dayofweek |= 1 << day_bit(day)?;
            state.insert(format!("weekly_schedule_{day}"), json!(schedule));
        }
        actions.push(set_weekly_schedule(dayofweek, &transitions));
    }
    Ok(SetResult { actions, state })
}

pub fn weekly_schedule() -> Extend {
    let exposes = DAYS
        .iter()
        .map(|d| {
            Expose::text(&format!("weekly_schedule_{d}"), access::STATE_SET)
                .with_category("config")
                .with_description(DESCRIPTION)
        })
        .collect();
    let from_zigbee = vec![fz(
        "hvacThermostat",
        command_types(["getWeeklyScheduleRsp"]),
        vec![],
        Arc::new(|msg, _| {
            let days = msg.data.get("dayofweek")?.as_u64()?;
            let day = (0..7).find(|b| days & (1 << b) != 0)?;
            let transitions = msg.data.get("transitions")?.as_array()?;
            Some(Payload::from_iter([(
                format!("weekly_schedule_{}", DAYS[day]),
                json!(schedule_text(transitions)),
            )]))
        }),
    )];
    let to_zigbee = vec![ToZigbee {
        keys: DAYS
            .iter()
            .map(|d| format!("weekly_schedule_{d}"))
            .collect(),
        set: Some(SetImpl::Native(Arc::new(|key, value, set| {
            schedule_set(key, value, set.message)
        }))),
        ..Default::default()
    }];
    Extend {
        exposes,
        from_zigbee,
        to_zigbee,
        ..Default::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn schedules_parse_and_print() {
        assert_eq!(
            parse("00:00/20 06:30/22.5", "monday").unwrap(),
            vec![(0, 2000), (390, 2250)]
        );
        assert!(parse("01:00/20", "monday").is_err(), "must start at 00:00");
        assert!(parse("00:00/36", "monday").is_err());
        assert!(parse("00:00/20.3", "monday").is_err());
        let t = [
            json!({"transitionTime": 390, "heatSetpoint": 2250}),
            json!({"transitionTime": 0, "heatSetpoint": 2000}),
        ];
        assert_eq!(schedule_text(&t), "00:00/20 06:30/22.5");
    }
}
