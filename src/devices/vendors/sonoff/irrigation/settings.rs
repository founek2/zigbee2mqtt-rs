//! SWV-ZF / SWV-ZN settings and small commands: the abnormal state, the seasonal adjustment, the
//! alarm settings, the rain delay and its end time, and removing an irrigation plan.

use std::sync::Arc;

use anyhow::Result;
use serde_json::{Value as Json, json};

use crate::devices::converters::fz;
use crate::devices::exposes::{Expose, access};
use crate::devices::utils::assert_object;
use crate::devices::{
    Action, Extend, GetImpl, MessageType, Payload, REPORT, SetImpl, SetMeta, SetResult, ToZigbee,
    ZclAction, number_json,
};
use crate::js;

use super::super::CLUSTER;
use super::super::helpers::{parse_raw_command, state};
use super::super::time::{UTC_EPOCH, format_utc, parse_iso_with_offset};
use super::units::{bytes, composite_endpoints, from_endpoints, write_array};

fn converter(key: &str, set: Option<SetImpl>, get_attribute: Option<&'static str>) -> ToZigbee {
    ToZigbee {
        endpoints: None,
        keys: vec![key.into()],
        options: vec![],
        set,
        get: get_attribute.map(|a| {
            let read = Action::Zcl(ZclAction::read(CLUSTER, [a]));
            GetImpl::Native(Arc::new(move |_, _| Ok(vec![read.clone()])))
        }),
    }
}

/// `entity.command(customClusterEwelink, id, {data}, {disableDefaultResponse: true})`
fn command(id: u8, data: Vec<u8>) -> Action {
    Action::Zcl(ZclAction::command(CLUSTER, id, data).disable_response(true))
}

/// `sonoffExtend.rainDelayEndDatetime()`: device local seconds since 2000, 0 when over.
pub fn rain_delay_end_datetime() -> Extend {
    let from_zigbee = fz(
        CLUSTER,
        REPORT,
        vec![],
        Arc::new(|msg, _| {
            let value = msg
                .data
                .get("rainDelayEndDatetime")
                .filter(|v| !v.is_null())?
                .as_f64()?;
            if value == 0.0 {
                return Some(state("rain_delay_end_datetime", json!("")));
            }
            #[expect(clippy::cast_possible_truncation, reason = "a UINT32 attribute")]
            let device = value as i64;
            let offset = crate::util::local_utc_offset_at(device + UTC_EPOCH);
            let text = format_utc(device - offset + UTC_EPOCH, offset);
            Some(state("rain_delay_end_datetime", json!(text)))
        }),
    );
    Extend {
        exposes: vec![
            Expose::text("rain_delay_end_datetime", access::STATE)
                .with_description("User triggered delay end time."),
        ],
        from_zigbee: vec![from_zigbee],
        ..Default::default()
    }
}

/// `getValveAbnormalStates`
fn abnormal_states(value: u32, dual: bool) -> Vec<&'static str> {
    let bits: &[(u32, &str, &str)] = &[
        (0b000001, "water_shortage", "water_shortage_channel_1"),
        (0b000010, "water_leakage", "water_leakage"),
        (0b001000, "fail_safe", "fail_safe_channel_1"),
        (0b010000, "", "water_shortage_channel_2"),
        (0b100000, "", "fail_safe_channel_2"),
    ];
    bits.iter()
        .filter(|(bit, single, _)| value & bit != 0 && (dual || !single.is_empty()))
        .map(|(_, single, dual_name)| if dual { *dual_name } else { *single })
        .collect()
}

