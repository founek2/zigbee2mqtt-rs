//! `remoteAttributeLinkage` (0x601e, an ARRAY of UINT8 TLVs after a `[count, _, _]` header):
//! TRV-ZBT keeps the thermostat linkage in TLV type 2 (`trvzbtRemoteTemperatureLinkage`),
//! TP-WGZBA and TRV-ZBL the external temperature source in type 1 (`remoteTemperatureSource`).

use std::sync::Arc;

use anyhow::{Result, bail};
use serde_json::{Value as Json, json};

use crate::devices::exposes::{Expose, access};
use crate::devices::{Action, Extend, NativeSet, Payload, SetResult, ZclAction, precision_round};
use crate::js;
use crate::protocol::zcl::dt;

use super::{Panel, array_bytes, converter, fz_attribute, get_read, state};

const ATTRIBUTE: &str = "remoteAttributeLinkage";
const LINKAGE_KEY: &str = "remote_temperature_linkage";
const SETPOINT_KEY: &str = "remote_setpoint_temperature";
const SELECT_KEY: &str = "temperature_sensor_select";
const INPUT_KEY: &str = "external_temperature_input";
/// `sonoffTemperatureSensorSelectLookup`
const SELECTS: [&str; 3] = [
    "local_temperature",
    "remote_temperature",
    "remote_source_offline",
];

fn i16_at(data: &[u8]) -> f64 {
    f64::from(i16::from_le_bytes([data[1], data[2]]))
}

/// `[1, 1, 0, type, 3, status, value i16 LE]`, written as an ARRAY of UINT8.
fn write_tlv(cluster: &str, kind: u8, status: u8, value: f64) -> Action {
    #[expect(
        clippy::cast_possible_truncation,
        reason = "Buffer.writeInt16LE of a range checked value"
    )]
    let raw = js::math_round(value * 100.0) as i16;
    let mut elements = vec![0x01, 0x01, 0x00, kind, 0x03, status];
    elements.extend(raw.to_le_bytes());
    let array = json!({"elementType": dt::UINT8, "elements": elements});
    Action::Zcl(ZclAction::write(
        cluster,
        vec![("24606".into(), Some(dt::ARRAY), array)],
    ))
}

/// `parseSonoffTrvzbtRemoteTemperatureLinkage`
fn parse_linkage(value: &Json) -> Option<Payload> {
    let bytes = array_bytes(value)?;
    if bytes.len() < 3 {
        return None;
    }
    // herdsman stops (publishing nothing) at a TLV running past the end
    let count = usize::from(bytes[0]);
    let mut offset = 3;
    for _ in 0..count {
        if offset + 1 >= bytes.len() {
            break;
        }
        let (kind, len) = (bytes[offset], usize::from(bytes[offset + 1]));
        offset += 2;
        let data = bytes.get(offset..offset + len)?;
        offset += len;
        if kind != 0x02 || len != 0x03 {
            continue;
        }
        let status = data[0];
        if status > 0x03 {
            return None;
        }
        let on = status == 0x01 || status == 0x03;
        return Some(Payload::from_iter([
            (
                LINKAGE_KEY.to_string(),
                json!(if on { "ON" } else { "OFF" }),
            ),
            (
                SETPOINT_KEY.to_string(),
                crate::devices::number_json(i16_at(data) / 100.0),
            ),
        ]));
    }
    None
}

fn is_setpoint(v: Option<&Json>) -> Option<f64> {
    v.and_then(Json::as_f64)
        .filter(|t| (5.0..=30.0).contains(t))
}

fn assert_linkage<'a>(value: &'a Json, key: &str) -> Result<&'a str> {
    match value.as_str() {
        Some(v @ ("ON" | "OFF")) => Ok(v),
        _ => bail!(
            "Invalid {key}: expected ON or OFF, got {}",
            js::string(value)
        ),
    }
}

