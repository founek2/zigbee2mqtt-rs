//! Shelly RPC over ZCL (`shellyRPCSetup`): JSON-RPC messages chunked into the RPC cluster, and
//! the RPC backed settings.

use std::sync::Arc;

use serde_json::{Map, Value as Json, json};

use anyhow::Result;

use crate::devices::exposes::{Expose, access};
use crate::devices::{Action, Extend, Payload, SetImpl, SetResult, ToZigbee};

use super::{presence, write};
use crate::devices::vendors::shelly::inputs::{switch_mode_exposes, tz_switch_mode};
use crate::devices::vendors::shelly::powerstrip::{powerstrip_power_on_behavior, powerstrip_ui};
use crate::devices::vendors::shelly::{RPC_CHUNK, RPC_CLUSTER};

/// `shellyRpcSend`: a JSON-RPC call written to the RPC cluster (`txCtl` = length, then
/// `data` in 40 character chunks). The firmware cannot answer over Zigbee, so it is send only.
pub fn rpc_send(method: &str, params: &Json) -> Vec<Action> {
    let mut command = Map::new();
    command.insert("id".into(), json!(1));
    command.insert("method".into(), json!(method));
    if !params.is_null() {
        command.insert("params".into(), params.clone());
    }
    let message = Json::Object(command).to_string();
    // JavaScript string length / substring work on UTF-16 code units
    let units: Vec<u16> = message.encode_utf16().collect();
    let mut actions = vec![write(RPC_CLUSTER, vec![("txCtl", json!(units.len()))])];
    for chunk in units.chunks(RPC_CHUNK) {
        actions.push(write(
            RPC_CLUSTER,
            vec![("data", json!(String::from_utf16_lossy(chunk)))],
        ));
    }
    actions
}

pub(crate) fn percentage(name: &str, label: &str) -> Expose {
    Expose::numeric(name, access::STATE_SET)
        .with_value_min(json!(0))
        .with_value_max(json!(100))
        .with_value_step(json!(1))
        .with_label(label)
        .with_unit("%")
}

/// An RPC setting without optimistic state (`POWERSTRIP_UI.SetConfig`).
pub(crate) fn tz_rpc(key: &str, params: fn(&Json) -> Result<Json>) -> ToZigbee {
    ToZigbee {
        keys: vec![key.into()],
        set: Some(SetImpl::Native(Arc::new(move |_, value, _| {
            Ok(SetResult {
                actions: rpc_send("POWERSTRIP_UI.SetConfig", &params(value)?),
                state: Payload::new(),
            })
        }))),
        ..Default::default()
    }
}

pub(crate) fn object(value: &Json) -> Result<&Map<String, Json>> {
    value
        .as_object()
        .ok_or_else(|| anyhow::anyhow!("Value '{value}' is not an object"))
}

/// `value.<key> ?? 0`
pub(crate) fn or_zero(v: &Map<String, Json>, key: &str) -> Json {
    v.get(key)
        .filter(|v| !v.is_null())
        .cloned()
        .unwrap_or(json!(0))
}

/// An object from `(key, value)` pairs; absent values are left out (`JSON.stringify` drops
/// `undefined`).
pub(crate) fn defined(pairs: &[(&str, Option<&Json>)]) -> Json {
    Json::Object(
        pairs
            .iter()
            .filter_map(|(k, v)| v.map(|v| ((*k).to_string(), v.clone())))
            .collect(),
    )
}

pub(crate) fn validate_time(value: Option<&Json>) -> Result<()> {
    let s = value.and_then(Json::as_str).unwrap_or_default();
    let b = s.as_bytes();
    let ok = b.len() == 5
        && b[2] == b':'
        && matches!(
            (b[0], b[1]),
            (b'0' | b'1', b'0'..=b'9') | (b'2', b'0'..=b'3')
        )
        && matches!((b[3], b[4]), (b'0'..=b'5', b'0'..=b'9'));
    if !ok {
        let shown = value.map_or("undefined".to_string(), |v| {
            v.as_str().map_or_else(|| v.to_string(), String::from)
        });
        anyhow::bail!("Invalid time \"{shown}\"");
    }
    Ok(())
}

