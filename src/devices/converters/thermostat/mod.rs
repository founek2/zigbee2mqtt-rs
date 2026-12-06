//! ZCL thermostats (hvacThermostat): `fz.thermostat` and the `tz.thermostat_*` converters.

use std::sync::Arc;

use anyhow::Result;
use serde_json::{Value as Json, json};

use super::{fz, read};
use crate::devices::exposes::{Expose, access};
use crate::devices::light::map_number_range;
use crate::devices::utils::assert_number;
use crate::devices::{
    Action, FromZigbee, GetImpl, Meta, Payload, REPORT, SetImpl, SetResult, ToZigbee, ZclAction,
    number_json,
};
use crate::js;

mod attributes;
mod schedule;
mod user_interface;

pub use attributes::{
    SetpointLimit, tz_clear_weekly_schedule, tz_programming_operation_mode, tz_relay_status_log,
    tz_remote_sensing, tz_setpoint_limit, tz_setpoint_raise_lower, tz_temperature_setpoint_hold,
    tz_temperature_setpoint_hold_duration,
};
pub(crate) use schedule::DAYS_OF_WEEK;
pub use schedule::{fz_weekly_schedule, tz_weekly_schedule};
pub use user_interface::{
    fz_fan, fz_hvac_user_interface, tz_fan_mode, tz_keypad_lockout, tz_temperature_display_mode,
};

const CLUSTER: &str = "hvacThermostat";

