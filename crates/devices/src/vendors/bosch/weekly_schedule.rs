//! `boschThermostatExtend.raWeeklySchedule()`: the heating schedule of the radiator thermostat
//! II, a text per weekday (`06:00/21 22:30/17.5`).
//!
//! The thermostat sleeps, so its answers get lost: a schedule written is read back, and sent
//! once more when the thermostat reports another one. herdsman awaits these steps one after
//! the other; here each step is a [`ReadThen`] that continues with the next one.

use std::sync::Arc;

use anyhow::{Result, anyhow, bail};
use serde_json::{Value as Json, json};

use crate::action::ContinuationCx;
use crate::converters::fz;
use crate::converters::thermostat::DAYS_OF_WEEK;
use crate::exposes::{Expose, access};
use crate::utils::assert_string;
use crate::{
    Action, Extend, Fields, FromZigbee, Payload, ReadThen, SetMeta, SetResult, ToZigbee, ZclAction,
    ZclOptions, command_types,
};
use protocol::js;
use protocol::zcl::{SendPolicy, status_name};

const CLUSTER: &str = "hvacThermostat";
/// The thermostat stores and runs 10 transitions per day, more than its `numberOfDailyTrans`
/// advertises. 10 is also the most zigbee-herdsman accepts in one command.
const MAX_TRANSITIONS: usize = 10;
const MIN_SETPOINT: f64 = 5.0;
const MAX_SETPOINT: f64 = 30.0;
const HEAT_MODE: u64 = 0x01;
const READ_ATTEMPTS: u32 = 3;
const RETRY_DELAY: u64 = 2000;
/// The queue of the requests to one thermostat (herdsman's store key): several days set at once
/// would pile up at its parent and fail more often.
const QUEUE: &str = "weeklyScheduleQueue";
/// Store key: how many writes of each day came in.
const WRITES: &str = "weeklyScheduleWrite";

/// A weekday of the schedule.
#[derive(Clone, Copy)]
struct Day(usize);

impl Day {
    /// Monday to Sunday (Sunday is bit 0).
    fn all() -> impl Iterator<Item = Day> {
        [1, 2, 3, 4, 5, 6, 0].into_iter().map(Day)
    }

    fn bit(self) -> u64 {
        1 << self.0
    }

    fn key(self) -> String {
        format!("weekly_schedule_{}", DAYS_OF_WEEK[self.0])
    }

    /// `Monday`
    fn name(self) -> String {
        let name = DAYS_OF_WEEK[self.0];
        format!("{}{}", name[..1].to_uppercase(), &name[1..])
    }
}

/// `formatTransitions`: `06:00/21 22:30/17.5`.
fn format_transitions(transitions: &[Json]) -> String {
    let mut list: Vec<(u64, f64)> = transitions
        .iter()
        .filter_map(|t| Some((t["transitionTime"].as_u64()?, t["heatSetpoint"].as_f64()?)))
        .collect();
    list.sort_by_key(|(time, _)| *time);
    let text = |(time, heat): &(u64, f64)| {
        let temperature = js::number_to_string(heat / 100.0);
        format!("{}/{temperature}", format_time(*time))
    };
    list.iter().map(text).collect::<Vec<_>>().join(" ")
}

fn format_time(minutes: u64) -> String {
    format!("{:02}:{:02}", minutes / 60, minutes % 60)
}

/// `quote`: the text as JSON, cut after 24 characters.
fn quote(text: &str) -> String {
    let short = match text.char_indices().nth(24) {
        Some((end, _)) => format!("{}...", &text[..end]),
        None => text.to_string(),
    };
    Json::from(short).to_string()
}

/// `transitionRegex`, `^([01]?\d|2[0-3]):([0-5]\d)\/(\d{1,2}(?:[.,]\d)?)$`: the minutes since
/// midnight and the temperature.
fn parse_transition(text: &str) -> Option<(u64, f64)> {
    let digits = |s: &str, lengths: std::ops::RangeInclusive<usize>| {
        lengths.contains(&s.len()) && s.bytes().all(|b| b.is_ascii_digit())
    };
    let (time, temperature) = text.split_once('/')?;
    let (hours, minutes) = time.split_once(':')?;
    if !digits(hours, 1..=2) || !digits(minutes, 2..=2) {
        return None;
    }
    let (hours, minutes): (u64, u64) = (hours.parse().ok()?, minutes.parse().ok()?);
    let temperature = temperature.replace(',', ".");
    let (whole, tenth) = temperature.split_once('.').unwrap_or((&temperature, "0"));
    if hours > 23 || minutes > 59 || !digits(whole, 1..=2) || !digits(tenth, 1..=1) {
        return None;
    }
    Some((hours * 60 + minutes, temperature.parse().ok()?))
}

