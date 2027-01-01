//! ZCL thermostats (hvacThermostat): `fz.thermostat` and the `tz.thermostat_*` converters.

use std::sync::Arc;

use anyhow::Result;
use serde_json::{Value as Json, json};

use super::{fz, read};
use crate::exposes::{Expose, access};
use crate::light::map_number_range;
use crate::utils::{assert_number, get_from_lookup, get_key};
use crate::{
    Action, FromZigbee, Meta, Payload, REPORT, SetResult, ToZigbee, ZclAction, number_json,
};
use protocol::js;
use protocol::types::Ieee;

mod attributes;
mod schedule;
mod user_interface;

#[cfg(test)]
mod tests;

pub use attributes::{
    SetpointLimit, tz_clear_weekly_schedule, tz_programming_operation_mode, tz_relay_status_log,
    tz_remote_sensing, tz_setpoint_limit, tz_setpoint_raise_lower, tz_temperature_setpoint_hold,
    tz_temperature_setpoint_hold_duration,
};
pub(crate) use schedule::DAYS_OF_WEEK;
pub use schedule::{fz_weekly_schedule, tz_weekly_schedule};
pub(crate) use user_interface::{FAN_MODES, KEYPAD_LOCKOUT, TEMPERATURE_DISPLAY};
pub use user_interface::{
    fz_fan, fz_hvac_user_interface, tz_fan_mode, tz_keypad_lockout, tz_temperature_display_mode,
};

const CLUSTER: &str = "hvacThermostat";

/// `constants.thermostatSystemModes`
pub const SYSTEM_MODES: &[(i64, &str)] = &[
    (0, "off"),
    (1, "auto"),
    (3, "cool"),
    (4, "heat"),
    (5, "emergency_heating"),
    (6, "precooling"),
    (7, "fan_only"),
    (8, "dry"),
    (9, "sleep"),
];
/// `legacy.thermostatSystemModes` (looked up when the value isn't one of [`SYSTEM_MODES`])
const LEGACY_SYSTEM_MODES: &[(i64, &str)] = &[
    (0, "off"),
    (1, "auto"),
    (3, "cool"),
    (4, "heat"),
    (5, "emergency heating"),
    (6, "precooling"),
    (7, "fan_only"),
    (8, "dry"),
    (9, "Sleep"),
];
const RUNNING_STATES: &[(i64, &str)] = &[
    (0, "idle"),
    (1, "heat"),
    (2, "cool"),
    (4, "fan_only"),
    (5, "heat"),
    (6, "cool"),
    (8, "heat"),
    (9, "heat"),
    (10, "cool"),
    (12, "cool"),
    (14, "cool"),
    (15, "cool"),
    (22, "cool"),
    (33, "heat"),
    (34, "cool"),
    (65, "heat"),
    (66, "cool"),
    (32768, "idle"),
    (32769, "heat"),
];
const RUNNING_MODES: &[(i64, &str)] = &[(0, "off"), (3, "cool"), (4, "heat")];
const CONTROL_SEQUENCES: &[(i64, &str)] = &[
    (0, "cooling_only"),
    (1, "cooling_with_reheat"),
    (2, "heating_only"),
    (3, "heating_with_reheat"),
    (4, "cooling_and_heating_4-pipes"),
    (5, "cooling_and_heating_4-pipes_with_reheat"),
];
const PROGRAMMING_MODES: &[(i64, &str)] = &[
    (0, "setpoint"),
    (1, "schedule"),
    (3, "schedule_with_preheat"),
    (4, "eco"),
    (5, "schedule_with_eco"),
];
const SETPOINT_SOURCES: &[(i64, &str)] = &[(0, "manual"), (1, "schedule"), (2, "externally")];
const LOUVER_POSITIONS: &[(i64, &str)] = &[
    (0, "fully_closed"),
    (1, "fully_closed"),
    (2, "fully_open"),
    (3, "quarter_open"),
    (4, "half_open"),
    (5, "three_quarters_open"),
];