/// `constants.thermostatSystemModes`
pub const SYSTEM_MODES: &[(u64, &str)] = &[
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
const LEGACY_SYSTEM_MODES: &[(u64, &str)] = &[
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
const RUNNING_STATES: &[(u64, &str)] = &[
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
const RUNNING_MODES: &[(u64, &str)] = &[(0, "off"), (3, "cool"), (4, "heat")];
const CONTROL_SEQUENCES: &[(u64, &str)] = &[
    (0, "cooling_only"),
    (1, "cooling_with_reheat"),
    (2, "heating_only"),
    (3, "heating_with_reheat"),
    (4, "cooling_and_heating_4-pipes"),
    (5, "cooling_and_heating_4-pipes_with_reheat"),
];
const PROGRAMMING_MODES: &[(u64, &str)] = &[
    (0, "setpoint"),
    (1, "schedule"),
    (3, "schedule_with_preheat"),
    (4, "eco"),
];
const SETPOINT_SOURCES: &[(u64, &str)] = &[(0, "manual"), (1, "schedule"), (2, "externally")];
const LOUVER_POSITIONS: &[(u64, &str)] = &[
    (0, "fully_closed"),
    (1, "fully_closed"),
    (2, "fully_open"),
    (3, "quarter_open"),
    (4, "half_open"),
    (5, "three_quarters_open"),
];

/// `utils.getFromLookup(value, table)`: errors for an unknown value (the converter publishes
/// nothing then, as herdsman's throw does).
fn name(v: &Json, table: &[(u64, &str)]) -> Option<Json> {
    let v = v.as_u64()?;
    table.iter().find(|(k, _)| *k == v).map(|(_, n)| json!(n))
}

/// `precisionRound(v, 2) / 100`, published when not below -273.15 (`check_absolute`)
fn hundredths(v: &Json, check_absolute: bool) -> Option<Json> {
    let value = crate::devices::number::js_precision_round(js::number(v), 2) / 100.0;
    (!check_absolute || value >= -273.15).then(|| number_json(value))
}

/// `utils.toLocalISOString` of `seconds` after 2000-01-01 local time.
fn local_iso(seconds: i64) -> String {
    use chrono::{Local, TimeZone};
    let start = Local
        .with_ymd_and_hms(2000, 1, 1, 0, 0, 0)
        .single()
        .expect("unambiguous");
    let date = start + chrono::Duration::seconds(seconds);
    date.format("%Y-%m-%dT%H:%M:%S%:z").to_string()
}

/// The `fz.thermostat` values in herdsman's order.
#[expect(
    clippy::too_many_lines,
    reason = "one branch per attribute, in herdsman's order"
)]
fn thermostat_values(d: &Payload, dont_map_pi: bool) -> Vec<(&'static str, Json)> {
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
            number_json(crate::devices::number::js_precision_round(js::number(v), 2) / 10.0)
        }),
    );
    put(
        "outdoor_temperature",
        get("outdoorTemp").and_then(|v| hundredths(v, true)),
    );
    put(
        "occupancy",
        get("occupancy").map(|v| json!(js::number(v) % 2.0 > 0.0)),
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
        get("setpointChangeAmount").map(|v| number_json(js::number(v) / 100.0)),
    );
    put(
        "setpoint_change_source",
        get("setpointChangeSource").and_then(|v| name(v, SETPOINT_SOURCES)),
    );
    put(
        "setpoint_change_source_timestamp",
        get("setpointChangeSourceTimeStamp")
            .and_then(Json::as_i64)
            .map(|s| json!(local_iso(s))),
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
        get("ctrlSeqeOfOper").and_then(|v| name(v, CONTROL_SEQUENCES)),
    );
    put(
        "programming_operation_mode",
        get("programingOperMode").and_then(|v| name(v, PROGRAMMING_MODES)),
    );
    put(
        "system_mode",
        get("systemMode").and_then(|v| name(v, SYSTEM_MODES)),
    );
    put(
        "running_mode",
        get("runningMode").and_then(|v| name(v, RUNNING_MODES)),
    );
    put(
        "running_state",
        get("runningState").and_then(|v| name(v, RUNNING_STATES)),
    );
    let demand = |v: &Json| {
        let max = if dont_map_pi { 100.0 } else { 255.0 };
        number_json(map_number_range(js::number(v), 0.0, max, 0.0, 100.0, 0))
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
        get("acLouverPosition").and_then(|v| name(v, LOUVER_POSITIONS)),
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
                thermostat_values(&msg.data, dont_map_pi)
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

/// A set / get converter of one hvacThermostat attribute; `encode` makes the written value.
fn attribute(
    key: &'static str,
    attribute: &'static str,
    options: Vec<Expose>,
    encode: impl Fn(&Json, &Meta) -> Result<Json> + Send + Sync + 'static,
) -> ToZigbee {
    ToZigbee::new([key])
        .with_options(options)
        .on_set(move |key, value, set| {
            Ok(SetResult {
                actions: vec![write(attribute, encode(value, &set.meta)?)],
                state: Payload::from_iter([(key.to_string(), value.clone())]),
            })
        })
        .get_actions(vec![read(CLUSTER, &[attribute])])
}

/// A get only converter reading one hvacThermostat attribute.
fn read_only(key: &str, attribute: &str) -> ToZigbee {
    ToZigbee::new([key]).get_actions(vec![read(CLUSTER, &[attribute])])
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
fn to_fixed(v: f64, n: i32) -> f64 {
    let f = 10f64.powi(n);
    (v * f).round() / f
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

/// `utils.getKey(table, value)` (first key in ascending order)
fn key_of(table: &[(u64, &str)], value: &Json) -> Option<u64> {
    let v = value.as_str()?;
    table.iter().find(|(_, n)| *n == v).map(|(k, _)| *k)
}

/// `tz.thermostat_system_mode`: the current names, then the legacy ones, else the value as it
/// is (which the write then rejects)
pub fn tz_system_mode() -> ToZigbee {
    attribute("system_mode", "systemMode", vec![], |v, _| {
        Ok(key_of(SYSTEM_MODES, v)
            .or_else(|| key_of(LEGACY_SYSTEM_MODES, v))
            .map_or_else(|| v.clone(), |k| json!(k)))
    })
}

/// `tz.thermostat_control_sequence_of_operation`: also stored in the attribute cache (devices
/// with exposes depending on it)
pub fn tz_control_sequence_of_operation() -> ToZigbee {
    ToZigbee {
        keys: vec!["control_sequence_of_operation".into()],
        set: Some(SetImpl::Native(Arc::new(|key, value, _| {
            let v = key_of(CONTROL_SEQUENCES, value).map_or_else(|| value.clone(), |k| json!(k));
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
        }))),
        get: Some(GetImpl::Native(Arc::new(|_, _| {
            Ok(vec![read(CLUSTER, &["ctrlSeqeOfOper"])])
        }))),
        ..Default::default()
    }
}
