//! SNZB-02UL e-ink display: remote sensor readings shown on the screen
//! (`sonoffExtend.remoteSensorData`) and the weather icon the device asks for
//! (`sonoffExtend.getCurrentWeatherInfo02UL`).

use std::sync::Arc;

use anyhow::{Result, bail};
use serde_json::{Value as Json, json};

use crate::devices::exposes::{Expose, access};
use crate::devices::utils::assert_string;
use crate::devices::{
    Action, Extend, MessageType, Payload, RespondImpl, Responder, SetImpl, SetResult, ToZigbee,
    ZclAction, ZclMessage,
};
use crate::js;
use crate::protocol::zcl::dt;

use super::helpers::{parse_raw_command, remote_sensor_elements, state};
use super::{CLUSTER, MANUFACTURER_CODE};

/// `remoteSensorData`, the 0x601E ARRAY attribute
const SENSOR_DATA: &str = "24606";
const DISPLAY_NOTE: &str =
    "Note: wake up the device by pressing the button on the back before changing this value.";

/// A remote reading: key, item type, how its `round(value * 100)` is encoded.
const READINGS: [(&str, u8, Encoding); 3] = [
    ("remote_temperature", 0x00, Encoding::I16),
    ("remote_humidity", 0x01, Encoding::U16),
    ("remote_pressure", 0x02, Encoding::I32),
];

#[derive(Clone, Copy)]
enum Encoding {
    I16,
    U16,
    I32,
}

impl Encoding {
    /// `buf.writeInt16LE` / `writeUInt16LE` / `writeInt32LE`, which throw out of range (and write
    /// NaN as 0).
    fn encode(self, v: f64) -> Result<Vec<u8>> {
        let (min, max) = match self {
            Self::I16 => (f64::from(i16::MIN), f64::from(i16::MAX)),
            Self::U16 => (0.0, f64::from(u16::MAX)),
            Self::I32 => (f64::from(i32::MIN), f64::from(i32::MAX)),
        };
        if v < min || v > max {
            bail!(
                "The value of \"value\" is out of range. It must be >= {} and <= {}. Received {}",
                js::number_to_string(min),
                js::number_to_string(max),
                js::number_to_string(v)
            );
        }
        let v = js::to_int32(v);
        Ok(match self {
            Self::I16 | Self::U16 => v.to_le_bytes()[..2].to_vec(),
            Self::I32 => v.to_le_bytes().to_vec(),
        })
    }
}

/// `writePayload(entity, items)`
fn write_items(items: &[(u8, u8, u8, &[u8])]) -> Action {
    let value = json!({"elementType": dt::UINT8, "elements": remote_sensor_elements(items)});
    Action::Zcl(ZclAction::write(
        CLUSTER,
        vec![(SENSOR_DATA.into(), Some(dt::ARRAY), value)],
    ))
}

fn remote_exposes() -> Vec<Expose> {
    let numeric = |name: &str, what: &str, unit: &str, (min, max): (i64, i64)| {
        Expose::numeric(name, access::STATE_SET)
            .with_value_min(json!(min))
            .with_value_max(json!(max))
            .with_unit(unit)
            .with_description(&format!(
                "{what} displayed on the E-ink screen. {DISPLAY_NOTE}"
            ))
            .with_category("config")
    };
    vec![
        Expose::enumeration("remote_sensors_state", access::STATE_SET, vec![json!("enable"), json!("disable")])
            .with_description(&format!("The remote temperature‑humidity source shares the same display area with the date. When the remote temperature‑humidity source is enabled, the date will no longer be shown. {DISPLAY_NOTE}"))
            .with_category("config"),
        numeric("remote_temperature", "Remote temperature value", "°C", (-20, 60))
            .with_value_step(json!(0.1)),
        numeric("remote_humidity", "Remote humidity value", "%", (5, 95)),
        numeric("remote_pressure", "Remote atmospheric pressure value", "hPa", (700, 1100))
            .with_value_step(json!(0.1)),
    ]
}

/// `/set` of a reading: written as one item unless the remote sensors are disabled.
fn set_reading(key: &str, value: &Json, cached: &Payload) -> Result<SetResult> {
    let mut actions = vec![];
    if cached.get("remote_sensors_state") != Some(&json!("disable")) {
        let (_, kind, encoding) = READINGS
            .iter()
            .find(|(k, ..)| *k == key)
            .expect("only registered for the readings");
        let scaled = js::math_round(js::number(value) * 100.0);
        let scaled = if scaled.is_nan() { 0.0 } else { scaled };
        let bytes = encoding.encode(scaled)?;
        actions.push(write_items(&[(*kind, 0x00, 0x01, &bytes)]));
    }
    Ok(SetResult {
        actions,
        state: state(key, value.clone()),
    })
}

/// `/set remote_sensors_state`: "enable" is only remembered (the next reading enables its item);
/// anything else writes every item with that state and no value.
fn set_sensors_state(value: &Json) -> SetResult {
    let mut actions = vec![];
    if *value != "enable" {
        let code = if *value == "disable" { 0x00 } else { 0x01 };
        let items: Vec<_> = READINGS
            .iter()
            .map(|(_, kind, _)| (*kind, 0x00, code, &[][..]))
            .collect();
        actions.push(write_items(&items));
    }
    SetResult {
        actions,
        state: state("remote_sensors_state", value.clone()),
    }
}

