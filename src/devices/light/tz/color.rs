//! `light_color` (with color temperature), color mode / options and hue / saturation moves.

#![expect(
    clippy::cast_possible_truncation,
    reason = "brightness / color / transition math converts floats like JavaScript numbers (saturating)"
)]

use std::sync::Arc;

use anyhow::{Result, bail};
use serde_json::{Map, Value as Json, json};

use super::colortemp::colortemp_set;
use super::{read_owned, set_only};
use crate::devices::converters::{cluster_command, read};
use crate::devices::exposes::presets;
use crate::devices::light::color::{
    Color, Xy, color_temp_range, map_number_range, sync_color_state,
};
use crate::devices::light::{LightMeta, OPTIONS, level_command, transition};
use crate::devices::utils;
use crate::devices::{Action, GetImpl, Meta, Payload, SetImpl, SetResult, ToZigbee, number_json};
use crate::protocol::zcl::specific::lighting_color_ctrl;

fn move_to_color(Xy(x, y): Xy, transtime: u16) -> Action {
    cluster_command(lighting_color_ctrl::MoveToColor {
        colorx: map_number_range(x, 0.0, 1.0, 0.0, 65535.0, 0) as u16,
        colory: map_number_range(y, 0.0, 1.0, 0.0, 65535.0, 0) as u16,
        transtime,
        options_mask: OPTIONS,
        options_override: OPTIONS,
    })
}

fn hue(h: f64) -> u8 {
    map_number_range(h, 0.0, 360.0, 0.0, 254.0, 0) as u8
}

fn enhanced_hue(h: f64) -> u16 {
    map_number_range(h, 0.0, 360.0, 0.0, 65535.0, 0) as u16
}

/// `tz.light_color.convertSet`
pub(super) fn color_set(lm: LightMeta, value: &Json, meta: &Meta) -> Result<SetResult> {
    let color = Color::from_converter_arg(value)?;
    let (transtime, _) = transition(meta)?;
    let mut new = Payload::new();
    let mut actions = vec![];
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
                    true,
                    map_number_range(v, 0.0, 100.0, 0.0, 254.0, 0) as u8,
                    transtime,
                ));
            }
            match (hsv.hue, hsv.saturation) {
                (Some(h), Some(s)) => {
                    let saturation = map_number_range(s, 0.0, 100.0, 0.0, 254.0, 0) as u8;
                    actions.push(if lm.supports_enhanced_hue {
                        cluster_command(lighting_color_ctrl::EnhancedMoveToHueAndSaturation {
                            enhancehue: enhanced_hue(h),
                            saturation,
                            transtime,
                            options_mask: OPTIONS,
                            options_override: OPTIONS,
                        })
                    } else {
                        cluster_command(lighting_color_ctrl::MoveToHueAndSaturation {
                            hue: hue(h),
                            saturation,
                            transtime,
                            options_mask: OPTIONS,
                            options_override: OPTIONS,
                        })
                    });
                }
                (Some(h), None) => {
                    let direction = value
                        .get("direction")
                        .and_then(Json::as_u64)
                        .and_then(|d| u8::try_from(d).ok())
                        .unwrap_or(0);
                    actions.push(if lm.supports_enhanced_hue {
                        cluster_command(lighting_color_ctrl::EnhancedMoveToHue {
                            enhancehue: enhanced_hue(h),
                            direction,
                            transtime,
                            options_mask: OPTIONS,
                            options_override: OPTIONS,
                        })
                    } else {
                        cluster_command(lighting_color_ctrl::MoveToHue {
                            hue: hue(h),
                            direction,
                            transtime,
                            options_mask: OPTIONS,
                            options_override: OPTIONS,
                        })
                    });
                }
                (None, Some(s)) => {
                    let saturation = map_number_range(s, 0.0, 100.0, 0.0, 254.0, 0) as u8;
                    actions.push(cluster_command(lighting_color_ctrl::MoveToSaturation {
                        saturation,
                        transtime,
                        options_mask: OPTIONS,
                        options_override: OPTIONS,
                    }));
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
            actions.push(move_to_color(xy, transtime));
        }
    }
    Ok(SetResult {
        actions,
        state: sync_color_state(&new, meta.state, color_temp_range(meta), meta.options),
    })
}

