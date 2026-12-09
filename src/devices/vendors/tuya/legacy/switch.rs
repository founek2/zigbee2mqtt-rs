//! herdsman's legacy Tuya datapoint switch converters (lib/legacy.ts): `legacy.fromZigbee.
//! tuya_switch` / `legacy.toZigbee.tuya_switch_state` (gang `l1`..`l6` on datapoints 1..6) and
//! `legacy.fromZigbee.moes_switch` / `legacy.toZigbee.moes_switch` (datapoints 14 and 15).

use std::sync::Arc;

use anyhow::{Result, bail};
use serde_json::{Value as Json, json};

use super::super::datapoints::send_datapoint;
use super::super::{CLUSTER, dp_type};
use super::first_dp_value;
use crate::devices::converters::fz;
use crate::devices::{
    FromZigbee, Meta, Payload, PayloadExt, SetMeta, SetResult, ToZigbee, ZclMessage, command_types,
};
use protocol::js;
use protocol::types::OnOff;

/// `dataPoints.state`
const STATE: u8 = 1;
/// `dataPoints.moesSwitchPowerOnBehavior`
const POWER_ON_BEHAVIOR: u8 = 14;
/// `dataPoints.moesSwitchIndicateLight`
const INDICATE_LIGHT: u8 = 15;

/// `moesSwitch.powerOnBehavior`
const POWER_ON_BEHAVIORS: [&str; 3] = ["off", "on", "previous"];
/// `moesSwitch.indicateLight`
const INDICATE_LIGHTS: [&str; 4] = ["off", "switch", "position", "freeze"];

/// The gangs of `tuya_switch`: `{l1: 1, .., l6: 6}`.
const GANGS: [&str; 6] = ["l1", "l2", "l3", "l4", "l5", "l6"];

/// `legacy.fromZigbee.tuya_switch`
fn switch_state(msg: &ZclMessage, meta: &Meta) -> Option<Payload> {
    let (dp, value) = first_dp_value(msg)?;
    let state = OnOff::from(js::truthy(&value));
    let mut result = Payload::new();
    if meta.endpoints.multi_endpoint {
        let gang = GANGS.get(usize::from(dp).checked_sub(1)?)?;
        // `endpoint in model.endpoint(msg.device)`
        meta.endpoints.id_of(Some(meta.device), gang)?;
        result.set(&format!("state_{gang}"), state);
    } else if dp == STATE {
        result.set("state", state);
    } else {
        return None;
    }
    Some(result)
}

/// `legacy.toZigbee.tuya_switch_state`: the gang's datapoint for multi endpoint definitions,
/// else datapoint 1.
fn set_switch_state(value: &Json, set: &SetMeta) -> Result<SetResult> {
    let dp = if set.meta.endpoints.multi_endpoint {
        let name = set.endpoint_name.unwrap_or_default();
        match GANGS.iter().position(|g| *g == name) {
            Some(i) => u8::try_from(i + 1)?,
            None => bail!("Endpoint '{name}' has no Tuya switch datapoint"),
        }
    } else {
        STATE
    };
    let Some(text) = value.as_str() else {
        bail!("value.toUpperCase is not a function");
    };
    let action = send_datapoint(dp, dp_type::BOOL, &json!(text == "ON"))?;
    let mut state = Payload::new();
    state.set("state", text.to_uppercase());
    Ok(SetResult {
        actions: vec![action],
        state,
    })
}

/// `legacy.fromZigbee.moes_switch`: datapoints 1..4 belong to `tuya_switch`.
fn moes_settings(msg: &ZclMessage) -> Option<Payload> {
    let (dp, value) = first_dp_value(msg)?;
    let (key, names): (&str, &[&str]) = match dp {
        1..=4 => return None,
        POWER_ON_BEHAVIOR => ("power_on_behavior", &POWER_ON_BEHAVIORS),
        INDICATE_LIGHT => ("indicate_light", &INDICATE_LIGHTS),
        _ => {
            tracing::debug!("Unrecognized DP #{dp} with data {value}");
            return None;
        }
    };
    let mut result = Payload::new();
    // an unknown value is `undefined`, left out of the payload
    let name = value
        .as_u64()
        .and_then(|v| names.get(usize::try_from(v).ok()?));
    if let Some(name) = name {
        result.set(key, *name);
    }
    Some(result)
}

/// `legacy.toZigbee.moes_switch`: `sendDataPointEnum(dp, getKey(lookup, value))`.
fn set_moes_setting(key: &str, value: &Json) -> Result<SetResult> {
    let (dp, names): (u8, &[&str]) = if key == "power_on_behavior" {
        (POWER_ON_BEHAVIOR, &POWER_ON_BEHAVIORS)
    } else {
        (INDICATE_LIGHT, &INDICATE_LIGHTS)
    };
    // `getKey` of an unknown value is `undefined`, sent as enum 0 (`Buffer.from([undefined])`)
    let index = value
        .as_str()
        .and_then(|v| names.iter().position(|n| *n == v))
        .unwrap_or_default();
    Ok(SetResult {
        actions: vec![send_datapoint(dp, dp_type::ENUM, &json!(index))?],
        state: Payload::new(),
    })
}

/// `legacy.fromZigbee.tuya_switch`
pub fn fz_legacy_switch() -> FromZigbee {
    let types = command_types(["dataReport", "dataResponse", "activeStatusReport"]);
    fz(CLUSTER, types, vec![], Arc::new(switch_state))
}

/// `legacy.toZigbee.tuya_switch_state`
pub fn tz_legacy_switch_state() -> ToZigbee {
    ToZigbee::new(["state"]).on_set(|_, value, set| set_switch_state(value, set))
}

/// `legacy.fromZigbee.moes_switch`
pub fn fz_moes_switch() -> FromZigbee {
    let types = command_types(["dataResponse", "dataReport"]);
    fz(
        CLUSTER,
        types,
        vec![],
        Arc::new(|msg, _| moes_settings(msg)),
    )
}

/// `legacy.toZigbee.moes_switch`
pub fn tz_moes_switch() -> ToZigbee {
    ToZigbee::new(["power_on_behavior", "indicate_light"])
        .on_set(|key, value, _| set_moes_setting(key, value))
}
