//! Converters local to herdsman's `devices/tuya.ts` (`fzLocal` / `tzLocal`) that several
//! definitions share and that need native code. The others are Rhai, in the base module
//! `definitions/tuya/base/local.rhai`.

use anyhow::{Result, anyhow};
use serde_json::{Value as Json, json};

use super::led::{COLOR_TEMP, HS, TUYA_RGB_MODE, sent_or_fail, synced, u8_of, u16_of};
use crate::converters::{cluster_command, command, read};
use crate::exposes::presets;
use crate::light::{
    Color, ColorState, LightMeta, color_set, color_temp_range, map_number_range, tz_color,
};
use crate::utils::to_number;
use crate::{Payload, PayloadExt, SetMeta, SetResult, ToZigbee};
use protocol::js;
use protocol::zcl::specific::{WithOptions, gen_level_ctrl, lighting_color_ctrl};

/// `tuyaMoveToHueAndSaturationBrightness2` (lightingColorCtrl, added by `tuyaLight`)
const TUYA_MOVE_TO_HUE_SATURATION_BRIGHTNESS2: u8 = 0xe1;

/// `tzLocal` color of TS0504B: white (RGB 1/1/1, or the white of the zigbee2mqtt frontend / Home
/// Assistant color pickers) switches the RGB channels off (`tuyaRgbMode` 0); other colors are
/// `tz.light_color` (the light's meta: red fix).
pub fn tz_ts0504b_color() -> ToZigbee {
    let lm = LightMeta {
        apply_red_fix: true,
        ..Default::default()
    };
    // `tz.light_color`'s get
    let get = tz_color(lm, true, false)
        .native_get()
        .cloned()
        .expect("tz.light_color is native");
    ToZigbee::new(["color"])
        .with_get(get)
        .on_set(move |_, value, set| {
            // the XY of white
            let white = match Color::from_converter_arg(value)? {
                Color::Rgb(rgb) if rgb.0 == 1.0 && rgb.1 == 1.0 && rgb.2 == 1.0 => {
                    Some(rgb.gamma_corrected().to_xy().rounded(4))
                }
                Color::Xy(xy)
                    if xy.0 == 0.3125
                        || xy.1 == 0.328_947_368_421_052_65
                        || xy.0 == 0.323
                        || xy.1 == 0.329 =>
                {
                    Some(xy)
                }
                _ => None,
            };
            let Some(xy) = white else {
                return color_set(lm, value, set);
            };
            let new = ColorState::xy(xy);
            let mut state = new.to_payload();
            state.extend(new.synced(set.meta.state, color_temp_range(set), set.meta.options));
            Ok(SetResult {
                actions: vec![command("lightingColorCtrl", 0xf0, vec![0])],
                state,
            })
        })
}

/// `tzLocal.led_control` of WZ5_dim_2: setting the color temperature switches to the white LEDs,
/// setting a color to the color LEDs (`tuyaRgbMode`); the brightness goes to the LEDs in use.
pub fn tz_local_led_control() -> ToZigbee {
    ToZigbee::new(["brightness", "color", "color_temp", "transition"])
        .on_set(|_, _, set| local_led_control_set(set))
        .on_get(|_, _| {
            Ok(vec![
                read("genLevelCtrl", &["currentLevel"]),
                read(
                    "lightingColorCtrl",
                    &[
                        "currentHue",
                        "currentSaturation",
                        "tuyaRgbMode",
                        "colorTemperature",
                    ],
                ),
            ])
        })
        .with_options(vec![presets::color_sync()])
}

