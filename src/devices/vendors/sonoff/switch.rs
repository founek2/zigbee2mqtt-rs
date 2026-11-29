//! Switch extends: external switch trigger mode / actions, inching, relay detach, stepper
//! sequences, fault codes.

use std::sync::Arc;

use anyhow::anyhow;
use serde_json::{Value as Json, json};

use crate::database::DeviceRecord;
use crate::devices::converters::{fz, fz_command_toggle};
use crate::devices::exposes::{Expose, access};
use crate::devices::{
    Action, Extend, GetImpl, MessageType, Payload, REPORT, SetImpl, SetResult, ToZigbee, ZclAction,
};
use crate::protocol::zcl::dt;

use super::firmware_at_least;
use super::{CLUSTER, MANUFACTURER_CODE};

const TRIGGER_MODES: [(&str, u64); 4] = [
    ("edge", 0),
    ("pulse", 1),
    ("following(off)", 2),
    ("following(on)", 130),
];

/// `sonoffExtend.externalSwitchTriggerMode({values, endpointNames})`
pub fn external_switch_trigger_mode(
    values: Option<Vec<String>>,
    endpoint_names: Option<Vec<String>>,
) -> Extend {
    let names: Vec<String> = values.unwrap_or_else(|| {
        TRIGGER_MODES
            .iter()
            .map(|(k, _)| (*k).to_string())
            .collect()
    });
    let values: Vec<Json> = names.iter().map(|k| json!(k)).collect();
    let description = format!(
        "External trigger mode, which can be one of {}. The appropriate triggering mode can be selected according to the type of external switch to achieve a better use experience.",
        names.join(", ")
    );
    let exposes = crate::devices::extends::expose_endpoints(
        Expose::enumeration("external_trigger_mode", access::ALL, values)
            .with_description(&description)
            .with_category("config"),
        endpoint_names.as_deref(),
    );
    let from_zigbee = vec![fz(
        CLUSTER,
        REPORT,
        vec![],
        Arc::new(|msg, _| {
            let v = msg.data.get("externalTriggerMode")?.as_u64()?;
            let name = TRIGGER_MODES
                .iter()
                .find(|(_, id)| *id == v)
                .map_or("edge", |(k, _)| k);
            Some(Payload::from_iter([(
                "external_trigger_mode".to_string(),
                json!(name),
            )]))
        }),
    )];
    let read = Action::Zcl(ZclAction::Read {
        endpoint: None,
        cluster: CLUSTER.into(),
        attributes: vec!["externalTriggerMode".into()],
        manufacturer_code: None,
    });
    let to_zigbee = vec![ToZigbee {
        endpoints: None,
        keys: vec!["external_trigger_mode".into()],
        options: vec![],
        set: Some(SetImpl::Native(Arc::new(|key, value, _| {
            let v = value
                .as_str()
                .ok_or_else(|| anyhow!("'{key}' must be a string"))?
                .to_lowercase();
            let id = TRIGGER_MODES
                .iter()
                .find(|(k, _)| *k == v)
                .map(|(_, id)| *id)
                .ok_or_else(|| {
                    anyhow!(
                        "Value '{v}' is not allowed, expected one of {}",
                        TRIGGER_MODES.map(|(k, _)| k).join(", ")
                    )
                })?;
            Ok(SetResult {
                actions: vec![crate::devices::converters::write(
                    CLUSTER,
                    "externalTriggerMode",
                    json!(id),
                )],
                state: Payload::from_iter([(key.to_string(), json!(v))]),
            })
        }))),
        get: Some(GetImpl::Native(Arc::new(move |_, _| {
            Ok(vec![read.clone()])
        }))),
    }];
    Extend {
        exposes,
        from_zigbee,
        to_zigbee,
        ..Default::default()
    }
}