/// `shellyModernExtend.shellyRPCSetup(features)` for the features of the supported devices:
/// `1LInputMode`, `1PMInputMode`, `2PMSwitchInputMode`, `2PMCoverInputMode`, `CoverTiltAuto`, `PowerstripUI`,
/// `PowerstripPowerOnBehavior`, `PresenceZonesAuto`, `PresenceZoneConfig`, `PresenceSensorConfig`,
/// `EcoMode`. Settings are written over RPC; the firmware cannot report
/// them back.
pub fn rpc_setup(features: &[String]) -> Result<Extend> {
    const MODES: &[&str] = &[
        "momentary",
        "follow",
        "flip",
        "detached",
        "cycle",
        "activate",
    ];
    let has = |f: &str| features.iter().any(|x| x == f);
    if let Some(f) = features.iter().find(|f| {
        ![
            "1LInputMode",
            "1PMInputMode",
            "2PMSwitchInputMode",
            "2PMCoverInputMode",
            // only reads the tilt setting, which the firmware can't answer (dormant in herdsman)
            "CoverTiltAuto",
            "PowerstripUI",
            "PowerstripPowerOnBehavior",
            // zone discovery needs RPC reads, which the firmware can't answer (dormant in herdsman)
            "PresenceZonesAuto",
            "PresenceZoneConfig",
            "PresenceSensorConfig",
            "EcoMode",
        ]
        .contains(&f.as_str())
    }) {
        anyhow::bail!("shelly::rpc_setup: feature '{f}' is not supported");
    }
    let (mut exposes, mut to_zigbee, mut dynamic_exposes) = (vec![], vec![], vec![]);
    if has("PowerstripUI") {
        powerstrip_ui(&mut exposes, &mut to_zigbee);
    }
    if has("PowerstripPowerOnBehavior") {
        powerstrip_power_on_behavior(&mut exposes, &mut to_zigbee);
    }
    // the cover puts its switch inputs on endpoints 2 / 3, the switch mode device on 3 / 4
    if has("2PMCoverInputMode") {
        dynamic_exposes.push(switch_mode_exposes(vec![("sw1", 2), ("sw2", 3)], MODES));
        to_zigbee.push(tz_switch_mode(|set| {
            i64::from(set.endpoint_name != Some("sw1"))
        }));
    } else if has("2PMSwitchInputMode") {
        dynamic_exposes.push(switch_mode_exposes(vec![("sw1", 3), ("sw2", 4)], MODES));
        to_zigbee.push(tz_switch_mode(|set| {
            i64::from(set.endpoint_name != Some("sw1"))
        }));
    }
    if has("1PMInputMode") {
        dynamic_exposes.push(switch_mode_exposes(vec![("sw1", 2)], MODES));
        to_zigbee.push(tz_switch_mode(|_| 0));
    }
    if has("1LInputMode") {
        // SW2 is permanently detached: only SW1 drives the relay, with fewer modes
        dynamic_exposes.push(switch_mode_exposes(vec![("sw1", 2)], &MODES[..4]));
        to_zigbee.push(tz_switch_mode(|_| 0));
    }
    if has("PresenceZoneConfig") {
        presence::zone_config(&mut dynamic_exposes, &mut to_zigbee);
    }
    if has("PresenceSensorConfig") {
        presence::sensor_config(&mut dynamic_exposes, &mut to_zigbee);
    }
    if has("EcoMode") {
        presence::eco_mode(&mut dynamic_exposes, &mut to_zigbee);
    }
    Ok(Extend {
        exposes,
        to_zigbee,
        dynamic_exposes,
        ..Default::default()
    })
}
