//! Shelly Presence Gen4: occupancy of each tracked person (`shellyPresenceOccupancy`) and the
//! presence settings of `shellyRPCSetup` (`PresenceZoneConfig`, `PresenceSensorConfig`,
//! `EcoMode`). The settings are written over RPC; the firmware cannot report them back, and
//! never answers RPC reads (`SHELLY_RPC_CAN_READ`), so `PresenceZonesAuto` does nothing.

use std::sync::Arc;

use anyhow::Result;
use serde_json::{Map, Value as Json, json};

use super::ENDPOINT;
use super::inputs::require_rpc_endpoint;
use super::rpc::rpc_send;
use crate::database::DeviceRecord;
use crate::devices::converters::{fz, read};
use crate::devices::exposes::{Expose, access};
use crate::devices::extends::{ReportingConfig, setup_reporting};
use crate::devices::utils::assert_object;
use crate::devices::{
    Action, EndpointSelector, Extend, GetImpl, MessageType, NativeExposes, Payload, SetImpl,
    SetResult, ToZigbee, number_json,
};
use crate::js;

/// `SHELLY_PRESENCE_TARGET_ENDPOINTS`: one endpoint per tracked person, 1 to 10
const TARGETS: u8 = 10;
/// `SHELLY_PRESENCE_MAX_ZONES`
const MAX_ZONES: f64 = 10.0;
/// `SHELLY_PRESENCE_FIRST_ZONE_ID`: the zone a device leaves the factory with
const FIRST_ZONE_ID: f64 = 200.0;
/// `RPC_MAX_ATTEMPTS` / `RPC_RETRY_PAUSE` of `rpcSendWithRetry`
const RPC_ATTEMPTS: u32 = 3;
const RPC_RETRY_PAUSE_MS: u64 = 1500;

/// `rpcSendWithRetry`: the presence sensor has no ZCL fallback, so a write is retried.
fn rpc_send_with_retry(method: &str, params: &Json) -> Action {
    Action::Retry {
        attempts: RPC_ATTEMPTS,
        pause_ms: RPC_RETRY_PAUSE_MS,
        actions: rpc_send(method, params),
    }
}

/// `shellyModernExtend.shellyPresenceOccupancy()`
pub fn presence_occupancy() -> Extend {
    let convert = fz(
        "msOccupancySensing",
        [MessageType::AttributeReport, MessageType::ReadResponse],
        vec![],
        Arc::new(|msg, meta| {
            let occupancy = msg.data.get("occupancy")?;
            let name = meta
                .endpoint_name_of(msg)
                .unwrap_or_else(|| msg.endpoint.to_string());
            if !(1..=TARGETS).any(|t| t.to_string() == name) {
                return None;
            }
            let occupied = js::to_int32(js::number(occupancy)) & 1 > 0;
            Some(Payload::from_iter([(
                meta.postfix("occupancy", msg),
                json!(occupied),
            )]))
        }),
    );
    let get = ToZigbee {
        keys: vec!["occupancy".into()],
        get: Some(GetImpl::Native(Arc::new(|_, _| {
            Ok(vec![read("msOccupancySensing", &["occupancy"])])
        }))),
        ..Default::default()
    };
    // reporting on every person's endpoint; one failing must not stop the others
    let reporting = ReportingConfig {
        min: 0,
        max: 3600,
        change: 0.0,
    };
    let configure = (1..=TARGETS)
        .map(|ep| {
            Action::Optional(Box::new(Action::ForEachEndpoint {
                endpoints: EndpointSelector::Ids(vec![ep]),
                actions: setup_reporting("msOccupancySensing", "occupancy", reporting, false),
            }))
        })
        .collect();
    Extend {
        exposes: (1..=TARGETS)
            .map(|ep| {
                crate::devices::exposes::presets::occupancy()
                    .with_access(access::STATE_GET)
                    .with_endpoint(&ep.to_string())
            })
            .collect(),
        from_zigbee: vec![convert],
        to_zigbee: vec![get],
        configure,
        ..Default::default()
    }
}

/// A real device with the RPC endpoint (the presence settings aren't shown for the dummy).
fn rpc_device(device: Option<&DeviceRecord>) -> Option<&DeviceRecord> {
    device.filter(|d| d.ep_list.contains(&ENDPOINT))
}