fn local_led_control_set(set: &SetMeta) -> Result<SetResult> {
    let (message, state) = (set.message, set.meta.state);
    let mut new = Payload::new();
    let mut actions = vec![];
    let current_mode = state.get("color_mode").filter(|m| !m.is_null());
    let mut mode = current_mode.cloned().unwrap_or(json!(COLOR_TEMP));
    if message.contains_key("color_temp") {
        mode = json!(COLOR_TEMP);
    }
    if message.contains_key("color") {
        mode = json!(HS);
    }
    if state.get("color_mode") != Some(&mode) {
        new.set("color_mode", mode.clone());
        let rgb_mode = u8::from(mode == json!(HS));
        actions.push(command("lightingColorCtrl", TUYA_RGB_MODE, vec![rgb_mode]));
    }
    // `transition * 10`, else 0.1: written as a uint16, so 0
    let transtime = match message.get("transition") {
        Some(Json::Number(n)) => n.as_f64().unwrap_or_default() * 10.0,
        _ => 0.1,
    };
    if mode == json!(COLOR_TEMP) {
        if let Some(brightness) = message.get("brightness") {
            actions.push(sent_or_fail((|| {
                let command = gen_level_ctrl::MoveToLevel {
                    level: u8_of(js::number(brightness))?,
                    transtime: u16_of(transtime)?,
                    ..Default::default()
                };
                Ok(cluster_command(command.with_options()))
            })()));
            new.set("brightness", brightness.clone());
        }
        if let Some(color_temp) = message.get("color_temp") {
            actions.push(sent_or_fail((|| {
                let command = lighting_color_ctrl::MoveToColorTemp {
                    colortemp: u16_of(js::number(color_temp))?,
                    transtime: u16_of(transtime)?,
                    ..Default::default()
                };
                Ok(cluster_command(command.with_options()))
            })()));
            new.set("color_temp", color_temp.clone());
        }
    } else if mode == json!(HS)
        && (message.contains_key("brightness") || message.contains_key("color"))
    {
        actions.push(hue_saturation_brightness(set, &mut new)?);
    }
    // `Object.assign(newState, libColor.syncColorState(newState, ..))`
    new.extend(synced(set, &new));
    Ok(SetResult {
        actions,
        state: new,
    })
}

/// The color LEDs: the state's brightness / hue / saturation with the message's.
fn hue_saturation_brightness(set: &SetMeta, new: &mut Payload) -> Result<crate::Action> {
    let (message, state) = (set.message, set.meta.state);
    let defined = |v: Option<&Json>| v.filter(|v| !v.is_null()).cloned();
    let state_color = |k: &str| defined(state.get("color").and_then(|c| c.get(k)));
    let mut brightness = defined(state.get("brightness")).unwrap_or(json!(254));
    let mut hue = state_color("hue").unwrap_or(json!(0));
    let mut saturation = state_color("saturation").unwrap_or(json!(100));
    if let Some(b) = message.get("brightness") {
        brightness = b.clone();
        new.set("brightness", b.clone());
    }
    if let Some(c) = message.get("color") {
        let hsv = match Color::from_converter_arg(c)? {
            Color::Hsv(hsv) => hsv,
            Color::Rgb(rgb) => rgb.gamma_corrected().to_xy().to_hsv(),
            Color::Xy(_) => {
                return Err(anyhow!(
                    "Cannot read properties of undefined (reading 'hue')"
                ));
            }
        };
        let mut color = serde_json::Map::new();
        if let Some(h) = hsv.hue {
            color.set("hue", h);
        }
        if let Some(s) = hsv.saturation {
            color.set("saturation", s);
        }
        hue = hsv.hue.map_or(Json::Null, Json::from);
        saturation = hsv.saturation.map_or(Json::Null, Json::from);
        new.set("color", Json::Object(color));
    }
    let brightness = to_number(&brightness, Some("brightness"))?;
    let map = |v: f64, high: f64| map_number_range(v, 0.0, high, 0.0, 1000.0, 0);
    let values = [
        js::number(&hue),
        map(js::number(&saturation), 100.0),
        map(brightness, 254.0),
    ];
    let payload = values.into_iter().map(|v| u16_of(v).map(u16::to_le_bytes));
    // no transition time
    Ok(sent_or_fail(payload.collect::<Result<Vec<_>>>().map(|p| {
        let id = TUYA_MOVE_TO_HUE_SATURATION_BRIGHTNESS2;
        command("lightingColorCtrl", id, p.concat())
    })))
}