/// `sonoffExtend.trvzbtRemoteTemperatureLinkage()`
pub fn remote_temperature_linkage() -> Extend {
    let cluster = Panel::TrvZbt.cluster();
    let set_linkage: NativeSet = Arc::new(move |key, value, set| {
        let linkage = assert_linkage(value, key)?;
        let mut actions = vec![];
        if linkage == "OFF" {
            let given = set.message.get(SETPOINT_KEY).filter(|v| !v.is_null());
            let temperature =
                is_setpoint(given.or(set.meta.state.get(SETPOINT_KEY))).unwrap_or(0.0);
            actions.push(write_tlv(cluster, 0x02, 0x00, temperature));
        }
        Ok(SetResult {
            actions,
            state: state(key, json!(linkage)),
        })
    });
    let set_setpoint: NativeSet = Arc::new(move |key, value, set| {
        let Some(temperature) = is_setpoint(Some(value)) else {
            bail!(
                "Invalid {key}: expected number between 5-30 °C (inclusive), got {}",
                js::string(value)
            );
        };
        let given = set.message.get(LINKAGE_KEY).filter(|v| !v.is_null());
        let linkage = match given.or(set.meta.state.get(LINKAGE_KEY)) {
            None => "OFF",
            Some(v) => assert_linkage(v, LINKAGE_KEY)?,
        };
        let mut actions = vec![];
        if linkage == "ON" {
            actions.push(write_tlv(cluster, 0x02, 0x01, temperature));
        }
        Ok(SetResult {
            actions,
            state: state(key, value.clone()),
        })
    });
    let get = || Some(get_read(cluster, &[ATTRIBUTE]));
    Extend {
        exposes: vec![
            Expose::binary(LINKAGE_KEY, access::ALL, json!("ON"), json!("OFF"))
                .with_label("Thermostat Linkage")
                .with_category("config")
                .with_description(
                    "Enables or disables target temperature linkage with the thermostat.",
                ),
            Expose::numeric(SETPOINT_KEY, access::ALL)
                .with_label("Thermostat Linkage Target Temperature")
                .with_value_min(json!(5))
                .with_value_max(json!(30))
                .with_value_step(json!(0.5))
                .with_unit("°C")
                .with_category("config")
                .with_description(
                    "Target temperature received from the thermostat while linkage is enabled.",
                ),
        ],
        from_zigbee: vec![fz_attribute(cluster, ATTRIBUTE, parse_linkage)],
        to_zigbee: vec![
            converter(&[LINKAGE_KEY], Some(set_linkage), get()),
            converter(&[SETPOINT_KEY], Some(set_setpoint), get()),
        ],
        ..Default::default()
    }
}

/// `getSonoffTemperatureSensorSelect`: 3 (the sensor is back) counts as remote.
pub(super) fn sensor_select(status: u8) -> Option<&'static str> {
    match status {
        0 => Some("local_temperature"),
        1 | 3 => Some("remote_temperature"),
        2 => Some("remote_source_offline"),
        _ => None,
    }
}

/// `parseSonoffTpWgzbaRemoteAttributeLinkage`
fn parse_source(value: &Json) -> Option<Payload> {
    let bytes = array_bytes(value)?;
    let no_config = bytes.len() >= 3 && bytes[0] == 0 && bytes[3..].iter().all(|b| *b == 0);
    if !bytes.is_empty() && (bytes.iter().all(|b| *b == 0) || no_config) {
        return Some(state(SELECT_KEY, json!("local_temperature")));
    }
    if bytes.len() < 3 {
        return None;
    }
    // unlike the linkage, a short TLV is only skipped: `slice` stops at the end
    let count = usize::from(bytes[0]);
    let mut out = Payload::new();
    let mut offset = 3;
    for _ in 0..count {
        if offset + 1 >= bytes.len() {
            break;
        }
        let (kind, len) = (bytes[offset], usize::from(bytes[offset + 1]));
        offset += 2;
        let data = &bytes[offset.min(bytes.len())..(offset + len).min(bytes.len())];
        offset += len;
        if kind != 0x01 || len != 0x03 || data.len() != 0x03 {
            continue;
        }
        let Some(select) = sensor_select(data[0]) else {
            continue;
        };
        out.insert(SELECT_KEY.into(), json!(select));
        let input = precision_round(i16_at(data) / 100.0, 1);
        out.insert(INPUT_KEY.into(), crate::devices::number_json(input));
    }
    (!out.is_empty()).then_some(out)
}