/// `sonoffExtend.inchingControlSet()`
#[expect(
    clippy::cast_possible_truncation,
    reason = "float to integer conversion of converter math, saturating like JavaScript numbers"
)]
pub fn inching_control_set(max_time: f64, endpoint_names: Option<Vec<String>>) -> Extend {
    let expose = Expose::composite("inching_control_set", "inching_control_set", access::SET)
        .with_category("config")
        .with_description("Device Inching function Settings. The device will automatically turn off (turn on) after each turn on (turn off) for a specified period of time.")
        .with_feature(Expose::binary("inching_control", access::SET, json!("ENABLE"), json!("DISABLE")).with_description("Enable/disable inching function."))
        .with_feature(
            Expose::numeric("inching_time", access::SET)
                .with_description("Delay time for executing a inching action.")
                .with_unit("seconds")
                .with_value_min(json!(0.5))
                .with_value_max(crate::devices::number_json(max_time))
                .with_value_step(json!(0.5)),
        )
        .with_feature(
            Expose::binary("inching_mode", access::SET, json!("ON"), json!("OFF"))
                .with_description("Set inching off or inching on mode.")
                .with_value_toggle(json!("ON")),
        );
    let to_zigbee = vec![ToZigbee {
        endpoints: None,
        keys: vec!["inching_control_set".into()],
        options: vec![],
        set: Some(SetImpl::Native(Arc::new(|key, value, meta| {
            // with an endpoint the features are `inching_time_<endpoint>` etc.
            let field = |f: &str| match meta.endpoint_name {
                Some(ep) => format!("{f}_{ep}"),
                None => f.to_string(),
            };
            let time = value
                .get(field("inching_time"))
                .and_then(Json::as_f64)
                .unwrap_or(f64::NAN);
            let tmp_time = (time * 2.0).round() as i64 as u16;
            let mut p = [0u8; 11];
            p[..4].copy_from_slice(&[0x01, 0x17, 0x07, 0x80]);
            if value.get(field("inching_control")) != Some(&json!("DISABLE")) {
                p[4] |= 0x80;
            }
            if value.get(field("inching_mode")) != Some(&json!("OFF")) {
                p[4] |= 0x01;
            }
            // channel 2 for `l2`, otherwise channel 1
            p[5] = u8::from(meta.endpoint_name == Some("l2"));
            p[6..8].copy_from_slice(&tmp_time.to_le_bytes());
            p[10] = p[..usize::from(p[2]) + 3].iter().fold(0, |acc, b| acc ^ b);
            Ok(SetResult {
                actions: vec![Action::Zcl(ZclAction::Command {
                    endpoint: None,
                    cluster: CLUSTER.into(),
                    command: 0x01, // protocolData
                    cluster_specific: true,
                    payload: p.to_vec(),
                    manufacturer_code: Some(MANUFACTURER_CODE),
                    disable_response: false,
                })],
                state: Payload::from_iter([(key.to_string(), value.clone())]),
            })
        }))),
        get: None,
    }];
    Extend {
        exposes: crate::devices::extends::expose_endpoints(expose, endpoint_names.as_deref()),
        to_zigbee,
        ..Default::default()
    }
}

const ACTIONS: [(u64, &str); 4] = [
    (2, "double_click"),
    (3, "long_press"),
    (4, "switch_on"),
    (5, "switch_off"),
];

/// `sonoffExtend.externalSwitchActions()`; `gate` = minimum firmware (and model) for the
/// extra actions.
pub fn external_switch_actions(version: &str, model_id: Option<&str>) -> Extend {
    let (v1, m1) = (version.to_string(), model_id.map(String::from));
    let (v2, m2) = (v1.clone(), m1.clone());
    let exposes = Arc::new(move |device: Option<&DeviceRecord>, _: &Payload| {
        // nothing for herdsman's dummy device (as before endpoints were supported)
        let Some(device) = device else {
            return vec![];
        };
        let mut actions = vec![json!("toggle")];
        if firmware_at_least(device, &v1, m1.as_deref()) {
            actions.extend(ACTIONS.iter().map(|(_, a)| json!(a)));
        }
        vec![
            Expose::enumeration("action", access::STATE, actions)
                .with_description("Triggered action (e.g. a button click)"),
        ]
    });
    let converter = fz(
        CLUSTER,
        [MessageType::AttributeReport],
        vec![],
        Arc::new(move |msg, meta| {
            if !firmware_at_least(meta.device, &v2, m2.as_deref()) {
                return None;
            }
            let v = msg.data.get("detachRelayActionEvent")?.as_u64()?;
            let action = ACTIONS.iter().find(|(id, _)| *id == v)?.1;
            Some(Payload::from_iter([("action".to_string(), json!(action))]))
        }),
    );
    Extend {
        dynamic_exposes: vec![exposes],
        from_zigbee: vec![fz_command_toggle(), converter],
        ..Default::default()
    }
}

