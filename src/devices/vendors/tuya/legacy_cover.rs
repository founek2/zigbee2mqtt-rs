//! herdsman's legacy Tuya datapoint cover converters (`legacy.fromZigbee.tuya_cover`,
//! `legacy.toZigbee.tuya_cover_control` / `tuya_cover_options`): position on datapoint 2 (moving)
//! and 3 (arrived), open / close / stop on datapoint 1, motor direction 5, motor speed 105.

use std::sync::Arc;

use anyhow::{Result, bail};
use serde_json::{Value as Json, json};

use super::datapoints::{data_value, send_datapoint};
use super::{CLUSTER, dp_type};
use crate::devices::converters::{fz, publish_after};
use crate::devices::exposes::presets;
use crate::devices::extends::invert_cover;
use crate::devices::utils::assert_string;
use crate::devices::{
    Action, Extend, Meta, Payload, RespondImpl, Responder, SetImpl, SetResult, ToZigbee,
    ZclMessage, command_types,
};
use crate::js;

const STATE: u8 = 1;
const POSITION: u8 = 2;
const ARRIVED: u8 = 3;
/// Set as the motor direction, reported as a manual change (`coverChange`).
const MOTOR_DIRECTION: u8 = 5;
/// Returned by configuration set.
const CONFIG: u8 = 7;
const SPEED: u8 = 105;

/// `coverPositionInvert`: covers reporting reversed positions.
const POSITION_INVERTED: [&str; 7] = [
    "_TZE200_wmcdj3aq",
    "_TZE200_nogaemzt",
    "_TZE200_xuzcvlku",
    "_TZE200_xaabybja",
    "_TZE200_rmymn92d",
    "_TZE200_gubdgai2",
    "_TZE200_r0jdjrvi",
];

/// `getCoverStateEnums`: the `[close, open, stop]` enums (`coverStateOverride`, else 2, 0, 1).
fn state_enums(manufacturer: Option<&str>) -> [u8; 3] {
    match manufacturer {
        Some("_TZE200_rddyvrci") => [1, 2, 0],
        Some("_TZE200_wmcdj3aq" | "_TZE200_cowvfni3" | "_TYST11_cowvfni3") => [0, 2, 1],
        _ => [2, 0, 1],
    }
}

/// `isCoverInverted(manufacturerName) ? !invert_cover : invert_cover`
fn inverted(meta: &Meta) -> bool {
    let listed = meta
        .device
        .manuf_name
        .as_deref()
        .is_some_and(|m| POSITION_INVERTED.contains(&m));
    listed != invert_cover(meta)
}

fn dp_values(msg: &ZclMessage) -> impl Iterator<Item = &Json> {
    msg.data
        .get("dpValues")
        .and_then(Json::as_array)
        .into_iter()
        .flatten()
}

fn dp_of(dp_value: &Json) -> Option<u8> {
    dp_value["dp"].as_u64().and_then(|d| u8::try_from(d).ok())
}

/// `legacy.fromZigbee.tuya_cover`
fn from_datapoints(msg: &ZclMessage, meta: &Meta) -> Option<Payload> {
    let mut result = Payload::new();
    for dp_value in dp_values(msg) {
        let value = data_value(dp_value);
        match dp_of(dp_value) {
            Some(dp @ (POSITION | ARRIVED)) => {
                let raw = js::to_int32(js::number(&value)) & 0xff;
                let position = if inverted(meta) { 100 - raw } else { raw };
                result.insert("running".into(), json!(dp != ARRIVED));
                // not calibrated yet: no position
                if (0..=100).contains(&position) {
                    result.insert("position".into(), json!(position));
                    let state = if position == 0 { "CLOSE" } else { "OPEN" };
                    result.insert("state".into(), json!(state));
                }
            }
            Some(SPEED) => {
                result.insert("motor_speed".into(), value);
            }
            // state, manual change and config replies are unreliable between covers
            Some(STATE | MOTOR_DIRECTION | CONFIG) => {}
            dp => tracing::debug!("Unrecognized DP #{dp:?}: {dp_value}"),
        }
    }
    Some(result)
}

