//! `inchingSwitch` of `tuyaOnOff`: turn off automatically after a delay, per channel
//! (manuSpecificTuya4 `inching` / `setInchingSwitch`, base64 strings of 3 bytes per channel).

use std::sync::Arc;

use serde_json::{Map, Value as Json, json};

use super::decoders::{base64, base64_decode};
use crate::devices::converters::fz;
use crate::devices::exposes::{Expose, access};
use crate::devices::{
    Action, FromZigbee, Payload, REPORT, SetImpl, SetResult, ToZigbee, ZclAction,
};

const CLUSTER: &str = "manuSpecificTuya4";
/// `setInchingSwitch`
const SET_INCHING_SWITCH: u8 = 0xfb;

/// `tuyaExposes.inchingSwitch(quantity)`
pub(super) fn expose(quantity: usize) -> Expose {
    let mut x = Expose::composite("inching_control_set", "inching_control_set", access::SET).with_description(
        "Device Inching function Settings. The device will automatically turn off after each turn on for a specified period of time.",
    );
    for i in 1..=quantity {
        x = x
            .with_feature(
                Expose::binary(
                    "inching_control",
                    access::SET,
                    json!("ENABLE"),
                    json!("DISABLE"),
                )
                .with_description(&format!(
                    "Enable/disable inching function for endpoint {i}."
                ))
                .with_label(&format!("Inching for Endpoint {i}"))
                .with_property(&format!("inching_control_{i}")),
            )
            .with_feature(
                Expose::numeric("inching_time", access::SET)
                    .with_description(&format!(
                        "Delay time for executing a inching action for endpoint {i}."
                    ))
                    .with_label(&format!("Inching time for endpoint {i}"))
                    .with_property(&format!("inching_time_{i}"))
                    .with_unit("seconds")
                    .with_value_min(json!(1))
                    .with_value_max(json!(65535))
                    .with_value_step(json!(1)),
            );
    }
    x
}

/// `tuya.fz.inchingSwitch`
pub(super) fn from_zigbee() -> FromZigbee {
    fz(
        CLUSTER,
        REPORT,
        vec![],
        Arc::new(|msg, _| {
            let v = msg.data.get("inching")?.as_str()?;
            Some(Payload::from_iter([(
                "inching_control_set".to_string(),
                Json::Object(decode(v)),
            )]))
        }),
    )
}

/// `tuya.tz.inchingSwitch`: the command goes to endpoint 1.
pub(super) fn to_zigbee() -> ToZigbee {
    ToZigbee {
        keys: vec!["inching_control_set".into()],
        set: Some(SetImpl::Native(Arc::new(|key, value, _| {
            Ok(SetResult {
                actions: vec![Action::Zcl(ZclAction::Command {
                    endpoint: Some(1),
                    cluster: CLUSTER.into(),
                    command: SET_INCHING_SWITCH,
                    cluster_specific: true,
                    // `Buffer.from(base64String)`: the characters of the base64 text
                    payload: encode(value).into_bytes(),
                    manufacturer_code: None,
                    disable_response: false,
                })],
                state: Payload::from_iter([(key.to_string(), value.clone())]),
            })
        }))),
        ..Default::default()
    }
}

/// `valueConverter.inchingSwitch.to`: 3 bytes per configured channel (1..6).
fn encode(value: &Json) -> String {
    let mut result = String::new();
    for i in 1..=6u32 {
        let (Some(control), Some(time)) = (
            value.get(format!("inching_control_{i}")),
            value.get(format!("inching_time_{i}")),
        ) else {
            continue;
        };
        let mut state = u32::from(control.as_str() == Some("ENABLE"));
        if i != 1 {
            // from the second channel on, the base is 2 ^ (channel - 1)
            state += 2u32.pow(i - 1);
        }
        let secs = parse_int(time);
        let bytes = [
            state.to_le_bytes()[0],
            (secs >> 8).to_le_bytes()[0],
            secs.rem_euclid(256).to_le_bytes()[0],
        ];
        result.push_str(&base64(&bytes));
    }
    result
}

/// `Number.parseInt(String(v), 10)` (NaN as 0, as `Buffer.from` stores it).
fn parse_int(v: &Json) -> i64 {
    let s = match v {
        Json::String(s) => s.clone(),
        other => other.to_string(),
    };
    let s = s.trim_start();
    let end = s
        .char_indices()
        .find(|(i, c)| !(c.is_ascii_digit() || (*i == 0 && (*c == '-' || *c == '+'))))
        .map_or(s.len(), |(i, _)| i);
    s[..end].parse().unwrap_or(0)
}

/// `valueConverter.inchingSwitch.from`: 4 base64 characters per channel.
fn decode(v: &str) -> Map<String, Json> {
    let mut data = Map::new();
    let chars: Vec<char> = v.chars().collect();
    for chunk in chars.chunks(4) {
        let b = base64_decode(&chunk.iter().collect::<String>());
        let Some(&first) = b.first() else {
            continue;
        };
        let high = i64::from(b.get(1).copied().unwrap_or(0)) << 8;
        // a missing low byte makes herdsman's sum NaN (null)
        let time = b
            .get(2)
            .map_or(Json::Null, |low| json!(high + i64::from(*low)));
        let (channel, enabled) = match first {
            0 | 1 => (1, first == 1),
            _ => (first.ilog2() + 1, first % 2 == 1),
        };
        data.insert(
            format!("inching_control_{channel}"),
            json!(if enabled { "ENABLE" } else { "DISABLE" }),
        );
        data.insert(format!("inching_time_{channel}"), time);
    }
    data
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inching_round_trip() {
        let v = json!({"inching_control_1": "ENABLE", "inching_time_1": 10, "inching_control_2": "DISABLE", "inching_time_2": "300"});
        // channel 1 enabled: [1, 0, 10]; channel 2 disabled: [2, 1, 44]
        assert_eq!(encode(&v), "AQAKAgEs");
        assert_eq!(
            Json::Object(decode("AQAKAgEs")),
            json!({"inching_control_1": "ENABLE", "inching_time_1": 10, "inching_control_2": "DISABLE", "inching_time_2": 300})
        );
    }
}
