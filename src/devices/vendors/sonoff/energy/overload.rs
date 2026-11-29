//! Overload protection (S60ZBTPF / S60ZBTPG).

use std::sync::Arc;

use anyhow::{Result, bail};
use serde_json::{Value as Json, json};

use crate::devices::converters::fz;
use crate::devices::exposes::{Expose, access};
use crate::devices::{
    Action, Extend, GetImpl, Payload, REPORT, SetImpl, SetResult, ToZigbee, ZclAction, number_json,
};
use crate::protocol::zcl::dt;

use crate::devices::vendors::sonoff::CLUSTER;
use crate::devices::vendors::sonoff::helpers::{js_number, read, state, to_int32};

/// Attribute 0x7003 (`limitsOfThresholdValue`), unnamed in `addCustomClusterEwelink()`.
const LIMITS_OF_THRESHOLD: &str = "28675";

/// `sonoffExtend.overloadProtection(powerMaxLimit, currentMaxLimit)`
pub fn overload_protection(power_max: f64, current_max: f64) -> Extend {
    let limit = |name: &str, description: &str, unit: &str, min: Json, max: Json, step: Json| {
        Expose::numeric(name, access::SET)
            .with_description(description)
            .with_unit(unit)
            .with_value_min(min)
            .with_value_max(max)
            .with_value_step(step)
    };
    let switch = |name: &str, description: &str| {
        Expose::binary(name, access::SET, json!("ENABLE"), json!("DISABLE"))
            .with_description(description)
    };
    let (power, current) = (number_json(power_max), number_json(current_max));
    let expose = Expose::composite("overload_protection", "overload_protection", access::ALL)
        .with_description(
            "Over load protection, max power and max current are required,other is optional",
        )
        .with_feature(limit(
            "max_power",
            "max power",
            "W",
            json!(0.1),
            power.clone(),
            json!(0.1),
        ))
        .with_feature(switch(
            "enable_min_power",
            "Enable/disable lower limit of power overload protection.",
        ))
        .with_feature(limit(
            "min_power",
            "Lower limit of power overload protection",
            "W",
            json!(0.1),
            power,
            json!(0.1),
        ))
        .with_feature(switch(
            "enable_max_voltage",
            "Enable/disable upper limit of voltage overload protection..",
        ))
        .with_feature(limit(
            "max_voltage",
            "Upper limit of voltage overload protection.",
            "V",
            json!(165),
            json!(277),
            json!(1),
        ))
        .with_feature(switch(
            "enable_min_voltage",
            "Enable/disable lower limit of voltage overload protection.",
        ))
        .with_feature(limit(
            "min_voltage",
            "Lower limit of voltage overload protection.",
            "V",
            json!(165),
            json!(277),
            json!(1),
        ))
        .with_feature(limit(
            "max_current",
            "Upper limit of current overload protection.",
            "A",
            json!(0.1),
            current.clone(),
            json!(0.1),
        ))
        .with_feature(switch(
            "enable_min_current",
            "Enable/disable lower limit of current overload protection.",
        ))
        .with_feature(limit(
            "min_current",
            "Lower limit of current overload protection.",
            "A",
            json!(0.1),
            current,
            json!(0.1),
        ));
    let from_zigbee = vec![fz(
        CLUSTER,
        REPORT,
        vec![],
        Arc::new(|msg, _| {
            if !msg.data.contains_key(LIMITS_OF_THRESHOLD) {
                return None;
            }
            parse_overload_protection(&msg.raw)
        }),
    )];
    let to_zigbee = vec![ToZigbee {
        keys: vec!["overload_protection".into()],
        set: Some(SetImpl::Native(Arc::new(move |key, value, _| {
            let payload = build_overload_protection_payload(value, power_max, current_max)?;
            Ok(SetResult {
                // the private payload makes the device store concrete thresholds; read back
                actions: vec![
                    Action::Zcl(ZclAction::Write {
                        endpoint: None,
                        cluster: CLUSTER.into(),
                        attributes: vec![(
                            LIMITS_OF_THRESHOLD.into(),
                            Some(dt::CHAR_STR),
                            json!(payload),
                        )],
                        manufacturer_code: None,
                        disable_response: false,
                    }),
                    read(&[LIMITS_OF_THRESHOLD]),
                ],
                state: state(key, value.clone()),
            })
        }))),
        get: Some(GetImpl::Native(Arc::new(|_, _| {
            Ok(vec![read(&[LIMITS_OF_THRESHOLD])])
        }))),
        ..Default::default()
    }];
    Extend {
        exposes: vec![expose],
        from_zigbee,
        to_zigbee,
        ..Default::default()
    }
}