/// `sonoffExtend.valveAbnormalState(dualChannel)`
pub fn valve_abnormal_state(dual: bool) -> Extend {
    let max = if dual { 0b111111 } else { 0b1111 };
    let mut values = vec!["normal".to_string()];
    for i in 1..=max {
        let s = abnormal_states(i, dual).join(",");
        if !s.is_empty() && !values.contains(&s) {
            values.push(s);
        }
    }
    let from_zigbee = fz(
        CLUSTER,
        REPORT,
        vec![],
        Arc::new(move |msg, _| {
            let value = js::to_uint32(msg.data.get("valveAbnormalState")?.as_f64()?);
            if value == 0 {
                return Some(state("valve_abnormal_state", json!("normal")));
            }
            let states = abnormal_states(value, dual);
            (!states.is_empty()).then(|| state("valve_abnormal_state", json!(states.join(","))))
        }),
    );
    Extend {
        exposes: vec![
            Expose::enumeration(
                "valve_abnormal_state",
                access::STATE,
                values.into_iter().map(Json::from).collect(),
            )
            .with_description("Valve abnormal state"),
        ],
        from_zigbee: vec![from_zigbee],
        ..Default::default()
    }
}

const MONTHS: [&str; 12] = [
    "january",
    "february",
    "march",
    "april",
    "may",
    "june",
    "july",
    "august",
    "september",
    "october",
    "november",
    "december",
];

/// `sonoffExtend.seasonalWateringAdjustment()`: a multiplier per month, in tenths.
pub fn seasonal_watering_adjustment() -> Extend {
    const KEY: &str = "seasonal_watering_adjustment";
    let expose = MONTHS.iter().fold(
        Expose::composite(KEY, KEY, access::ALL)
            .with_description("Monthly watering adjustment multiplier (1.0 = 100%, 2.0 = 200%)"),
        |e, month| {
            e.with_feature(
                Expose::numeric(month, access::ALL)
                    .with_value_min(json!(0.1))
                    .with_value_max(json!(2))
                    .with_value_step(json!(0.1))
                    .with_description(&format!("Adjustment multiplier for {month}")),
            )
        },
    );
    let from_zigbee = fz(
        CLUSTER,
        REPORT,
        vec![],
        Arc::new(|msg, _| {
            let value = msg
                .data
                .get("seasonalWateringAdjustment")
                .filter(|v| js::truthy(v))?;
            let array = bytes(value)?;
            if array.len() < 12 {
                tracing::error!(
                    "seasonalWateringAdjustment invalid length={}, expected>=12",
                    array.len()
                );
                return None;
            }
            let months = MONTHS
                .iter()
                .zip(&array)
                .map(|(m, v)| ((*m).to_string(), number_json(f64::from(*v) / 10.0)));
            Some(state(KEY, Json::Object(months.collect())))
        }),
    );
    let set = SetImpl::Native(Arc::new(|key, value, _| {
        let object = assert_object(value, Some(key))?;
        let array: Vec<u8> = MONTHS
            .iter()
            .map(|m| {
                let v = object.get(*m).map_or(f64::NAN, js::number);
                let v = if v.is_finite() { v } else { 1.0 };
                u8::try_from(js::to_uint32(js::math_round(v.clamp(0.1, 2.0) * 10.0))).unwrap_or(0)
            })
            .collect();
        Ok(SetResult {
            actions: vec![write_array(0x501e, &array)],
            state: state(key, value.clone()),
        })
    }));
    Extend {
        exposes: vec![expose],
        from_zigbee: vec![from_zigbee],
        to_zigbee: vec![converter(
            KEY,
            Some(set),
            Some("seasonalWateringAdjustment"),
        )],
        ..Default::default()
    }
}

const ALARM_KEY: &str = "valve_alarm_settings";
/// The enable bits of `valveAlarmSettings` byte 0.
const ALARM_FLAGS: [(&str, u8, &str); 3] = [
    (
        "enable_alarm_water_shortage",
        0b00001,
        "Water shortage alarm",
    ),
    ("enable_alarm_water_leak", 0b00010, "Water leak alarm"),
    (
        "enable_water_shortage_auto_close",
        0b01000,
        "Auto close valve on water shortage",
    ),
];

