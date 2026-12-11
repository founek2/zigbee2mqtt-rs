//! `tuya.modernExtend.tuyaWeatherForecast()`: the weather a device with a display shows, set
//! through `temperature_N` / `humidity_N` / `condition_N` and sent again when it asks.

use std::sync::Arc;

use anyhow::Result;
use serde_json::Value as Json;

use super::CLUSTER;
use crate::{Action, Extend, Payload, RespondImpl, Responder, SetResult, ToZigbee};
use crate::{ZclAction, command_types};
use protocol::js;
use protocol::js::buffer::{Endian, IntFormat, read_int, write_int};
use protocol::zcl::specific::manu_specific_tuya::TuyaWeatherSync;

/// `TuyaWeatherID`
const TEMPERATURE: u8 = 1;
const HUMIDITY: u8 = 2;
const CONDITION: u8 = 3;

const U8: IntFormat = IntFormat::unsigned(1, Endian::Big);
const I16: IntFormat = IntFormat::signed(2, Endian::Big);

/// `M8ProTuyaWeatherCondition`, the default `weatherConditionMap`
pub const M8PRO_WEATHER_CONDITIONS: [(&str, u8); 24] = [
    ("sunny", 100),
    ("heavy_rain", 101),
    ("cloudy", 102),
    ("sandstorm", 103),
    ("light_snow", 104),
    ("snow", 105),
    ("freezing_fog", 106),
    ("rainstorm", 107),
    ("shower", 108),
    ("dust", 109),
    ("spit", 112),
    ("sleet", 113),
    ("yin", 114),
    ("freezing_rain", 115),
    ("rain", 118),
    ("fog", 121),
    ("heavy_shower", 123),
    ("heavy_snow", 124),
    ("heavy_downpour", 125),
    ("blizzard", 126),
    ("hailstone", 127),
    ("snow_shower", 130),
    ("haze", 140),
    ("thunder_shower", 143),
];

/// `tuyaWeatherForecast(args)`
#[derive(Clone, Debug)]
pub struct WeatherArgs {
    /// `includeCurrentWeather` (default true): day 0 is the current weather
    pub include_current: bool,
    /// `numberOfForecastDays` (default 3)
    pub days: u8,
    /// `correctForNegativeValues`: temperatures below 1 are sent one lower
    pub correct_negative: bool,
    /// `weatherConditionMap`: condition name → the device's number
    pub conditions: Vec<(String, Json)>,
}

/// `tuya.modernExtend.tuyaWeatherForecast()`
pub fn weather_forecast(args: WeatherArgs) -> Extend {
    let args = Arc::new(args);
    let first = u8::from(!args.include_current);
    let keys: Vec<String> = (first..=args.days)
        .flat_map(|i| {
            [
                format!("temperature_{i}"),
                format!("humidity_{i}"),
                format!("condition_{i}"),
            ]
        })
        .collect();
    let set_args = args.clone();
    let set = ToZigbee::new(keys).on_set(move |key, value, set| {
        // herdsman `meta.state[key] = value`, then the payload from the state
        let mut state = set.meta.state.clone();
        state.insert(key.to_string(), value.clone());
        let payload = sync_payload(&set_args, &state, set_args.days, set_args.include_current)?;
        Ok(SetResult {
            // not awaited; a failure isn't even logged
            actions: vec![Action::Optional(Box::new(sync(payload)))],
            state: Payload::from_iter([(key.to_string(), value.clone())]),
        })
    });
    let responder = Responder {
        cluster: CLUSTER.into(),
        types: command_types(["tuyaWeatherRequest"]).to_vec(),
        respond: RespondImpl::Native(Arc::new(move |msg, meta| {
            let bytes: Vec<u8> = msg.data.get("payload").map(byte_array).unwrap_or_default();
            let payload = parse_request(&bytes)
                .and_then(|(days, current)| sync_payload(&args, meta.state, days, current));
            match payload {
                Ok(payload) => vec![Action::Optional(Box::new(sync(payload)))],
                Err(e) => {
                    tracing::error!("Exception while calling fromZigbee converter: {e}");
                    vec![]
                }
            }
        })),
    };
    Extend {
        to_zigbee: vec![set],
        responders: vec![responder],
        ..Default::default()
    }
}

fn sync(payload: Vec<u8>) -> Action {
    Action::Zcl(ZclAction::cluster_command(&TuyaWeatherSync { payload }))
}

fn byte_array(v: &Json) -> Vec<u8> {
    v.as_array()
        .map(|a| {
            a.iter()
                .filter_map(|b| b.as_u64().and_then(|b| u8::try_from(b).ok()))
                .collect()
        })
        .unwrap_or_default()
}

