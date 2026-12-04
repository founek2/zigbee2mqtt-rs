//! Weekly schedules in three groups (`trvzbtWeeklySchedule` / `tpWgzbaWeeklySchedule`): command
//! 0x13 `scheduleGroup` reads (`[1, 0, group]`) and writes (`[1, 1, group, count, days, 1,
//! transitions..]`) the transitions of a group; `weeklyScheduleActiveNum` is the group used in
//! auto mode. herdsman keeps the active and the edited group per device in a module cache; here
//! they live in the converter store.

use std::sync::Arc;

use anyhow::{Result, anyhow, bail};
use serde_json::{Value as Json, json};

use crate::devices::converters::fz;
use crate::devices::exposes::{Expose, access};
use crate::devices::utils::assert_string;
use crate::devices::{
    Action, DeviceActions, DeviceStore, Extend, FromZigbee, MessageType, NativeGet, Payload,
    REPORT, SetResult,
};
use crate::js;

use super::{Panel, command, converter, parse_raw_command, read, write};

const COMMAND: u8 = 0x13;
const STORE: &str = "sonoff_thermostat_schedule";
const ACTIVE_KEY: &str = "schedule_active_group";
const SELECTED_KEY: &str = "schedule_group_to_edit";
/// `sonoffTrvzbtScheduleDays`; the index is the day's bit (`constants.thermostatDayOfWeek`).
const DAYS: [&str; 7] = [
    "sunday",
    "monday",
    "tuesday",
    "wednesday",
    "thursday",
    "friday",
    "saturday",
];
const GROUPS: [&str; 3] = ["1", "2", "3"];
const TEMPERATURE_RANGE: (f64, f64) = (5.0, 30.0);

/// The groups herdsman caches (internal numbers 0..=2).
#[derive(Default)]
struct Groups {
    active: Option<u8>,
    selected: Option<u8>,
}

fn with_groups<R>(store: &DeviceStore, ieee: &str, f: impl FnOnce(&mut Groups) -> R) -> R {
    store.with(ieee, STORE, f)
}

/// `getSonoffTrvzbtScheduleSelectedNum`: the edited group, else the active one, else the first.
fn selected(g: &Groups) -> u8 {
    g.selected.or(g.active).unwrap_or(0)
}

/// `getValidSonoffTrvzbtScheduleGroupNum`
fn valid_group(value: &Json) -> Option<u8> {
    let n = js::number(value);
    [0.0, 1.0, 2.0]
        .iter()
        .position(|g| *g == n)
        .and_then(|i| u8::try_from(i).ok())
}

fn public_group(group: u8) -> Json {
    json!((group + 1).to_string())
}

/// `assertSonoffTrvzbtSchedulePublicGroup` + `toSonoffTrvzbtScheduleInternalGroup`
fn assert_group(value: &Json, key: &str) -> Result<u8> {
    let text = js::string(value);
    GROUPS
        .iter()
        .zip(0u8..)
        .find_map(|(g, n)| (*g == text).then_some(n))
        .ok_or_else(|| anyhow!("Invalid {key}: expected one of 1, 2, 3, got {text}"))
}

/// A transition: minutes after midnight and the heat setpoint in centi °C.
type Transition = (u16, i16);

/// `parseSonoffTrvzbtScheduleString`
fn parse_schedule(value: &str, day: &str) -> Result<Vec<Transition>> {
    let mut raw: Vec<&str> = value.split_whitespace().collect();
    if raw.is_empty() {
        raw.push("");
    }
    raw.sort_unstable();
    if raw.len() > 12 {
        bail!("Invalid schedule for {day}: days must have no more than 12 transitions");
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
        let two_digits = |s: &str| s.len() == 2 && s.bytes().all(|b| b.is_ascii_digit());
        let (Ok(hour), Ok(minute)) = (h.parse::<u16>(), m.parse::<u16>()) else {
            return Err(invalid());
        };
        if !two_digits(h) || !two_digits(m) || hour > 23 || minute > 59 || !valid_temperature(temp)
        {
            return Err(invalid());
        }
        let temp = js::parse_float(&json!(temp));
        if temp < TEMPERATURE_RANGE.0 || temp > TEMPERATURE_RANGE.1 {
            bail!(
                "Invalid schedule for {day}: temperature value must be between 5-30 (inclusive), found: {}",
                js::number_to_string(temp)
            );
        }
        #[expect(
            clippy::cast_possible_truncation,
            reason = "5..=30 °C in centi degrees"
        )]
        transitions.push((hour * 60 + minute, js::math_round(temp * 100.0) as i16));
    }
    if transitions[0].0 != 0 {
        bail!("Invalid schedule for {day}: the first transition of each day should start at 00:00");
    }
    Ok(transitions)
}

