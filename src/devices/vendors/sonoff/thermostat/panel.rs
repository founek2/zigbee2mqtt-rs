//! Settings only the TP-WGZBA panel has: the heating hysteresis, the night mode / do not
//! disturb periods, the relay outputs, the factory reset and the NTC probe.

use std::sync::Arc;

use anyhow::{Result, bail};
use serde_json::{Value as Json, json};

use crate::devices::exposes::{Expose, access};
use crate::devices::utils::assert_number;
use crate::devices::{
    Action, Extend, NativeSet, Payload, SetResult, ToZigbee, ZclAction, number_json,
};
use crate::js;
use crate::protocol::zcl::dt;
use crate::protocol::zcl::specific::gen_basic;

use super::{fz_attribute, get_read, state, write};

const CLUSTER: &str = "customSonoffTpWgzba";

/// `getSonoffStructNumber`: element `index` of a struct when it has type `elm_type`.
fn struct_number(value: &Json, index: usize, elm_type: u8) -> Option<f64> {
    let element = value.as_array()?.get(index)?;
    if element.get("elmType")?.as_u64()? != u64::from(elm_type) {
        return None;
    }
    element.get("elmVal")?.as_f64()
}

/// `buildSonoffStruct`
fn build_struct(elm_type: u8, values: &[i64]) -> Json {
    Json::Array(
        values
            .iter()
            .map(|v| json!({"elmType": elm_type, "elmVal": v}))
            .collect(),
    )
}

fn centi(v: f64) -> i64 {
    #[expect(
        clippy::cast_possible_truncation,
        reason = "Math.round of a small temperature"
    )]
    let raw = js::math_round(v * 100.0) as i64;
    raw
}

/// `sonoffExtend.tpWgzbaTemperatureHysteresis()`
pub fn temperature_hysteresis() -> Extend {
    const LOW: &str = "hysteresis_low";
    const HIGH: &str = "hysteresis_high";
    let threshold = |key: &str, label: &str, min: f64, max: f64, description: &str| {
        Expose::numeric(key, access::ALL)
            .with_category("config")
            .with_label(label)
            .with_unit("°C")
            .with_value_min(json!(min))
            .with_value_max(json!(max))
            .with_value_step(json!(0.2))
            .with_description(description)
    };
    let set: NativeSet = Arc::new(|key, value, set| {
        let value = assert_number(value, Some(key))?;
        let current = |k: &str, default: f64| {
            set.meta
                .state
                .get(k)
                .and_then(Json::as_f64)
                .unwrap_or(default)
        };
        let low = if key == LOW {
            value
        } else {
            current(LOW, -2.0)
        };
        let high = if key == HIGH {
            value
        } else {
            current(HIGH, 2.0)
        };
        let threshold = build_struct(dt::INT16, &[centi(low), centi(high)]);
        Ok(SetResult {
            actions: vec![write(CLUSTER, "temperatureControlThreshold", threshold)],
            state: Payload::from_iter([
                (LOW.to_string(), number_json(low)),
                (HIGH.to_string(), number_json(high)),
            ]),
        })
    });
    Extend {
        exposes: vec![
            threshold(
                LOW,
                "Minimum heating start threshold",
                -2.6,
                -0.2,
                "Heating starts when the room temperature falls below the target temperature plus this offset.",
            ),
            threshold(
                HIGH,
                "Maximum heating stop threshold",
                0.0,
                2.6,
                "Heating stops when the room temperature rises above the target temperature plus this offset.",
            ),
        ],
        from_zigbee: vec![fz_attribute(CLUSTER, "temperatureControlThreshold", |v| {
            let low = struct_number(v, 0, dt::INT16)?;
            let high = struct_number(v, 1, dt::INT16)?;
            Some(Payload::from_iter([
                (LOW.to_string(), number_json(low / 100.0)),
                (HIGH.to_string(), number_json(high / 100.0)),
            ]))
        })],
        to_zigbee: vec![
            ToZigbee::new([LOW, HIGH])
                .with_set(set)
                .with_get(get_read(CLUSTER, &["temperatureControlThreshold"])),
        ],
        ..Default::default()
    }
}

/// `formatSonoffTpWgzbaTimeValue`
fn format_time(minutes: f64) -> String {
    let m = minutes.clamp(0.0, 1439.0);
    let pad = |v: f64| format!("{:0>2}", js::number_to_string(v));
    format!("{}:{}", pad((m / 60.0).floor()), pad(m % 60.0))
}

