//! `toZigbee` converters (herdsman-converters `tz.*`).

use std::sync::Arc;

use anyhow::{Result, bail};
use serde_json::{Value as Json, json};

use crate::devices::{Action, GetImpl, Payload, SetImpl, SetMeta, SetResult, ToZigbee};

use super::write;
use crate::devices::converters::{cluster_command, read};
use crate::devices::utils::assert_string;
use crate::devices::utils::{get_from_lookup, table};
use crate::protocol::zcl::specific::gen_on_off;

/// herdsman `tz.on_off` (state from `meta.message`, `on_time` / `off_wait_time` via onWithTimedOff).
pub fn tz_on_off() -> ToZigbee {
    ToZigbee {
        endpoints: None,
        keys: vec!["state".into(), "on_time".into(), "off_wait_time".into()],
        options: vec![],
        set: Some(SetImpl::Native(Arc::new(|_, _, set| {
            on_off_set(set.message.get("state"), set)
        }))),
        get: Some(GetImpl::Native(Arc::new(|_, _| {
            Ok(vec![read("genOnOff", &["onOff"])])
        }))),
    }
}

/// `tz.on_off.convertSet` for an explicit `state` value.
#[expect(
    clippy::cast_possible_truncation,
    reason = "float to integer conversion of converter math, saturating like JavaScript numbers"
)]
pub fn on_off_set(state: Option<&Json>, set: &SetMeta) -> Result<SetResult> {
    let state = state
        .and_then(Json::as_str)
        .map(str::to_lowercase)
        .unwrap_or_default();
    if !["toggle", "off", "on"].contains(&state.as_str()) {
        bail!("'{state}' not allowed, expected one of: toggle, off, on");
    }
    let (on_time, off_wait) = (set.message.get("on_time"), set.message.get("off_wait_time"));
    if state == "on"
        && (on_time.is_some_and(|v| !v.is_null()) || off_wait.is_some_and(|v| !v.is_null()))
    {
        let tenths = |v: Option<&Json>, name: &str| -> Result<u16> {
            let v = match v.filter(|v| !v.is_null()) {
                None => 0.0,
                Some(v) => v
                    .as_f64()
                    .ok_or_else(|| anyhow::anyhow!("The {name} value must be a number!"))?,
            };
            let t = (v * 10.0).round();
            if !(0.0..=65534.0).contains(&t) {
                bail!("The {name} value must be between 0 and 6553.4, got '{v}'");
            }
            Ok(t as u16)
        };
        let (ontime, offwaittime) = (
            tenths(on_time, "on_time")?,
            tenths(off_wait, "off_wait_time")?,
        );
        return Ok(SetResult {
            actions: vec![cluster_command(gen_on_off::OnWithTimedOff {
                ctrlbits: 0,
                ontime,
                offwaittime,
            })],
            state: Payload::new(),
        });
    }
    let on = match state.as_str() {
        "off" => Some(false),
        "on" => Some(true),
        _ => None,
    };
    let new_state = if state == "toggle" {
        // meta.state[`state${meta.endpoint_name ? `_${meta.endpoint_name}` : ""}`]
        let current = match set.endpoint_name {
            Some(n) => set.meta.state.get(&format!("state_{n}")),
            None => set.meta.state.get("state"),
        };
        match current.and_then(Json::as_str) {
            Some(current) => Payload::from_iter([(
                "state".to_string(),
                json!(if current == "OFF" { "ON" } else { "OFF" }),
            )]),
            None => Payload::new(),
        }
    } else {
        Payload::from_iter([("state".to_string(), json!(state.to_uppercase()))])
    };
    Ok(SetResult {
        actions: vec![on_off_command(on)],
        state: new_state,
    })
}

/// genOnOff `on` (`Some(true)`), `off` (`Some(false)`) or `toggle` (`None`).
pub fn on_off_command(on: Option<bool>) -> Action {
    match on {
        Some(true) => cluster_command(gen_on_off::On),
        Some(false) => cluster_command(gen_on_off::Off),
        None => cluster_command(gen_on_off::Toggle),
    }
}

/// `tz.power_on_behavior`
pub fn tz_power_on_behavior() -> ToZigbee {
    ToZigbee {
        endpoints: None,
        keys: vec!["power_on_behavior".into()],
        options: vec![],
        set: Some(SetImpl::Native(Arc::new(|key, value, _| {
            let value = assert_string(value, Some(key))?.to_lowercase();
            let v = get_from_lookup(
                &json!(value),
                &table(&[("off", 0), ("on", 1), ("toggle", 2), ("previous", 255)]),
            )?
            .clone();
            Ok(SetResult {
                actions: vec![write("genOnOff", "startUpOnOff", v)],
                state: Payload::from_iter([(key.to_string(), json!(value))]),
            })
        }))),
        get: Some(GetImpl::Native(Arc::new(|_, _| {
            Ok(vec![read("genOnOff", &["startUpOnOff"])])
        }))),
    }
}

/// herdsman `utils.determineEndpoint(entity, meta, cluster)`: the addressed endpoint when one is
/// named (`None`), else the first endpoint with the input cluster, else the first endpoint.
pub(crate) fn determine_endpoint(set: &SetMeta, cluster: u16) -> Option<u8> {
    if set.endpoint_name.is_some() {
        return None;
    }
    let eps = &set.meta.device.ep_list;
    eps.iter()
        .copied()
        .find(|id| {
            set.meta
                .device
                .endpoint(*id)
                .is_some_and(|e| e.in_cluster_list.contains(&cluster))
        })
        .or_else(|| eps.first().copied())
}

/// A getter reading `attributes` of `cluster` from the entity for `key` (`tz.metering_power`,
/// `tz.battery_percentage_remaining`, ...).
pub fn tz_read(key: &str, cluster: &'static str, attributes: &'static [&'static str]) -> ToZigbee {
    ToZigbee {
        keys: vec![key.into()],
        get: Some(GetImpl::Native(Arc::new(move |_, _| {
            Ok(vec![read(cluster, attributes)])
        }))),
        ..Default::default()
    }
}

/// `tz.electrical_measurement_power` (get only): `activePower`.
pub fn tz_electrical_measurement_power() -> ToZigbee {
    ToZigbee {
        keys: vec!["power".into()],
        get: Some(GetImpl::Native(Arc::new(|_, set| {
            Ok(vec![Action::Zcl(
                crate::devices::ZclAction::read("haElectricalMeasurement", ["activePower"])
                    .endpoint(determine_endpoint(set, 0x0b04)),
            )])
        }))),
        ..Default::default()
    }
}