/// The `overloadProtection` converter: decodes attribute 0x7003 from the raw frame (`rawData`)
/// at herdsman's fixed offsets (right for read responses; reports are one byte shorter).
fn parse_overload_protection(raw: &[u8]) -> Option<Payload> {
    const START: usize = 7;
    let byte = |i: usize| raw.get(i + START).copied();
    let word = |i: usize| {
        raw.get(i + START..i + START + 4)
            .map(|b| f64::from(u32::from_le_bytes([b[0], b[1], b[2], b[3]])) / 1000.0)
    };
    let (mut current, mut voltage, mut power) = (0, 0, 0);
    let mut index = 3;
    match byte(1)? {
        1 => {
            current = byte(index)?;
            index += 1;
        }
        2 => {
            voltage = byte(index)?;
            index += 1;
        }
        3 => {
            power = byte(index)?;
            index += 1;
        }
        4 => {
            current = byte(index)?;
            voltage = byte(index + 1)?;
            power = byte(index + 2)?;
            index += 3;
        }
        _ => {}
    }
    // flag 1: upper limit, 2: lower limit, 3: both
    let limits = |flag: u8| (flag == 1 || flag == 3, flag == 2 || flag == 3);
    let (max_current_on, min_current_on) = limits(current);
    let (max_voltage_on, min_voltage_on) = limits(voltage);
    let (max_power_on, min_power_on) = limits(power);
    let mut value = |enabled: bool| -> Option<f64> {
        if !enabled {
            return Some(0.0);
        }
        let v = word(index)?;
        index += 4;
        Some(v)
    };
    let max_current = value(max_current_on)?;
    let min_current = value(min_current_on)?;
    let max_voltage = value(max_voltage_on)?;
    let min_voltage = value(min_voltage_on)?;
    let max_power = value(max_power_on)?;
    let min_power = value(min_power_on)?;
    let enable = |on: bool| json!(if on { "ENABLE" } else { "DISABLE" });
    Some(state(
        "overload_protection",
        json!({
            "enable_max_voltage": enable(max_voltage_on),
            "enable_min_current": enable(min_current_on),
            "enable_min_power": enable(min_power_on),
            "enable_min_voltage": enable(min_voltage_on),
            "max_current": number_json(max_current),
            "max_power": number_json(max_power),
            "max_voltage": number_json(max_voltage),
            "min_current": number_json(min_current),
            "min_power": number_json(min_power),
            "min_voltage": number_json(min_voltage),
        }),
    ))
}

/// `sonoffExtend.buildOverloadProtectionPayload`: the string written to attribute 0x7003 (its
/// first byte is the length).
fn build_overload_protection_payload(
    value: &Json,
    power_max: f64,
    current_max: f64,
) -> Result<Vec<u8>> {
    let number = |k: &str| 1000.0 * js_number(value.get(k));
    let enabled = |k: &str| value.get(k).and_then(Json::as_str) == Some("ENABLE");
    let mut max_current = number("max_current");
    let min_current = number("min_current");
    let max_voltage = number("max_voltage");
    let min_voltage = number("min_voltage");
    let mut max_power = number("max_power");
    let min_power = number("min_power");
    let mut p = vec![0u8, 0x04, 27, 1, 0, 1];
    let push = |p: &mut Vec<u8>, v: f64| p.extend_from_slice(&to_int32(v).to_le_bytes());
    if max_current == 0.0 {
        max_current = current_max * 1000.0;
    }
    push(&mut p, max_current);
    if enabled("enable_min_current") {
        p[3] |= 2;
        push(&mut p, min_current);
    }
    if enabled("enable_max_voltage") {
        p[4] |= 1;
        push(&mut p, max_voltage);
    }
    if enabled("enable_min_voltage") {
        p[4] |= 2;
        push(&mut p, min_voltage);
    }
    if max_power == 0.0 {
        max_power = power_max * 1000.0;
    }
    push(&mut p, max_power);
    if enabled("enable_min_power") {
        p[5] |= 2;
        push(&mut p, min_power);
    }
    p[0] = u8::try_from(p.len() - 1)?;
    p[2] = p[0].wrapping_sub(2);
    if p[3] == 3 && min_current >= max_current {
        bail!("Invalid input: maximum current must be greater than the minimum current ");
    }
    if p[4] == 3 && min_voltage >= max_voltage {
        bail!("Invalid input: maximum voltage must be greater than the minimum voltage ");
    }
    if p[5] == 3 && min_power >= max_power {
        bail!("Invalid input: maximum power must be greater than the minimum power ");
    }
    Ok(p)
}

// consumption history (readConsumptionRecord / clearConsumptionHistory)
