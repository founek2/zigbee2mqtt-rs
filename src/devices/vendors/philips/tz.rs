//! `philips.tz`: `hue_power_on_behavior`, `hue_power_on_error`, `effect`, `gradient_scene`,
//! `gradient`; `manuSpecificPhilips2Fz`.

use std::sync::Arc;

use anyhow::{Result, anyhow, bail};
use serde_json::{Value as Json, json};

use super::codec::{self, Philips2Data, clamp};
use super::light::color_xy;
use super::scenes::GRADIENT_SCENES;
use super::{MANUFACTURER, multi_color, read_state, supports};
use crate::devices::converters::fz;
use crate::devices::light::{Rgb, map_number_range};
use crate::devices::utils::{assert_string, get_from_lookup, to_number};
use crate::devices::{
    Action, FromZigbee, GetImpl, Meta, Payload, REPORT, SetImpl, SetMeta, SetResult, ToZigbee,
    ZclAction,
};

fn write(cluster: &str, id: u16, data_type: u8, value: Json, manufacturer: bool) -> Action {
    let w = ZclAction::write(cluster, vec![(id.to_string(), Some(data_type), value)]);
    Action::Zcl(if manufacturer {
        w.manufacturer(Some(MANUFACTURER))
    } else {
        w
    })
}

const ENUM8: u8 = 0x30;
const UINT8: u8 = 0x20;
const UINT16: u8 = 0x21;

/// `(colorTemperature, colorXY)` support of the light (`colorCapabilities` bits 4 and 3; herdsman
/// reads the attribute, here the value cached by the light's configure is used).
fn color_support(meta: &Meta) -> (bool, bool) {
    if !supports(meta, "lightingColorCtrl") {
        return (false, false);
    }
    let caps = meta
        .cached("lightingColorCtrl", "colorCapabilities")
        .and_then(Json::as_u64)
        .unwrap_or(0);
    (caps & (1 << 4) != 0, caps & (1 << 3) != 0)
}

fn default_xy(actions: &mut Vec<Action>) {
    actions.push(write("lightingColorCtrl", 3, UINT16, json!(0xffff), true));
    actions.push(write("lightingColorCtrl", 4, UINT16, json!(0xffff), true));
}

fn power_on_set(value: &Json, set: &SetMeta) -> Result<SetResult> {
    let mut value = if value == "default" {
        json!("on")
    } else {
        value.clone()
    };
    let (temp, xy) = color_support(&set.meta);
    let mut a = vec![];
    match value.as_str() {
        Some("off") => a.push(write("genOnOff", 16387, ENUM8, json!(0), false)),
        Some("recover") => {
            a.push(write("genOnOff", 16387, ENUM8, json!(0xff), false));
            a.push(write("genLevelCtrl", 16384, UINT8, json!(0xff), false));
            if temp {
                a.push(write(
                    "lightingColorCtrl",
                    16400,
                    UINT16,
                    json!(0xffff),
                    false,
                ));
            }
            if xy {
                default_xy(&mut a);
            }
        }
        Some("on") => {
            a.push(write("genOnOff", 16387, ENUM8, json!(1), false));
            let m = set.message;
            let given = |k: &str| m.get(k).filter(|v| !v.is_null());
            let brightness = match given("hue_power_on_brightness") {
                Some(b) if b == 255 => json!(254),
                Some(b) => b.clone(),
                None => json!(0xfe),
            };
            a.push(write("genLevelCtrl", 16384, UINT8, brightness, false));
            if supports(&set.meta, "lightingColorCtrl") {
                match (
                    given("hue_power_on_color_temperature"),
                    given("hue_power_on_color"),
                ) {
                    (Some(_), Some(_)) => {
                        tracing::error!("Provide either color temperature or color, not both");
                    }
                    (Some(t), None) => {
                        a.push(write("lightingColorCtrl", 16400, UINT16, t.clone(), false));
                        if xy {
                            default_xy(&mut a);
                        }
                    }
                    (None, Some(c)) => {
                        let c = Rgb::from_hex(&crate::js::string(c)).to_xy();
                        let x = map_number_range(c.0, 0.0, 1.0, 0.0, 65535.0, 0);
                        let y = map_number_range(c.1, 0.0, 1.0, 0.0, 65535.0, 0);
                        // the published state becomes the xy value (herdsman)
                        value = json!({"x": x, "y": y});
                        if temp {
                            a.push(write("lightingColorCtrl", 16400, UINT16, json!(366), false));
                        }
                        a.push(write("lightingColorCtrl", 3, UINT16, json!(x), true));
                        a.push(write("lightingColorCtrl", 4, UINT16, json!(y), true));
                    }
                    (None, None) => {
                        if temp {
                            a.push(write("lightingColorCtrl", 16400, UINT16, json!(366), false));
                        }
                        if xy {
                            default_xy(&mut a);
                        }
                    }
                }
            }
        }
        _ => {}
    }
    Ok(SetResult {
        actions: a,
        state: Payload::from_iter([("hue_power_on_behavior".into(), value)]),
    })
}

