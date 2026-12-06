//! Tuya LED controllers: `tuya.fz.led_controller`, `tuya.tz.led_controller` (TYZS1L) and
//! `tuya.tz.led_control` (TS0505A_led): hue / saturation, color temperature and the Tuya
//! brightness / RGB mode attributes of lightingColorCtrl.

use std::sync::Arc;

use anyhow::{Result, anyhow, bail};
use serde_json::{Value as Json, json};

use crate::devices::converters::{cluster_command, command, fz, read};
use crate::devices::exposes::presets;
use crate::devices::light::{
    ColorState, cached_color_temp_range, color_temp_range, map_number_range,
};
use crate::devices::utils::{assert_number, assert_string};
use crate::devices::{
    Action, Fields, FromZigbee, GetImpl, Meta, Payload, PayloadExt, REPORT, SetImpl, SetMeta,
    SetResult, ToZigbee, number_json,
};
use crate::js;
use crate::protocol::zcl::specific::{
    WithOptions, gen_level_ctrl, gen_on_off, lighting_color_ctrl,
};
use crate::types::OnOff;

/// `constants.colorModeLookup`
const HS: &str = "hs";
const COLOR_TEMP: &str = "color_temp";
const TUYA_RGB_MODE: u8 = 0xf0;
const TUYA_MOVE_TO_HUE_SATURATION_BRIGHTNESS: u8 = 0x06;

fn map(v: f64, from: (f64, f64), to: (f64, f64)) -> f64 {
    map_number_range(v, from.0, from.1, to.0, to.1, 0)
}

/// `tuya.fz.led_controller`
pub fn fz_led_controller() -> FromZigbee {
    fz(
        "lightingColorCtrl",
        REPORT,
        vec![presets::color_sync()],
        Arc::new(|msg, meta| {
            let d = &msg.data;
            let mut result = Payload::new();
            if let Some(v) = d.get("colorTemperature") {
                result.insert(meta.postfix("color_temp", msg), number_json(js::number(v)));
            }
            if let Some(v) = d.get("tuyaBrightness") {
                result.insert(meta.postfix("brightness", msg), v.clone());
            }
            if let Some(v) = d.get("tuyaRgbMode") {
                let mode = if v == &json!(1) { HS } else { COLOR_TEMP };
                result.insert(meta.postfix("color_mode", msg), json!(mode));
            }
            let mut color = serde_json::Map::new();
            if let Some(h) = d.get_f64("currentHue") {
                let hue = number_json(map(h, (0.0, 254.0), (0.0, 360.0)));
                color.set("hue", hue.clone());
                color.set("h", hue);
            }
            if let Some(s) = d.get_f64("currentSaturation") {
                let saturation = number_json(map(s, (0.0, 254.0), (0.0, 100.0)));
                color.set("saturation", saturation.clone());
                color.set("s", saturation);
            }
            result.insert(meta.postfix("color", msg), Json::Object(color));
            let synced = ColorState::of(&result).synced(
                meta.state,
                cached_color_temp_range(meta),
                meta.options,
            );
            result.extend(synced);
            Some(result)
        }),
    )
}