/// `parseTransitions`: the transitions of `setWeeklySchedule`, sorted by time.
fn parse_transitions(day: Day, value: &str) -> Result<Vec<Json>> {
    let name = day.name();
    let raw: Vec<&str> = value.split_whitespace().collect();
    if raw.is_empty() {
        bail!("{name}: at least one transition is required!");
    }
    if raw.len() > MAX_TRANSITIONS {
        bail!(
            "{name}: at most {MAX_TRANSITIONS} transitions are possible, got {}!",
            raw.len()
        );
    }
    let mut transitions = vec![];
    for text in raw {
        let (time, temperature) = parse_transition(text).ok_or_else(|| {
            anyhow!(
                "{name}: {} is not a transition, expected HH:MM/temperature (e.g. 06:00/21 or 22:30/17.5)!",
                quote(text)
            )
        })?;
        if !(MIN_SETPOINT..=MAX_SETPOINT).contains(&temperature) {
            bail!(
                "{name}: {temperature} °C in {} is outside of {MIN_SETPOINT}-{MAX_SETPOINT} °C!",
                quote(text)
            );
        }
        transitions.push((time, js::number_json(js::math_round(temperature * 100.0))));
    }
    transitions.sort_by_key(|(time, _)| *time);
    if let Some(pair) = transitions.windows(2).find(|w| w[0].0 == w[1].0) {
        bail!("{name}: two transitions at {}!", format_time(pair[0].0));
    }
    Ok(transitions
        .into_iter()
        .map(|(time, heat)| json!({"transitionTime": time, "heatSetpoint": heat}))
        .collect())
}

/// What follows a read (with the schedule) or a write (with the error of an unconfirmed one).
type Then<T> = Arc<dyn Fn(T) -> Result<Vec<Action>> + Send + Sync>;

/// `command`, then `then` with its answer or its error.
fn request(
    command: &str,
    params: Json,
    then: impl Fn(&ContinuationCx) -> Result<Vec<Action>> + Send + Sync + 'static,
) -> Action {
    let command = ZclAction::named_command(CLUSTER, command, params);
    ReadThen::with_cx(Some(command), move |cx| {
        Ok(SetResult {
            actions: then(cx)?,
            state: Payload::new(),
        })
    })
    .options(ZclOptions::send_policy(SendPolicy::Immediate))
    .optional()
    .into()
}

/// `readDay`: the response also reaches the fromZigbee converter, which publishes it.
#[derive(Clone)]
struct DayRead {
    day: Day,
    /// The error of the write before it.
    send_error: Option<String>,
    then: Then<String>,
}

impl DayRead {
    fn attempt(self, attempt: u32) -> Action {
        let params = json!({"daystoreturn": self.day.bit(), "modetoreturn": HEAT_MODE});
        request("getWeeklySchedule", params, move |cx| {
            self.answer(attempt, cx)
        })
    }

    fn answer(&self, attempt: u32, cx: &ContinuationCx) -> Result<Vec<Action>> {
        let name = self.day.name();
        let note = (self.send_error.as_ref())
            .map(|e| format!(", the write was not confirmed either ({e})"))
            .unwrap_or_default();
        if let Some(status) = cx.status {
            let status = status_text(status);
            bail!("{name}: the thermostat refused to read the weekly schedule ({status}){note}!");
        }
        let transitions = (cx.values.get("transitions"))
            .and_then(Json::as_array)
            .filter(|_| cx.values.get_u64("dayofweek") == Some(self.day.bit()));
        if let Some(transitions) = transitions {
            let schedule = format_transitions(transitions);
            if schedule.is_empty() {
                tracing::warn!(
                    "Weekly schedule for {name} on device '{}' is empty, this can result in a \
                     setpoint of 0 °C in operating mode 'schedule'",
                    cx.meta.device.ieee_addr
                );
            }
            return (self.then)(schedule);
        }
        let error = (cx.error).unwrap_or("no weekly schedule for this day in the response");
        tracing::debug!("{name}: weekly schedule read attempt {attempt} failed ({error})");
        if attempt < READ_ATTEMPTS {
            let again = self.clone().attempt(attempt + 1);
            return Ok(vec![Action::Wait { ms: RETRY_DELAY }, again]);
        }
        bail!(
            "{name}: no weekly schedule received after {READ_ATTEMPTS} attempts ({error}){note}!"
        );
    }
}

