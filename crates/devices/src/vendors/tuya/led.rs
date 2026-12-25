//! Tuya LED controllers: `tuya.fz.led_controller`, `tuya.tz.led_controller` (TYZS1L) and
//! `tuya.tz.led_control` (TS0505A_led): hue / saturation, color temperature and the Tuya
//! brightness / RGB mode attributes of lightingColorCtrl.

use std::sync::Arc;

use anyhow::{Result, anyhow};
use serde_json::{Value as Json, json};

use crate::converters::{cluster_command, command, fz, read};
use crate::exposes::presets;
use crate::light::{
    ColorMode, ColorState, cached_color_temp_range, color_temp_range, map_number_range,
};
use crate::utils::{assert_number, assert_object, assert_string};
use crate::{
    Action, Fields, FromZigbee, Meta, Payload, PayloadExt, REPORT, SetMeta, SetResult, ToZigbee,
    number_json,
};
use protocol::js::{
    self,
    buffer::{self, Endian, IntFormat},
};
use protocol::types::OnOff;
use protocol::zcl::specific::{WithOptions, gen_level_ctrl, gen_on_off, lighting_color_ctrl};

/// `constants.colorModeLookup`
pub(super) const HS: &str = "hs";
pub(super) const COLOR_TEMP: &str = "color_temp";
pub(super) const TUYA_RGB_MODE: u8 = 0xf0;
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
            let mut new = ColorState::of(&result);
            // herdsman's `color` is there even when the message has none: without a known mode
            // that makes it "xy"
            if new.mode.is_none() && ColorState::of(meta.state).mode.is_none() && new.hue.is_none()
            {
                new.mode = Some(ColorMode::Xy);
            }
            result.extend(sync_color(
                &result,
                new,
                meta,
                cached_color_temp_range(meta, Some(msg.endpoint)),
            ));
            Some(result)
        }),
    )
}

/// `tuya.tz.led_controller`: on (move to level 255 with on/off) / off (off with effect), hue
/// and saturation.
pub fn tz_led_controller() -> ToZigbee {
    ToZigbee::new(["state", "color"])
        .on_set(|key, value, _| {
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
            assert_object(value, None)?;
            let num = |k: &str| value.get(k).map_or(f64::NAN, js::number);
            let hue = map(num("h"), (0.0, 360.0), (0.0, 254.0));
            let saturation = map(num("s"), (0.0, 100.0), (0.0, 254.0));
            Ok(SetResult {
                actions: vec![
                    sent_or_fail(u8_of(hue).map(|hue| {
                        cluster_command(
                            lighting_color_ctrl::MoveToHue {
                                hue,
                                direction: 0,
                                transtime: 0,
                                ..Default::default()
                            }
                            .with_options(),
                        )
                    })),
                    sent_or_fail(u8_of(saturation).map(|saturation| {
                        cluster_command(
                            lighting_color_ctrl::MoveToSaturation {
                                saturation,
                                transtime: 0,
                                ..Default::default()
                            }
                            .with_options(),
                        )
                    })),
                ],
                state: Payload::new(),
            })
        })
        .on_get(|key, _| {
            Ok(match key {
                "state" => vec![read("genOnOff", &["onOff"])],
                _ => vec![read(
                    "lightingColorCtrl",
                    &["currentHue", "currentSaturation"],
                )],
            })
        })
}

/// A uint8 command parameter as Node writes it when herdsman encodes the frame: the integer part
/// (NaN is 0), Node's `RangeError` outside 0..255.
pub(super) fn u8_of(v: f64) -> Result<u8> {
    let [b] = uint_bytes(v)?;
    Ok(b)
}

/// [`u8_of`] of a uint16 parameter.
pub(super) fn u16_of(v: f64) -> Result<u16> {
    Ok(u16::from_le_bytes(uint_bytes(v)?))
}

fn uint_bytes<const N: usize>(v: f64) -> Result<[u8; N]> {
    let bytes = buffer::number_bytes(v, IntFormat::unsigned(N, Endian::Little))?;
    bytes.try_into().map_err(|_| anyhow!("{N} bytes"))
}

/// A command with a parameter Node refuses fails where it is sent: herdsman throws when it
/// encodes the frame, after the commands before it went out.
pub(super) fn sent_or_fail(command: Result<Action>) -> Action {
    command.unwrap_or_else(|e| Action::Fail(e.to_string()))
}

/// moveToLevel (level, transtime 0, options)
fn move_to_level(level: f64) -> Action {
    sent_or_fail(u8_of(level).map(|level| {
        cluster_command(
            gen_level_ctrl::MoveToLevel {
                level,
                transtime: 0,
                ..Default::default()
            }
            .with_options(),
        )
    }))
}

/// tuyaRgbMode `enable` then moveToColorTemp (mireds 500..154 mapped to 0..254, unless
/// `in_mireds`: `meta.tuyaColorTempInMireds`)
fn color_temp_commands(mireds: f64, in_mireds: bool) -> [Action; 2] {
    let colortemp = if in_mireds {
        mireds
    } else {
        map(mireds, (500.0, 154.0), (0.0, 254.0))
    };
    [
        command("lightingColorCtrl", TUYA_RGB_MODE, vec![0]),
        sent_or_fail(u16_of(colortemp).map(|colortemp| {
            cluster_command(
                lighting_color_ctrl::MoveToColorTemp {
                    colortemp,
                    transtime: 0,
                    ..Default::default()
                }
                .with_options(),
            )
        })),
    ]
}

/// `globalStore` `brightness` of the device
fn stored_brightness(meta: &Meta, set: Option<f64>) -> Option<f64> {
    meta.store.with(
        meta.device.ieee_addr,
        "tuya_led_brightness",
        |b: &mut Option<f64>| {
            if set.is_some() {
                *b = set;
            }
            *b
        },
    )
}

/// `libColor.syncColorState(new, ..)` with the colors of `new` as `color`: only the color
/// properties. With `color_sync: false` they are copied as they are, `h` and `s` included.
fn sync_color(
    new: &Payload,
    color: ColorState,
    meta: &Meta,
    range: (Option<f64>, Option<f64>),
) -> Payload {
    if meta.options.get_bool("color_sync").unwrap_or(true) {
        return color.synced(meta.state, range, meta.options);
    }
    ["color_mode", "color", "color_temp"]
        .into_iter()
        .filter_map(|k| Some((k.to_string(), new.get(k)?.clone())))
        .collect()
}

/// The state `led_control` returns: what `syncColorState` gives, so not the brightness.
pub(super) fn synced(set: &SetMeta, new: &Payload) -> Payload {
    let color = ColorState::of(new);
    sync_color(new, color, &set.meta, color_temp_range(set))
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
        let in_mireds = set.definition_flag(|f| f.tuya_color_temp_in_mireds);
        let mut actions = color_temp_commands(js::number(mireds), in_mireds).to_vec();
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
    let hsb = (|| -> Result<Action> {
        let p = vec![u8_of(hue)?, u8_of(saturation)?, 0, 0, u8_of(brightness)?];
        let id = TUYA_MOVE_TO_HUE_SATURATION_BRIGHTNESS;
        Ok(command("lightingColorCtrl", id, p))
    })();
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
            sent_or_fail(hsb),
        ],
        state: synced(set, &new),
    })
}

/// `tuya.tz.led_control`
pub fn tz_led_control() -> ToZigbee {
    ToZigbee::new(["brightness", "color", "color_temp"])
        .on_set(led_control_set)
        .on_get(|_, _| {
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
        })
        .with_options(vec![presets::color_sync()])
}