/// `shellyPresenceEndpointNames` of a real device: the discovered zone count, else the one
/// zone every device has.
fn zone_names(device: &DeviceRecord) -> Vec<String> {
    let count = match device.meta.get("presence_zone_count") {
        Some(Json::Number(n)) => n.as_f64().map_or(1.0, |n| n.trunc().clamp(1.0, MAX_ZONES)),
        _ => 1.0,
    };
    (1..=10)
        .take_while(|i| f64::from(*i) <= count)
        .map(|i: u8| i.to_string())
        .collect()
}

/// `presenceZoneIdForEndpoint`: the RPC id of the zone named `endpoint` ("1".."N"), from the
/// discovered ids, else the factory numbering from 200.
fn zone_id(device: &DeviceRecord, endpoint: &str) -> Option<Json> {
    let index = js::number(&json!(endpoint)) - 1.0;
    if index.fract() != 0.0 || index < 0.0 || !index.is_finite() {
        return None;
    }
    let discovered = device
        .meta
        .get("presence_zone_ids")
        .and_then(Json::as_array)
        .and_then(|ids| ids.iter().zip(0u32..).find(|(_, i)| f64::from(*i) == index))
        .map(|(id, _)| id)
        .filter(|v| v.is_number());
    Some(
        discovered
            .cloned()
            .unwrap_or_else(|| number_json(FIRST_ZONE_ID + index)),
    )
}

fn delay_expose(name: &str, label: &str, description: &str, zone: &str) -> Expose {
    Expose::numeric(name, access::STATE_SET)
        .with_value_min(json!(0))
        .with_value_max(json!(3600))
        .with_value_step(json!(1))
        .with_unit("s")
        .with_label(label)
        .with_description(&format!(
            "{description} The device cannot report this value back over Zigbee, so it shows what was last set"
        ))
        .with_category("config")
        .with_endpoint(zone)
}

/// `PresenceZoneConfig`: `presence_delay` / `absence_delay` of each zone.
pub(super) fn zone_config(exposes: &mut Vec<NativeExposes>, to_zigbee: &mut Vec<ToZigbee>) {
    exposes.push(Arc::new(|device, _| {
        let Some(d) = rpc_device(device) else {
            return vec![];
        };
        zone_names(d)
            .iter()
            .flat_map(|zone| {
                [
                    delay_expose(
                        "presence_delay",
                        "Presence delay",
                        "Time presence must be continuously detected before this zone is reported occupied.",
                        zone,
                    ),
                    delay_expose(
                        "absence_delay",
                        "Absence delay",
                        "Time without presence before this zone is reported empty.",
                        zone,
                    ),
                ]
            })
            .collect()
    }));
    to_zigbee.push(ToZigbee {
        keys: vec!["presence_delay".into(), "absence_delay".into()],
        set: Some(SetImpl::Native(Arc::new(|key, value, set| {
            // `assertString(meta.endpoint_name)` fails on `undefined.toString()`
            let endpoint = set.endpoint_name.ok_or_else(|| {
                anyhow::anyhow!("Cannot read properties of undefined (reading 'toString')")
            })?;
            let zone = zone_id(set.meta.device, endpoint).ok_or_else(|| {
                anyhow::anyhow!("No Shelly presence zone for endpoint {endpoint}")
            })?;
            let seconds = number_json(js::math_round(js::number(value)).clamp(0.0, 3600.0));
            require_rpc_endpoint(&set.meta)?;
            // a zone reports its delays as presence_thr / absence_thr
            let field = if key == "presence_delay" {
                "presence_thr"
            } else {
                "absence_thr"
            };
            Ok(SetResult {
                actions: vec![rpc_send_with_retry(
                    "PresenceZone.SetConfig",
                    &json!({"id": zone, "config": {field: seconds}}),
                )],
                state: Payload::from_iter([(key.to_string(), seconds)]),
            })
        }))),
        ..Default::default()
    });
}

/// `PresenceSensorConfig`: the [`super::presence_settings::GROUPS`] of `Presence.SetConfig`, one
/// composite each.
pub(super) fn sensor_config(exposes: &mut Vec<NativeExposes>, to_zigbee: &mut Vec<ToZigbee>) {
    use super::presence_settings::GROUPS;
    exposes.push(Arc::new(|device, _| {
        if rpc_device(device).is_none() {
            return vec![];
        }
        GROUPS
            .iter()
            .map(super::presence_settings::Group::expose)
            .collect()
    }));
    to_zigbee.push(ToZigbee {
        keys: GROUPS.iter().map(|g| g.key.to_string()).collect(),
        set: Some(SetImpl::Native(Arc::new(|key, value, set| {
            let Some(group) = GROUPS.iter().find(|g| g.key == key) else {
                return Ok(SetResult::default());
            };
            let (config, state) = group.config(assert_object(value, None)?)?;
            if state.is_empty() {
                return Ok(SetResult::default());
            }
            require_rpc_endpoint(&set.meta)?;
            Ok(SetResult {
                actions: vec![rpc_send_with_retry(
                    "Presence.SetConfig",
                    &json!({"config": config}),
                )],
                state: Payload::from_iter([(key.to_string(), Json::Object(state))]),
            })
        }))),
        ..Default::default()
    });
}

