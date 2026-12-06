//! `light_color` (with color temperature), color mode / options and hue / saturation moves.

#![expect(
    clippy::cast_possible_truncation,
    reason = "brightness / color / transition math converts floats like JavaScript numbers (saturating)"
)]

use std::sync::Arc;

use anyhow::{Result, bail};
use serde_json::{Value as Json, json};

use super::colortemp::colortemp_set;
use super::{read_owned, set_only};
use crate::devices::converters::read;
use crate::devices::exposes::presets;
use crate::devices::light::color::{Color, Xy, color_temp_range, map_number_range};
use crate::devices::light::color_state::ColorState;
use crate::devices::light::{LightMeta, level_command, light_command, transition};
use crate::devices::utils;
use crate::devices::{
    Action, DefinitionFlags, Fields, GetImpl, Payload, SetImpl, SetMeta, SetResult, ToZigbee,
};
use crate::protocol::zcl::specific::lighting_color_ctrl;

fn move_to_color(flags: DefinitionFlags, Xy(x, y): Xy, transtime: u16) -> Action {
    light_command(
        flags,
        lighting_color_ctrl::MoveToColor {
            colorx: map_number_range(x, 0.0, 1.0, 0.0, 65535.0, 0) as u16,
            colory: map_number_range(y, 0.0, 1.0, 0.0, 65535.0, 0) as u16,
            transtime,
            ..Default::default()
        },
    )
}

fn hue(h: f64) -> u8 {
    map_number_range(h, 0.0, 360.0, 0.0, 254.0, 0) as u8
}

fn enhanced_hue(h: f64) -> u16 {
    map_number_range(h, 0.0, 360.0, 0.0, 65535.0, 0) as u16
}

/// `tz.light_color.convertSet`
pub(crate) fn color_set(lm: LightMeta, value: &Json, set: &SetMeta) -> Result<SetResult> {
    let color = Color::from_converter_arg(value)?;
    let (transtime, _) = transition(set)?;
    let mut actions = vec![];
    let new = match color {
        Color::Hsv(hsv) if lm.supports_hue_and_saturation => {
            if let Some(v) = hsv.value
                && value.is_object()
            {
                actions.push(level_command(
                    set.meta.flags,
                    true,
                    map_number_range(v, 0.0, 100.0, 0.0, 254.0, 0) as u8,
                    transtime,
                ));
            }
            // the commands carry the hue mapped through `hue_correction`
            let corrected = hsv.color_corrected(set.meta.options);
            match (corrected.hue, corrected.saturation) {
                (Some(h), Some(s)) => {
                    let saturation = map_number_range(s, 0.0, 100.0, 0.0, 254.0, 0) as u8;
                    actions.push(if set.definition_flag(|f| f.supports_enhanced_hue) {
                        light_command(
                            set.meta.flags,
                            lighting_color_ctrl::EnhancedMoveToHueAndSaturation {
                                enhancehue: enhanced_hue(h),
                                saturation,
                                transtime,
                                ..Default::default()
                            },
                        )
                    } else {
                        light_command(
                            set.meta.flags,
                            lighting_color_ctrl::MoveToHueAndSaturation {
                                hue: hue(h),
                                saturation,
                                transtime,
                                ..Default::default()
                            },
                        )
                    });
                }
                (Some(h), None) => {
                    let direction = value
                        .get_u64("direction")
                        .and_then(|d| u8::try_from(d).ok())
                        .unwrap_or(0);
                    actions.push(if set.definition_flag(|f| f.supports_enhanced_hue) {
                        light_command(
                            set.meta.flags,
                            lighting_color_ctrl::EnhancedMoveToHue {
                                enhancehue: enhanced_hue(h),
                                direction,
                                transtime,
                                ..Default::default()
                            },
                        )
                    } else {
                        light_command(
                            set.meta.flags,
                            lighting_color_ctrl::MoveToHue {
                                hue: hue(h),
                                direction,
                                transtime,
                                ..Default::default()
                            },
                        )
                    });
                }
                (None, Some(s)) => {
                    let saturation = map_number_range(s, 0.0, 100.0, 0.0, 254.0, 0) as u8;
                    actions.push(light_command(
                        set.meta.flags,
                        lighting_color_ctrl::MoveToSaturation {
                            saturation,
                            transtime,
                            ..Default::default()
                        },
                    ));
                }
                (None, None) => {}
            }
            ColorState::hs(hsv)
        }
        _ => {
            let mut xy = match color {
                Color::Rgb(rgb) => rgb.gamma_corrected().to_xy().rounded(4),
                Color::Hsv(hsv) => hsv.color_corrected(set.meta.options).to_xy().rounded(4),
                Color::Xy(xy) => xy,
            };
            if lm.apply_red_fix && xy.0 == 0.701 && xy.1 == 0.299 {
                xy = Xy(0.7006, 0.2993);
            }
            actions.push(move_to_color(set.meta.flags, xy, transtime));
            ColorState::xy(xy)
        }
    };
    Ok(SetResult {
        actions,
        state: new.synced(set.meta.state, color_temp_range(set), set.meta.options),
    })
}