/// `parseSonoffTpWgzbaTimeValue`: `HH:mm` → minutes after midnight.
fn parse_time(value: &str, key: &str) -> Result<i64> {
    let b = value.as_bytes();
    let ok = b.len() == 5
        && b[2] == b':'
        && matches!(
            (b[0], b[1]),
            (b'0' | b'1', b'0'..=b'9') | (b'2', b'0'..=b'3')
        )
        && matches!((b[3], b[4]), (b'0'..=b'5', b'0'..=b'9'));
    if !ok {
        bail!("Invalid {key}: expected HH:mm between 00:00 and 23:59");
    }
    let digits = |i: usize| i64::from(b[i] - b'0') * 10 + i64::from(b[i + 1] - b'0');
    Ok(digits(0) * 60 + digits(3))
}

/// `parseSonoffTpWgzbaTimePeriod`
fn parse_period(value: &Json, key: &str) -> Result<(i64, i64)> {
    let parts: Vec<&str> = value
        .as_str()
        .map(|s| s.split('-').collect())
        .unwrap_or_default();
    let [start, end] = parts[..] else {
        bail!("Invalid {key}: expected HH:mm-HH:mm");
    };
    Ok((
        parse_time(start, &format!("{key} start"))?,
        parse_time(end, &format!("{key} end"))?,
    ))
}

/// `sonoffExtend.tpWgzbaTimePeriod(key, attribute, description)` for `screenNightModePeriod` or
/// `radarDoNotDisturbPeriod`.
pub fn time_period(key: &str, attribute: &str, description: &str) -> Result<Extend> {
    let attribute = match attribute {
        "screenNightModePeriod" => "screenNightModePeriod",
        "radarDoNotDisturbPeriod" => "radarDoNotDisturbPeriod",
        _ => bail!("tp_wgzba_time_period: unknown attribute '{attribute}'"),
    };
    let set: NativeSet = Arc::new(move |key, value, _| {
        let (start, end) = parse_period(value, key)?;
        Ok(SetResult {
            actions: vec![write(
                CLUSTER,
                attribute,
                build_struct(dt::UINT16, &[start, end]),
            )],
            state: state(key, value.clone()),
        })
    });
    let state_key = key.to_string();
    Ok(Extend {
        exposes: vec![
            Expose::text(key, access::ALL)
                .with_category("config")
                .with_description(&format!(
                    "{description} Format: HH:mm-HH:mm, e.g. 00:00-06:00."
                )),
        ],
        from_zigbee: vec![fz_attribute(CLUSTER, attribute, move |v| {
            let start = struct_number(v, 0, dt::UINT16)?;
            let end = struct_number(v, 1, dt::UINT16)?;
            let period = format!("{}-{}", format_time(start), format_time(end));
            Some(state(&state_key, json!(period)))
        })],
        to_zigbee: vec![
            ToZigbee::new([key])
                .with_set(set)
                .with_get(get_read(CLUSTER, &[attribute])),
        ],
        ..Default::default()
    })
}

const RELAY_OUTPUTS: [&str; 2] = ["normally_open_no", "normally_closed_nc"];

/// `getSonoffTpWgzbaOutputBit`
fn output_bit(value: Option<&Json>, key: &str) -> Result<Option<u8>> {
    let Some(value) = value else {
        return Ok(None);
    };
    match value
        .as_str()
        .and_then(|v| RELAY_OUTPUTS.iter().position(|o| *o == v))
    {
        Some(bit) => Ok(Some(u8::from(bit == 1))),
        None => bail!("Invalid {key}: expected normally_open_no or normally_closed_nc"),
    }
}