/// `sonoffExtend.detachRelayModeControl(relayCount)`: relay separation per outlet in the
/// `detachRelayMode2` bitmap.
pub fn detach_relay_mode_control(relays: u8) -> Extend {
    let mut expose = Expose::composite("detach_relay_mode", "detach_relay_mode", access::ALL)
        .with_category("config");
    if (1..=3).contains(&relays) {
        expose = expose.with_description("Relay separation mode. Can be used when the load is a smart device (such as smart light), when we control the wall switch, do not want to turn off the power of the smart light, but through a scene command to control the smart light on or off, then we can enable the relay separation mode.");
        for i in 1..=relays {
            expose = expose.with_feature(
                Expose::binary(
                    &format!("detach_relay_outlet{i}"),
                    access::SET,
                    json!("ENABLE"),
                    json!("DISABLE"),
                )
                .with_description("Enable/disable detach relay."),
            );
        }
    }
    let from_zigbee = vec![fz(
        CLUSTER,
        REPORT,
        vec![],
        Arc::new(|msg, _| {
            let mode = msg.data.get("detachRelayMode2")?.as_u64()?;
            let state = |bit: u64| json!(if mode & bit != 0 { "ENABLE" } else { "DISABLE" });
            Some(Payload::from_iter([(
                "detach_relay_mode".to_string(),
                json!({
                    "detach_relay_outlet1": state(0x01),
                    "detach_relay_outlet2": state(0x02),
                    "detach_relay_outlet3": state(0x04),
                }),
            )]))
        }),
    )];
    let to_zigbee = vec![ToZigbee {
        keys: vec!["detach_relay_mode".into()],
        set: Some(SetImpl::Native(Arc::new(|key, value, _| {
            let enabled =
                |i: u8| value.get(format!("detach_relay_outlet{i}")) == Some(&json!("ENABLE"));
            let mask = (1..=3u8)
                .filter(|i| enabled(*i))
                .fold(0u8, |m, i| m | (1 << (i - 1)));
            Ok(SetResult {
                actions: vec![crate::devices::converters::write(
                    CLUSTER,
                    "detachRelayMode2",
                    json!(mask),
                )],
                state: Payload::from_iter([(key.to_string(), value.clone())]),
            })
        }))),
        get: Some(GetImpl::Native(Arc::new(|_, _| {
            Ok(vec![crate::devices::converters::read(
                CLUSTER,
                &["detachRelayMode2"],
            )])
        }))),
        ..Default::default()
    }];
    Extend {
        exposes: vec![expose],
        from_zigbee,
        to_zigbee,
        ..Default::default()
    }
}

