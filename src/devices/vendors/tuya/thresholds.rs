//! herdsman `parseThresholds` / `encodeThresholds`: alarm thresholds of Tuya energy meters
//! (`tuya.valueConverter.threshold_4` .. `threshold_8`), 4 bytes each: id, enabled, uint16 value.

use anyhow::{Result, anyhow, bail};
use serde_json::{Map, Value as Json, json};

use super::value_converters::js_number;
use crate::devices::Meta;
use crate::devices::number::number_json;

/// `[id, enabled property, value property]` of a threshold set.
type Definitions = &'static [(u8, &'static str, Option<&'static str>)];

const SET_1: Definitions = &[
    (
        4,
        "leakage_current_alarm",
        Some("leakage_current_threshold"),
    ),
    (
        5,
        "device_temperature_alarm",
        Some("device_temperature_threshold"),
    ),
];
const SET_1_B: Definitions = &[
    (3, "rs485_baud_rate_enabled", Some("rs485_baud_rate")),
    (4, "rs485_address_enabled", Some("rs485_address")),
    (5, "rs485_data_format_enabled", Some("rs485_data_format")),
    (7, "high_power_alarm", Some("high_power_threshold")),
];
const SET_2: Definitions = &[
    (1, "over_current_alarm", Some("over_current_threshold")),
    (
        2,
        "unbalanced_load_alarm",
        Some("unbalanced_load_threshold"),
    ),
    (3, "over_voltage_alarm", Some("over_voltage_threshold")),
    (4, "under_voltage_alarm", Some("under_voltage_threshold")),
    (5, "phase_loss_alarm", None),
    (7, "negative_active_power_alarm", None),
    (
        8,
        "custom_data_reporting_interval",
        Some("data_reporting_interval"),
    ),
    (9, "device_locating", Some("device_locating_threshold")),
];
const SET_3: Definitions = &[(3, "lost_flow_alarm", Some("lost_flow_threshold"))];

/// The threshold converters (herdsman `threshold_4` .. `threshold_8`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Thresholds {
    /// `threshold_4`: leakage current / device temperature (`alarm_set_1`)
    Set1,
    /// `threshold_5`: `alarm_set_2`, over current in 0.1 A
    Set2OverCurrent,
    /// `threshold_6`: `alarm_set_3`, lost flow in 0.1
    Set3,
    /// `threshold_7`: RS485 configuration and high power (`alarm_set_1`)
    Set1Rs485,
    /// `threshold_8`: `alarm_set_2`, reporting interval in half seconds
    Set2ReportingInterval,
}

impl Thresholds {
    fn definitions(self) -> Definitions {
        match self {
            Self::Set1 => SET_1,
            Self::Set1Rs485 => SET_1_B,
            Self::Set2OverCurrent | Self::Set2ReportingInterval => SET_2,
            Self::Set3 => SET_3,
        }
    }

    /// The state property holding the current values.
    fn state_key(self) -> &'static str {
        match self {
            Self::Set1 | Self::Set1Rs485 => "alarm_set_1",
            Self::Set2OverCurrent | Self::Set2ReportingInterval => "alarm_set_2",
            Self::Set3 => "alarm_set_3",
        }
    }

    /// `from`: the thresholds of a raw datapoint.
    pub fn parse(self, b: &[u8]) -> Result<Map<String, Json>> {
        let mut result = parse(b, self.definitions())?;
        let truthy = |r: &Map<String, Json>, k: &str| r.get(k).is_some_and(crate::util::js_truthy);
        let mut scale = |k: &str, f: &dyn Fn(f64) -> Json| {
            if truthy(&result, k) {
                let v = js_number(&result[k]);
                result.insert(k.into(), f(v));
            }
        };
        match self {
            Self::Set2OverCurrent => scale("over_current_threshold", &|v| number_json(v / 10.0)),
            Self::Set3 => scale("lost_flow_threshold", &|v| number_json(v / 10.0)),
            Self::Set2ReportingInterval => {
                scale("data_reporting_interval", &|v| number_json(v / 2.0));
            }
            Self::Set1Rs485 => {
                scale("rs485_baud_rate", &|v| number_json(1200.0 * 2f64.powf(v)));
                if truthy(&result, "rs485_data_format") {
                    let format = match result["rs485_data_format"].as_u64() {
                        Some(81) => "N81",
                        Some(82) => "E81",
                        Some(83) => "O81",
                        Some(84) => "N82",
                        _ => bail!(
                            "Key '{}' not found in: [81, 82, 83, 84]",
                            result["rs485_data_format"]
                        ),
                    };
                    result.insert("rs485_data_format".into(), json!(format));
                }
            }
            Self::Set1 => {}
        }
        Ok(result)
    }

    /// `to`: the raw datapoint of the given thresholds, missing ones from the current state.
    pub fn encode(self, v: &Json, meta: &Meta) -> Result<Vec<u8>> {
        let mut encoded = v.as_object().cloned().unwrap_or_default();
        let truthy = |k: &str| v.get(k).is_some_and(crate::util::js_truthy);
        let scaled = |k: &str, f: f64| json!(js_number(&v[k]) * f);
        match self {
            Self::Set2OverCurrent if truthy("over_current_threshold") => {
                encoded.insert(
                    "over_current_threshold".into(),
                    scaled("over_current_threshold", 10.0),
                );
            }
            Self::Set3 if truthy("lost_flow_threshold") => {
                encoded.insert(
                    "lost_flow_threshold".into(),
                    scaled("lost_flow_threshold", 10.0),
                );
            }
            Self::Set2ReportingInterval if truthy("data_reporting_interval") => {
                encoded.insert(
                    "data_reporting_interval".into(),
                    scaled("data_reporting_interval", 2.0),
                );
            }
            Self::Set1Rs485 => {
                if truthy("rs485_baud_rate") {
                    let baud = (js_number(&v["rs485_baud_rate"]) / 1200.0).log2();
                    encoded.insert("rs485_baud_rate".into(), json!(baud));
                }
                if truthy("rs485_data_format") {
                    let code = match v["rs485_data_format"]
                        .as_str()
                        .map(str::to_uppercase)
                        .as_deref()
                    {
                        Some("N81") => 81,
                        Some("E81") => 82,
                        Some("O81") => 83,
                        Some("N82") => 84,
                        _ => bail!(
                            "Key '{}' not found in: [N81, E81, O81, N82]",
                            v["rs485_data_format"]
                        ),
                    };
                    encoded.insert("rs485_data_format".into(), json!(code));
                }
            }
            _ => {}
        }
        let current = meta
            .state
            .get(self.state_key())
            .and_then(Json::as_object)
            .cloned()
            .unwrap_or_default();
        encode(&encoded, &current, self.definitions())
    }
}

