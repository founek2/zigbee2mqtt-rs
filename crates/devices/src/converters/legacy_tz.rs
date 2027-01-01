//! Smaller legacy `tz.*` converters: `identify`, `squawk`, `TYZB01_on_off`,
//! `thermostat_ac_louver_position`.

use anyhow::bail;
use serde_json::{Value as Json, json};

use super::{cluster_command, on_off_set, read, write};
use crate::exposes::presets;
use crate::utils::{assert_object, assert_string, get_from_lookup, get_key};
use crate::{Payload, SetResult, ToZigbee};
use protocol::js;
use protocol::js::buffer::{Endian, IntFormat, checked_int};
use protocol::zcl::specific::{gen_identify, gen_on_off, ss_ias_wd};

/// `tz.identify`: genIdentify `identify` for the value given, else the `identify_timeout`
/// option, else 3 seconds.
pub fn tz_identify() -> ToZigbee {
    ToZigbee::new(["identify"])
        .with_meta_options()
        .on_set(|_, value, set| {
            // `value ?? meta.options.identify_timeout ?? 3`
            let time = [Some(value), set.meta.options.get("identify_timeout")]
                .into_iter()
                .flatten()
                .find(|v| !v.is_null())
                .cloned()
                .unwrap_or(json!(3));
            let identifytime = checked_int(&time, IntFormat::unsigned(2, Endian::Little))?;
            Ok(SetResult {
                actions: vec![cluster_command(gen_identify::Identify {
                    identifytime: u16::try_from(identifytime)?,
                })],
                state: Payload::new(),
            })
        })
        .with_options(vec![presets::identify_timeout()])
}

/// `tz.squawk`: `{state, level?, strobe?}` as the ssIasWd `squawk` command.
pub fn tz_squawk() -> ToZigbee {
    ToZigbee::new(["squawk"]).on_set(|key, value, _| {
        let value = assert_object(value, Some(key))?;
        let state = [("system_is_armed", 0), ("system_is_disarmed", 1)];
        let level = [("low", 0), ("medium", 1), ("high", 2), ("very_high", 3)];
        let get = |k: &str| value.get(k).unwrap_or(&Json::Null);
        // `value.level || "very_high"`, `value.strobe != null ? value.strobe : false`
        let level_value = Some(get("level"))
            .filter(|v| js::truthy(v))
            .cloned()
            .unwrap_or(json!("very_high"));
        let strobe = js::truthy(get("strobe"));
        let info = get_from_lookup(get("state"), &state)?
            + (u8::from(strobe) << 4)
            + (get_from_lookup(&level_value, &level)? << 6);
        Ok(SetResult {
            actions: vec![cluster_command(ss_ias_wd::Squawk { squawkinfo: info })],
            state: Payload::new(),
        })
    })
}

/// `tz.TYZB01_on_off`: `tz.on_off`, then for `on` / `off` with `time_in_seconds` (of the
/// endpoint addressed, `time_in_seconds_<endpoint>`) an `onWithTimedOff` turning it back after
/// that time.
pub fn tz_tyzb01_on_off() -> ToZigbee {
    ToZigbee::new(["state", "time_in_seconds"])
        .on_set(|key, value, set| {
            let mut result = on_off_set(set.message.get("state"), set)?;
            let lower = assert_string(value, Some(key))?.to_lowercase();
            if lower != "on" && lower != "off" {
                return Ok(result);
            }
            let time = if set.message.contains_key("state") {
                set.message.get("time_in_seconds")
            } else {
                set.endpoint_name
                    .and_then(|n| set.message.get(&format!("time_in_seconds_{n}")))
            };
            let Some(time) = time.filter(|v| js::truthy(v)) else {
                return Ok(result);
            };
            let seconds = js::number(time);
            if seconds.fract() != 0.0 || !(0.0..=65534.0).contains(&seconds) {
                bail!(
                    "The time_in_seconds value must be convertible to an integer in the range: <0x0000, 0xFFFE>"
                );
            }
            let seconds = u16::try_from(js::to_uint32(seconds))?;
            let on = lower == "on";
            result
                .actions
                .push(cluster_command(gen_on_off::OnWithTimedOff {
                    ctrlbits: 0,
                    ontime: if on { 0 } else { seconds },
                    offwaittime: if on { seconds } else { 0 },
                }));
            Ok(result)
        })
        .on_get(|_, _| Ok(vec![read("genOnOff", &["onOff"])]))
}

/// herdsman `constants.thermostatAcLouverPositions` (0 and 1 are both `fully_closed`).
const AC_LOUVER_POSITIONS: [(i64, &str); 6] = [
    (0, "fully_closed"),
    (1, "fully_closed"),
    (2, "fully_open"),
    (3, "quarter_open"),
    (4, "half_open"),
    (5, "three_quarters_open"),
];

/// `tz.thermostat_ac_louver_position`: hvacThermostat `acLouverPosition` by name (`fully_closed`
/// is 1; a value without a name is written as it is).
pub fn tz_thermostat_ac_louver_position() -> ToZigbee {
    ToZigbee::new(["ac_louver_position"])
        .on_set(|key, value, _| {
            let position = if value.as_str() == Some("fully_closed") {
                json!(1)
            } else {
                get_key(&AC_LOUVER_POSITIONS, value).map_or_else(|| value.clone(), |k| json!(k))
            };
            Ok(SetResult {
                actions: vec![write("hvacThermostat", "acLouverPosition", position)],
                state: Payload::from_iter([(key.to_string(), value.clone())]),
            })
        })
        .on_get(|_, _| Ok(vec![read("hvacThermostat", &["acLouverPosition"])]))
}
