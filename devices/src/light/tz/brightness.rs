//! `light_onoff_brightness` and the brightness move / step converters.

#![expect(
    clippy::cast_possible_truncation,
    reason = "brightness / color / transition math converts floats like JavaScript numbers (saturating)"
)]

use anyhow::{Result, bail};
use serde_json::{Value as Json, json};

use crate::converters::{on_off_set, read};
use crate::exposes::presets;
use crate::light::color::map_number_range;
use crate::light::{
    LightMeta, brightness_transition, level_command, light_command, memory, state_str, transition,
};
use crate::utils;
use crate::{
    Action, DeviceCondition, DeviceField, Fields, Meta, Payload, PayloadExt, ReadThen, SetMeta,
    SetResult, ToZigbee, ZclAction, number_json,
};
use protocol::types::OnOff;
use protocol::zcl::specific::gen_level_ctrl;

/// `tz.light_onoff_brightness.convertSet`
pub(crate) fn onoff_brightness_set(lm: LightMeta, set: &SetMeta) -> Result<SetResult> {
    let message = set.message;
    let (transtime, specified) = brightness_transition(set)?;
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
            state_str(&set.meta).unwrap_or_default().to_lowercase()
        } else if brightness == Some(0.0) {
            "off".into()
        } else {
            "on".into()
        }));
    }
    let state = state.expect("set above");
    let target = match state.as_deref() {
        Some("toggle") => Some(if state_str(&set.meta) == Some("ON") {
            "off"
        } else {
            "on"
        }),
        other => other,
    }
    .map(String::from);
    let request = Request {
        state,
        target,
        transtime,
        state_brightness: set.meta.state.get_f64("brightness"),
    };
    let publish_brightness = brightness.is_some();

    if request.target.as_deref() == Some("off") {
        brightness = if specified || brightness == Some(0.0) {
            Some(0.0)
        } else {
            None
        };
        if brightness.is_some()
            && state_str(&set.meta) == Some("OFF")
            && lm.no_off_transition_when_off.applies(set.meta.device)
        {
            brightness = None;
        }
        if request.state_brightness.is_some() && state_str(&set.meta) == Some("ON") {
            memory(&set.meta, |m| {
                m.brightness = request.state_brightness;
                m.turned_off_with_transition = Some(brightness.is_some());
            });
        }
    } else if request.target.as_deref() == Some("on")
        && brightness.is_none()
        && (specified || memory(&set.meta, |m| m.turned_off_with_transition == Some(true)))
    {
        // the published state might have been clobbered by reporting
        let on_level = configured_on_level(&set.meta);
        if on_level == json!(0) && set.entity_meta("onLevelSupported") != Some(&json!(false)) {
            // herdsman `try { await entity.read("genLevelCtrl", ["onLevel"]) } catch { }`: a
            // failed read (or a group's, which answers nothing) leaves it 0
            let read = ZclAction::read("genLevelCtrl", ["onLevel"]);
            let then = ReadThen::for_set(set, read, move |values, set| {
                let on_level = values.get("onLevel").cloned().unwrap_or(json!(0));
                turn_on_at_level(lm, set, &request, on_level)
            });
            return Ok(Action::from(then.optional()).into());
        }
        return turn_on_at_level(lm, set, &request, on_level);
    }
    finish_brightness(lm, set, &request, brightness, publish_brightness)
}

/// What `light_onoff_brightness` was asked for, as it continues after the `onLevel` read.
#[derive(Clone)]
struct Request {
    /// The requested state, lower case; `None` for `null` (keep the state).
    state: Option<String>,
    /// The state the light goes to (`toggle` resolved).
    target: Option<String>,
    transtime: u16,
    /// `meta.state.brightness` when the `/set` came.
    state_brightness: Option<f64>,
}

/// `level_config.on_level` of the state (herdsman `getObjectProperty(levelConfig, "on_level",
/// 0)`).
fn configured_on_level(meta: &Meta) -> Json {
    let level_config = meta.state.get("level_config");
    let on_level = level_config.and_then(|l| l.get("on_level"));
    on_level.cloned().unwrap_or(json!(0))
}