/// `precisionRound(v, 2) / 100`, published when not below -273.15 (`check_absolute`)
fn hundredths(v: &Json, check_absolute: bool) -> Option<Json> {
    let value = crate::number::js_precision_round(js::attribute_number(v), 2) / 100.0;
    (!check_absolute || value >= -273.15).then(|| number_json(value))
}

/// herdsman's `date = new Date(2000, 0, 1); date.setSeconds(seconds)` as
/// `utils.toLocalISOString` writes it, in the time zone `tz`: the seconds are added to the wall
/// clock, so midnight stays midnight in summer time. `None` when that is no time: herdsman
/// writes JavaScript's Invalid Date as `NaN-NaN-NaNTNaN:NaN:NaN-NaN:NaN`, which isn't published
/// here (docs/reference/compatibility.md). chrono's range (±262143 years) ends a little before
/// JavaScript's (±8.64e15 ms, ±275760 years); the years between are no times here either.
fn local_iso<Tz: chrono::TimeZone>(seconds: i64, tz: &Tz) -> Option<String> {
    let start = chrono::NaiveDate::from_ymd_opt(2000, 1, 1)?.and_hms_opt(0, 0, 0)?;
    let wall = start.checked_add_signed(chrono::TimeDelta::try_seconds(seconds)?)?;
    let utc = crate::utils::local_to_utc_in(wall, tz);
    Some(crate::utils::local_iso_string(utc.with_timezone(tz)))
}

/// `setpoint_change_source_timestamp`; a value that is no time is left out, with a warning.
fn setpoint_change_timestamp(ieee: Ieee, value: &Json) -> Option<Json> {
    let iso = value.as_i64().and_then(|s| local_iso(s, &chrono::Local));
    if iso.is_none() {
        tracing::warn!(
            "{ieee}: setpointChangeSourceTimeStamp {value} is not a valid time, ignored"
        );
    }
    iso.map(Json::String)
}