/// `Zcl.Status[status] ?? "status <status>"`
fn status_text(status: u8) -> String {
    match status_name(status) {
        "undefined" => format!("status {status}"),
        name => name.to_string(),
    }
}

/// `sendDay`: the thermostat often stores a day but acknowledges it too late, a failed delivery.
/// Only its rejection is an error here, the read-back decides the rest.
fn send_day(day: Day, transitions: &[Json], then: Then<Option<String>>) -> Action {
    let params = json!({
        "dayofweek": day.bit(), "numoftrans": transitions.len(), "mode": HEAT_MODE,
        "transitions": transitions,
    });
    request("setWeeklySchedule", params, move |cx| {
        let name = day.name();
        if let Some(status) = cx.status {
            let status = status_text(status);
            bail!("{name}: the thermostat refused the weekly schedule ({status})!");
        }
        let Some(error) = cx.error else {
            return then(None);
        };
        tracing::debug!(
            "{name}: weekly schedule write not confirmed ({error}), checking with a read-back"
        );
        let mut actions = vec![Action::Wait { ms: RETRY_DELAY }];
        actions.extend(then(Some(error.to_string()))?);
        Ok(actions)
    })
}

/// The write and its read-back, then `then` with the error of the write and the schedule the
/// thermostat reports.
fn send_and_read(
    day: Day,
    transitions: &[Json],
    then: impl Fn(Option<&str>, &str) -> Result<Vec<Action>> + Send + Sync + 'static,
) -> Action {
    let then = Arc::new(then);
    let read_back = move |send_error: Option<String>| {
        let (then, error) = (then.clone(), send_error.clone());
        let read = DayRead {
            day,
            send_error,
            then: Arc::new(move |schedule| then(error.as_deref(), &schedule)),
        };
        Ok(vec![read.attempt(1)])
    };
    send_day(day, transitions, Arc::new(read_back))
}

/// `writeDay`: when the read-back differs, the write most likely got lost and the day is sent
/// once more.
fn write_day(day: Day, transitions: Vec<Json>) -> Action {
    let expected = format_transitions(&transitions);
    let list = transitions.clone();
    send_and_read(day, &list, move |first_error, first| {
        if first == expected {
            return Ok(vec![]);
        }
        let name = day.name();
        tracing::debug!(
            "{name}: thermostat reports '{first}' after the weekly schedule write, sending it once more"
        );
        let acknowledged = |e: Option<&str>| e.unwrap_or("acknowledged").to_string();
        let (expected, first_error) = (expected.clone(), acknowledged(first_error));
        let again = send_and_read(day, &transitions, move |second_error, second| {
            if second == expected {
                return Ok(vec![]);
            }
            bail!(
                "{name}: weekly schedule not stored after two attempts (first: {first_error}, \
                 second: {}), the thermostat reports '{second}' instead of '{expected}'!",
                acknowledged(second_error)
            );
        });
        Ok(vec![again])
    })
}

/// `readDay` in the thermostat's queue.
fn read_day(day: Day) -> Action {
    let read = DayRead {
        day,
        send_error: None,
        then: Arc::new(|_| Ok(vec![])),
    };
    serialized(read.attempt(1))
}

fn serialized(action: Action) -> Action {
    Action::Serialized {
        key: QUEUE.into(),
        actions: vec![action],
    }
}