/// `sonoffExtend.remoteSensorData()`
pub fn remote_sensor_data() -> Extend {
    let mut to_zigbee: Vec<ToZigbee> = READINGS
        .iter()
        .map(|(key, ..)| ToZigbee {
            endpoints: None,
            keys: vec![(*key).into()],
            options: vec![],
            set: Some(SetImpl::Native(Arc::new(|key, value, set| {
                set_reading(key, value, set.meta.state)
            }))),
            get: None,
        })
        .collect();
    to_zigbee.push(ToZigbee {
        endpoints: None,
        keys: vec!["remote_sensors_state".into()],
        options: vec![],
        set: Some(SetImpl::Native(Arc::new(|_, value, _| {
            Ok(set_sensors_state(value))
        }))),
        get: None,
    });
    Extend {
        exposes: remote_exposes(),
        to_zigbee,
        ..Default::default()
    }
}

/// `getCurrentWeatherInfo` / `getCurrentWeatherInfoReply`
const WEATHER_COMMAND: u8 = 0x14;
const WEATHERS: [&str; 6] = [
    "sunny",
    "partly_cloudy",
    "overcast",
    "rain",
    "snow",
    "windy",
];

fn weather_code(name: Option<&Json>) -> Option<u8> {
    let name = name?.as_str()?;
    WEATHERS
        .iter()
        .zip(0u8..)
        .find_map(|(w, code)| (*w == name).then_some(code))
}

/// The reply command carrying `data`.
fn weather_reply(data: Vec<u8>) -> ZclAction {
    ZclAction::command(CLUSTER, WEATHER_COMMAND, data)
        .manufacturer(MANUFACTURER_CODE)
        .disable_response(true)
}

/// Answers the device's `getCurrentWeatherInfo` with the selected weather (sunny when none is).
/// herdsman means to answer in the opposite direction with the request's sequence number, but a
/// raw message has neither in its meta, so it sends a client -> server frame with a new sequence
/// number; this does the same.
fn answer_weather_request(msg: &ZclMessage, cached: &Payload) -> Vec<Action> {
    let Some(frame) = msg.frame() else {
        return vec![];
    };
    let Some((WEATHER_COMMAND, payload)) = parse_raw_command(frame) else {
        return vec![];
    };
    if payload.len() != 9 {
        tracing::warn!(
            "getCurrentWeatherInfo02UL: invalid payload length={}",
            payload.len()
        );
        return vec![];
    }
    let device_type = payload[0];
    if device_type != 0x00 {
        tracing::warn!("getCurrentWeatherInfo02UL: unsupported device type={device_type}");
        return vec![];
    }
    let selected = cached.get("weather");
    let code = weather_code(selected).unwrap_or_else(|| {
        tracing::warn!(
            "getCurrentWeatherInfo02UL: no weather selected (weather={}), falling back to sunny",
            selected.map_or_else(|| "undefined".to_string(), Json::to_string)
        );
        0x00
    });
    vec![Action::Zcl(weather_reply(vec![device_type, 0x01, code]))]
}

/// `sonoffExtend.getCurrentWeatherInfo02UL()`. herdsman sends the answer from a converter of the
/// `raw` request; here a responder does. The periodic updates write a fixed location
/// (herdsman's defaults).
pub fn current_weather_info_02ul() -> Extend {
    let exposes = vec![
        Expose::enumeration("periodic_weather_updates", access::SET, vec![json!("enable")])
            .with_category("config")
            .with_description("Enable weather updates every 4 hours. Note: This feature does not fetch weather data. A Blueprint or custom external converter is required to provide weather information. After enabling, press the device button to save the setting."),
        Expose::enumeration("weather", access::STATE_SET, WEATHERS.iter().map(|w| json!(w)).collect())
            .with_category("config")
            .with_description("Manually select a weather icon to display on the E-Ink screen. The display updates immediately if the device is awake. Otherwise, the selected weather will be saved and applied at the next weather update (if Weather Updates is enabled)."),
    ];
    let to_zigbee = vec![
        ToZigbee {
            endpoints: None,
            keys: vec!["periodic_weather_updates".into()],
            options: vec![],
            set: Some(SetImpl::Native(Arc::new(|_, _, _| {
                Ok(SetResult {
                    actions: vec![Action::Zcl(ZclAction::write(
                        CLUSTER,
                        vec![
                            ("longitude".into(), None, json!(114_057_900)),
                            ("latitude".into(), None, json!(22_543_100)),
                        ],
                    ))],
                    state: Payload::new(),
                })
            }))),
            get: None,
        },
        ToZigbee {
            endpoints: None,
            keys: vec!["weather".into()],
            options: vec![],
            // sent without waiting, failures ignored (`.catch(() => undefined)`)
            set: Some(SetImpl::Native(Arc::new(|key, value, _| {
                assert_string(value, Some(key))?;
                let actions = weather_code(Some(value))
                    .map(|code| {
                        Action::Optional(Box::new(Action::Zcl(weather_reply(vec![
                            0x00, 0x01, code,
                        ]))))
                    })
                    .into_iter()
                    .collect();
                Ok(SetResult {
                    actions,
                    state: state(key, value.clone()),
                })
            }))),
            get: None,
        },
    ];
    Extend {
        exposes,
        to_zigbee,
        responders: vec![Responder {
            cluster: CLUSTER.into(),
            types: vec![MessageType::Raw],
            respond: RespondImpl::Native(Arc::new(|msg, meta| {
                answer_weather_request(msg, meta.state)
            })),
        }],
        ..Default::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn readings_encode_like_buffer_writes() {
        assert_eq!(Encoding::I16.encode(-550.0).unwrap(), [0xda, 0xfd]);
        assert_eq!(Encoding::U16.encode(5550.0).unwrap(), [0xae, 0x15]);
        assert_eq!(
            Encoding::I32.encode(101_325.0).unwrap(),
            [0xcd, 0x8b, 0x01, 0x00]
        );
        assert!(Encoding::I16.encode(40_000.0).is_err());
    }
}
