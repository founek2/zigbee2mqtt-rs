//! Temporary modes (`trvzbtTemporaryMode` / `tpWgzbaTemporaryMode`): boost heats at 30 °C for up
//! to 180 minutes, timer at a chosen temperature for up to 24 hours. TRV-ZBT writes the three
//! attributes; TP-WGZBA sends command 0x11 `setTemporaryMode` and confirms it with a response.
//! The unset parts come from the last state (herdsman's `resolveSonoffTemporaryMode*`).

use std::sync::Arc;

use anyhow::{Result, bail};
use serde_json::{Value as Json, json};

use crate::devices::converters::fz;
use crate::devices::exposes::{Expose, access};
use crate::devices::{Action, Extend, MessageType, Payload, REPORT, SetMeta, SetResult, ToZigbee};
use protocol::js;

use super::{Panel, command, parse_raw_command, write};

const MODE_KEY: &str = "temporary_mode_mode";
const DURATION_KEY: &str = "temporary_mode_duration";
const TARGET_KEY: &str = "temporary_mode_target_temperature";
const MODES: [&str; 3] = ["disabled", "timer", "boost"];
const COMMAND: u8 = 0x11;

/// `temporaryMode` attribute values (`sonoffTrvzbtTemporaryModeLookup`)
fn attribute_code(mode: &str) -> u8 {
    match mode {
        "timer" => 1,
        "boost" => 0,
        _ => 0xff,
    }
}

fn attribute_mode(code: &Json) -> Option<&'static str> {
    match code.as_u64()? {
        0xff => Some("disabled"),
        1 => Some("timer"),
        0 => Some("boost"),
        _ => None,
    }
}

/// `sonoffTpWgzbaTemporaryCommandModeLookup`
fn command_code(mode: &str) -> u8 {
    match mode {
        "boost" => 1,
        "timer" => 2,
        _ => 0,
    }
}

fn command_mode(code: u8) -> Option<&'static str> {
    ["disabled", "boost", "timer"]
        .get(usize::from(code))
        .copied()
}

/// A temporary mode: mode, duration in minutes, target temperature.
#[derive(Clone, Debug, PartialEq)]
struct Temporary {
    mode: String,
    duration: f64,
    target: f64,
}

fn as_mode(v: Option<&Json>) -> Option<&str> {
    v.and_then(Json::as_str).filter(|m| MODES.contains(m))
}

fn as_duration(v: Option<&Json>) -> Option<f64> {
    v.and_then(Json::as_f64)
        .filter(|d| (1.0..=1440.0).contains(d))
}

fn as_target(v: Option<&Json>) -> Option<f64> {
    v.and_then(Json::as_f64)
        .filter(|t| (5.0..=30.0).contains(t))
}

impl Temporary {
    /// `applySonoffTemporaryModeBoost`
    fn boosted(mut self) -> Self {
        if self.mode == "boost" {
            self.duration = self.duration.min(180.0);
            self.target = 30.0;
        }
        self
    }

    /// `getSonoffTemporaryModeState`: the cached state with defaults.
    fn from_state(mode: Option<&Json>, duration: Option<&Json>, target: Option<&Json>) -> Self {
        let mode = as_mode(mode).unwrap_or("disabled");
        Self {
            mode: mode.into(),
            duration: as_duration(duration).unwrap_or(5.0),
            target: as_target(target).unwrap_or(30.0),
        }
        .boosted()
    }

    /// `getSonoffTemporaryModeResult`
    fn result(&self) -> Payload {
        Payload::from_iter([
            (MODE_KEY.to_string(), json!(self.mode)),
            (
                DURATION_KEY.to_string(),
                crate::devices::number_json(self.duration),
            ),
            (
                TARGET_KEY.to_string(),
                crate::devices::number_json(self.target),
            ),
        ])
    }
}

/// `resolveSonoffTemporaryModeReport`: reported parts over the cached state; the target only
/// counts in timer mode.
fn resolve_report(
    cached: &Payload,
    mode: Option<&str>,
    duration: Option<f64>,
    target: Option<f64>,
) -> Temporary {
    let mode = mode.map(|m| json!(m));
    let duration = duration.map(|d| json!(d));
    let mut t = Temporary::from_state(
        as_mode(mode.as_ref()).map_or(cached.get(MODE_KEY), |_| mode.as_ref()),
        as_duration(duration.as_ref()).map_or(cached.get(DURATION_KEY), |_| duration.as_ref()),
        cached.get(TARGET_KEY),
    );
    if let Some(target) = target.filter(|t| (5.0..=30.0).contains(t))
        && t.mode == "timer"
    {
        t.target = target;
    }
    t.boosted()
}