fn alarm_expose() -> Expose {
    let minutes = |name: &str, max: i64, description: &str| {
        Expose::numeric(name, access::ALL)
            .with_value_min(json!(1))
            .with_value_max(json!(max))
            .with_unit("min")
            .with_description(description)
    };
    ALARM_FLAGS
        .iter()
        .fold(
            Expose::composite(ALARM_KEY, ALARM_KEY, access::ALL)
                .with_description("Valve alarm settings"),
            |e, (name, _, d)| {
                e.with_feature(
                    Expose::binary(name, access::ALL, json!(true), json!(false))
                        .with_description(d),
                )
            },
        )
        .with_feature(minutes(
            "alarm_water_shortage_duration",
            10,
            "Water shortage trigger alarm duration",
        ))
        .with_feature(minutes(
            "alarm_water_leak_duration",
            3,
            "Water leak trigger alarm duration",
        ))
}

fn alarm_report(data: &Payload) -> Option<Payload> {
    let array = bytes(data.get("valveAlarmSettings").filter(|v| js::truthy(v))?)?;
    if array.len() < 4 {
        tracing::error!(
            "valveAlarmSettings invalid length={}, expected>=4",
            array.len()
        );
        return None;
    }
    let mut settings: serde_json::Map<String, Json> = ALARM_FLAGS
        .iter()
        .map(|(name, bit, _)| ((*name).to_string(), json!(array[0] & bit != 0)))
        .collect();
    settings.insert("alarm_water_shortage_duration".into(), json!(array[1]));
    settings.insert("alarm_water_leak_duration".into(), json!(array[2]));
    Some(state(ALARM_KEY, Json::Object(settings)))
}

fn alarm_set(key: &str, value: &Json) -> Result<SetResult> {
    let object = assert_object(value, Some(key))?;
    let mut settings = serde_json::Map::new();
    let mut enable = 0;
    for (name, bit, _) in ALARM_FLAGS {
        let on = object.get(name).is_some_and(js::truthy);
        settings.insert(name.into(), json!(on));
        enable |= if on { bit } else { 0 };
    }
    let mut array = vec![enable];
    for name in ["alarm_water_shortage_duration", "alarm_water_leak_duration"] {
        // `Number(x) || 0`
        let n = object.get(name).map_or(f64::NAN, js::number);
        let n = if n.is_nan() { 0.0 } else { n };
        settings.insert(name.into(), number_json(n));
        array.push(u8::try_from(js::to_uint32(n) & 0xff).unwrap_or(0));
    }
    array.push(0);
    Ok(SetResult {
        actions: vec![write_array(0x5020, &array)],
        state: state(key, Json::Object(settings)),
    })
}

/// `sonoffExtend.valveAlarmSettings()`
pub fn valve_alarm_settings() -> Extend {
    let from_zigbee = fz(
        CLUSTER,
        REPORT,
        vec![],
        Arc::new(|msg, _| alarm_report(&msg.data)),
    );
    let set = SetImpl::Native(Arc::new(|key, value, _| alarm_set(key, value)));
    Extend {
        exposes: vec![alarm_expose()],
        from_zigbee: vec![from_zigbee],
        to_zigbee: vec![converter(ALARM_KEY, Some(set), Some("valveAlarmSettings"))],
        ..Default::default()
    }
}

/// The rain delay request: device seconds (0 disables) and the state text.
fn rain_delay_request(value: &Json) -> Option<(u32, String)> {
    const INVALID: &str =
        "Invalid rain_delay, expected ISO 8601 datetime with timezone offset (Z or ±HH:mm).";
    let Some(text) = value.as_str() else {
        tracing::error!("{INVALID}");
        return None;
    };
    if text == "0" {
        return Some((0, text.into()));
    }
    let Some(utc) = parse_iso_with_offset(text) else {
        tracing::error!("{INVALID}");
        return None;
    };
    let offset = crate::util::local_utc_offset_secs();
    let Ok(device) = u32::try_from(utc + offset - UTC_EPOCH) else {
        tracing::error!(
            "Invalid rain_delay, converted device 2000-local value out of uint32 range."
        );
        return None;
    };
    Some((device, format_utc(utc, offset)))
}