/// `sonoffExtend.programmableStepperSequence(sequences)`: step sequences of the relays driven by
/// an external switch, written as a ZCL array (0x0022).
pub fn programmable_stepper_sequence(sequences: Vec<String>) -> Extend {
    let step = |n: u8| {
        Expose::composite(&format!("step_{n}"), &format!("step_{n}"), access::ALL)
            .with_feature(
                Expose::binary("enable_step", access::ALL, json!(true), json!(false))
                    .with_description("Enable/disable this step."),
            )
            .with_feature(
                Expose::binary("relay_outlet_1", access::ALL, json!(true), json!(false))
                    .with_description("Outlet 1 relay state."),
            )
            .with_feature(
                Expose::binary("relay_outlet_2", access::ALL, json!(true), json!(false))
                    .with_description("Outlet 2 relay state."),
            )
    };
    let exposes = sequences
        .iter()
        .map(|seq| {
            let name = format!("programmable_stepper_seq{seq}");
            Expose::composite(&name, &name, access::ALL)
                .with_category("config")
                .with_description(&format!("Configure programmable stepper sequence {seq}."))
                .with_feature(Expose::binary("enable_stepper", access::ALL, json!(true), json!(false)).with_description("Enable/disable the stepper sequence."))
                .with_feature(
                    Expose::numeric("switch_outlet", access::ALL)
                        .with_value_min(json!(1))
                        .with_value_max(json!(2))
                        .with_value_step(json!(1))
                        .with_description("The outlet channel of the external trigger switch bound to this sequence."),
                )
                .with_feature(Expose::binary("enable_double_press", access::ALL, json!(true), json!(false)).with_description("Enable/disable double press to switch steps."))
                .with_feature(
                    Expose::numeric("double_press_interval", access::ALL)
                        .with_value_min(json!(0))
                        .with_value_max(json!(32767))
                        .with_value_step(json!(1))
                        .with_unit("ms")
                        .with_description("Set the double press interval for step switching."),
                )
                .with_feature(step(1))
                .with_feature(step(2))
                .with_feature(step(3))
                .with_feature(step(4))
        })
        .collect();
    let to_zigbee = vec![ToZigbee {
        keys: sequences
            .iter()
            .map(|s| format!("programmable_stepper_seq{s}"))
            .collect(),
        set: Some(SetImpl::Native(Arc::new(|key, value, _| {
            let v = value
                .as_object()
                .ok_or_else(|| anyhow!("'{key}' must be an object, got {value}"))?;
            let flag = |m: &serde_json::Map<String, Json>, k: &str| {
                m.get(k)
                    .is_some_and(|v| v.as_bool().unwrap_or(!v.is_null()))
            };
            // JavaScript bit operations on numbers (`undefined` / NaN -> 0)
            #[expect(
                clippy::cast_possible_truncation,
                reason = "JavaScript bit operations truncate"
            )]
            let int = |k: &str| v.get(k).and_then(Json::as_f64).map_or(0, |f| f as i64);
            let seq_index = key
                .trim_start_matches("programmable_stepper_seq")
                .parse::<i64>()
                .map_or(0, |n| n - 1);
            let interval = int("double_press_interval");
            let mut array = vec![0x01u8, 9, 1];
            array.push(
                (if flag(v, "enable_stepper") { 0x80 } else { 0 }) | (seq_index & 0x7f) as u8,
            );
            array.push(((int("switch_outlet") - 1) & 0xff) as u8);
            array.push(
                (if flag(v, "enable_double_press") {
                    0x80
                } else {
                    0
                }) | ((interval >> 8) & 0x7f) as u8,
            );
            array.push((interval & 0xff) as u8);
            for i in 1..=4 {
                let empty = serde_json::Map::new();
                let step = v
                    .get(&format!("step_{i}"))
                    .and_then(Json::as_object)
                    .unwrap_or(&empty);
                array.push(
                    (if flag(step, "enable_step") { 0x80 } else { 0 })
                        | u8::from(flag(step, "relay_outlet_1"))
                        | (u8::from(flag(step, "relay_outlet_2")) << 1),
                );
            }
            Ok(SetResult {
                actions: vec![Action::Zcl(ZclAction::Write {
                    endpoint: None,
                    cluster: CLUSTER.into(),
                    attributes: vec![(
                        "0x0022".into(),
                        Some(dt::ARRAY),
                        json!({"elementType": 0x20, "elements": array}),
                    )],
                    manufacturer_code: None,
                    disable_response: false,
                })],
                state: Payload::from_iter([(key.to_string(), value.clone())]),
            })
        }))),
        ..Default::default()
    }];
    let from_zigbee = vec![fz(
        CLUSTER,
        [MessageType::AttributeReport],
        vec![],
        Arc::new(|msg, _| {
            let raw = msg.data.get("programmableStepperSequence")?.as_array()?;
            let array: Vec<u8> = raw
                .iter()
                .map(|b| b.as_u64().map_or(0, |b| (b & 0xff) as u8))
                .collect();
            if array.first() != Some(&0x01) {
                return None;
            }
            let at = |i: usize| u64::from(array.get(i).copied().unwrap_or(0));
            let count = at(2);
            let mut result = Payload::new();
            for i in 0..usize::try_from(count).unwrap_or(0) {
                let offset = 3 + i * 8;
                let mut seq = serde_json::Map::new();
                seq.insert("enable_stepper".into(), json!(at(offset) & 0x80 != 0));
                seq.insert("switch_outlet".into(), json!(at(offset + 1) + 1));
                seq.insert(
                    "enable_double_press".into(),
                    json!(at(offset + 2) & 0x80 != 0),
                );
                seq.insert(
                    "double_press_interval".into(),
                    json!(((at(offset + 2) & 0x7f) << 8) | at(offset + 3)),
                );
                for j in 0..4 {
                    let b = at(offset + 4 + j);
                    seq.insert(
                        format!("step_{}", j + 1),
                        json!({"enable_step": b & 0x80 != 0, "relay_outlet_1": b & 0x01 != 0, "relay_outlet_2": b & 0x02 != 0}),
                    );
                }
                result.insert(
                    format!("programmable_stepper_seq{}", (at(offset) & 0x7f) + 1),
                    Json::Object(seq),
                );
            }
            Some(result)
        }),
    )];
    Extend {
        exposes,
        from_zigbee,
        to_zigbee,
        ..Default::default()
    }
}

