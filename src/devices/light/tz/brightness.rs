//! `light_onoff_brightness` and the brightness move / step converters.

#![expect(
    clippy::cast_possible_truncation,
    reason = "brightness / color / transition math converts floats like JavaScript numbers (saturating)"
)]

use std::sync::Arc;

use anyhow::{Result, bail};
use serde_json::{Value as Json, json};

use super::set_only;
use crate::devices::converters::{cluster_command, on_off_set, read};
use crate::devices::exposes::presets;
use crate::devices::light::color::map_number_range;
use crate::devices::light::{
    LightMeta, OPTIONS, brightness_transition, level_command, memory, state_str, transition,
};
use crate::devices::utils;
use crate::devices::{
    Action, DeviceCondition, GetImpl, Meta, Payload, SetImpl, SetResult, ToZigbee, number_json,
};
use crate::protocol::zcl::specific::gen_level_ctrl;

/// `tz.light_onoff_brightness.convertSet`
pub(super) fn onoff_brightness_set(lm: LightMeta, meta: &Meta) -> Result<SetResult> {
    let message = meta.message;
    let (transtime, specified) = brightness_transition(meta)?;
    let mut brightness = requested_brightness(message)?;
    let mut state = requested_state(message)?;
    if !matches!(state, Some(Some(_))) && brightness.is_none() {
        bail!(
            "At least one of \"brightness\" or \"state\" must have a value: '{}'",
            Json::Object(message.clone())
        );
    }
    if state.is_none() {
        state = Some(Some(if lm.move_to_level_with_on_off_disable {
            state_str(meta).unwrap_or_default().to_lowercase()
        } else if brightness == Some(0.0) {
            "off".into()
        } else {
            "on".into()
        }));
    }
    let state = state.expect("set above");
    let mut publish_brightness = brightness.is_some();
    let target = match state.as_deref() {
        Some("toggle") => Some(if state_str(meta) == Some("ON") {
            "off"
        } else {
            "on"
        }),
        Some(s) => Some(if s == "off" {
            "off"
        } else if s == "on" {
            "on"
        } else {
            s
        }),
        None => None,
    };
    let state_brightness = meta.state.get("brightness").and_then(Json::as_f64);

    if target == Some("off") {
        brightness = if specified || brightness == Some(0.0) {
            Some(0.0)
        } else {
            None
        };
        if brightness.is_some()
            && state_str(meta) == Some("OFF")
            && lm.no_off_transition_when_off.applies(meta.device)
        {
            brightness = None;
        }
        if state_brightness.is_some() && state_str(meta) == Some("ON") {
            memory(meta, |m| {
                m.brightness = state_brightness;
                m.turned_off_with_transition = Some(brightness.is_some());
            });
        }
    } else if target == Some("on")
        && brightness.is_none()
        && (specified || memory(meta, |m| m.turned_off_with_transition == Some(true)))
    {
        brightness = Some(on_level_brightness(meta, state_brightness));
        publish_brightness = true;
    }

    let Some(mut b) = brightness else {
        let mut result = on_off_set(state.as_ref().map(|s| json!(s)).as_ref(), meta)?;
        if result.state.get("state") == Some(&json!("ON")) && state_brightness == Some(0.0) {
            result.state.insert("brightness".into(), json!(1));
        }
        return Ok(result);
    };
    if b == 0.0 && (target == Some("on") || state.is_none()) {
        b = 1.0;
    }
    if b == 1.0 && lm.turns_off_at_brightness1 {
        b = 2.0;
    }
    if target != Some("off") {
        memory(meta, |m| {
            m.brightness = Some(b);
            m.turned_off_with_transition = None;
        });
    }
    let actions = level_actions(lm, meta, state.as_deref(), target, b, transtime)?;
    let mut result = Payload::new();
    if publish_brightness {
        result.insert("brightness".into(), number_json(b));
    }
    if state.is_some() && !lm.move_to_level_with_on_off_disable {
        result.insert("state".into(), json!(if b == 0.0 { "OFF" } else { "ON" }));
    }
    Ok(SetResult {
        actions,
        state: result,
    })
}