/// The `fz.thermostat` values in herdsman's order.
#[expect(
    clippy::too_many_lines,
    reason = "one branch per attribute, in herdsman's order"
)]
fn thermostat_values(d: &Payload, dont_map_pi: bool, ieee: Ieee) -> Vec<(&'static str, Json)> {
    // `utils.getFromLookup`: an unknown value throws, and the property is left out
    let lookup = |v: &Json, table: &[(i64, &str)]| get_from_lookup(v, table).ok().map(|n| json!(n));
    let mut out = vec![];
    let mut put = |key: &'static str, v: Option<Json>| {
        if let Some(v) = v {
            out.push((key, v));
        }
    };
    let get = |k: &str| d.get(k);
    put(
        "local_temperature",
        get("localTemp").and_then(|v| hundredths(v, true)),
    );
    put(
        "local_temperature_calibration",
        get("localTemperatureCalibration").map(|v| {
            number_json(crate::number::js_precision_round(js::attribute_number(v), 2) / 10.0)
        }),
    );
    put(
        "outdoor_temperature",
        get("outdoorTemp").and_then(|v| hundredths(v, true)),
    );
    put(
        "occupancy",
        get("occupancy").map(|v| json!(js::attribute_number(v) % 2.0 > 0.0)),
    );
    put(
        "occupied_heating_setpoint",
        get("occupiedHeatingSetpoint").and_then(|v| hundredths(v, true)),
    );
    put(
        "unoccupied_heating_setpoint",
        get("unoccupiedHeatingSetpoint").and_then(|v| hundredths(v, false)),
    );
    put(
        "occupied_cooling_setpoint",
        get("occupiedCoolingSetpoint").and_then(|v| hundredths(v, false)),
    );
    put(
        "unoccupied_cooling_setpoint",
        get("unoccupiedCoolingSetpoint").and_then(|v| hundredths(v, false)),
    );
    put(
        "setpoint_change_amount",
        get("setpointChangeAmount").map(|v| number_json(js::attribute_number(v) / 100.0)),
    );
    put(
        "setpoint_change_source",
        get("setpointChangeSource").and_then(|v| lookup(v, SETPOINT_SOURCES)),
    );
    put(
        "setpoint_change_source_timestamp",
        get("setpointChangeSourceTimeStamp").and_then(|v| setpoint_change_timestamp(ieee, v)),
    );
    put(
        "remote_sensing",
        get("remoteSensing").and_then(Json::as_u64).map(|v| {
            let at = |bit: u64| {
                if v & bit != 0 {
                    "remotely"
                } else {
                    "internally"
                }
            };
            json!({"local_temperature": at(1), "outdoor_temperature": at(2), "occupancy": at(4)})
        }),
    );
    put(
        "control_sequence_of_operation",
        get("ctrlSeqeOfOper").and_then(|v| lookup(v, CONTROL_SEQUENCES)),
    );
    put(
        "programming_operation_mode",
        get("programingOperMode").and_then(|v| lookup(v, PROGRAMMING_MODES)),
    );
    put(
        "system_mode",
        get("systemMode").and_then(|v| lookup(v, SYSTEM_MODES)),
    );
    put(
        "running_mode",
        get("runningMode").and_then(|v| lookup(v, RUNNING_MODES)),
    );
    put(
        "running_state",
        get("runningState").and_then(|v| lookup(v, RUNNING_STATES)),
    );
    let demand = |v: &Json| {
        let max = if dont_map_pi { 100.0 } else { 255.0 };
        number_json(map_number_range(
            js::attribute_number(v),
            0.0,
            max,
            0.0,
            100.0,
            0,
        ))
    };
    put("pi_heating_demand", get("pIHeatingDemand").map(demand));
    put("pi_cooling_demand", get("pICoolingDemand").map(demand));
    put(
        "temperature_setpoint_hold",
        get("tempSetpointHold").map(|v| json!(v.as_f64() == Some(1.0))),
    );
    put(
        "temperature_setpoint_hold_duration",
        get("tempSetpointHoldDuration").cloned(),
    );
    for (key, attr) in [
        ("min_heat_setpoint_limit", "minHeatSetpointLimit"),
        ("max_heat_setpoint_limit", "maxHeatSetpointLimit"),
        ("abs_min_heat_setpoint_limit", "absMinHeatSetpointLimit"),
        ("abs_max_heat_setpoint_limit", "absMaxHeatSetpointLimit"),
        ("abs_min_cool_setpoint_limit", "absMinCoolSetpointLimit"),
        ("abs_max_cool_setpoint_limit", "absMaxCoolSetpointLimit"),
        ("min_setpoint_dead_band", "minSetpointDeadBand"),
    ] {
        put(key, get(attr).and_then(|v| hundredths(v, true)));
    }
    put(
        "ac_louver_position",
        get("acLouverPosition").and_then(|v| lookup(v, LOUVER_POSITIONS)),
    );
    out
}

/// `fz.thermostat`; `dont_map_pi`: `meta.thermostat.dontMapPIHeatingDemand` (the demand is
/// already 0..100).
pub fn fz_thermostat(dont_map_pi: bool) -> FromZigbee {
    fz(
        CLUSTER,
        REPORT,
        vec![],
        Arc::new(move |msg, meta| {
            Some(
                thermostat_values(&msg.data, dont_map_pi, meta.device.ieee_addr)
                    .into_iter()
                    .map(|(k, v)| (meta.postfix(k, msg), v))
                    .collect(),
            )
        }),
    )
}

fn write(attribute: &str, value: Json) -> Action {
    Action::Zcl(ZclAction::write(
        CLUSTER,
        vec![(attribute.into(), None, value)],
    ))
}

/// What a converter of one attribute publishes after the write.
#[derive(Clone, Copy)]
enum Publish {
    /// `{[key]: value}`
    Value,
    Nothing,
}