/// `resolveSonoffTemporaryModeSet`: the message over the cached state, and whether it named a
/// mode.
fn resolve_set(set: &SetMeta, key: &str, value: &Json) -> Result<(Temporary, bool)> {
    let last = Temporary::from_state(
        set.meta.state.get(MODE_KEY),
        set.meta.state.get(DURATION_KEY),
        set.meta.state.get(TARGET_KEY),
    );
    let given = |k: &str| {
        let v = if k == key {
            Some(value)
        } else {
            set.message.get(k)
        };
        v.filter(|v| !v.is_null()).cloned()
    };
    // `message.mode ?? last.mode`, but any value other than undefined counts as given
    let mode_given = key == MODE_KEY || set.message.contains_key(MODE_KEY);
    let mode = given(MODE_KEY).unwrap_or_else(|| json!(last.mode));
    let duration = given(DURATION_KEY).unwrap_or_else(|| {
        let cached = as_duration(set.meta.state.get(DURATION_KEY));
        json!(cached.unwrap_or(if mode == "boost" { 5.0 } else { last.duration }))
    });
    let target = given(TARGET_KEY).unwrap_or_else(|| json!(last.target));
    let Some(mode) = as_mode(Some(&mode)) else {
        bail!(
            "Invalid temporary_mode_mode: expected disabled, timer or boost, got {}",
            js::string(&mode)
        );
    };
    let Some(duration) = as_duration(Some(&duration)) else {
        bail!(
            "Invalid temporary_mode_duration: expected value between 1-1440 (inclusive), got {}",
            js::string(&duration)
        );
    };
    let Some(target) = as_target(Some(&target)) else {
        bail!(
            "Invalid temporary_mode_target_temperature: expected value between 5-30 (inclusive), got {}",
            js::string(&target)
        );
    };
    let t = Temporary {
        mode: mode.into(),
        duration,
        target,
    }
    .boosted();
    Ok((t, mode_given))
}

/// The requests that start (or end) a temporary mode.
fn start(panel: Panel, t: &Temporary, mode_given: bool) -> Vec<Action> {
    let cluster = panel.cluster();
    let seconds = js::to_uint32(js::math_round(t.duration * 60.0));
    #[expect(
        clippy::cast_possible_truncation,
        reason = "5..=30 °C in centi degrees"
    )]
    let target = js::math_round(t.target * 100.0) as i16;
    let disabled = t.mode == "disabled";
    match panel {
        Panel::TrvZbt if disabled => {
            if mode_given {
                vec![write(cluster, "temporaryMode", json!(0xff))]
            } else {
                vec![]
            }
        }
        Panel::TrvZbt => vec![
            write(cluster, "temporaryModeTime", json!(seconds)),
            write(cluster, "temporaryModeTemp", json!(target)),
            write(cluster, "temporaryMode", json!(attribute_code(&t.mode))),
        ],
        Panel::TpWgzba if disabled && !mode_given => vec![],
        Panel::TpWgzba => {
            let mut payload = vec![command_code(&t.mode), 0, 0, 0, 0];
            if !disabled {
                payload[1..5].copy_from_slice(&seconds.to_le_bytes());
                payload.extend(target.to_le_bytes());
            }
            vec![command(cluster, COMMAND, payload)]
        }
    }
}

fn exposes(panel: Panel) -> Vec<Expose> {
    let (mode, duration, target) = match panel {
        Panel::TrvZbt => (
            "Temporary mode: Boost heats at 30°C; Timer uses a custom temperature and duration.",
            "Boost Mode: Sets maximum TRV temperature for up to 180 minutes. Timer Mode: Customizes temperature and duration, up to 24 hours.",
            "Target temperature used in timer mode.",
        ),
        Panel::TpWgzba => (
            "Disabled exits temporary mode. Boost runs the heating at 30°C. Timer runs the heating at a custom temperature and duration.",
            "Boost Mode: Runs for up to 180 minutes. Timer Mode: Runs at a custom temperature for up to 24 hours.",
            "In timer mode, the temperature can be set to 5-30°C.",
        ),
    };
    vec![
        Expose::enumeration(
            MODE_KEY,
            access::ALL,
            MODES.iter().map(|m| json!(m)).collect(),
        )
        .with_description(mode),
        Expose::numeric(DURATION_KEY, access::ALL)
            .with_value_min(json!(1))
            .with_value_max(json!(1440))
            .with_value_step(json!(1))
            .with_unit("minutes")
            .with_description(duration),
        Expose::numeric(TARGET_KEY, access::ALL)
            .with_value_min(json!(5))
            .with_value_max(json!(30))
            .with_value_step(json!(0.5))
            .with_unit("°C")
            .with_description(target),
    ]
}