fn parse(b: &[u8], definitions: Definitions) -> Result<Map<String, Json>> {
    let mut result = Map::new();
    for chunk in (0..b.len()).step_by(4) {
        let Some((_, enabled, value)) = definitions.iter().find(|(id, ..)| *id == b[chunk]) else {
            continue;
        };
        match b.get(chunk + 1) {
            Some(0) => {
                result.insert((*enabled).into(), json!("OFF"));
            }
            Some(1) => {
                result.insert((*enabled).into(), json!("ON"));
            }
            _ => {}
        }
        if let Some(value) = value {
            let v = b
                .get(chunk + 2..chunk + 4)
                .ok_or_else(|| anyhow!("threshold {}: missing value", b[chunk]))?;
            result.insert((*value).into(), json!(u16::from_be_bytes([v[0], v[1]])));
        }
    }
    Ok(result)
}

/// `values[k] ?? currentState[k]`
fn pick<'a>(
    values: &'a Map<String, Json>,
    current: &'a Map<String, Json>,
    k: &str,
) -> Option<&'a Json> {
    values
        .get(k)
        .filter(|v| !v.is_null())
        .or_else(|| current.get(k))
}

fn encode(
    values: &Map<String, Json>,
    current: &Map<String, Json>,
    definitions: Definitions,
) -> Result<Vec<u8>> {
    let mut out = vec![];
    for (id, enabled_key, value_key) in definitions {
        let Some(enabled) = pick(values, current, enabled_key) else {
            continue;
        };
        let value = match value_key {
            None => json!(0),
            Some(k) => match pick(values, current, k) {
                Some(v) => v.clone(),
                None => continue,
            },
        };
        let enabled = match enabled.as_str().map(str::to_uppercase).as_deref() {
            Some("OFF") => 0,
            Some("ON") => 1,
            _ => bail!("Key '{enabled}' not found in: [OFF, ON]"),
        };
        // Buffer.writeUInt16BE: range checked, fractions truncated
        let v = js_number(&value);
        if !(v.is_nan() || (0.0..65536.0).contains(&v)) {
            bail!(
                "The value of \"value\" is out of range. It must be >= 0 and <= 65535. Received {value}"
            );
        }
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "range checked above; NaN writes 0 like Node"
        )]
        let v = v as u16;
        out.extend_from_slice(&[*id, enabled]);
        out.extend_from_slice(&v.to_be_bytes());
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_and_encode_round_trip() {
        let raw = [1, 1, 0, 30, 5, 0, 0, 0, 8, 1, 0, 60];
        let p = parse(&raw, SET_2).unwrap();
        assert_eq!(
            Json::Object(p.clone()),
            json!({"over_current_alarm": "ON", "over_current_threshold": 30, "phase_loss_alarm": "OFF",
                   "custom_data_reporting_interval": "ON", "data_reporting_interval": 60})
        );
        assert_eq!(encode(&p, &Map::new(), SET_2).unwrap(), raw);
    }
}