/// The forecast days and whether the current weather is wanted, from a `tuyaWeatherRequest`
/// payload: length (u16), version, location type, the requested fields up to `0x12` (then the
/// days and a flag) or `0x13`, and the current weather flag.
fn parse_request(buf: &[u8]) -> Result<(u8, bool)> {
    let byte = |offset: &mut i64| -> Result<u8> {
        let b = read_int(buf, *offset, U8)?;
        *offset += 1;
        Ok(u8::try_from(b)?)
    };
    let mut offset = 4;
    read_int(buf, 0, IntFormat::unsigned(2, Endian::Little))?;
    read_int(buf, 3, U8)?;
    let mut next = byte(&mut offset)?;
    while next != 0x12 && next != 0x13 {
        next = byte(&mut offset)?;
    }
    let days = if next == 0x12 {
        let days = byte(&mut offset)?;
        byte(&mut offset)?;
        days
    } else {
        0
    };
    Ok((days, byte(&mut offset)? != 0))
}

/// `_prepareTuyaWeatherSyncPayload`: the values of `days` days from `state` (0 for those not
/// set), day 0 too when `current`. herdsman's buffer fits only 3 days with the current weather
/// and 3 without: other counts overflow it (a `RangeError`).
fn sync_payload(args: &WeatherArgs, state: &Payload, days: u8, current: bool) -> Result<Vec<u8>> {
    let mut buf = vec![0; 6 + if current { 6 } else { 1 } + usize::from(days) * 6];
    let mut offset = 0;
    let mut write = |v: &Json, format: IntFormat| -> Result<()> {
        write_int(&mut buf, v, offset, format)?;
        offset += i64::try_from(format.len())?;
        Ok(())
    };
    for b in [0x11, 0, 0x12, days, 0x13, u8::from(current)] {
        write(&Json::from(b), U8)?;
    }
    let first = u8::from(!current);
    for (id, name) in [
        (TEMPERATURE, "temperature"),
        (HUMIDITY, "humidity"),
        (CONDITION, "condition"),
    ] {
        write(&Json::from(id), U8)?;
        for i in first..=days {
            let v = state.get(&format!("{name}_{i}")).cloned();
            let (v, format) = match id {
                TEMPERATURE => (v.map(|v| corrected(args, v)), I16),
                HUMIDITY => (v, I16),
                // an unknown condition is `undefined`, written as 0
                _ => (v.map(|v| condition(args, &v)), U8),
            };
            write(&v.unwrap_or(Json::from(0)), format)?;
        }
    }
    write(&Json::from(0), U8)?;
    Ok(buf)
}

/// `_vCorr`
fn corrected(args: &WeatherArgs, v: Json) -> Json {
    let n = js::number(&v);
    if args.correct_negative && n < 1.0 {
        js::number_json(n - 1.0)
    } else {
        v
    }
}

/// `weatherConditionMap[value]`
fn condition(args: &WeatherArgs, v: &Json) -> Json {
    let name = js::string(v);
    args.conditions
        .iter()
        .find(|(n, _)| *n == name)
        .map_or(Json::Null, |(_, id)| id.clone())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn args(correct_negative: bool) -> WeatherArgs {
        WeatherArgs {
            include_current: true,
            days: 3,
            correct_negative,
            conditions: vec![("sunny".into(), json!(100)), ("rain".into(), json!(118))],
        }
    }

    #[test]
    fn the_sync_payload_lists_temperatures_humidities_and_conditions() {
        let state = json!({"temperature_0": -3, "humidity_0": 55, "condition_0": "rain",
                           "temperature_2": 21, "condition_1": "unknown"});
        let state = state.as_object().cloned().unwrap();
        let payload = sync_payload(&args(true), &state, 3, true).unwrap();
        #[rustfmt::skip]
        let expected = [0x11, 0, 0x12, 3, 0x13, 1,
            1, 0xff, 0xfc, 0, 0, 0, 21, 0, 0,
            2, 0, 55, 0, 0, 0, 0, 0, 0,
            3, 118, 0, 0, 0,
            0];
        assert_eq!(payload, expected);
        // without the current weather, nor the correction
        let payload = sync_payload(&args(false), &state, 3, false).unwrap();
        #[rustfmt::skip]
        let expected = [0x11, 0, 0x12, 3, 0x13, 0,
            1, 0, 0, 0, 21, 0, 0,
            2, 0, 0, 0, 0, 0, 0,
            3, 0, 0, 0,
            0];
        assert_eq!(payload, expected);
        // a value out of range (writeInt16BE), a buffer too short for 2 days
        let hot = json!({"temperature_1": 40000})
            .as_object()
            .cloned()
            .unwrap();
        assert!(sync_payload(&args(false), &hot, 3, false).is_err());
        assert!(sync_payload(&args(false), &state, 2, true).is_err());
    }

    #[test]
    fn requests_name_the_days_and_the_current_weather() {
        // length, version, location type, fields 1 2 3, 0x12, 3 days, 0x13 flag, current
        assert_eq!(
            parse_request(&[9, 0, 1, 0, 1, 2, 3, 0x12, 3, 0x13, 1]).unwrap(),
            (3, true)
        );
        assert_eq!(
            parse_request(&[9, 0, 1, 0, 1, 0x13, 0]).unwrap(),
            (0, false)
        );
        assert!(parse_request(&[9, 0, 1, 0, 1, 2]).is_err());
    }
}