/// `tuya.tz.led_controller`: on (move to level 255 with on/off) / off (off with effect), hue
/// and saturation.
pub fn tz_led_controller() -> ToZigbee {
    ToZigbee {
        keys: vec!["state".into(), "color".into()],
        set: Some(SetImpl::Native(Arc::new(|key, value, _| {
            if key == "state" {
                let s = assert_string(value, Some(key))?;
                let action = if s.parse() == Ok(OnOff::Off) {
                    cluster_command(gen_on_off::OffWithEffect {
                        effectid: 1,
                        effectvariant: 1,
                    })
                } else {
                    cluster_command(
                        gen_level_ctrl::MoveToLevelWithOnOff {
                            level: 255,
                            transtime: 0,
                            ..Default::default()
                        }
                        .with_options(),
                    )
                };
                return Ok(SetResult {
                    actions: vec![action],
                    state: Payload::from_iter([("state".to_string(), json!(s.to_uppercase()))]),
                });
            }
            if !value.is_object() {
                bail!("Value '{value}' is not an object");
            }
            let num = |k: &str| value.get(k).map_or(f64::NAN, js::number);
            let hue = map(num("h"), (0.0, 360.0), (0.0, 254.0));
            let saturation = map(num("s"), (0.0, 100.0), (0.0, 254.0));
            Ok(SetResult {
                actions: vec![
                    cluster_command(
                        lighting_color_ctrl::MoveToHue {
                            hue: u8_of(hue),
                            direction: 0,
                            transtime: 0,
                            ..Default::default()
                        }
                        .with_options(),
                    ),
                    cluster_command(
                        lighting_color_ctrl::MoveToSaturation {
                            saturation: u8_of(saturation),
                            transtime: 0,
                            ..Default::default()
                        }
                        .with_options(),
                    ),
                ],
                state: Payload::new(),
            })
        }))),
        get: Some(GetImpl::Native(Arc::new(|key, _| {
            Ok(match key {
                "state" => vec![read("genOnOff", &["onOff"])],
                _ => vec![read(
                    "lightingColorCtrl",
                    &["currentHue", "currentSaturation"],
                )],
            })
        }))),
        ..Default::default()
    }
}

/// A uint8 command parameter (the ZCL encoder takes the integer part; NaN encodes as 0).
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "uint8 command parameters, saturating like the ZCL encoder"
)]
fn u8_of(v: f64) -> u8 {
    v as u8
}

#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "uint16 command parameters, saturating like the ZCL encoder"
)]
fn u16_of(v: f64) -> u16 {
    v as u16
}

/// moveToLevel (level, transtime 0, options)
fn move_to_level(level: f64) -> Action {
    cluster_command(
        gen_level_ctrl::MoveToLevel {
            level: u8_of(level),
            transtime: 0,
            ..Default::default()
        }
        .with_options(),
    )
}

/// tuyaRgbMode `enable` then moveToColorTemp (mireds 500..154 mapped to 0..254)
fn color_temp_commands(mireds: f64) -> [Action; 2] {
    [
        command("lightingColorCtrl", TUYA_RGB_MODE, vec![0]),
        cluster_command(
            lighting_color_ctrl::MoveToColorTemp {
                colortemp: u16_of(map(mireds, (500.0, 154.0), (0.0, 254.0))),
                transtime: 0,
                ..Default::default()
            }
            .with_options(),
        ),
    ]
}

/// `globalStore` `brightness` of the device
fn stored_brightness(meta: &Meta, set: Option<f64>) -> Option<f64> {
    meta.store.with(
        &meta.device.ieee_addr,
        "tuya_led_brightness",
        |b: &mut Option<f64>| {
            if set.is_some() {
                *b = set;
            }
            *b
        },
    )
}

fn synced(set: &SetMeta, new: &Payload) -> Payload {
    let mut state = new.clone();
    state.extend(ColorState::of(new).synced(
        set.meta.state,
        color_temp_range(set),
        set.meta.options,
    ));
    state
}

/// `|| 100`: NaN and 0 become 100
fn or_100(v: f64) -> f64 {
    if v.is_nan() || v == 0.0 { 100.0 } else { v }
}

/// The hue / saturation / brightness of `led_control` from the state, `value` and the message.
fn hsb(value: &Json, set: &SetMeta) -> Result<(f64, f64, f64)> {
    let state_color = set
        .meta
        .state
        .get("color")
        .filter(|c| !c.is_null())
        .ok_or_else(|| anyhow!("Cannot read properties of undefined (reading 'h')"))?;
    let num = |c: &Json, k: &str| c.get(k).map_or(f64::NAN, js::number);
    let mut brightness = or_100(stored_brightness(&set.meta, None).unwrap_or(f64::NAN));
    let mut hue = or_100(map(num(state_color, "h"), (0.0, 360.0), (0.0, 254.0)));
    let mut saturation = or_100(map(num(state_color, "s"), (0.0, 100.0), (0.0, 254.0)));
    let truthy = |c: &Json, k: &str| c.get(k).is_some_and(js::truthy);
    let mut apply = |c: &Json, brightness_keys: bool| {
        for k in ["h", "hue"] {
            if truthy(c, k) {
                hue = map(num(c, k), (0.0, 360.0), (0.0, 254.0));
            }
        }
        for k in ["s", "saturation"] {
            if truthy(c, k) {
                saturation = map(num(c, k), (0.0, 100.0), (0.0, 254.0));
            }
        }
        if brightness_keys {
            for k in ["b", "brightness"] {
                if truthy(c, k) {
                    brightness = num(c, k);
                }
            }
        }
    };
    if value.is_object() {
        apply(value, true);
    }
    if let Some(c) = set.message.get("color").filter(|c| c.is_object()) {
        apply(c, true);
    }
    Ok((hue, saturation, brightness))
}