/// `light.readColorAttributes`
pub(super) fn color_attributes(lm: LightMeta, set: &SetMeta, extra: &[&str]) -> Vec<String> {
    let mut attrs = vec!["colorMode".to_string()];
    let color = set.message.get("color").filter(|c| !c.is_null());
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
                if set.definition_flag(|f| f.supports_enhanced_hue) {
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
            move |key, value, set| match key {
                "color" => color_set(lm, value, set),
                _ => colortemp_set(key, value, set),
            },
        ))),
        get: Some(GetImpl::Native(Arc::new(move |_, set| {
            Ok(vec![match (color, color_temp) {
                (true, true) => read_owned(
                    "lightingColorCtrl",
                    color_attributes(lm, set, &["colorTemperature"]),
                ),
                (true, false) => read_owned("lightingColorCtrl", color_attributes(lm, set, &[])),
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
            move |key, value, set| match key {
                "color" => color_set(lm, value, set),
                _ => colortemp_via_color_set(value, set),
            },
        ))),
        get: Some(GetImpl::Native(Arc::new(move |_, set| {
            Ok(vec![read_owned(
                "lightingColorCtrl",
                color_attributes(lm, set, &[]),
            )])
        }))),
    }
}

/// `color_temp` / `color_temp_percent` as `moveToColor`; herdsman passes a percent unconverted.
fn colortemp_via_color_set(value: &Json, set: &SetMeta) -> Result<SetResult> {
    let mireds = utils::assert_number(value, None)?;
    // herdsman's `kelvinToXy[..]` lookup is undefined outside of its table
    let Some(Xy(x, y)) = Xy::from_mireds(mireds) else {
        bail!("Cannot read properties of undefined (reading 'x')");
    };
    let (transtime, _) = transition(set)?;
    Ok(SetResult {
        actions: vec![move_to_color(set.meta.flags, Xy(x, y), transtime)],
        state: ColorState::color_temp(mireds).synced(
            set.meta.state,
            color_temp_range(set),
            set.meta.options,
        ),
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
            let options = i64::from(value.get_bool("execute_if_off").unwrap_or(false));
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
pub(super) fn hue_saturation_move(
    flags: DefinitionFlags,
    key: &str,
    value: &Json,
) -> Result<Vec<Action>> {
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
        light_command(
            flags,
            lighting_color_ctrl::MoveHue {
                movemode,
                rate,
                ..Default::default()
            },
        )
    } else {
        light_command(
            flags,
            lighting_color_ctrl::MoveSaturation {
                movemode,
                rate,
                ..Default::default()
            },
        )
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
    set_only(
        &["hue_move", "saturation_move"],
        vec![],
        |key, value, set| {
            Ok(SetResult {
                actions: hue_saturation_move(set.meta.flags, key, value)?,
                state: Payload::new(),
            })
        },
    )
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
                light_command(
                    meta.meta.flags,
                    lighting_color_ctrl::StepHue {
                        stepmode,
                        stepsize,
                        transtime: step_transtime,
                        ..Default::default()
                    },
                )
            } else {
                light_command(
                    meta.meta.flags,
                    lighting_color_ctrl::StepSaturation {
                        stepmode,
                        stepsize,
                        transtime: step_transtime,
                        ..Default::default()
                    },
                )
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