/// `faultCode` TLV (type 0x07, length 2) as `Alarm Active` / `Normal` per fault bit:
/// `faultCodeMiniZb1gs()` (overheat only) and `faultCodeMiniZb1gsp({hasSwitch})`.
fn fault_code(faults: Vec<(&'static str, u64)>) -> Extend {
    let exposes = faults
        .iter()
        .map(|(name, _)| {
            let e = Expose::binary(
                name,
                access::STATE_GET,
                json!("Alarm Active"),
                json!("Normal"),
            )
            .with_category("diagnostic");
            if *name == "overload_protection" {
                e.with_label("Electrical Status")
            } else {
                e
            }
        })
        .collect();
    let keys = faults.iter().map(|(n, _)| (*n).to_string()).collect();
    let from_zigbee = vec![fz(
        CLUSTER,
        REPORT,
        vec![],
        Arc::new(move |msg, _| {
            // `value >>> 0`
            #[expect(
                clippy::cast_possible_truncation,
                reason = "JavaScript `>>> 0` truncates"
            )]
            let tlv = (msg.data.get("faultCode")?.as_f64()? as i64 as u64) & 0xffff_ffff;
            if (tlv >> 24) & 0xff != 0x07 || (tlv >> 16) & 0xff != 0x02 {
                return None;
            }
            let value = tlv & 0xffff;
            Some(
                faults
                    .iter()
                    .map(|(name, bit)| {
                        let s = if value & bit != 0 {
                            "Alarm Active"
                        } else {
                            "Normal"
                        };
                        ((*name).to_string(), json!(s))
                    })
                    .collect(),
            )
        }),
    )];
    let to_zigbee = vec![ToZigbee {
        keys,
        get: Some(GetImpl::Native(Arc::new(|_, _| {
            Ok(vec![crate::devices::converters::read(
                CLUSTER,
                &["faultCode"],
            )])
        }))),
        ..Default::default()
    }];
    Extend {
        exposes,
        from_zigbee,
        to_zigbee,
        ..Default::default()
    }
}

/// `sonoffExtend.faultCodeMiniZb1gs()`
pub fn fault_code_mini_zb1gs() -> Extend {
    fault_code(vec![("device_overheated", 0b001)])
}

/// `sonoffExtend.faultCodeMiniZb1gsp({hasSwitch})`
pub fn fault_code_mini_zb1gsp(has_switch: bool) -> Extend {
    let mut faults = vec![
        ("device_overheated", 0b001),
        ("metering_communication_error", 0b010),
        ("overload_protection", 0b100),
    ];
    if !has_switch {
        faults.remove(0);
    }
    fault_code(faults)
}

/// `sonoffExtend.detachRelayActionEvent()`
pub fn detach_relay_action_event() -> Extend {
    const LOOKUP: [(u64, &str); 5] = [
        (1, "single_click"),
        (2, "double_click"),
        (3, "long_press"),
        (4, "switch_on"),
        (5, "switch_off"),
    ];
    Extend {
        exposes: vec![crate::devices::exposes::presets::action(
            LOOKUP.iter().map(|(_, a)| json!(a)).collect(),
        )],
        from_zigbee: vec![fz(
            CLUSTER,
            [MessageType::AttributeReport],
            vec![],
            Arc::new(|msg, _| {
                let v = msg.data.get("detachRelayActionEvent")?.as_u64()?;
                let action = LOOKUP.iter().find(|(id, _)| *id == v)?.1;
                Some(Payload::from_iter([("action".to_string(), json!(action))]))
            }),
        )],
        ..Default::default()
    }
}