/// `light.readColorAttributes`
pub(super) fn color_attributes(lm: LightMeta, meta: &Meta, extra: &[&str]) -> Vec<String> {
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

/// `tz.light_color_and_colortemp_via_color` (`ikeaLight` with `colorTemp.viaColor`): the color
/// temperature is sent as the XY color of the mireds.
pub(crate) fn tz_color_via_color(lm: LightMeta) -> ToZigbee {
    ToZigbee {
        endpoints: None,
        keys: ["color", "color_temp", "color_temp_percent"]
            .map(String::from)
            .to_vec(),
        options: vec![presets::color_sync(), presets::transition()],
        set: Some(SetImpl::Native(Arc::new(
            move |key, value, meta| match key {
                "color" => color_set(lm, value, meta),
                _ => colortemp_via_color_set(value, meta),
            },
        ))),
        get: Some(GetImpl::Native(Arc::new(move |_, meta| {
            Ok(vec![read_owned(
                "lightingColorCtrl",
                color_attributes(lm, meta, &[]),
            )])
        }))),
    }
}

/// `color_temp` / `color_temp_percent` as `moveToColor`; herdsman passes a percent unconverted.
fn colortemp_via_color_set(value: &Json, meta: &Meta) -> Result<SetResult> {
    let mireds = utils::assert_number(value, None)?;
    // herdsman's `kelvinToXy[..]` lookup is undefined outside of its table
    let Some(Xy(x, y)) = Xy::from_mireds(mireds) else {
        bail!("Cannot read properties of undefined (reading 'x')");
    };
    let (transtime, _) = transition(meta)?;
    let new = Payload::from_iter([
        ("color_mode".to_string(), json!("color_temp")),
        ("color_temp".to_string(), value.clone()),
    ]);
    Ok(SetResult {
        actions: vec![move_to_color(Xy(x, y), transtime)],
        state: sync_color_state(&new, meta.state, color_temp_range(meta), meta.options),
    })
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

/// `tz.light_hue_saturation_move.convertSet` for `hue_move` / `saturation_move`.
pub(super) fn hue_saturation_move(key: &str, value: &Json) -> Result<Vec<Action>> {
    let hue = key == "hue_move";
    let stop = value == &json!("stop") || value.as_f64() == Some(0.0);
    let (rate, movemode) = if stop {
        (1.0, 0)
    } else {
        let v = utils::number(value, Some(key))?;
        (v.abs(), if v > 0.0 { 1 } else { 3 })
    };
    let rate = rate.min(255.0) as u8;
    let mut actions = vec![if hue {
        cluster_command(lighting_color_ctrl::MoveHue {
            movemode,
            rate,
            options_mask: OPTIONS,
            options_override: OPTIONS,
        })
    } else {
        cluster_command(lighting_color_ctrl::MoveSaturation {
            movemode,
            rate,
            options_mask: OPTIONS,
            options_override: OPTIONS,
        })
    }];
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
            let v = utils::number(value, Some(key))?;
            let hue = key == "hue_step";
            let (transtime, _) = transition(meta)?;
            let (stepmode, stepsize) = (if v > 0.0 { 1 } else { 3 }, v.abs().min(255.0) as u8);
            // a uint8 transition time
            let step_transtime = transtime.min(255) as u8;
            let step = if hue {
                cluster_command(lighting_color_ctrl::StepHue {
                    stepmode,
                    stepsize,
                    transtime: step_transtime,
                    options_mask: OPTIONS,
                    options_override: OPTIONS,
                })
            } else {
                cluster_command(lighting_color_ctrl::StepSaturation {
                    stepmode,
                    stepsize,
                    transtime: step_transtime,
                    options_mask: OPTIONS,
                    options_override: OPTIONS,
                })
            };
            let attr = if hue {
                "currentHue"
            } else {
                "currentSaturation"
            };
            Ok(SetResult {
                actions: vec![
                    step,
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