/// `philipsTz.hue_power_on_behavior`
pub fn hue_power_on_behavior() -> ToZigbee {
    ToZigbee {
        keys: vec!["hue_power_on_behavior".into()],
        set: Some(SetImpl::Native(Arc::new(|_, value, set| {
            power_on_set(value, set)
        }))),
        ..Default::default()
    }
}

/// `philipsTz.hue_power_on_error`: the power on settings need `hue_power_on_behavior`.
pub fn hue_power_on_error() -> ToZigbee {
    ToZigbee {
        keys: [
            "hue_power_on_brightness",
            "hue_power_on_color_temperature",
            "hue_power_on_color",
        ]
        .map(String::from)
        .to_vec(),
        set: Some(SetImpl::Native(Arc::new(|_, _, set| {
            if !set.message.contains_key("hue_power_on_behavior") {
                bail!("Provide a value for 'hue_power_on_behavior'");
            }
            Ok(SetResult::default())
        }))),
        ..Default::default()
    }
}

/// `philipsTz.effect`: Hue effects natively, the stop variants also stop Hue effects, the others
/// with the standard `tz.effect`.
pub fn effect() -> ToZigbee {
    let standard = crate::devices::light::tz_effect();
    let Some(SetImpl::Native(standard)) = standard.set else {
        unreachable!("tz.effect is native")
    };
    ToZigbee {
        keys: vec!["effect".into()],
        set: Some(SetImpl::Native(Arc::new(move |key, value, set| {
            let lower = assert_string(value, Some("effect"))?.to_lowercase();
            if matches!(
                lower.as_str(),
                "none" | "stop_hue_effect" | "finish_effect" | "stop_effect"
            ) {
                let mut actions = vec![multi_color(codec::hex_bytes("200000"))];
                if matches!(lower.as_str(), "finish_effect" | "stop_effect")
                    && let Ok(r) = standard(key, value, set)
                {
                    actions.extend(r.actions);
                }
                return Ok(SetResult {
                    actions,
                    state: Payload::from_iter([("effect".into(), json!("none"))]),
                });
            }
            let Some(t) = codec::effect_type(&lower) else {
                return standard(key, value, set);
            };
            let mut d = Philips2Data {
                on_off: Some(true),
                effect_type: Some(t),
                ..Default::default()
            };
            if let Some(c) = set.message.get("color") {
                d.color_xy = Some(color_xy(c)?);
            }
            if let Some(s) = set.message.get("effect_speed") {
                d.effect_speed = Some(clamp(crate::js::number(s), 0.0, 1.0));
            }
            let mut state = Payload::from_iter([("effect".into(), json!(lower))]);
            if let Some(s) = d.effect_speed {
                state.insert("effect_speed".into(), crate::devices::number_json(s));
            }
            Ok(SetResult {
                actions: vec![
                    multi_color(codec::encode(&d)),
                    Action::Delayed {
                        ms: 1000,
                        action: Box::new(Action::Optional(Box::new(read_state()))),
                    },
                ],
                state,
            })
        }))),
        ..Default::default()
    }
}

/// `philipsTz.gradient_scene`
pub fn gradient_scene() -> ToZigbee {
    ToZigbee {
        keys: vec!["gradient_scene".into()],
        set: Some(SetImpl::Native(Arc::new(|_, value, _| {
            let scene = get_from_lookup(value, GRADIENT_SCENES)?;
            Ok(SetResult {
                actions: vec![multi_color(codec::hex_bytes(scene))],
                state: Payload::new(),
            })
        }))),
        ..Default::default()
    }
}

