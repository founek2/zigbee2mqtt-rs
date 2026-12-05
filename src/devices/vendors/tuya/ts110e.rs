//! The TS110E dimmer converters (`tuya.fz.TS110E*`, `tuya.tz.TS110E_*`): brightness in the Tuya
//! attribute `0xF000` (0..1000), min / max brightness `0xFC03` / `0xFC04`, light / switch type
//! `0xFC02`, and `moveToLevelTuya`.

use std::sync::Arc;

use anyhow::{Result, anyhow};
use serde_json::{Value as Json, json};

use crate::devices::converters::{command, fz, named_command, on_off_set, read};
use crate::devices::light::map_number_range;
use crate::devices::utils::{assert_string, to_number};
use crate::devices::{
    Action, FromZigbee, GetImpl, Meta, Payload, REPORT, SetImpl, SetResult, ToZigbee, ZclAction,
    number_json,
};
use crate::protocol::zcl::dt;

const BRIGHTNESS: &str = "61440";
const MIN_BRIGHTNESS: &str = "64515";
const MAX_BRIGHTNESS: &str = "64516";
const TYPE: &str = "64514";
/// genLevelCtrl `moveToLevelTuya` (`level`, `transtime`: uint16)
const MOVE_TO_LEVEL_TUYA: u8 = 0xf0;
const LIGHT_TYPES: [&str; 3] = ["led", "incandescent", "halogen"];
const SWITCH_TYPES: [&str; 3] = ["momentary", "toggle", "state"];

fn range(v: &Json, from: (f64, f64), to: (f64, f64)) -> Option<Json> {
    let v = v.as_f64()?;
    Some(number_json(map_number_range(
        v, from.0, from.1, to.0, to.1, 0,
    )))
}

/// `tuya.fz.TS110E`: min / max brightness, and the brightness (postfixed).
pub fn fz_ts110e() -> FromZigbee {
    fz(
        "genLevelCtrl",
        REPORT,
        vec![],
        Arc::new(|msg, meta| {
            let d = &msg.data;
            let mut p = Payload::new();
            if let Some(v) = d
                .get(MIN_BRIGHTNESS)
                .and_then(|v| range(v, (0.0, 1000.0), (1.0, 255.0)))
            {
                p.insert("min_brightness".into(), v);
            }
            if let Some(v) = d
                .get(MAX_BRIGHTNESS)
                .and_then(|v| range(v, (0.0, 1000.0), (1.0, 255.0)))
            {
                p.insert("max_brightness".into(), v);
            }
            if let Some(v) = d
                .get(BRIGHTNESS)
                .and_then(|v| range(v, (0.0, 1000.0), (0.0, 255.0)))
            {
                p.insert(meta.postfix("brightness", msg), v);
            }
            Some(p)
        }),
    )
}

/// `tuya.fz.TS110E_light_type` / `TS110E_switch_type` (postfixed): attribute `0xFC02`.
fn fz_type(key: &'static str, names: [&'static str; 3], postfix: bool) -> FromZigbee {
    fz(
        "genLevelCtrl",
        REPORT,
        vec![],
        Arc::new(move |msg, meta| {
            let mut p = Payload::new();
            if let Some(v) = msg.data.get(TYPE) {
                let property = if postfix {
                    meta.postfix(key, msg)
                } else {
                    key.to_string()
                };
                // `lookup[value]`: undefined for an unknown value
                let name = v
                    .as_u64()
                    .and_then(|i| names.get(usize::try_from(i).ok()?))
                    .map_or(Json::Null, |n| json!(n));
                p.insert(property, name);
            }
            Some(p)
        }),
    )
}

pub fn fz_ts110e_light_type() -> FromZigbee {
    fz_type("light_type", LIGHT_TYPES, false)
}

pub fn fz_ts110e_switch_type() -> FromZigbee {
    fz_type("switch_type", SWITCH_TYPES, true)
}

/// herdsman's `entity.ID`: the endpoint addressed, the first one without an endpoint name.
fn endpoint_id(meta: &Meta) -> u8 {
    meta.endpoint_name
        .and_then(|n| meta.endpoints.id_of(Some(meta.device), n))
        .or_else(|| meta.device.ep_list.first().copied())
        .unwrap_or(1)
}