fn led_control_set(key: &str, value: &Json, set: &SetMeta) -> Result<SetResult> {
    let message = set.message;
    let no_color = message.get("color").is_none_or(Json::is_null)
        && message.get("color_temp").is_none_or(Json::is_null);
    if key == "brightness"
        && set.meta.state.get("color_mode") == Some(&json!(COLOR_TEMP))
        && no_color
    {
        let level = js::number(value);
        stored_brightness(&set.meta, Some(level));
        return Ok(SetResult {
            actions: vec![move_to_level(level)],
            state: Payload::from_iter([("brightness".to_string(), number_json(level))]),
        });
    }
    let color_temp = |level: f64, mireds: &Json| -> Result<SetResult> {
        let mut actions = color_temp_commands(js::number(mireds)).to_vec();
        actions.push(move_to_level(level));
        let new = Payload::from_iter([
            ("brightness".to_string(), number_json(level)),
            ("color_mode".to_string(), json!(COLOR_TEMP)),
            ("color_temp".to_string(), mireds.clone()),
        ]);
        Ok(SetResult {
            actions,
            state: synced(set, &new),
        })
    };
    if key == "brightness" && message.get("color_temp").is_some_and(Json::is_number) {
        let level = js::number(value);
        stored_brightness(&set.meta, Some(level));
        return color_temp(level, &message["color_temp"]);
    }
    if key == "color_temp" {
        assert_number(value, Some("color_temp"))?;
        return color_temp(
            or_100(stored_brightness(&set.meta, None).unwrap_or(0.0)),
            value,
        );
    }
    let (hue, saturation, brightness) = hsb(value, set)?;
    let mut p = vec![u8_of(hue), u8_of(saturation)];
    p.extend_from_slice(&[0, 0]);
    p.push(u8_of(brightness));
    stored_brightness(&set.meta, Some(brightness));
    let h = number_json(map(hue, (0.0, 254.0), (0.0, 360.0)));
    let s = number_json(map(saturation, (0.0, 254.0), (0.0, 100.0)));
    let new = Payload::from_iter([
        ("brightness".to_string(), number_json(brightness)),
        (
            "color".to_string(),
            json!({"h": h, "hue": h, "s": s, "saturation": s}),
        ),
        ("color_mode".to_string(), json!(HS)),
    ]);
    Ok(SetResult {
        actions: vec![
            command("lightingColorCtrl", TUYA_RGB_MODE, vec![1]),
            command(
                "lightingColorCtrl",
                TUYA_MOVE_TO_HUE_SATURATION_BRIGHTNESS,
                p,
            ),
        ],
        state: synced(set, &new),
    })
}

/// `tuya.tz.led_control`
pub fn tz_led_control() -> ToZigbee {
    ToZigbee {
        keys: vec!["brightness".into(), "color".into(), "color_temp".into()],
        options: vec![presets::color_sync()],
        set: Some(SetImpl::Native(Arc::new(led_control_set))),
        get: Some(GetImpl::Native(Arc::new(|_, _| {
            Ok(vec![read(
                "lightingColorCtrl",
                &[
                    "currentHue",
                    "currentSaturation",
                    "tuyaBrightness",
                    "tuyaRgbMode",
                    "colorTemperature",
                ],
            )])
        }))),
        ..Default::default()
    }
}