/// The requested brightness: `brightness`, or `brightness_percent` scaled to 0..255; 255 is
/// sent as 254.
pub(super) fn requested_brightness(message: &Payload) -> Result<Option<f64>> {
    let brightness = if let Some(b) = message.get("brightness").filter(|v| !v.is_null()) {
        Some(
            b.as_f64()
                .or_else(|| b.as_str().and_then(|s| s.parse().ok()))
                .unwrap_or(f64::NAN),
        )
    } else {
        message
            .get("brightness_percent")
            .filter(|v| !v.is_null())
            .map(|b| map_number_range(b.as_f64().unwrap_or(f64::NAN), 0.0, 100.0, 0.0, 255.0, 0))
    };
    let brightness = if brightness == Some(255.0) {
        Some(254.0)
    } else {
        brightness
    };
    if let Some(b) = brightness
        && (b.is_nan() || !(0.0..=254.0).contains(&b))
    {
        bail!(
            "Brightness value of message: '{}' invalid, must be a number >= 0 and =< 254",
            Json::Object(message.clone())
        );
    }
    Ok(brightness)
}

/// The requested state, lower case: undefined is `None`, `null` / non-string `Some(None)`.
pub(super) fn requested_state(message: &Payload) -> Result<Option<Option<String>>> {
    let state = message
        .get("state")
        .map(|s| s.as_str().map(str::to_lowercase));
    if let Some(Some(s)) = &state
        && !["on", "off", "toggle"].contains(&s.as_str())
    {
        bail!(
            "State value of message: '{}' invalid, must be 'ON', 'OFF' or 'TOGGLE'",
            Json::Object(message.clone())
        );
    }
    Ok(state)
}

/// The brightness a light turns on with (ZCL OnLevel): `level_config.on_level` from the state,
/// else the cached attribute; `previous` (or 0 / 255) restores the remembered brightness.
pub(super) fn on_level_brightness(meta: &Meta, state_brightness: Option<f64>) -> f64 {
    let on_level = meta
        .state
        .get("level_config")
        .and_then(|l| l.get("on_level"))
        .cloned()
        .or_else(|| meta.cached("genLevelCtrl", "onLevel").cloned())
        .unwrap_or(json!(0));
    let on_level = if on_level == json!(0) {
        json!("previous")
    } else {
        on_level
    };
    if on_level == json!(255) || on_level == json!("previous") {
        memory(meta, |m| m.brightness)
            .or(state_brightness)
            .unwrap_or(254.0)
    } else {
        on_level.as_f64().unwrap_or(254.0)
    }
}

/// The level commands for brightness `b`: Move to Level (with On/Off), or for lights with
/// `moveToLevelWithOnOffDisable` a plain Move to Level plus On/Off when the state changes.
pub(super) fn level_actions(
    lm: LightMeta,
    meta: &Meta,
    state: Option<&str>,
    target: Option<&str>,
    b: f64,
    transtime: u16,
) -> Result<Vec<Action>> {
    let mut actions = vec![];
    if lm.move_to_level_with_on_off_disable {
        if state_str(meta).map(str::to_lowercase).as_deref() != target {
            if target == Some("on") {
                actions.push(level_command(false, b as u8, transtime));
            }
            actions.extend(on_off_set(state.map(|s| json!(s)).as_ref(), meta)?.actions);
        } else {
            actions.push(level_command(false, b as u8, transtime));
        }
    } else {
        actions.push(level_command(state.is_some(), b as u8, transtime));
    }
    Ok(actions)
}

/// `tz.light_onoff_brightness`; with `transition_fix` herdsman's `TS0505B_1_transitionFixesOnOffBrightness`
/// (Tuya TS0505B: transition 0 behaves like 1 s, a transition to off overrides a later on).
pub fn tz_light_onoff_brightness(lm: LightMeta, transition_fix: bool) -> ToZigbee {
    tz_light_onoff_brightness_when(lm, None, transition_fix)
}