/// A set / get converter of one attribute of `cluster`; `encode` makes the written value.
fn cluster_attribute(
    cluster: &'static str,
    (key, attribute): (&'static str, &'static str),
    options: Vec<Expose>,
    publish: Publish,
    encode: impl Fn(&Json, &Meta) -> Result<Json> + Send + Sync + 'static,
) -> ToZigbee {
    ToZigbee::new([key])
        .with_options(options)
        .on_set(move |key, value, set| {
            let write = ZclAction::write(
                cluster,
                vec![(attribute.into(), None, encode(value, &set.meta)?)],
            );
            let state = match publish {
                Publish::Value => Payload::from_iter([(key.to_string(), value.clone())]),
                Publish::Nothing => Payload::new(),
            };
            Ok(SetResult {
                actions: vec![Action::Zcl(write)],
                state,
            })
        })
        .get_actions(vec![read(cluster, &[attribute])])
}

/// A set / get converter of one hvacThermostat attribute publishing the value; `encode` makes
/// the written value.
fn attribute(
    key: &'static str,
    attribute: &'static str,
    options: Vec<Expose>,
    encode: impl Fn(&Json, &Meta) -> Result<Json> + Send + Sync + 'static,
) -> ToZigbee {
    cluster_attribute(CLUSTER, (key, attribute), options, Publish::Value, encode)
}

/// A get only converter reading one hvacThermostat attribute.
fn read_only(key: &str, attribute: &str) -> ToZigbee {
    super::tz_read(key, CLUSTER, &[attribute])
}

/// `tz.thermostat_local_temperature` (get only)
pub fn tz_local_temperature() -> ToZigbee {
    read_only("local_temperature", "localTemp")
}

/// `tz.thermostat_running_state` (get only)
pub fn tz_running_state() -> ToZigbee {
    read_only("running_state", "runningState")
}

/// `tz.thermostat_running_mode` (get only)
pub fn tz_running_mode() -> ToZigbee {
    read_only("running_mode", "runningMode")
}

/// `tz.thermostat_pi_heating_demand` (get only)
pub fn tz_pi_heating_demand() -> ToZigbee {
    read_only("pi_heating_demand", "pIHeatingDemand")
}

/// `tz.thermostat_outdoor_temperature` (get only)
pub fn tz_outdoor_temperature() -> ToZigbee {
    read_only("outdoor_temperature", "outdoorTemp")
}

/// `tz.thermostat_occupancy` (get only)
pub fn tz_occupancy() -> ToZigbee {
    read_only("occupancy", "occupancy")
}

/// `tz.thermostat_local_temperature_calibration`: tenths
pub fn tz_local_temperature_calibration() -> ToZigbee {
    attribute(
        "local_temperature_calibration",
        "localTemperatureCalibration",
        vec![],
        |v, _| Ok(number_json((assert_number(v, None)? * 10.0).round())),
    )
}

/// `Number(x.toFixed(n))`
fn to_fixed(v: f64, n: usize) -> f64 {
    js::to_fixed(v, n).parse().unwrap_or(f64::NAN)
}

/// `utils.normalizeCelsiusVersionOfFahrenheit`: the Celsius value of the nearest half degree
/// Fahrenheit.
fn normalize_fahrenheit(c: f64) -> f64 {
    let f = c * 1.8 + 32.0;
    let rounded = to_fixed(to_fixed(f * 2.0, 1).round() / 2.0, 1);
    to_fixed((rounded - 32.0) / 1.8, 2)
}

/// The setpoint written for `value` °C: half degrees (or the nearest half degree Fahrenheit
/// with the `thermostat_unit: fahrenheit` option), in hundredths. `key` names the property in
/// the error of a value that isn't a number.
fn setpoint_value(value: &Json, meta: &Meta, key: Option<&str>) -> Result<Json> {
    let v = assert_number(value, key)?;
    let fahrenheit = meta.options.get("thermostat_unit") == Some(&json!("fahrenheit"));
    let result = if fahrenheit {
        (normalize_fahrenheit(v) * 100.0).round()
    } else {
        to_fixed(to_fixed(v * 2.0, 1).round() / 2.0, 1) * 100.0
    };
    Ok(number_json(result))
}

