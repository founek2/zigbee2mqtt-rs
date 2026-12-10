//! Covers and fans driven by genLevelCtrl / genOnOff: `fz.cover_position_via_brightness`,
//! `fz.cover_state_via_onoff`, `tz.cover_via_brightness`, `fz.fan_speed` and `tz.fan_speed`.

use std::sync::Arc;

use serde_json::{Value as Json, json};

use super::{cluster_command, fz, read};
use crate::exposes::presets;
use crate::extends::invert_cover;
use crate::light::map_number_range;
use crate::utils::{assert_number, assert_string, get_from_lookup};
use crate::{Payload, REPORT, SetResult, ToZigbee};
use protocol::js::buffer::{Endian, IntFormat, checked_int};
use protocol::js::{self, number_json};
use protocol::types::OpenClose;
use protocol::zcl::specific::{WithOptions, gen_level_ctrl};

/// `fz.cover_position_via_brightness`: `currentLevel` 0..255 as the position 0..100 and the state
/// (open when above 0), both inverted with `invert_cover`. A report without `currentLevel`
/// publishes a NaN position (`null`) and CLOSE, as herdsman's `Number(undefined)` does.
pub fn fz_cover_position_via_brightness() -> crate::FromZigbee {
    fz(
        "genLevelCtrl",
        REPORT,
        vec![presets::invert_cover()],
        Arc::new(|msg, meta| {
            let level = msg.data.get("currentLevel").map_or(f64::NAN, js::number);
            let mut position = map_number_range(level, 0.0, 255.0, 0.0, 100.0, 0);
            let invert = invert_cover(meta);
            if invert {
                position = 100.0 - position;
            }
            // `position > 0` is false for NaN either way
            let open = (position > 0.0) != invert;
            Some(Payload::from_iter([
                ("state".to_string(), OpenClose::closed(!open).into()),
                ("position".to_string(), number_json(position)),
            ]))
        }),
    )
}

/// `fz.cover_state_via_onoff`: `onOff` 1 is OPEN, anything else CLOSE.
pub fn fz_cover_state_via_onoff() -> crate::FromZigbee {
    fz(
        "genOnOff",
        REPORT,
        vec![],
        Arc::new(|msg, _| {
            let on_off = msg.data.get("onOff")?;
            let open = on_off.as_f64() == Some(1.0);
            Some(Payload::from_iter([(
                "state".to_string(),
                OpenClose::closed(!open).into(),
            )]))
        }),
    )
}

/// `tz.cover_via_brightness`: `position` (or `state` open / close, 100 / 0) as
/// `moveToLevelWithOnOff`, inverted by `invert_cover` XOR the definition's `cover_inverted`
/// (herdsman's `allEqual` for groups); `stop` is genLevelCtrl `stop` and changes no state.
pub fn tz_cover_via_brightness() -> ToZigbee {
    ToZigbee::new(["position", "state"])
        .on_set(|key, value, set| {
            let value = if value.is_number() {
                value.clone()
            } else {
                let lower = assert_string(value, Some(key))?.to_lowercase();
                if lower == "stop" {
                    let stop = gen_level_ctrl::Stop::default().with_options();
                    return Ok(SetResult {
                        actions: vec![cluster_command(stop)],
                        state: Payload::new(),
                    });
                }
                json!(get_from_lookup(
                    &Json::String(lower),
                    &[("open", 100), ("close", 0)]
                )?)
            };
            let invert = set.definition_flag(|f| f.cover_inverted) != invert_cover(&set.meta);
            let v = assert_number(&value, None)?;
            let position = if invert { 100.0 - v } else { v };
            // a position outside 0..100 is a level the uint8 can't hold: herdsman's RangeError
            let level = map_number_range(position, 0.0, 100.0, 0.0, 255.0, 0);
            let level = checked_int(&number_json(level), IntFormat::unsigned(1, Endian::Little))?;
            let command = gen_level_ctrl::MoveToLevelWithOnOff {
                level: u8::try_from(level)?,
                transtime: 0,
                ..Default::default()
            };
            Ok(SetResult {
                actions: vec![cluster_command(command.with_options())],
                state: Payload::from_iter([("position".to_string(), value)]),
            })
        })
        .on_get(|_, _| Ok(vec![read("genLevelCtrl", &["currentLevel"])]))
        .with_options(vec![presets::invert_cover()])
}

/// `fz.fan_speed`: `currentLevel` as `speed` (postfixed with the endpoint's name).
pub fn fz_fan_speed() -> crate::FromZigbee {
    fz(
        "genLevelCtrl",
        REPORT,
        vec![],
        Arc::new(|msg, meta| {
            let level = msg.data.get("currentLevel")?;
            Some(Payload::from_iter([(
                meta.postfix("speed", msg),
                level.clone(),
            )]))
        }),
    )
}

/// `tz.fan_speed`: `speed` as the level of `moveToLevel` (a uint8: herdsman's RangeError
/// outside it).
pub fn tz_fan_speed() -> ToZigbee {
    ToZigbee::new(["speed"])
        .on_set(|key, value, _| {
            assert_number(value, Some(key))?;
            let level = checked_int(value, IntFormat::unsigned(1, Endian::Little))?;
            let command = gen_level_ctrl::MoveToLevel {
                level: u8::try_from(level)?,
                transtime: 0,
                ..Default::default()
            };
            Ok(SetResult {
                actions: vec![cluster_command(command.with_options())],
                state: Payload::from_iter([("speed".to_string(), value.clone())]),
            })
        })
        .on_get(|_, _| Ok(vec![read("genLevelCtrl", &["currentLevel"])]))
}
