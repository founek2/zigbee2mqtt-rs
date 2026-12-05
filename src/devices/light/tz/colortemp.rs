//! Color temperature set, move, step and startup.

#![expect(
    clippy::cast_possible_truncation,
    reason = "brightness / color / transition math converts floats like JavaScript numbers (saturating)"
)]

use std::sync::Arc;

use anyhow::{Result, anyhow, bail};
use serde_json::{Value as Json, json};

use super::set_only;
use crate::devices::converters::{cluster_command, read};
use crate::devices::exposes::presets;
use crate::devices::light::color::{
    clamp_color_temp, color_temp_range, map_number_range, sync_color_state,
};
use crate::devices::light::{OPTIONS, transition};
use crate::devices::utils;
use crate::devices::{Action, GetImpl, Meta, Payload, SetImpl, SetResult, ToZigbee, number_json};
use crate::protocol::zcl::specific::lighting_color_ctrl;

/// `tz.light_colortemp.convertSet`
pub(super) fn colortemp_set(key: &str, value: &Json, meta: &Meta) -> Result<SetResult> {
    let range = color_temp_range(meta);
    let mut value = value.clone();
    if key == "color_temp_percent" {
        let v = utils::number(&value, Some(key))?;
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
    let v = clamp_color_temp(utils::number(&value, Some(key))?, range);
    let (transtime, _) = transition(meta)?;
    let new = Payload::from_iter([
        ("color_mode".to_string(), json!("color_temp")),
        ("color_temp".to_string(), number_json(v)),
    ]);
    Ok(SetResult {
        actions: vec![cluster_command(lighting_color_ctrl::MoveToColorTemp {
            colortemp: v as u16,
            transtime,
            options_mask: OPTIONS,
            options_override: OPTIONS,
        })],
        state: sync_color_state(&new, meta.state, range, meta.options),
    })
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
                    .map_or(Ok(55.0), |r| utils::number(r, Some("rate")))?;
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
                let r = utils::number(r, Some(&format!("{key}.rate")))?;
                if let Some(m) = value.get("minimum").filter(|v| !v.is_null()) {
                    minimum = utils::number(m, Some(&format!("{key}.minimum")))?;
                }
                if let Some(m) = value.get("maximum").filter(|v| !v.is_null()) {
                    maximum = utils::number(m, Some(&format!("{key}.maximum")))?;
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
            let mut actions = vec![cluster_command(lighting_color_ctrl::MoveColorTemp {
                movemode,
                rate: rate as u16,
                minimum: minimum as u16,
                maximum: maximum as u16,
                options_mask: OPTIONS,
                options_override: OPTIONS,
            })];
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
            let v = utils::number(value, Some(key))?;
            let (transtime, _) = transition(meta)?;
            let step = cluster_command(lighting_color_ctrl::StepColorTemp {
                stepmode: if v > 0.0 { 1 } else { 3 },
                stepsize: v.abs() as u16,
                transtime,
                minimum: 0,
                maximum: 600,
                options_mask: OPTIONS,
                options_override: OPTIONS,
            });
            let ms = 100 + u64::from(transtime) * 100;
            Ok(SetResult {
                actions: vec![
                    step,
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
                None => utils::number(value, Some(key))?,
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