/// The attributes of the mode (both families report them).
fn fz_attributes(panel: Panel) -> crate::devices::FromZigbee {
    fz(
        panel.cluster(),
        REPORT,
        vec![],
        Arc::new(|msg, meta| {
            let (mode, time, temp) = (
                msg.data.get("temporaryMode"),
                msg.data.get("temporaryModeTime"),
                msg.data.get("temporaryModeTemp"),
            );
            if mode.is_none() && time.is_none() && temp.is_none() {
                return None;
            }
            // utils.assertNumber throws (nothing published) for anything else
            let scaled = |v: Option<&Json>, by: f64| match v {
                None => Some(None),
                Some(v) => v.as_f64().map(|n| Some(n / by)),
            };
            let (duration, target) = (scaled(time, 60.0)?, scaled(temp, 100.0)?);
            Some(
                resolve_report(meta.state, mode.and_then(attribute_mode), duration, target)
                    .result(),
            )
        }),
    )
}

/// TP-WGZBA: the response to `setTemporaryMode`, `[status, mode, ...]`.
fn fz_command_response(panel: Panel) -> crate::devices::FromZigbee {
    fz(
        panel.cluster(),
        [MessageType::Raw],
        vec![],
        Arc::new(|msg, meta| {
            let (COMMAND, payload) = parse_raw_command(msg.frame()?)? else {
                return None;
            };
            if payload.len() < 6 || payload[0] != 0x00 {
                return None;
            }
            Some(resolve_report(meta.state, command_mode(payload[1]), None, None).result())
        }),
    )
}

/// `sonoffExtend.trvzbtTemporaryMode()` / `tpWgzbaTemporaryMode()`
pub fn temporary_mode(panel: Panel) -> Extend {
    let cluster = panel.cluster();
    let set = Arc::new(move |key: &str, value: &Json, set: &SetMeta| {
        let (t, mode_given) = resolve_set(set, key, value)?;
        Ok(SetResult {
            actions: start(panel, &t, mode_given),
            state: t.result(),
        })
    });
    let get: crate::devices::NativeGet = match panel {
        Panel::TrvZbt => super::get_read(
            cluster,
            &["temporaryMode", "temporaryModeTime", "temporaryModeTemp"],
        ),
        Panel::TpWgzba => Arc::new(move |_, _| {
            Ok(vec![command(
                cluster,
                COMMAND,
                vec![0xff, 0, 0, 0, 0, 0, 0],
            )])
        }),
    };
    let mut from_zigbee = vec![fz_attributes(panel)];
    if panel == Panel::TpWgzba {
        from_zigbee.push(fz_command_response(panel));
    }
    Extend {
        exposes: exposes(panel),
        from_zigbee,
        to_zigbee: vec![
            ToZigbee::new([MODE_KEY, DURATION_KEY, TARGET_KEY])
                .with_set(set)
                .with_get(get),
        ],
        ..Default::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reports_resolve_like_herdsman() {
        let cached = Payload::from_iter([(TARGET_KEY.to_string(), json!(22))]);
        let t = resolve_report(&cached, Some("timer"), Some(90.0), Some(21.5));
        assert_eq!(
            (t.mode.as_str(), t.duration, t.target),
            ("timer", 90.0, 21.5)
        );
        let t = resolve_report(&cached, Some("boost"), Some(300.0), Some(21.5));
        assert_eq!(
            (t.mode.as_str(), t.duration, t.target),
            ("boost", 180.0, 30.0)
        );
        let t = resolve_report(&Payload::new(), None, None, None);
        assert_eq!(
            (t.mode.as_str(), t.duration, t.target),
            ("disabled", 5.0, 30.0)
        );
    }
}