/// Not all covers report arrival: `running: false` 3 seconds after the last moving report.
fn running_timer(msg: &ZclMessage) -> Vec<Action> {
    let key = format!("running_timer_{}", msg.endpoint);
    let stopped = Payload::from_iter([("running".into(), json!(false))]);
    dp_values(msg)
        .filter_map(dp_of)
        .filter(|dp| matches!(*dp, POSITION | ARRIVED))
        .flat_map(|dp| {
            let secs = if dp == POSITION { 3.0 } else { 0.0 };
            publish_after(key.clone(), secs, stopped.clone())
        })
        .collect()
}

/// `legacy.toZigbee.tuya_cover_control`
fn control(key: &str, value: &Json, meta: &Meta) -> Result<SetResult> {
    let action = if key == "position" {
        let position = js::number(value);
        if !(0.0..=100.0).contains(&position) {
            bail!("Tuya_cover_control: Curtain motor position is out of range");
        }
        let position = if inverted(meta) {
            100.0 - position
        } else {
            position
        };
        send_datapoint(POSITION, dp_type::VALUE, &json!(position))?
    } else {
        let [close, open, stop] = state_enums(meta.device.manuf_name.as_deref());
        let command = match assert_string(value, Some(key))?.to_lowercase().as_str() {
            "close" => close,
            "open" => open,
            "stop" => stop,
            _ => bail!("Tuya_cover_control: Invalid command received"),
        };
        send_datapoint(STATE, dp_type::ENUM, &json!(command))?
    };
    Ok(SetResult {
        actions: vec![action],
        state: Payload::new(),
    })
}

/// `legacy.toZigbee.tuya_cover_options`: `{reverse_direction, motor_speed}`
fn options(value: &Json) -> Result<SetResult> {
    let mut actions = vec![];
    if let Some(reverse) = value.get("reverse_direction").filter(|v| !v.is_null()) {
        let direction = u8::from(js::truthy(reverse));
        actions.push(send_datapoint(
            MOTOR_DIRECTION,
            dp_type::ENUM,
            &json!(direction),
        )?);
    }
    if let Some(speed) = value.get("motor_speed").filter(|v| !v.is_null()) {
        let speed = js::number(speed);
        if !(0.0..=255.0).contains(&speed) {
            bail!("Tuya_cover_control: Motor speed is out of range");
        }
        actions.push(send_datapoint(SPEED, dp_type::VALUE, &json!(speed))?);
    }
    Ok(SetResult {
        actions,
        state: Payload::new(),
    })
}

/// `fromZigbee: [legacy.fromZigbee.tuya_cover]`, `toZigbee: [legacy.toZigbee.tuya_cover_control,
/// legacy.toZigbee.tuya_cover_options]`
pub fn legacy_cover() -> Extend {
    let types = command_types(["dataReport", "dataResponse"]);
    Extend {
        from_zigbee: vec![fz(
            CLUSTER,
            types.clone(),
            vec![presets::invert_cover()],
            Arc::new(from_datapoints),
        )],
        responders: vec![Responder {
            cluster: CLUSTER.into(),
            types: types.to_vec(),
            respond: RespondImpl::Native(Arc::new(|msg, _| running_timer(msg))),
        }],
        to_zigbee: vec![
            ToZigbee {
                keys: vec!["state".into(), "position".into()],
                options: vec![presets::invert_cover()],
                set: Some(SetImpl::Native(Arc::new(|key, value, set| {
                    control(key, value, &set.meta)
                }))),
                ..Default::default()
            },
            ToZigbee {
                keys: vec!["options".into()],
                set: Some(SetImpl::Native(Arc::new(|_, value, _| options(value)))),
                ..Default::default()
            },
        ],
        ..Default::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn state_enums_follow_cover_state_override() {
        assert_eq!(state_enums(Some("_TZE200_rddyvrci")), [1, 2, 0]);
        assert_eq!(state_enums(Some("_TYST11_cowvfni3")), [0, 2, 1]);
        assert_eq!(state_enums(Some("_TZE200_5zbp6j0u")), [2, 0, 1]);
    }
}