/// `tz.light_onoff_brightness` for a definition whose `moveToLevelWithOnOffDisable` is a function
/// of the device: `move_disable_when` decides it per device.
pub fn tz_light_onoff_brightness_when(
    lm: LightMeta,
    move_disable_when: Option<DeviceCondition>,
    transition_fix: bool,
) -> ToZigbee {
    ToZigbee {
        endpoints: None,
        keys: [
            "state",
            "brightness",
            "brightness_percent",
            "on_time",
            "off_wait_time",
        ]
        .map(String::from)
        .to_vec(),
        options: vec![presets::transition()],
        set: Some(SetImpl::Native(Arc::new(move |_, _, meta| {
            let lm = LightMeta {
                move_to_level_with_on_off_disable: lm.move_to_level_with_on_off_disable
                    || move_disable_when
                        .as_ref()
                        .is_some_and(|c| c.matches(meta.device)),
                ..lm
            };
            if !transition_fix {
                return onoff_brightness_set(lm, meta);
            }
            let (time, _) = brightness_transition(meta)?;
            let mut seconds = f64::from(time) / 10.0;
            let mut message = meta.message.clone();
            if seconds == 0.0 {
                let wanted = message
                    .get("state")
                    .and_then(Json::as_str)
                    .map(str::to_lowercase);
                if wanted.as_deref() == Some("off") {
                    message = Payload::from_iter([("state".to_string(), json!("OFF"))]);
                } else {
                    seconds = 0.1;
                    message.insert("transition".into(), json!(seconds));
                }
            }
            let patched = Meta {
                message: &message,
                ..*meta
            };
            let mut result = onoff_brightness_set(lm, &patched)?;
            if seconds != 0.0 {
                let ms = (seconds * 1000.0) as u64 + 100;
                result.actions.push(Action::Delayed {
                    ms,
                    action: Box::new(read("genOnOff", &["onOff"])),
                });
            }
            Ok(result)
        }))),
        get: Some(GetImpl::Native(Arc::new(|key, _| {
            Ok(match key {
                "brightness" => vec![read("genLevelCtrl", &["currentLevel"])],
                "state" => vec![read("genOnOff", &["onOff"])],
                _ => vec![],
            })
        }))),
    }
}

/// `tz.light_brightness_move`
pub fn tz_brightness_move() -> ToZigbee {
    set_only(
        &["brightness_move", "brightness_move_onoff"],
        vec![],
        |key, value, _| {
            if value == &json!("stop") || value.as_f64() == Some(0.0) {
                return Ok(SetResult {
                    actions: vec![
                        cluster_command(gen_level_ctrl::Stop {
                            options_mask: OPTIONS,
                            options_override: OPTIONS,
                        }),
                        Action::Delayed {
                            ms: 500,
                            action: Box::new(read("genOnOff", &["onOff"])),
                        },
                        Action::Delayed {
                            ms: 500,
                            action: Box::new(read("genLevelCtrl", &["currentLevel"])),
                        },
                    ],
                    state: Payload::new(),
                });
            }
            let v = utils::number(value, Some(key))?;
            let (movemode, rate) = (u8::from(v <= 0.0), v.abs().min(255.0) as u8);
            let action = if key.ends_with("onoff") {
                cluster_command(gen_level_ctrl::MoveWithOnOff {
                    movemode,
                    rate,
                    options_mask: OPTIONS,
                    options_override: OPTIONS,
                })
            } else {
                cluster_command(gen_level_ctrl::Move {
                    movemode,
                    rate,
                    options_mask: OPTIONS,
                    options_override: OPTIONS,
                })
            };
            Ok(SetResult {
                actions: vec![action],
                state: Payload::new(),
            })
        },
    )
}

/// `tz.light_brightness_step`
pub(crate) fn tz_brightness_step(lm: LightMeta) -> ToZigbee {
    set_only(
        &["brightness_step", "brightness_step_onoff"],
        vec![presets::transition()],
        move |key, value, meta| {
            let on_off = key.ends_with("_onoff");
            let v = utils::number(value, Some(key))?;
            let (transtime, _) = transition(meta)?;
            let (stepmode, stepsize) = (u8::from(v <= 0.0), v.abs().min(255.0) as u8);
            let mut actions = vec![if on_off {
                cluster_command(gen_level_ctrl::StepWithOnOff {
                    stepmode,
                    stepsize,
                    transtime,
                    options_mask: OPTIONS,
                    options_override: OPTIONS,
                })
            } else {
                cluster_command(gen_level_ctrl::Step {
                    stepmode,
                    stepsize,
                    transtime,
                    options_mask: OPTIONS,
                    options_override: OPTIONS,
                })
            }];
            let mut state = Payload::new();
            if let Some(current) = meta.state.get("brightness").and_then(Json::as_f64) {
                let is_on = state_str(meta) == Some("ON");
                let mut b = if on_off || is_on {
                    current + v
                } else {
                    current
                };
                if v == 0.0 {
                    actions.push(read("genLevelCtrl", &["currentLevel"]));
                }
                b = b
                    .min(254.0)
                    .max(if on_off || state_str(meta) == Some("OFF") {
                        0.0
                    } else {
                        1.0
                    });
                if lm.turns_off_at_brightness1 {
                    if on_off && v < 0.0 && b == 1.0 {
                        b = 0.0;
                    } else if on_off && v > 0.0 && current == 0.0 {
                        b += 1.0;
                    }
                }
                state.insert("brightness".into(), number_json(b));
                state.insert("state".into(), json!(if b == 0.0 { "OFF" } else { "ON" }));
            }
            Ok(SetResult { actions, state })
        },
    )
}