fn onoff_brightness_set(meta: &Meta) -> Result<SetResult> {
    let message = meta.message;
    let state = meta.state;
    let id = endpoint_id(meta);
    let postfixed = |prefix: &str, plain: &str| {
        if state.keys().any(|k| k.starts_with(prefix)) {
            format!("{prefix}{id}")
        } else {
            plain.to_string()
        }
    };
    let (brightness_key, state_key) = (
        postfixed("brightness_l", "brightness"),
        postfixed("state_l", "state"),
    );
    let wanted_state = message.get("state").filter(|v| !v.is_null());
    let brightness = message.get("brightness").filter(|v| !v.is_null());
    if wanted_state == Some(&json!("OFF")) || (wanted_state.is_some() && brightness.is_none()) {
        return on_off_set(wanted_state, meta);
    }
    let Some(brightness) = brightness else {
        return Ok(SetResult::default());
    };
    let brightness = to_number(brightness, Some("brightness"))?;
    let current = to_number(
        state.get(&brightness_key).unwrap_or(&Json::Null),
        Some("brightness"),
    )?;
    // at most 1 off: a rounding / float precision issue
    let unchanged =
        (map_number_range(brightness, 0.0, 254.0, 0.0, 254.0, 0) - current).abs() <= 1.0;
    let action = if state.get(&state_key) == Some(&json!("OFF")) && unchanged {
        // moveToLevelTuya doesn't turn it on when the brightness is unchanged
        named_command("genOnOff", "on", Json::Null)?
    } else {
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "the uint16 level parameter, saturating like the ZCL encoder"
        )]
        let level = map_number_range(brightness, 0.0, 254.0, 0.0, 1000.0, 0) as u16;
        let mut payload = level.to_le_bytes().to_vec();
        payload.extend_from_slice(&100u16.to_le_bytes());
        command("genLevelCtrl", MOVE_TO_LEVEL_TUYA, payload)
    };
    Ok(SetResult {
        actions: vec![action],
        state: Payload::from_iter([
            ("state".to_string(), json!("ON")),
            ("brightness".to_string(), number_json(brightness)),
        ]),
    })
}

/// `tuya.tz.TS110E_onoff_brightness`
pub fn tz_ts110e_onoff_brightness() -> ToZigbee {
    ToZigbee {
        keys: vec!["state".into(), "brightness".into()],
        set: Some(SetImpl::Native(Arc::new(|_, _, meta| {
            onoff_brightness_set(meta)
        }))),
        get: Some(GetImpl::Native(Arc::new(|key, _| {
            Ok(match key {
                "state" => vec![read("genOnOff", &["onOff"])],
                "brightness" => vec![read("genLevelCtrl", &[BRIGHTNESS])],
                _ => vec![],
            })
        }))),
        ..Default::default()
    }
}

fn typed_write(attribute: &str, data_type: u8, value: Json) -> Action {
    Action::Zcl(ZclAction::write(
        "genLevelCtrl",
        vec![(attribute.into(), Some(data_type), value)],
    ))
}

fn options_set(key: &str, value: &Json) -> Result<Vec<Action>> {
    Ok(vec![match key {
        "min_brightness" | "max_brightness" => {
            let attribute = if key == "min_brightness" {
                MIN_BRIGHTNESS
            } else {
                MAX_BRIGHTNESS
            };
            let v = to_number(value, Some(key))?;
            typed_write(
                attribute,
                dt::UINT16,
                number_json(map_number_range(v, 1.0, 255.0, 0.0, 1000.0, 0)),
            )
        }
        _ => {
            let s = assert_string(value, Some("light_type/switch_type"))?;
            let names = if key == "light_type" {
                LIGHT_TYPES
            } else {
                SWITCH_TYPES
            };
            let index = names
                .iter()
                .position(|n| *n == s)
                .ok_or_else(|| anyhow!("{key} '{s}' is not one of {names:?}"))?;
            typed_write(TYPE, dt::UINT8, json!(index))
        }
    }])
}

/// `tuya.tz.TS110E_options`: min / max brightness, light / switch type.
pub fn tz_ts110e_options() -> ToZigbee {
    ToZigbee {
        keys: [
            "min_brightness",
            "max_brightness",
            "light_type",
            "switch_type",
        ]
        .map(String::from)
        .to_vec(),
        set: Some(SetImpl::Native(Arc::new(|key, value, _| {
            Ok(SetResult {
                actions: options_set(key, value)?,
                state: Payload::from_iter([(key.to_string(), value.clone())]),
            })
        }))),
        get: Some(GetImpl::Native(Arc::new(|key, _| {
            let attribute = match key {
                "min_brightness" => MIN_BRIGHTNESS,
                "max_brightness" => MAX_BRIGHTNESS,
                _ => TYPE,
            };
            Ok(vec![read("genLevelCtrl", &[attribute])])
        }))),
        ..Default::default()
    }
}

/// `tuya.tz.TS110E_light_onoff_brightness`: `tz.light_onoff_brightness`, preceded by an On
/// when turning on (the device doesn't turn off by a press after only moveToLevelWithOnOff).
pub fn tz_ts110e_light_onoff_brightness() -> ToZigbee {
    let mut tz = crate::devices::light::tz_light_onoff_brightness(Default::default(), false);
    let Some(SetImpl::Native(inner)) = tz.set.take() else {
        unreachable!("tz.light_onoff_brightness is native");
    };
    tz.set = Some(SetImpl::Native(Arc::new(move |key, value, meta| {
        let message = meta.message;
        let turn_on = message.get("state") == Some(&json!("ON"))
            || message
                .get("brightness")
                .and_then(Json::as_f64)
                .is_some_and(|b| b > 1.0);
        let mut result = inner(key, value, meta)?;
        if turn_on {
            result
                .actions
                .insert(0, named_command("genOnOff", "on", Json::Null)?);
        }
        Ok(result)
    })));
    tz
}