fn gradient_set(key: &str, value: &Json, set: &SetMeta) -> Result<SetResult> {
    let (message, options) = (set.message, set.meta.options);
    let transition = message
        .get("transition")
        .filter(|t| !t.is_null())
        .or_else(|| options.get("transition"))
        .filter(|t| !t.is_null() && t.as_str() != Some(""));
    let fade = match transition {
        Some(t) => Some(crate::js::math_round(
            to_number(t, Some("transition"))? * 10.0,
        )),
        None => None,
    };
    let style_value = message.get("gradient_style").filter(|s| !s.is_null());
    let style = style_value
        .and_then(|s| codec::gradient_style(&crate::js::string(s)))
        .unwrap_or(0);
    let colors = if key == "gradient" {
        Some(value)
    } else {
        message.get("gradient")
    }
    .filter(|c| !c.is_null())
    .or_else(|| set.meta.state.get("gradient").filter(|c| !c.is_null()));
    let Some(colors) = colors.filter(|c| c.as_array().is_none_or(|a| !a.is_empty())) else {
        return Ok(SetResult::default());
    };
    let colors: Vec<String> = colors
        .as_array()
        .ok_or_else(|| anyhow!("'gradient' must be a list of colors, got {colors}"))?
        .iter()
        .map(crate::js::string)
        .collect();
    let scene = codec::encode_gradient(&colors, style, fade)?;
    let mut state = Payload::new();
    if let Some(s) = style_value {
        state.insert("gradient_style".into(), s.clone());
    }
    Ok(SetResult {
        actions: vec![multi_color(codec::hex_bytes(&scene))],
        state,
    })
}

/// `philipsTz.gradient({reverse: true})`
pub fn gradient() -> ToZigbee {
    ToZigbee {
        keys: vec!["gradient".into(), "gradient_style".into()],
        set: Some(SetImpl::Native(Arc::new(gradient_set))),
        get: Some(GetImpl::Native(Arc::new(|_, _| {
            Ok(vec![Action::Optional(Box::new(read_state()))])
        }))),
        ..Default::default()
    }
}

/// `manuSpecificPhilips2Fz`: the decoded light state (and the raw blob as `philips_raw`).
pub fn fz_philips2() -> FromZigbee {
    fz(
        "manuSpecificPhilips2",
        REPORT,
        vec![],
        Arc::new(|msg, _| {
            let raw: Vec<u8> = msg
                .data
                .get("state")?
                .as_array()?
                .iter()
                .filter_map(|b| b.as_u64().and_then(|b| u8::try_from(b).ok()))
                .collect();
            let mut p = Payload::from_iter([("philips_raw".into(), json!(codec::to_hex(&raw)))]);
            // a short blob throws in herdsman: nothing published
            let d = codec::decode(&raw)?;
            state_of(&d, &mut p);
            Some(p)
        }),
    )
}

fn state_of(d: &Philips2Data, p: &mut Payload) {
    use crate::devices::number_json;
    if let Some(on) = d.on_off {
        p.insert("state".into(), json!(if on { "ON" } else { "OFF" }));
    }
    if let Some(b) = d.brightness {
        p.insert("brightness".into(), number_json(b));
    }
    if let Some(m) = d.color_mirek {
        p.insert("color_temp".into(), number_json(m));
        p.insert("color_mode".into(), json!("color_temp"));
    }
    if let Some(xy) = d.color_xy {
        p.insert("color".into(), json!({"x": xy.0, "y": xy.1}));
        p.insert("color_mode".into(), json!("xy"));
    }
    if let Some(f) = d.fade_speed {
        p.insert("transition".into(), number_json(f / 10.0));
    }
    if let Some(t) = d.effect_type {
        let name = codec::effect_name(t).map_or_else(|| format!("unknown_0x{t:x}"), String::from);
        p.insert("effect".into(), json!(name));
    }
    if let Some(s) = d.effect_speed {
        p.insert("effect_speed".into(), number_json(s));
    }
    if let Some((style, colors)) = &d.gradient_colors {
        let hex: Vec<Json> = colors.iter().map(|c| json!(c.to_rgb().to_hex())).collect();
        let xy: Vec<Json> = colors.iter().map(|c| json!({"x": c.0, "y": c.1})).collect();
        p.insert("gradient".into(), Json::Array(hex));
        p.insert("gradient_xy".into(), Json::Array(xy));
        p.insert(
            "gradient_style".into(),
            json!(codec::gradient_style_name(*style)),
        );
    }
    if let Some((scale, offset)) = d.gradient_params {
        p.insert("gradient_scale".into(), number_json(scale));
        p.insert("gradient_offset".into(), number_json(offset));
    }
}
