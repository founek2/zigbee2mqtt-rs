//! Light `toZigbee` converters (`light_onoff_brightness`, `light_color`, `light_colortemp`, moves, steps, ...).

#![expect(
    clippy::cast_possible_truncation,
    reason = "brightness / color / transition math converts floats like JavaScript numbers (saturating)"
)]

use std::sync::Arc;

use anyhow::{Result, anyhow, bail};
use serde_json::{Map, Value as Json, json};

use super::color::{
    Color, Xy, clamp_color_temp, color_temp_range, map_number_range, sync_color_state,
};
use super::{
    LightMeta, MOVE_TO_LEVEL, MOVE_TO_LEVEL_WITH_ON_OFF, level_command, memory, state_str,
    transition, with_options,
};
use crate::devices::converters::{command, lookup, on_off_set, read};
use crate::devices::exposes::{Expose, presets};
use crate::devices::{
    Action, DeviceCondition, GetImpl, Meta, Payload, SetImpl, SetResult, ToZigbee, ZclAction,
    number_json,
};

/// `tz.light_onoff_brightness.convertSet`
fn onoff_brightness_set(lm: LightMeta, meta: &Meta) -> Result<SetResult> {
    let message = meta.message;
    let (transtime, specified) = transition(meta)?;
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
        if brightness.is_some() && state_str(meta) == Some("OFF") && lm.no_off_transition_when_off {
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
fn requested_brightness(message: &Payload) -> Result<Option<f64>> {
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
fn requested_state(message: &Payload) -> Result<Option<Option<String>>> {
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
fn on_level_brightness(meta: &Meta, state_brightness: Option<f64>) -> f64 {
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
fn level_actions(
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
                actions.push(level_command(MOVE_TO_LEVEL, b as u8, transtime));
            }
            actions.extend(on_off_set(state.map(|s| json!(s)).as_ref(), meta)?.actions);
        } else {
            actions.push(level_command(MOVE_TO_LEVEL, b as u8, transtime));
        }
    } else {
        let id = if state.is_none() {
            MOVE_TO_LEVEL
        } else {
            MOVE_TO_LEVEL_WITH_ON_OFF
        };
        actions.push(level_command(id, b as u8, transtime));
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
            let (time, _) = transition(meta)?;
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

pub(crate) fn ignore(key: &str) -> ToZigbee {
    ToZigbee {
        endpoints: None,
        keys: vec![key.into()],
        options: vec![],
        set: Some(SetImpl::Native(Arc::new(
            |_, _, _| Ok(SetResult::default()),
        ))),
        get: None,
    }
}

pub(crate) fn set_only(
    keys: &[&str],
    options: Vec<Expose>,
    f: impl Fn(&str, &Json, &Meta) -> Result<SetResult> + Send + Sync + 'static,
) -> ToZigbee {
    ToZigbee {
        endpoints: None,
        keys: keys.iter().map(|k| (*k).to_string()).collect(),
        options,
        set: Some(SetImpl::Native(Arc::new(f))),
        get: None,
    }
}

fn number(value: &Json, key: &str) -> Result<f64> {
    value
        .as_f64()
        .or_else(|| value.as_str().and_then(|s| s.parse().ok()))
        .ok_or_else(|| anyhow!("{key} must be a number, got {value}"))
}

/// `tz.light_brightness_move`
pub(crate) fn tz_brightness_move() -> ToZigbee {
    set_only(
        &["brightness_move", "brightness_move_onoff"],
        vec![],
        |key, value, _| {
            if value == &json!("stop") || value.as_f64() == Some(0.0) {
                return Ok(SetResult {
                    actions: vec![
                        command("genLevelCtrl", 0x03, vec![0, 0]),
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
            let v = number(value, key)?;
            let id = if key.ends_with("onoff") { 0x05 } else { 0x01 };
            let payload = with_options(vec![if v > 0.0 { 0 } else { 1 }, v.abs().min(255.0) as u8]);
            Ok(SetResult {
                actions: vec![command("genLevelCtrl", id, payload)],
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
            let v = number(value, key)?;
            let (transtime, _) = transition(meta)?;
            let mut p = vec![if v > 0.0 { 0 } else { 1 }, v.abs().min(255.0) as u8];
            p.extend_from_slice(&transtime.to_le_bytes());
            let mut actions = vec![command(
                "genLevelCtrl",
                if on_off { 0x06 } else { 0x02 },
                with_options(p),
            )];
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

/// `tz.light_colortemp.convertSet`
fn colortemp_set(key: &str, value: &Json, meta: &Meta) -> Result<SetResult> {
    let range = color_temp_range(meta);
    let mut value = value.clone();
    if key == "color_temp_percent" {
        let v = number(&value, key)?;
        value = json!(
            map_number_range(
                v,
                0.0,
                100.0,
                range.0.unwrap_or(154.0),
                range.1.unwrap_or(500.0),
                0
            )
            .to_string()
        );
    }
    if let Some(s) = value.as_str() {
        let preset = match s {
            "warmest" => range.1.map(Json::from),
            "warm" => Some(json!(454)),
            "neutral" => Some(json!(370)),
            "cool" => Some(json!(250)),
            "coolest" => range.0.map(Json::from),
            _ => None,
        };
        if let Some(p) = preset {
            value = p;
        } else if matches!(s, "warmest" | "coolest") {
            bail!(
                "color_temp must be a number, got '{s}' (color temperature range of the device unknown)"
            );
        }
    }
    let v = clamp_color_temp(number(&value, key)?, range);
    let (transtime, _) = transition(meta)?;
    let mut p = (v as u16).to_le_bytes().to_vec();
    p.extend_from_slice(&transtime.to_le_bytes());
    let new = Payload::from_iter([
        ("color_mode".to_string(), json!("color_temp")),
        ("color_temp".to_string(), number_json(v)),
    ]);
    Ok(SetResult {
        actions: vec![command("lightingColorCtrl", 0x0a, with_options(p))],
        state: sync_color_state(&new, meta.state, range, meta.options),
    })
}

/// `tz.light_color.convertSet`
fn color_set(lm: LightMeta, value: &Json, meta: &Meta) -> Result<SetResult> {
    let color = Color::from_converter_arg(value)?;
    let (transtime, _) = transition(meta)?;
    let mut new = Payload::new();
    let mut actions = vec![];
    let tt = transtime.to_le_bytes();
    match color {
        Color::Hsv(hsv) if lm.supports_hue_and_saturation => {
            new.insert("color_mode".into(), json!("hs"));
            let mut c = Map::new();
            if let Some(h) = hsv.hue {
                c.insert("hue".into(), number_json(h));
            }
            if let Some(s) = hsv.saturation {
                c.insert("saturation".into(), number_json(s));
            }
            new.insert("color".into(), Json::Object(c));
            if let Some(v) = hsv.value
                && value.is_object()
            {
                actions.push(level_command(
                    MOVE_TO_LEVEL_WITH_ON_OFF,
                    map_number_range(v, 0.0, 100.0, 0.0, 254.0, 0) as u8,
                    transtime,
                ));
            }
            match (hsv.hue, hsv.saturation) {
                (Some(h), Some(s)) => {
                    let sat = map_number_range(s, 0.0, 100.0, 0.0, 254.0, 0) as u8;
                    if lm.supports_enhanced_hue {
                        let mut p = (map_number_range(h, 0.0, 360.0, 0.0, 65535.0, 0) as u16)
                            .to_le_bytes()
                            .to_vec();
                        p.push(sat);
                        p.extend_from_slice(&tt);
                        actions.push(command("lightingColorCtrl", 0x43, with_options(p)));
                    } else {
                        let mut p = vec![map_number_range(h, 0.0, 360.0, 0.0, 254.0, 0) as u8, sat];
                        p.extend_from_slice(&tt);
                        actions.push(command("lightingColorCtrl", 0x06, with_options(p)));
                    }
                }
                (Some(h), None) => {
                    let direction = value
                        .get("direction")
                        .and_then(Json::as_u64)
                        .and_then(|d| u8::try_from(d).ok())
                        .unwrap_or(0);
                    if lm.supports_enhanced_hue {
                        let mut p = (map_number_range(h, 0.0, 360.0, 0.0, 65535.0, 0) as u16)
                            .to_le_bytes()
                            .to_vec();
                        p.push(direction);
                        p.extend_from_slice(&tt);
                        actions.push(command("lightingColorCtrl", 0x40, with_options(p)));
                    } else {
                        let mut p = vec![
                            map_number_range(h, 0.0, 360.0, 0.0, 254.0, 0) as u8,
                            direction,
                        ];
                        p.extend_from_slice(&tt);
                        actions.push(command("lightingColorCtrl", 0x00, with_options(p)));
                    }
                }
                (None, Some(s)) => {
                    let mut p = vec![map_number_range(s, 0.0, 100.0, 0.0, 254.0, 0) as u8];
                    p.extend_from_slice(&tt);
                    actions.push(command("lightingColorCtrl", 0x03, with_options(p)));
                }
                (None, None) => {}
            }
        }
        _ => {
            let mut xy = match color {
                Color::Rgb(rgb) => rgb.gamma_corrected().to_xy().rounded(4),
                Color::Hsv(hsv) => hsv.to_xy().rounded(4),
                Color::Xy(xy) => xy,
            };
            if lm.apply_red_fix && xy.0 == 0.701 && xy.1 == 0.299 {
                xy = Xy(0.7006, 0.2993);
            }
            new.insert("color_mode".into(), json!("xy"));
            new.insert(
                "color".into(),
                json!({"x": number_json(xy.0), "y": number_json(xy.1)}),
            );
            let mut p = (map_number_range(xy.0, 0.0, 1.0, 0.0, 65535.0, 0) as u16)
                .to_le_bytes()
                .to_vec();
            p.extend_from_slice(
                &(map_number_range(xy.1, 0.0, 1.0, 0.0, 65535.0, 0) as u16).to_le_bytes(),
            );
            p.extend_from_slice(&tt);
            actions.push(command("lightingColorCtrl", 0x07, with_options(p)));
        }
    }
    Ok(SetResult {
        actions,
        state: sync_color_state(&new, meta.state, color_temp_range(meta), meta.options),
    })
}

/// `light.readColorAttributes`
fn color_attributes(lm: LightMeta, meta: &Meta, extra: &[&str]) -> Vec<String> {
    let mut attrs = vec!["colorMode".to_string()];
    let color = meta.message.get("color").filter(|c| !c.is_null());
    let wants =
        |k: &str| color.is_none() || color.is_some_and(|c| c.get(k).is_some_and(|v| !v.is_null()));
    if wants("x") {
        attrs.push("currentX".into());
    }
    if wants("y") {
        attrs.push("currentY".into());
    }
    if lm.supports_hue_and_saturation {
        if wants("hue") {
            attrs.push(
                if lm.supports_enhanced_hue {
                    "enhancedCurrentHue"
                } else {
                    "currentHue"
                }
                .into(),
            );
        }
        if wants("saturation") {
            attrs.push("currentSaturation".into());
        }
    }
    attrs.extend(extra.iter().map(|a| (*a).to_string()));
    attrs
}

fn read_owned(cluster: &str, attributes: Vec<String>) -> Action {
    Action::Zcl(ZclAction::Read {
        endpoint: None,
        cluster: cluster.into(),
        attributes,
        manufacturer_code: None,
    })
}

/// `tz.light_color_colortemp` / `tz.light_colortemp` / `tz.light_color`
pub(crate) fn tz_color(lm: LightMeta, color: bool, color_temp: bool) -> ToZigbee {
    let mut keys = vec![];
    if color {
        keys.push("color".to_string());
    }
    if color_temp {
        keys.extend(["color_temp".to_string(), "color_temp_percent".to_string()]);
    }
    ToZigbee {
        endpoints: None,
        keys,
        options: vec![presets::color_sync(), presets::transition()],
        set: Some(SetImpl::Native(Arc::new(
            move |key, value, meta| match key {
                "color" => color_set(lm, value, meta),
                _ => colortemp_set(key, value, meta),
            },
        ))),
        get: Some(GetImpl::Native(Arc::new(move |_, meta| {
            Ok(vec![match (color, color_temp) {
                (true, true) => read_owned(
                    "lightingColorCtrl",
                    color_attributes(lm, meta, &["colorTemperature"]),
                ),
                (true, false) => read_owned("lightingColorCtrl", color_attributes(lm, meta, &[])),
                _ => read("lightingColorCtrl", &["colorMode", "colorTemperature"]),
            }])
        }))),
    }
}

pub(crate) fn tz_color_mode() -> ToZigbee {
    ToZigbee {
        endpoints: None,
        keys: vec!["color_mode".into()],
        options: vec![],
        set: None,
        get: Some(GetImpl::Native(Arc::new(|_, _| {
            Ok(vec![read("lightingColorCtrl", &["colorMode"])])
        }))),
    }
}

pub(crate) fn tz_color_options() -> ToZigbee {
    ToZigbee {
        endpoints: None,
        keys: vec!["color_options".into()],
        options: vec![],
        set: Some(SetImpl::Native(Arc::new(|key, value, _| {
            if !value.is_object() {
                bail!("'{key}' must be an object");
            }
            let options = i64::from(
                value
                    .get("execute_if_off")
                    .and_then(Json::as_bool)
                    .unwrap_or(false),
            );
            Ok(SetResult {
                actions: vec![crate::devices::converters::write(
                    "lightingColorCtrl",
                    "options",
                    json!(options),
                )],
                state: Payload::from_iter([(key.to_string(), value.clone())]),
            })
        }))),
        get: Some(GetImpl::Native(Arc::new(|_, _| {
            Ok(vec![read("lightingColorCtrl", &["options"])])
        }))),
    }
}

/// `tz.light_colortemp_move`
pub(crate) fn tz_colortemp_move() -> ToZigbee {
    set_only(
        &["colortemp_move", "color_temp_move"],
        vec![],
        |key, value, meta| {
            let (mut minimum, mut maximum) = (0.0, 600.0);
            let (rate, movemode) = if let Some(s) = value.as_str() {
                minimum = 153.0;
                maximum = 370.0;
                let rate = meta
                    .message
                    .get("rate")
                    .filter(|v| !v.is_null())
                    .map_or(Ok(55.0), |r| number(r, "rate"))?;
                match s.to_lowercase().as_str() {
                    "stop" | "release" | "0" => (1.0, 0),
                    "up" | "1" => (rate, 1),
                    "down" => (rate, 3),
                    _ => bail!(
                        "{key}: invalid string value \"{s}\". Expected \"stop\", \"release\", \"0\", \"up\", \"1\", or \"down\""
                    ),
                }
            } else if let Some(n) = value.as_f64() {
                if n == 0.0 {
                    (1.0, 0)
                } else {
                    (n.abs(), if n > 0.0 { 1 } else { 3 })
                }
            } else if value.is_object() {
                let r = value
                    .get("rate")
                    .filter(|v| !v.is_null())
                    .ok_or_else(|| anyhow!("{key}: object must contain 'rate' property"))?;
                let r = number(r, &format!("{key}.rate"))?;
                if let Some(m) = value.get("minimum").filter(|v| !v.is_null()) {
                    minimum = number(m, &format!("{key}.minimum"))?;
                }
                if let Some(m) = value.get("maximum").filter(|v| !v.is_null()) {
                    maximum = number(m, &format!("{key}.maximum"))?;
                }
                if minimum >= maximum {
                    bail!("{key}: minimum ({minimum}) must be less than maximum ({maximum})");
                }
                if r == 0.0 {
                    (1.0, 0)
                } else {
                    (r.abs(), if r > 0.0 { 1 } else { 3 })
                }
            } else {
                bail!(
                    "{key}: invalid value type. Expected number, string, or object with rate property"
                );
            };
            let mut p = vec![movemode];
            p.extend_from_slice(&(rate as u16).to_le_bytes());
            p.extend_from_slice(&(minimum as u16).to_le_bytes());
            p.extend_from_slice(&(maximum as u16).to_le_bytes());
            let mut actions = vec![command("lightingColorCtrl", 0x4b, with_options(p))];
            if movemode == 0 {
                actions.push(Action::Delayed {
                    ms: 100,
                    action: Box::new(read(
                        "lightingColorCtrl",
                        &["colorTemperature", "colorMode"],
                    )),
                });
            }
            Ok(SetResult {
                actions,
                state: Payload::new(),
            })
        },
    )
}

/// `tz.light_colortemp_step`
pub(crate) fn tz_colortemp_step() -> ToZigbee {
    set_only(
        &["color_temp_step"],
        vec![presets::transition()],
        |key, value, meta| {
            let v = number(value, key)?;
            let (transtime, _) = transition(meta)?;
            let mut p = vec![if v > 0.0 { 1 } else { 3 }];
            p.extend_from_slice(&(v.abs() as u16).to_le_bytes());
            p.extend_from_slice(&transtime.to_le_bytes());
            p.extend_from_slice(&0u16.to_le_bytes());
            p.extend_from_slice(&600u16.to_le_bytes());
            let ms = 100 + u64::from(transtime) * 100;
            Ok(SetResult {
                actions: vec![
                    command("lightingColorCtrl", 0x4c, with_options(p)),
                    Action::Delayed {
                        ms,
                        action: Box::new(read("lightingColorCtrl", &["colorTemperature"])),
                    },
                ],
                state: Payload::new(),
            })
        },
    )
}

/// `tz.light_colortemp_startup`
pub(crate) fn tz_colortemp_startup() -> ToZigbee {
    ToZigbee {
        endpoints: None,
        keys: vec!["color_temp_startup".into()],
        options: vec![],
        set: Some(SetImpl::Native(Arc::new(|key, value, meta| {
            let range = color_temp_range(meta);
            let preset = |s: &str| match s {
                "warmest" => range.1,
                "warm" => Some(454.0),
                "neutral" => Some(370.0),
                "cool" => Some(250.0),
                "coolest" => range.0,
                "previous" => Some(65535.0),
                _ => None,
            };
            let mut v = match value.as_str().and_then(preset) {
                Some(p) => p,
                None => number(value, key)?,
            };
            if v != 65535.0 {
                v = clamp_color_temp(v, range);
            }
            Ok(SetResult {
                actions: vec![crate::devices::converters::write(
                    "lightingColorCtrl",
                    "startUpColorTemperature",
                    number_json(v),
                )],
                state: Payload::from_iter([(key.to_string(), number_json(v))]),
            })
        }))),
        get: Some(GetImpl::Native(Arc::new(|_, _| {
            Ok(vec![read(
                "lightingColorCtrl",
                &["startUpColorTemperature"],
            )])
        }))),
    }
}

/// `tz.light_hue_saturation_move.convertSet` for `hue_move` / `saturation_move`.
fn hue_saturation_move(key: &str, value: &Json) -> Result<Vec<Action>> {
    let hue = key == "hue_move";
    let stop = value == &json!("stop") || value.as_f64() == Some(0.0);
    let (rate, movemode) = if stop {
        (1.0, 0)
    } else {
        let v = number(value, key)?;
        (v.abs(), if v > 0.0 { 1 } else { 3 })
    };
    let mut actions = vec![command(
        "lightingColorCtrl",
        if hue { 0x01 } else { 0x04 },
        with_options(vec![movemode, rate.min(255.0) as u8]),
    )];
    if stop {
        let attr = if hue {
            "currentHue"
        } else {
            "currentSaturation"
        };
        actions.push(Action::Delayed {
            ms: 100,
            action: Box::new(read("lightingColorCtrl", &[attr, "colorMode"])),
        });
    }
    Ok(actions)
}

pub(crate) fn tz_hue_saturation_move() -> ToZigbee {
    set_only(&["hue_move", "saturation_move"], vec![], |key, value, _| {
        Ok(SetResult {
            actions: hue_saturation_move(key, value)?,
            state: Payload::new(),
        })
    })
}

/// `tz.light_hue_saturation_step`
pub(crate) fn tz_hue_saturation_step() -> ToZigbee {
    set_only(
        &["hue_step", "saturation_step"],
        vec![presets::transition()],
        |key, value, meta| {
            let v = number(value, key)?;
            let hue = key == "hue_step";
            let (transtime, _) = transition(meta)?;
            let p = vec![
                if v > 0.0 { 1 } else { 3 },
                v.abs().min(255.0) as u8,
                transtime.min(255) as u8,
            ];
            let attr = if hue {
                "currentHue"
            } else {
                "currentSaturation"
            };
            Ok(SetResult {
                actions: vec![
                    command(
                        "lightingColorCtrl",
                        if hue { 0x02 } else { 0x05 },
                        with_options(p),
                    ),
                    Action::Delayed {
                        ms: 100 + u64::from(transtime) * 100,
                        action: Box::new(read("lightingColorCtrl", &[attr, "colorMode"])),
                    },
                ],
                state: Payload::new(),
            })
        },
    )
}

/// `tz.effect`
pub(crate) fn tz_effect() -> ToZigbee {
    set_only(&["effect", "alert", "flash"], vec![], |key, value, meta| {
        if key != "effect" {
            bail!("'{key}' is deprecated and not supported");
        }
        let v = value
            .as_str()
            .ok_or_else(|| anyhow!("'{key}' must be a string"))?
            .to_lowercase();
        let actions = match v.as_str() {
            "colorloop" => {
                let t = meta
                    .message
                    .get("transition")
                    .filter(|v| !v.is_null())
                    .map_or(Ok(15.0), |t| number(t, "transition"))?;
                let speed = (255.0 / t).round().clamp(1.0, 255.0);
                hue_saturation_move("hue_move", &json!(speed))?
            }
            "stop_colorloop" => hue_saturation_move("hue_move", &json!("stop"))?,
            _ => {
                let table: Vec<(String, Json)> = [
                    ("blink", 0),
                    ("breathe", 1),
                    ("okay", 2),
                    ("channel_change", 11),
                    ("finish_effect", 254),
                    ("stop_effect", 255),
                ]
                .iter()
                .map(|(k, v)| ((*k).to_string(), json!(v)))
                .collect();
                let id = lookup(&json!(v), &table)?
                    .as_u64()
                    .and_then(|i| u8::try_from(i).ok())
                    .unwrap_or(0);
                vec![command("genIdentify", 0x40, vec![id, 0])]
            }
        };
        Ok(SetResult {
            actions,
            state: Payload::new(),
        })
    })
}