/// Turning on with a transition, or after a transition to off: at `on_level` (ZCL OnLevel,
/// 255 or `previous` for the remembered brightness). 0 means unsupported: the entity's
/// `onLevelSupported` becomes false and the remembered brightness is used.
fn turn_on_at_level(
    lm: LightMeta,
    set: &SetMeta,
    request: &Request,
    on_level: Json,
) -> Result<SetResult> {
    let mut first = vec![];
    let on_level = if on_level == json!(0) {
        if set.entity_meta("onLevelSupported") != Some(&json!(false)) {
            first.push(Action::set_device_field(
                DeviceField::EntityMeta {
                    endpoint: set.endpoint_id(),
                    key: "onLevelSupported".into(),
                },
                false,
            ));
        }
        json!("previous")
    } else {
        on_level
    };
    let brightness = if on_level == json!(255) || on_level == json!("previous") {
        let current = request.state_brightness.unwrap_or(254.0);
        memory(&set.meta, |m| m.brightness).unwrap_or(current)
    } else {
        on_level.as_f64().unwrap_or(f64::NAN)
    };
    let mut result = finish_brightness(lm, set, request, Some(brightness), true)?;
    first.append(&mut result.actions);
    result.actions = first;
    Ok(result)
}

/// The rest of `light_onoff_brightness` once the brightness is known: On / Off without one,
/// else the level command and the brightness remembered.
fn finish_brightness(
    lm: LightMeta,
    set: &SetMeta,
    request: &Request,
    brightness: Option<f64>,
    publish_brightness: bool,
) -> Result<SetResult> {
    let (state, target) = (request.state.as_deref(), request.target.as_deref());
    let Some(mut b) = brightness else {
        let mut result = on_off_set(state.map(|s| json!(s)).as_ref(), set)?;
        if result.state.get("state") == Some(&json!("ON")) && request.state_brightness == Some(0.0)
        {
            result.state.set("brightness", 1);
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
        memory(&set.meta, |m| {
            m.brightness = Some(b);
            m.turned_off_with_transition = None;
        });
    }
    let actions = level_actions(lm, set, state, target, b, request.transtime)?;
    let mut result = Payload::new();
    if publish_brightness {
        result.set("brightness", number_json(b));
    }
    if state.is_some() && !lm.move_to_level_with_on_off_disable {
        result.set("state", OnOff::from(b != 0.0));
    }
    Ok(SetResult {
        actions,
        state: result,
    })
}

/// The requested brightness: `brightness`, or `brightness_percent` scaled to 0..255; 255 is
/// sent as 254.
pub(super) fn requested_brightness(message: &Payload) -> Result<Option<f64>> {
    let brightness = if let Some(b) = message.defined("brightness") {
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

/// The level commands for brightness `b`: Move to Level (with On/Off), or for lights with
/// `moveToLevelWithOnOffDisable` a plain Move to Level plus On/Off when the state changes.
pub(super) fn level_actions(
    lm: LightMeta,
    set: &SetMeta,
    state: Option<&str>,
    target: Option<&str>,
    b: f64,
    transtime: u16,
) -> Result<Vec<Action>> {
    let mut actions = vec![];
    if lm.move_to_level_with_on_off_disable {
        if state_str(&set.meta).map(str::to_lowercase).as_deref() != target {
            if target == Some("on") {
                actions.push(level_command(set, false, b as u8, transtime));
            }
            actions.extend(on_off_set(state.map(|s| json!(s)).as_ref(), set)?.actions);
        } else {
            actions.push(level_command(set, false, b as u8, transtime));
        }
    } else {
        actions.push(level_command(set, state.is_some(), b as u8, transtime));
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
    ToZigbee::new(
        [
            "state",
            "brightness",
            "brightness_percent",
            "on_time",
            "off_wait_time",
        ]
        .map(String::from)
        .to_vec(),
    )
    .on_set(move |_, _, set| {
        let lm = LightMeta {
            move_to_level_with_on_off_disable: lm.move_to_level_with_on_off_disable
                || move_disable_when
                    .as_ref()
                    .is_some_and(|c| c.matches(set.meta.device)),
            ..lm
        };
        if !transition_fix {
            return onoff_brightness_set(lm, set);
        }
        let (time, _) = brightness_transition(set)?;
        let mut seconds = f64::from(time) / 10.0;
        let mut message = set.message.clone();
        if seconds == 0.0 {
            let wanted = message.get_str("state").map(str::to_lowercase);
            if wanted.as_deref() == Some("off") {
                message = Payload::from_iter([("state".to_string(), json!("OFF"))]);
            } else {
                seconds = 0.1;
                message.set("transition", seconds);
            }
        }
        let patched = set.with_message(&message);
        let mut result = onoff_brightness_set(lm, &patched)?;
        if seconds != 0.0 {
            let ms = (seconds * 1000.0) as u64 + 100;
            result.actions.push(Action::Delayed {
                ms,
                action: Box::new(read("genOnOff", &["onOff"])),
            });
        }
        Ok(result)
    })
    .on_get(|key, _| {
        Ok(match key {
            "brightness" => vec![read("genLevelCtrl", &["currentLevel"])],
            "state" => vec![read("genOnOff", &["onOff"])],
            _ => vec![],
        })
    })
    .with_options(vec![presets::transition()])
}

/// The state after `brightness_move: stop`, read: `onOff`, then `currentLevel`, from the
/// light or a group's first member (herdsman `getEntityOrFirstGroupMember`).
fn stopped_state() -> ReadThen {
    let read_on_off = ZclAction::read("genOnOff", ["onOff"]);
    ReadThen::new(read_on_off, |values, _| {
        let on = values.get("onOff") == Some(&json!(1));
        let read_level = ZclAction::read("genLevelCtrl", ["currentLevel"]);
        let then = ReadThen::new(read_level, move |values, _| {
            let mut state = Payload::new();
            // herdsman publishes `brightness: undefined` as nothing
            if let Some(level) = values.get("currentLevel") {
                state.set("brightness", level.clone());
            }
            state.set("state", OnOff::from(on));
            Ok(SetResult {
                actions: vec![],
                state,
            })
        });
        Ok(Action::from(then.from_member()).into())
    })
    .from_member()
}

/// `tz.light_brightness_move`
pub fn tz_brightness_move() -> ToZigbee {
    ToZigbee::new(["brightness_move", "brightness_move_onoff"]).on_set(|key, value, set| {
        if value == &json!("stop") || value.as_f64() == Some(0.0) {
            return Ok(SetResult {
                actions: vec![
                    light_command(set, gen_level_ctrl::Stop::default()),
                    // the new brightness can't be known: read from the light (a group's first
                    // member)
                    Action::Wait { ms: 500 },
                    stopped_state().into(),
                ],
                state: Payload::new(),
            });
        }
        let v = utils::number(value, Some(key))?;
        let (movemode, rate) = (u8::from(v <= 0.0), v.abs().min(255.0) as u8);
        let action = if key.ends_with("onoff") {
            light_command(
                set,
                gen_level_ctrl::MoveWithOnOff {
                    movemode,
                    rate,
                    ..Default::default()
                },
            )
        } else {
            light_command(
                set,
                gen_level_ctrl::Move {
                    movemode,
                    rate,
                    ..Default::default()
                },
            )
        };
        Ok(SetResult {
            actions: vec![action],
            state: Payload::new(),
        })
    })
}

/// `tz.light_brightness_step`
pub(crate) fn tz_brightness_step(lm: LightMeta) -> ToZigbee {
    ToZigbee::new(["brightness_step", "brightness_step_onoff"])
        .with_options(vec![presets::transition()])
        .on_set(move |key, value, set| {
            let on_off = key.ends_with("_onoff");
            let v = utils::number(value, Some(key))?;
            let (transtime, _) = transition(set)?;
            let (stepmode, stepsize) = (u8::from(v <= 0.0), v.abs().min(255.0) as u8);
            let mut actions = vec![if on_off {
                light_command(
                    set,
                    gen_level_ctrl::StepWithOnOff {
                        stepmode,
                        stepsize,
                        transtime,
                        ..Default::default()
                    },
                )
            } else {
                light_command(
                    set,
                    gen_level_ctrl::Step {
                        stepmode,
                        stepsize,
                        transtime,
                        ..Default::default()
                    },
                )
            }];
            let mut state = Payload::new();
            if let Some(current) = set.meta.state.get_f64("brightness") {
                let is_on = state_str(&set.meta) == Some("ON");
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
                    .max(if on_off || state_str(&set.meta) == Some("OFF") {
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
                state.set("brightness", number_json(b));
                state.set("state", OnOff::from(b != 0.0));
            }
            Ok(SetResult { actions, state })
        })
}