/// `sonoffExtend.tpWgzbaRelayOutput()`
pub fn relay_output() -> Extend {
    const UNDERFLOOR: &str = "hydronic_underfloor_heating_relay_output";
    const BOILER: &str = "boiler_dry_contact_output";
    let values = || RELAY_OUTPUTS.iter().map(|v| json!(v)).collect();
    let set: NativeSet = Arc::new(|key, value, set| {
        let selected = output_bit(Some(value), key)?;
        // herdsman checks both cached values, even the one being replaced
        let current = |k: &str| output_bit(set.meta.state.get(k), k).map(Option::unwrap_or_default);
        let (cached_underfloor, cached_boiler) = (current(UNDERFLOOR)?, current(BOILER)?);
        let underfloor = if key == UNDERFLOOR {
            selected.unwrap_or(0)
        } else {
            cached_underfloor
        };
        let boiler = if key == BOILER {
            selected.unwrap_or(0)
        } else {
            cached_boiler
        };
        let relay = underfloor | (boiler << 1);
        Ok(SetResult {
            actions: vec![write(CLUSTER, "relayOutputType", json!(relay))],
            state: state(key, value.clone()),
        })
    });
    Extend {
        exposes: vec![
            Expose::enumeration(UNDERFLOOR, access::ALL, values())
                .with_category("config")
                .with_description("Select how the 3 A relay operates. Normally open (NO): The output is powered during heating and unpowered when heating stops. Normally closed (NC): The output is unpowered during heating and powered when heating stops."),
            Expose::enumeration(BOILER, access::ALL, values())
                .with_category("config")
                .with_description("Select how the boiler dry-contact relay operates. Normally open (NO): The contact closes during heating and opens when heating stops. Normally closed (NC): The contact opens during heating and closes when heating stops."),
        ],
        from_zigbee: vec![fz_attribute(CLUSTER, "relayOutputType", |v| {
            let bits = js::to_int32(v.as_f64()?);
            let output = |bit: i32| json!(RELAY_OUTPUTS[usize::from(bit & 1 == 1)]);
            Some(Payload::from_iter([
                (UNDERFLOOR.to_string(), output(bits)),
                (BOILER.to_string(), output(bits >> 1)),
            ]))
        })],
        to_zigbee: vec![ToZigbee::new([UNDERFLOOR, BOILER]).with_set(set).with_get(get_read(CLUSTER, &["relayOutputType"]))],
        ..Default::default()
    }
}

/// `sonoffExtend.tpWgzbaFactoryReset()`: genBasic `resetFactDefault`.
pub fn factory_reset() -> Extend {
    let set: NativeSet = Arc::new(|_, value, _| {
        if value != "reset" {
            bail!("'{}' not allowed, choose between: reset", js::string(value));
        }
        Ok(SetResult {
            actions: vec![Action::Zcl(
                ZclAction::cluster_command(&gen_basic::ResetFactDefault).disable_response(true),
            )],
            state: Payload::new(),
        })
    });
    Extend {
        exposes: vec![
            Expose::enumeration("factory_reset", access::SET, vec![json!("reset")])
                .with_category("config")
                .with_description("Resetting the device will restore its factory settings and erase all device data. Please proceed with caution."),
        ],
        to_zigbee: vec![ToZigbee::new(["factory_reset"]).with_set(set)],
        ..Default::default()
    }
}

/// `formatSonoffTpWgzbaNtcTemperature`
fn format_ntc(value: f64) -> String {
    let raw = js::to_int32(value) & 0xffff;
    match raw {
        32768 => return "invalid_unknown".into(),
        33024 => return "not_connected".into(),
        33280 => return "short_circuit".into(),
        33536 => return "adc_invalid".into(),
        _ => {}
    }
    let signed = if raw >= 0x8000 { raw - 0x10000 } else { raw };
    if signed < -27315 {
        return "invalid_unknown".into();
    }
    format!("{:.2} °C", f64::from(signed) / 100.0)
}

/// `sonoffExtend.tpWgzbaNtcTemperature()`
pub fn ntc_temperature() -> Extend {
    const KEY: &str = "ntc_temperature";
    Extend {
        exposes: vec![
            Expose::text(KEY, access::STATE)
                .with_label("NTC temperature")
                .with_category("diagnostic")
                .with_description("Current external NTC temperature or sensor status."),
        ],
        from_zigbee: vec![fz_attribute(CLUSTER, "currentNtcTemperature", |v| {
            Some(state(KEY, json!(format_ntc(v.as_f64()?))))
        })],
        ..Default::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn like_herdsman() {
        assert_eq!(format_ntc(2150.0), "21.50 °C");
        assert_eq!(format_ntc(-500.0), "-5.00 °C");
        assert_eq!(format_ntc(-32512.0), "not_connected");
        assert_eq!(format_ntc(-30000.0), "invalid_unknown");
        assert_eq!(format_time(1500.0), "23:59");
        assert_eq!(format_time(65.0), "01:05");
        assert_eq!(
            parse_period(&json!("22:30-06:00"), "k").unwrap(),
            (1350, 360)
        );
        assert_eq!(
            parse_period(&json!("24:00-06:00"), "k")
                .unwrap_err()
                .to_string(),
            "Invalid k start: expected HH:mm between 00:00 and 23:59"
        );
        assert_eq!(
            parse_period(&json!("22:30"), "k").unwrap_err().to_string(),
            "Invalid k: expected HH:mm-HH:mm"
        );
    }
}