/// `registerWrite`, then the write in the thermostat's queue: only the newest value of a day is
/// sent, one still waiting is skipped when a newer one comes in.
fn set_day(day: Day, value: &Json, set: &SetMeta) -> Result<SetResult> {
    single_endpoint(set)?;
    let transitions = parse_transitions(day, assert_string(value, Some(&day.key()))?)?;
    let store = set.meta.store;
    let ticket = store.with(set.meta.device.ieee_addr, WRITES, |t: &mut [u64; 7]| {
        t[day.0] += 1;
        t[day.0]
    });
    let write = Action::for_device(move |device, store, _| {
        let newest = store.with(device.ieee_addr, WRITES, |t: &mut [u64; 7]| {
            t[day.0] == ticket
        });
        if newest {
            return vec![write_day(day, transitions.clone())];
        }
        tracing::debug!(
            "{}: weekly schedule write skipped, a newer one is queued",
            day.name()
        );
        vec![]
    });
    // no state: it is published from the read-back
    Ok(SetResult {
        actions: vec![serialized(write)],
        state: Payload::new(),
    })
}

fn single_endpoint(set: &SetMeta) -> Result<()> {
    set.not_for_groups().map_err(|_| {
        anyhow!("The weekly schedule can only be set or read per device, not for a group!")
    })
}

fn fz_weekly_schedule() -> FromZigbee {
    fz(
        CLUSTER,
        command_types(["getWeeklyScheduleRsp"]),
        vec![],
        Arc::new(|msg, _| {
            let day = msg.data.get_u64("dayofweek")?;
            let day = Day::all().find(|d| d.bit() == day)?;
            if msg.data.get_u64("mode")? & HEAT_MODE == 0 {
                return None;
            }
            let transitions = msg.data.get("transitions")?.as_array()?;
            let schedule = format_transitions(transitions);
            Some(Payload::from_iter([(day.key(), json!(schedule))]))
        }),
    )
}

/// `raWeeklySchedule()`: `weekly_schedule_monday` .. `weekly_schedule_sunday`.
pub fn ra_weekly_schedule() -> Extend {
    // one converter per day: zigbee2mqtt uses a converter only once per message
    let converter = |day: Day| {
        ToZigbee::new([day.key()])
            .on_set(move |_, value, set| set_day(day, value, set))
            .on_get(move |_, set| {
                single_endpoint(set)?;
                Ok(vec![read_day(day)])
            })
    };
    // a thermostat that doesn't answer must not fail the whole configure
    let read_all = Action::Try {
        actions: Day::all().map(read_day).collect(),
        fallback: vec![Action::warn(format!(
            "Reading the weekly schedule failed during configure: {}",
            Action::CAUGHT_ERROR
        ))],
    };
    Extend {
        exposes: Day::all()
            .map(|d| Expose::text(&d.key(), access::ALL).with_category("config"))
            .collect(),
        from_zigbee: vec![fz_weekly_schedule()],
        to_zigbee: Day::all().map(converter).collect(),
        configure: vec![read_all.with_default_endpoint(1)],
        ..Default::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MONDAY: Day = Day(1);

    /// herdsman's messages of `parseTransitions`.
    #[test]
    fn transitions_parse_and_print() {
        let parsed = parse_transitions(MONDAY, " 22:30/17,5  6:00/21 ").unwrap();
        assert_eq!(
            parsed,
            vec![
                json!({"transitionTime": 360, "heatSetpoint": 2100}),
                json!({"transitionTime": 1350, "heatSetpoint": 1750}),
            ]
        );
        assert_eq!(format_transitions(&parsed), "06:00/21 22:30/17.5");
        let error = |value: &str| parse_transitions(MONDAY, value).unwrap_err().to_string();
        assert_eq!(error("  "), "Monday: at least one transition is required!");
        let eleven = ["06:00/21"; 11].join(" ");
        assert_eq!(
            error(&eleven),
            "Monday: at most 10 transitions are possible, got 11!"
        );
        for text in [
            "24:00/21",
            "06:60/21",
            "6/21",
            "06:00/21.55",
            "06:00/121",
            "06:00/",
        ] {
            assert_eq!(
                error(text),
                format!(
                    "Monday: \"{text}\" is not a transition, expected HH:MM/temperature (e.g. 06:00/21 or 22:30/17.5)!"
                )
            );
        }
        assert!(error("06:00/21-and-much-more-text").contains("\"06:00/21-and-much-more-t...\""));
        assert_eq!(
            error("06:00/4.5"),
            "Monday: 4.5 °C in \"06:00/4.5\" is outside of 5-30 °C!"
        );
        assert_eq!(
            error("06:00/21 6:00/20"),
            "Monday: two transitions at 06:00!"
        );
    }
}
