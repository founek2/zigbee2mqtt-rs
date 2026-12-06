//! The remaining `tz.thermostat_*` converters of hvacThermostat attributes and commands.

use anyhow::{Result, bail};
use serde_json::{Value as Json, json};

use super::{
    CLUSTER, PROGRAMMING_MODES, attribute, key_of, setpoint_value, thermostat_unit, write,
};
use crate::devices::converters::{cluster_command, read};
use crate::devices::utils::assert_object;
use crate::devices::{Fields, Payload, SetResult, ToZigbee};
use crate::js;
use crate::protocol::zcl::specific::hvac_thermostat::{
    ClearWeeklySchedule, GetRelayStatusLog, SetpointRaiseLower,
};

/// A setpoint limit of hvacThermostat, written like the setpoints.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SetpointLimit {
    MinHeat,
    MaxHeat,
    MinCool,
    MaxCool,
}

impl SetpointLimit {
    pub const ALL: [Self; 4] = [Self::MinHeat, Self::MaxHeat, Self::MinCool, Self::MaxCool];

    /// The state property.
    pub fn key(self) -> &'static str {
        match self {
            Self::MinHeat => "min_heat_setpoint_limit",
            Self::MaxHeat => "max_heat_setpoint_limit",
            Self::MinCool => "min_cool_setpoint_limit",
            Self::MaxCool => "max_cool_setpoint_limit",
        }
    }

    /// The hvacThermostat attribute.
    fn attribute(self) -> &'static str {
        match self {
            Self::MinHeat => "minHeatSetpointLimit",
            Self::MaxHeat => "maxHeatSetpointLimit",
            Self::MinCool => "minCoolSetpointLimit",
            Self::MaxCool => "maxCoolSetpointLimit",
        }
    }
}

/// `tz.thermostat_min_heat_setpoint_limit` / `max_heat_setpoint_limit` /
/// `min_cool_setpoint_limit` / `max_cool_setpoint_limit`
pub fn tz_setpoint_limit(limit: SetpointLimit) -> ToZigbee {
    let key = limit.key();
    // herdsman's min_heat_setpoint_limit asserts the number without naming the property
    let named = (limit != SetpointLimit::MinHeat).then_some(key);
    attribute(
        key,
        limit.attribute(),
        vec![thermostat_unit()],
        move |v, meta| setpoint_value(v, meta, named),
    )
}

/// A converter writing the value as it is, without a state.
fn raw_attribute(key: &str, attribute_name: &'static str) -> ToZigbee {
    ToZigbee::new([key])
        .on_set(move |_, value, _| {
            Ok(SetResult {
                actions: vec![write(attribute_name, value.clone())],
                state: Payload::new(),
            })
        })
        .get_actions(vec![read(CLUSTER, &[attribute_name])])
}

/// `tz.thermostat_temperature_setpoint_hold`
pub fn tz_temperature_setpoint_hold() -> ToZigbee {
    raw_attribute("temperature_setpoint_hold", "tempSetpointHold")
}

/// `tz.thermostat_temperature_setpoint_hold_duration`
pub fn tz_temperature_setpoint_hold_duration() -> ToZigbee {
    raw_attribute(
        "temperature_setpoint_hold_duration",
        "tempSetpointHoldDuration",
    )
}

/// `tz.thermostat_remote_sensing`
pub fn tz_remote_sensing() -> ToZigbee {
    raw_attribute("remote_sensing", "remoteSensing")
}

/// `tz.thermostat_programming_operation_mode`
pub fn tz_programming_operation_mode() -> ToZigbee {
    attribute(
        "programming_operation_mode",
        "programingOperMode",
        vec![],
        |v, _| match key_of(PROGRAMMING_MODES, v) {
            Some(k) => Ok(json!(k)),
            None => {
                let names: Vec<&str> = PROGRAMMING_MODES.iter().map(|(_, n)| *n).collect();
                bail!(
                    "Programming operation mode invalid, must be one of: {}",
                    names.join(", ")
                )
            }
        },
    )
}

/// `tz.thermostat_setpoint_raise_lower`: `{mode, amount}`, the amount in hundredths.
pub fn tz_setpoint_raise_lower() -> ToZigbee {
    ToZigbee::new(["setpoint_raise_lower"]).on_set(|key, value, _| {
        let value = assert_object(value, Some(key))?;
        let amount = js::math_round(value.get_f64("amount").unwrap_or(f64::NAN)) * 100.0;
        let command = SetpointRaiseLower {
            mode: byte(value.get("mode"))?,
            amount: i8::try_from(js::to_int32(amount))
                .map_err(|_| out_of_range(amount, "-128", "127"))?,
        };
        Ok(SetResult {
            actions: vec![cluster_command(command)],
            state: Payload::new(),
        })
    })
}

/// A command field of type uint8 (`undefined` is NaN, written as 0).
fn byte(v: Option<&Json>) -> Result<u8> {
    let n = v.map_or(f64::NAN, js::number);
    u8::try_from(js::to_int32(n)).map_err(|_| out_of_range(n, "0", "255"))
}

/// Node's `RangeError` of a buffer write outside the field's range.
fn out_of_range(v: f64, min: &str, max: &str) -> anyhow::Error {
    anyhow::anyhow!(
        "The value of \"value\" is out of range. It must be >= {min} and <= {max}. Received {}",
        js::number_to_string(v)
    )
}

/// `tz.thermostat_relay_status_log` (get only: the `getRelayStatusLog` command)
pub fn tz_relay_status_log() -> ToZigbee {
    ToZigbee::new(["relay_status_log"]).get_actions(vec![cluster_command(GetRelayStatusLog)])
}

/// `tz.thermostat_clear_weekly_schedule`
pub fn tz_clear_weekly_schedule() -> ToZigbee {
    ToZigbee::new(["clear_weekly_schedule"]).on_set(|_, _, _| {
        Ok(SetResult {
            actions: vec![cluster_command(ClearWeeklySchedule)],
            state: Payload::new(),
        })
    })
}