/// `options.thermostat_unit()`
pub fn thermostat_unit() -> Expose {
    Expose::enumeration(
        "thermostat_unit",
        access::SET,
        vec![json!("celsius"), json!("fahrenheit")],
    )
    .with_description("Controls the temperature unit of the thermostat (default celsius).")
}

/// A setpoint of hvacThermostat (herdsman-converters `SETPOINT_LOOKUP`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Setpoint {
    OccupiedHeating,
    UnoccupiedHeating,
    OccupiedCooling,
    UnoccupiedCooling,
}

impl Setpoint {
    pub const ALL: [Self; 4] = [
        Self::OccupiedHeating,
        Self::UnoccupiedHeating,
        Self::OccupiedCooling,
        Self::UnoccupiedCooling,
    ];

    /// The state property.
    pub fn key(self) -> &'static str {
        match self {
            Self::OccupiedHeating => "occupied_heating_setpoint",
            Self::UnoccupiedHeating => "unoccupied_heating_setpoint",
            Self::OccupiedCooling => "occupied_cooling_setpoint",
            Self::UnoccupiedCooling => "unoccupied_cooling_setpoint",
        }
    }

    /// The hvacThermostat attribute.
    pub fn attribute(self) -> &'static str {
        match self {
            Self::OccupiedHeating => "occupiedHeatingSetpoint",
            Self::UnoccupiedHeating => "unoccupiedHeatingSetpoint",
            Self::OccupiedCooling => "occupiedCoolingSetpoint",
            Self::UnoccupiedCooling => "unoccupiedCoolingSetpoint",
        }
    }

    pub fn from_attribute(attribute: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|s| s.attribute() == attribute)
    }
}

/// `tz.thermostat_occupied_heating_setpoint` / `unoccupied_heating_setpoint` /
/// `occupied_cooling_setpoint` / `unoccupied_cooling_setpoint`
pub fn tz_setpoint(setpoint: Setpoint) -> ToZigbee {
    let key = setpoint.key();
    attribute(
        key,
        setpoint.attribute(),
        vec![thermostat_unit()],
        move |v, meta| setpoint_value(v, meta, Some(key)),
    )
}

/// `tz.thermostat_system_mode`: the current names, then the legacy ones, else the value as it
/// is (which the write then rejects)
pub fn tz_system_mode() -> ToZigbee {
    attribute("system_mode", "systemMode", vec![], |v, _| {
        Ok(get_key(SYSTEM_MODES, v)
            .copied()
            .or_else(|| get_key(LEGACY_SYSTEM_MODES, v).copied())
            .map_or_else(|| v.clone(), |k| json!(k)))
    })
}

/// `tz.thermostat_control_sequence_of_operation`: also stored in the attribute cache (devices
/// with exposes depending on it)
pub fn tz_control_sequence_of_operation() -> ToZigbee {
    ToZigbee::new(["control_sequence_of_operation"])
        .on_set(|key, value, _| {
            let v = get_key(CONTROL_SEQUENCES, value)
                .copied()
                .map_or_else(|| value.clone(), |k| json!(k));
            Ok(SetResult {
                actions: vec![
                    write("ctrlSeqeOfOper", v.clone()),
                    Action::Zcl(ZclAction::SaveAttributes {
                        endpoint: None,
                        cluster: CLUSTER.into(),
                        data: Payload::from_iter([("ctrlSeqeOfOper".to_string(), v)]),
                    }),
                ],
                state: Payload::from_iter([(key.to_string(), value.clone())]),
            })
        })
        .on_get(|_, _| Ok(vec![read(CLUSTER, &["ctrlSeqeOfOper"])]))
}