/// `EcoMode`
pub(super) fn eco_mode(exposes: &mut Vec<NativeExposes>, to_zigbee: &mut Vec<ToZigbee>) {
    exposes.push(Arc::new(|device, _| {
        if rpc_device(device).is_none() {
            return vec![];
        }
        vec![
            Expose::binary("eco_mode", access::STATE_SET, json!(true), json!(false))
                .with_label("Eco mode")
                .with_description("Reduce CPU and radio activity to lower power consumption (may slightly increase response latency). Write-only: the device cannot report this back over Zigbee, so it shows what was last set from here")
                .with_category("config"),
        ]
    }));
    to_zigbee.push(ToZigbee {
        keys: vec!["eco_mode".into()],
        set: Some(SetImpl::Native(Arc::new(|_, value, set| {
            require_rpc_endpoint(&set.meta)?;
            let on = value == &json!(true);
            Ok(SetResult {
                actions: vec![rpc_send_with_retry(
                    "Sys.SetConfig",
                    &json!({"config": {"device": {"eco_mode": on}}}),
                )],
                state: Payload::from_iter([("eco_mode".into(), json!(on))]),
            })
        }))),
        ..Default::default()
    });
}

/// `shellyMergeConfig`: `value` at `path` of `config`, creating the objects on the way.
pub(super) fn merge_config(config: &mut Map<String, Json>, path: &[&str], value: Json) {
    let Some((last, parents)) = path.split_last() else {
        return;
    };
    let mut cursor = config;
    for segment in parents {
        let entry = cursor
            .entry((*segment).to_string())
            .or_insert_with(|| json!({}));
        if !entry.is_object() {
            *entry = json!({});
        }
        let Json::Object(next) = entry else {
            return;
        };
        cursor = next;
    }
    cursor.insert((*last).to_string(), value);
}

/// The result of a set: the RPC config and the state (`Result` for the `custom` check).
pub(super) type GroupWrite = Result<(Map<String, Json>, Map<String, Json>)>;

#[cfg(test)]
mod tests {
    use super::*;

    fn device(meta: Json) -> DeviceRecord {
        DeviceRecord {
            meta: meta.as_object().cloned().unwrap_or_default(),
            ..Default::default()
        }
    }

    /// `shellyPresenceEndpointNames` / `presenceZoneIdForEndpoint`
    #[test]
    fn zones_from_meta_or_the_factory_zone() {
        assert_eq!(zone_names(&device(json!({}))), ["1"]);
        assert_eq!(
            zone_names(&device(json!({"presence_zone_count": 3.7}))),
            ["1", "2", "3"]
        );
        assert_eq!(
            zone_names(&device(json!({"presence_zone_count": 40}))).len(),
            10
        );
        assert_eq!(
            zone_names(&device(json!({"presence_zone_count": "2"}))),
            ["1"]
        );
        let d = device(json!({"presence_zone_ids": [201, 205]}));
        assert_eq!(zone_id(&d, "2"), Some(json!(205)));
        assert_eq!(zone_id(&d, "3"), Some(json!(202)));
        assert_eq!(zone_id(&device(json!({})), "1"), Some(json!(200)));
        assert_eq!(zone_id(&d, "0"), None);
        assert_eq!(zone_id(&d, "x"), None);
    }

    #[test]
    fn merge_config_builds_nested_objects() {
        let mut config = Map::new();
        merge_config(&mut config, &["sensor", "state", "det_act_thr"], json!(5));
        merge_config(&mut config, &["sensor", "height"], json!(2.5));
        merge_config(&mut config, &["zmin"], json!(0.3));
        assert_eq!(
            Json::Object(config),
            json!({"sensor": {"state": {"det_act_thr": 5}, "height": 2.5}, "zmin": 0.3})
        );
    }
}