fn is_input(v: Option<&Json>) -> Option<f64> {
    v.and_then(Json::as_f64)
        .filter(|t| (0.0..=99.9).contains(t))
}

fn assert_select(value: &Json, key: &str) -> Result<u8> {
    let found = value
        .as_str()
        .and_then(|s| SELECTS.iter().position(|v| *v == s));
    match found.and_then(|i| u8::try_from(i).ok()) {
        Some(code) => Ok(code),
        None => bail!(
            "Invalid {key}: expected local_temperature, remote_temperature, remote_source_offline, got {}",
            js::string(value)
        ),
    }
}

/// `sonoffExtend.remoteTemperatureSource(clusterName)`
pub fn remote_temperature_source(panel: Panel) -> Extend {
    let cluster = panel.cluster();
    let set: NativeSet = Arc::new(move |key, value, set| {
        let mut select = match set.meta.state.get(SELECT_KEY) {
            None => 1,
            Some(cached) => assert_select(cached, SELECT_KEY)?,
        };
        let mut input = is_input(set.meta.state.get(INPUT_KEY));
        if key == INPUT_KEY {
            let Some(v) = is_input(Some(value)) else {
                bail!(
                    "Invalid {key}: expected number between 0-99.9 °C (inclusive), got {}",
                    js::string(value)
                );
            };
            input = Some(v);
        } else {
            select = assert_select(value, key)?;
            if input.is_none() && select != 0 {
                bail!(
                    "Invalid {key}: external_temperature_input must be set before a non-local temperature_sensor_select"
                );
            }
        }
        Ok(SetResult {
            actions: vec![write_tlv(cluster, 0x01, select, input.unwrap_or(0.0))],
            state: state(key, value.clone()),
        })
    });
    Extend {
        exposes: vec![
            Expose::enumeration(SELECT_KEY, access::ALL, SELECTS.iter().map(|s| json!(s)).collect())
                .with_label("Temperature sensor")
                .with_description(concat!(
                    "Select the temperature source used for control.",
                    "local_temperature: Uses the built-in sensor.",
                    "remote_temperature: Uses the external temperature sensor.",
                    "remote_source_offline: The external sensor is offline, so the device automatically uses the built-in sensor.",
                    "When the external sensor reconnects, the device reports 0x03 and switches back to the external temperature sensor."
                )),
            Expose::numeric(INPUT_KEY, access::ALL)
                .with_label("External temperature")
                .with_value_min(json!(0))
                .with_value_max(json!(99.9))
                .with_value_step(json!(0.1))
                .with_unit("°C")
                .with_category("config")
                .with_description("The value of an external temperature sensor. Note: synchronisation of this value with the external temperature sensor needs to happen outside of Zigbee2MQTT."),
        ],
        from_zigbee: vec![fz_attribute(cluster, ATTRIBUTE, parse_source)],
        to_zigbee: vec![converter(
            &[SELECT_KEY, INPUT_KEY],
            Some(set),
            Some(get_read(cluster, &[ATTRIBUTE])),
        )],
        ..Default::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_like_herdsman() {
        let linkage = json!([1, 1, 0, 2, 3, 3, 0x6a, 0x08]);
        assert_eq!(
            parse_linkage(&linkage),
            Some(Payload::from_iter([
                (LINKAGE_KEY.to_string(), json!("ON")),
                (SETPOINT_KEY.to_string(), json!(21.54)),
            ]))
        );
        assert_eq!(parse_linkage(&json!([1, 1, 0, 2, 3, 4, 0, 0])), None);
        assert_eq!(
            parse_source(&json!([0, 0, 0, 0])),
            Some(state(SELECT_KEY, json!("local_temperature")))
        );
        assert_eq!(
            parse_source(&json!({"elementType": 32, "elements": [1, 1, 0, 1, 3, 2, 0x6a, 0x08]})),
            Some(Payload::from_iter([
                (SELECT_KEY.to_string(), json!("remote_source_offline")),
                (INPUT_KEY.to_string(), json!(21.5)),
            ]))
        );
    }
}