/// `sonoffExtend.rainDelay()`: command 0x08 with the end time, big endian.
pub fn rain_delay() -> Extend {
    let set = SetImpl::Native(Arc::new(|key, value, _| {
        Ok(
            rain_delay_request(value).map_or_else(SetResult::default, |(device, text)| SetResult {
                actions: vec![command(0x08, device.to_be_bytes().to_vec())],
                state: state(key, json!(text)),
            }),
        )
    }));
    Extend {
        exposes: vec![
            Expose::text("rain_delay", access::SET).with_description(
                "Schedule delay end time in ISO format with timezone (e.g. YYYY-MM-DDTHH:mm:ss+08:00), or \"0\" to disable",
            ),
        ],
        to_zigbee: vec![converter("rain_delay", Some(set), None)],
        ..Default::default()
    }
}

/// `sonoffExtend.irrigationPlanRemove(endpointNames)`: command 0x07 `[index]`.
pub fn irrigation_plan_remove(endpoint_names: Option<Vec<String>>) -> Extend {
    const KEY: &str = "irrigation_plan_remove";
    let expose = Expose::composite(KEY, KEY, access::SET)
        .with_description("Remove irrigation plan")
        .with_feature(
            Expose::numeric("plan_index", access::SET)
                .with_value_min(json!(0))
                .with_value_max(json!(5))
                .with_description("The index of the irrigation plan to remove"),
        );
    let set = SetImpl::Native(Arc::new(
        |key: &str, value: &Json, set: &SetMeta| -> Result<SetResult> {
            let object = assert_object(value, Some(key))?;
            let index = object.get("plan_index").map_or(f64::NAN, js::number);
            let byte = u8::try_from(js::to_uint32(index) & 0xff).unwrap_or(0);
            let settings = format!("irrigation_plan_settings_{}", js::number_to_string(index));
            let settings = match set.endpoint_name {
                Some(ep) => format!("{settings}_{ep}"),
                None => settings,
            };
            Ok(SetResult {
                actions: vec![command(0x07, vec![byte])],
                state: Payload::from_iter([
                    (key.to_string(), json!({"plan_index": number_json(index)})),
                    (settings, Json::Null),
                ]),
            })
        },
    ));
    Extend {
        exposes: composite_endpoints(expose, endpoint_names.as_deref()),
        to_zigbee: vec![ToZigbee {
            endpoints: endpoint_names,
            ..converter(KEY, Some(set), None)
        }],
        ..Default::default()
    }
}

/// `sonoffExtend.irrigationPlanRemovedReport(endpointNames)`: command 0x0a `[index]` from the
/// device after a plan was removed on it.
pub fn irrigation_plan_removed_report(endpoint_names: Option<Vec<String>>) -> Extend {
    const KEY: &str = "irrigation_plan_removed_report";
    let names = endpoint_names.clone();
    let from_zigbee = fz(
        CLUSTER,
        [MessageType::Raw],
        vec![],
        Arc::new(move |msg, meta| {
            let (0x0a, payload) = parse_raw_command(msg.frame()?)? else {
                return None;
            };
            if !from_endpoints(names.as_deref(), meta, msg) {
                return None;
            }
            let Some(&index) = payload.first() else {
                tracing::error!("irrigationPlanRemovedReport invalid payload length");
                return None;
            };
            Some(Payload::from_iter([
                (meta.postfix(KEY, msg), json!(index)),
                (
                    meta.postfix(&format!("irrigation_plan_settings_{index}"), msg),
                    Json::Null,
                ),
            ]))
        }),
    );
    let expose = Expose::numeric(KEY, access::STATE)
        .with_description("Local irrigation plan removed report")
        .with_value_min(json!(0))
        .with_value_max(json!(5));
    Extend {
        exposes: crate::devices::extends::expose_endpoints(expose, endpoint_names.as_deref()),
        from_zigbee: vec![from_zigbee],
        ..Default::default()
    }
}