/// `\d+(?:\.\d{1,2})?`
fn valid_temperature(s: &str) -> bool {
    let (int, frac) = s.split_once('.').unwrap_or((s, "1"));
    let digits = |p: &str| !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit());
    digits(int) && digits(frac) && frac.len() <= 2
}

/// `formatSonoffTrvzbtScheduleTransitions`: the valid transitions, sorted.
fn format_schedule(transitions: &[Transition]) -> String {
    let mut valid: Vec<Transition> = transitions
        .iter()
        .copied()
        .filter(|(time, sp)| {
            let t = f64::from(*sp) / 100.0;
            *time < 24 * 60 && t >= TEMPERATURE_RANGE.0 && t <= TEMPERATURE_RANGE.1
        })
        .collect();
    valid.sort_unstable();
    valid
        .iter()
        .map(|(time, sp)| {
            format!(
                "{:02}:{:02}/{}",
                time / 60,
                time % 60,
                js::number_to_string(f64::from(*sp) / 100.0)
            )
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// `buildSonoffTrvzbtSchedulePayload`
fn write_command(panel: Panel, group: u8, days: u8, transitions: &[Transition]) -> Action {
    let count = u8::try_from(transitions.len()).unwrap_or(u8::MAX);
    let mut payload = vec![0x01, 0x01, group, count, days, 0x01];
    for (time, sp) in transitions {
        payload.extend(time.to_le_bytes());
        payload.extend(sp.to_le_bytes());
    }
    command(panel.cluster(), COMMAND, payload)
}

/// `sendSonoffTrvzbtScheduleReadCommand`
fn read_command(panel: Panel, group: u8) -> Action {
    command(panel.cluster(), COMMAND, vec![0x01, 0x00, group])
}

fn day_bit(day: &str) -> u8 {
    DAYS.iter().position(|d| *d == day).map_or(0, |i| 1 << i)
}

/// `weekly_schedule_<day>` keys of the message, in message order.
fn schedule_keys(message: &Payload) -> Vec<(&str, &str)> {
    message
        .keys()
        .filter_map(|k| {
            let day = k.strip_prefix("weekly_schedule_")?;
            DAYS.contains(&day).then_some((k.as_str(), day))
        })
        .collect()
}

/// The active group from `weeklyScheduleActiveNum`; the edited group follows it until one is
/// chosen.
fn fz_active(panel: Panel) -> FromZigbee {
    fz(
        panel.cluster(),
        REPORT,
        vec![],
        Arc::new(move |msg, meta| {
            let raw = msg.data.get("weeklyScheduleActiveNum")?;
            let Some(active) = valid_group(raw) else {
                tracing::warn!(
                    "{} received invalid weeklyScheduleActiveNum={raw}",
                    panel.label()
                );
                return None;
            };
            with_groups(meta.store, &meta.device.ieee_addr, |g| {
                g.active = Some(active);
                let mut result =
                    Payload::from_iter([(ACTIVE_KEY.to_string(), public_group(active))]);
                if g.selected.is_none() {
                    g.selected = Some(active);
                    result.insert(SELECTED_KEY.into(), public_group(active));
                }
                Some(result)
            })
        }),
    )
}

/// The transitions of a read response `[1, 0, group, count, days, mode, ...]`, `None` when
/// truncated. Mode bit 0: a heat setpoint follows the time, bit 1: a cool setpoint (skipped).
fn parse_transitions(payload: &[u8]) -> Option<(u8, Vec<Transition>)> {
    let (count, days, mode) = (payload[3], payload[4], payload[5]);
    let mut offset = 6;
    let mut take = |n: usize| {
        let bytes = payload.get(offset..offset + n)?;
        offset += n;
        Some(bytes)
    };
    let mut transitions = vec![];
    for _ in 0..count {
        let time = u16::from_le_bytes(take(2)?.try_into().ok()?);
        let heat = if mode & 0x01 != 0 {
            i16::from_le_bytes(take(2)?.try_into().ok()?)
        } else {
            0
        };
        if mode & 0x02 != 0 {
            take(2)?;
        }
        transitions.push((time, heat));
    }
    Some((days, transitions))
}

/// Read / write responses of `scheduleGroup`, published when they are about the edited group.
fn fz_schedule(panel: Panel) -> FromZigbee {
    fz(
        panel.cluster(),
        [MessageType::Raw],
        vec![],
        Arc::new(move |msg, meta| {
            let (COMMAND, payload) = parse_raw_command(msg.frame()?)? else {
                return None;
            };
            if payload.len() < 4 || payload[0] != 0x01 {
                return None;
            }
            let group = valid_group(&json!(payload[2]))?;
            let mirrored =
                with_groups(meta.store, &meta.device.ieee_addr, |g| selected(g) == group);
            if payload[1] == 0x01 {
                // write response: only TRV-ZBT publishes its status
                let status = if payload[3] == 0x00 {
                    "success"
                } else {
                    "fail"
                };
                return (panel == Panel::TrvZbt && mirrored).then(|| {
                    Payload::from_iter([("weekly_schedule_status".to_string(), json!(status))])
                });
            }
            if payload[1] != 0x00 || payload.len() < 6 {
                return None;
            }
            let (days, transitions) = parse_transitions(payload)?;
            if !mirrored {
                return None;
            }
            let schedule = json!(format_schedule(&transitions));
            let mut result = Payload::from_iter([(SELECTED_KEY.to_string(), public_group(group))]);
            for (i, day) in DAYS.iter().enumerate() {
                if days & (1 << i) != 0 {
                    result.insert(format!("weekly_schedule_{day}"), schedule.clone());
                }
            }
            Some(result)
        }),
    )
}

/// `/set weekly_schedule_<day>`: one command per distinct schedule of the message, for the
/// group being edited.
fn set_schedule(
    panel: Panel,
    key: &str,
    value: &Json,
    meta: &crate::devices::Meta,
) -> Result<SetResult> {
    assert_string(value, Some(key))?;
    let ieee = &meta.device.ieee_addr;
    let group = match meta.message.get(SELECTED_KEY) {
        Some(g) => {
            let g = assert_group(g, SELECTED_KEY)?;
            with_groups(meta.store, ieee, |s| s.selected = Some(g));
            g
        }
        None => with_groups(meta.store, ieee, |s| selected(s)),
    };
    let keys = schedule_keys(meta.message);
    let mut state = Payload::from_iter([(SELECTED_KEY.to_string(), public_group(group))]);
    let mut actions = vec![];
    if keys.len() <= 1 {
        let day = key.trim_start_matches("weekly_schedule_");
        let transitions = parse_schedule(assert_string(value, Some(key))?, day)?;
        actions.push(write_command(panel, group, day_bit(day), &transitions));
        state.insert(key.into(), value.clone());
        return Ok(SetResult { actions, state });
    }
    // days with the same schedule share a command, in the order the schedules first appear
    let mut groups: Vec<(&str, Vec<&str>)> = vec![];
    for (k, day) in keys {
        let schedule = assert_string(&meta.message[k], Some(k))?;
        match groups.iter_mut().find(|(s, _)| *s == schedule) {
            Some((_, days)) => days.push(day),
            None => groups.push((schedule, vec![day])),
        }
    }
    for (schedule, days) in groups {
        let transitions = parse_schedule(schedule, &days.join(", "))?;
        let mut bits = 0;
        for day in days {
            bits |= day_bit(day);
            state.insert(format!("weekly_schedule_{day}"), json!(schedule));
        }
        actions.push(write_command(panel, group, bits, &transitions));
    }
    Ok(SetResult { actions, state })
}

fn schedule_description(panel: Panel) -> &'static str {
    match panel {
        Panel::TrvZbt => {
            "The preset heating schedule to use when the system mode is set to \"auto\" (indicated with ⏲ on the TRV). Up to 12 transitions can be defined per day, where a transition is expressed in the format 'HH:mm/temperature', each separated by a space. The first transition for each day must start at 00:00 and the valid temperature range is 5-30°C (in 0.5°C steps). The temperature will be set at the time of the first transition until the time of the next transition, e.g. '04:00/20 10:00/25' will result in the temperature being set to 20°C at 04:00 until 10:00, when it will change to 25°C."
        }
        Panel::TpWgzba => {
            "The preset heating schedule to use when the system mode is set to \"auto\". Up to 12 transitions can be defined per day, where a transition is expressed in the format 'HH:mm/temperature'. The first transition for each day must start at 00:00 and the valid temperature range is 5-30°C."
        }
    }
}

fn exposes(panel: Panel) -> Vec<Expose> {
    let groups = || GROUPS.iter().map(|g| json!(g)).collect();
    let mut exposes = vec![
        Expose::enumeration(ACTIVE_KEY, access::ALL, groups())
            .with_category("config")
            .with_description("The schedule group currently used in Auto mode."),
        Expose::enumeration(SELECTED_KEY, access::ALL, groups())
            .with_category("config")
            .with_description(match panel {
                Panel::TrvZbt => {
                    "Select the schedule group to view or edit its weekly schedule settings."
                }
                Panel::TpWgzba => "Select the schedule group to view or edit.",
            }),
    ];
    exposes.extend(DAYS.iter().map(|day| {
        Expose::text(&format!("weekly_schedule_{day}"), access::ALL)
            .with_category("config")
            .with_description(schedule_description(panel))
    }));
    exposes
}

/// `convertGet`: reads the transitions of the edited group.
fn get_selected(panel: Panel) -> NativeGet {
    Arc::new(move |_, meta| {
        let group = with_groups(meta.store, &meta.device.ieee_addr, |g| selected(g));
        Ok(vec![read_command(panel, group)])
    })
}

/// `sonoffExtend.trvzbtWeeklySchedule()` / `tpWgzbaWeeklySchedule()`
pub fn weekly_schedule(panel: Panel) -> Extend {
    let cluster = panel.cluster();
    let set_active = Arc::new(
        move |key: &str, value: &Json, meta: &crate::devices::Meta| {
            let group = assert_group(value, key)?;
            with_groups(meta.store, &meta.device.ieee_addr, |g| {
                g.active = Some(group);
            });
            Ok(SetResult {
                actions: vec![write(cluster, "weeklyScheduleActiveNum", json!(group))],
                state: Payload::from_iter([(key.to_string(), public_group(group))]),
            })
        },
    );
    let set_selected = Arc::new(
        move |key: &str, value: &Json, meta: &crate::devices::Meta| {
            let group = assert_group(value, key)?;
            with_groups(meta.store, &meta.device.ieee_addr, |g| {
                g.selected = Some(group);
            });
            let actions = if schedule_keys(meta.message).is_empty() {
                vec![read_command(panel, group)]
            } else {
                vec![]
            };
            Ok(SetResult {
                actions,
                state: Payload::from_iter([(key.to_string(), public_group(group))]),
            })
        },
    );
    let day_keys: Vec<String> = DAYS
        .iter()
        .map(|d| format!("weekly_schedule_{d}"))
        .collect();
    let day_keys: Vec<&str> = day_keys.iter().map(String::as_str).collect();
    Extend {
        exposes: exposes(panel),
        from_zigbee: vec![fz_active(panel), fz_schedule(panel)],
        to_zigbee: vec![
            converter(
                &[ACTIVE_KEY],
                Some(set_active),
                Some(super::get_read(cluster, &["weeklyScheduleActiveNum"])),
            ),
            converter(
                &[SELECTED_KEY],
                Some(set_selected),
                Some(get_selected(panel)),
            ),
            converter(
                &day_keys,
                Some(Arc::new(move |key, value, meta| {
                    set_schedule(panel, key, value, meta)
                })),
                Some(get_selected(panel)),
            ),
        ],
        ..Default::default()
    }
}

/// `sonoffExtend.trvzbtReadScheduleOnConfigure()` / `tpWgzbaReadScheduleOnConfigure()`: reads
/// the active group (its report updates the store) and then the transitions of that group (the
/// cached one, or the first, when the read fails).
pub fn read_schedule_on_configure(panel: Panel) -> Extend {
    let read_active = Action::Optional(Box::new(read(
        panel.cluster(),
        &["weeklyScheduleActiveNum"],
    )));
    let read_group = Action::ForDevice(DeviceActions(Arc::new(move |dev, store, _| {
        let group = with_groups(store, &dev.ieee_addr, |g| g.active.unwrap_or(0));
        vec![read_command(panel, group)]
    })));
    Extend {
        configure: vec![Action::ForEachEndpoint {
            endpoints: crate::devices::EndpointSelector::Ids(vec![1]),
            actions: vec![read_active, read_group],
        }],
        ..Default::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn schedules_parse_and_format_like_herdsman() {
        assert_eq!(
            parse_schedule("10:00/25 00:00/20.5", "monday").unwrap(),
            [(0, 2050), (600, 2500)]
        );
        assert_eq!(
            parse_schedule("04:00/20", "monday")
                .unwrap_err()
                .to_string(),
            "Invalid schedule for monday: the first transition of each day should start at 00:00"
        );
        assert_eq!(
            parse_schedule("00:00/31", "monday")
                .unwrap_err()
                .to_string(),
            "Invalid schedule for monday: temperature value must be between 5-30 (inclusive), found: 31"
        );
        assert_eq!(
            parse_schedule("0:00/20", "sunday, monday")
                .unwrap_err()
                .to_string(),
            "Invalid schedule for sunday, monday: transitions must be in format HH:mm/temperature (e.g. 12:00/15.5), found: 0:00/20"
        );
        assert!(parse_schedule("", "monday").is_err());
        assert!(parse_schedule("00:00/20.555", "monday").is_err());
        assert_eq!(
            format_schedule(&[(600, 2500), (0, 2050), (1500, 2000)]),
            "00:00/20.5 10:00/25"
        );
    }
}
