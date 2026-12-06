//! herdsman's legacy Tuya datapoint sensor converters (lib/legacy.ts): `tuya_water_leak`,
//! `TS0222`, `tuya_air_quality` and `tuya_dinrail_switch`.

use std::sync::Arc;

use serde_json::Value as Json;

use super::super::CLUSTER;
use super::super::datapoints::data_value;
use super::{dp_of, dp_values, first_dp_value};
use crate::devices::converters::fz;
use crate::devices::number::number_json;
use crate::devices::{FromZigbee, Meta, Payload, PayloadExt, ZclMessage, command_types};
use crate::js;

/// `dataPoints.state`
const STATE: u8 = 1;
/// `dataPoints.waterLeak`
const WATER_LEAK: u8 = 101;

/// The air quality sensors publishing DP 22 as CO2 (else formaldehyde).
const CO2_ON_22: [&str; 4] = [
    "_TZE200_dwcarsat",
    "_TZE200_ryfmq5rl",
    "_TZE200_mja3fuja",
    "_TZE204_dwcarsat",
];
/// The air quality sensors publishing DP 2 as PM2.5 (else CO2).
const PM25_ON_2: [&str; 2] = ["_TZE200_dwcarsat", "_TZE204_dwcarsat"];

/// `{[key]: value / divisor}`
fn scaled(key: &str, value: &Json, divisor: f64) -> Payload {
    let mut result = Payload::new();
    result.set(key, number_json(js::number(value) / divisor));
    result
}

/// `legacy.fromZigbee.tuya_water_leak`: datapoint 101.
fn water_leak(msg: &ZclMessage) -> Option<Payload> {
    let (dp, value) = first_dp_value(msg)?;
    (dp == WATER_LEAK).then(|| Payload::from_iter([("water_leak".into(), value)]))
}

/// `legacy.fromZigbee.TS0222`: illuminance on datapoint 2, battery on 4, of every datapoint.
fn ts0222(msg: &ZclMessage) -> Payload {
    let mut result = Payload::new();
    for dp_value in dp_values(msg) {
        match dp_of(dp_value) {
            Some(2) => result.set("illuminance", data_value(dp_value)),
            Some(4) => result.set("battery", data_value(dp_value)),
            dp => tracing::debug!("Unrecognized DP #{dp:?} with data {dp_value}"),
        }
    }
    result
}

/// `legacy.fromZigbee.tuya_air_quality`: what datapoints 2 and 22 measure depends on the
/// manufacturer.
fn air_quality(msg: &ZclMessage, meta: &Meta) -> Option<Payload> {
    let (dp, value) = first_dp_value(msg)?;
    let manufacturer = meta.device.manuf_name.as_deref().unwrap_or_default();
    let number = js::number(&value);
    Some(match dp {
        18 => {
            let signed = if number > f64::from(0x2000) {
                number - f64::from(0xffff)
            } else {
                number
            };
            scaled("temperature", &Json::from(signed), 10.0)
        }
        19 => scaled("humidity", &value, 10.0),
        22 if CO2_ON_22.contains(&manufacturer) => scaled("co2", &value, 1.0),
        22 | 20 => scaled("formaldehyd", &value, 1.0),
        2 if PM25_ON_2.contains(&manufacturer) => {
            // values above the sensor's range (0..1000 ug/m3) are wrong
            if number > 1000.0 {
                return None;
            }
            scaled("pm25", &value, 1.0)
        }
        2 if manufacturer == "_TZE200_ryfmq5rl" => scaled("formaldehyd", &value, 100.0),
        2 if manufacturer == "_TZE200_mja3fuja" => scaled("formaldehyd", &value, 1.0),
        2 => scaled("co2", &value, 1.0),
        21 if manufacturer == "_TZE200_ryfmq5rl" => scaled("voc", &value, 10.0),
        21 => scaled("voc", &value, 1.0),
        _ => {
            tracing::debug!("Unrecognized DP #{dp} with data {value}");
            return None;
        }
    })
}

/// `legacy.fromZigbee.tuya_dinrail_switch`: state and the power meter (datapoints 17..20).
fn dinrail_switch(msg: &ZclMessage) -> Option<Payload> {
    let (dp, value) = first_dp_value(msg)?;
    Some(match dp {
        STATE => {
            let state = if js::truthy(&value) { "ON" } else { "OFF" };
            Payload::from_iter([("state".into(), state.into())])
        }
        17 => scaled("energy", &value, 100.0),
        18 => scaled("current", &value, 1000.0),
        19 => scaled("power", &value, 10.0),
        20 => scaled("voltage", &value, 10.0),
        _ => {
            tracing::debug!("Unrecognized DP #{dp} with data {value}");
            return None;
        }
    })
}

/// `legacy.fromZigbee.tuya_water_leak`
pub fn fz_water_leak() -> FromZigbee {
    let types = command_types(["dataReport"]);
    fz(CLUSTER, types, vec![], Arc::new(|msg, _| water_leak(msg)))
}

/// `legacy.fromZigbee.TS0222`
pub fn fz_ts0222() -> FromZigbee {
    let types = command_types(["dataResponse", "dataReport"]);
    fz(CLUSTER, types, vec![], Arc::new(|msg, _| Some(ts0222(msg))))
}

/// `legacy.fromZigbee.tuya_air_quality`
pub fn fz_air_quality() -> FromZigbee {
    let types = command_types(["dataReport", "dataResponse"]);
    fz(CLUSTER, types, vec![], Arc::new(air_quality))
}

/// `legacy.fromZigbee.tuya_dinrail_switch`
pub fn fz_dinrail_switch() -> FromZigbee {
    let types = command_types(["dataReport", "dataResponse", "activeStatusReport"]);
    fz(
        CLUSTER,
        types,
        vec![],
        Arc::new(|msg, _| dinrail_switch(msg)),
    )
}
