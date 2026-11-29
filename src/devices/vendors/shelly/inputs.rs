//! Switch inputs: action events, input type and momentary toggle binding.

use std::sync::Arc;

use serde_json::{Value as Json, json};

use anyhow::Result;

use crate::devices::REPORT;
use crate::devices::command_types;
use crate::devices::converters::fz;
use crate::devices::exposes::{Expose, access};
use crate::devices::vendors::shelly::ENDPOINT;
use crate::devices::vendors::shelly::rpc::rpc_send;
use crate::devices::{
    Action, FromZigbee, GetImpl, Meta, NativeExposes, Payload, SetImpl, SetResult, ToZigbee,
    ZclAction, ZclMessage,
};

pub(crate) const WRITE_ONLY: &str =
    "The device cannot report this back over Zigbee, so it shows what was last set from here";

/// `shellyInputNumber`: the input (`swN` -> N) a message came from, from the endpoint names.
fn input_number(msg: &ZclMessage, meta: &Meta) -> Option<u32> {
    meta.endpoints
        .resolve(Some(meta.device))
        .into_iter()
        .find_map(|(name, id)| {
            let n = name.strip_prefix("sw")?;
            if id != msg.endpoint || n.is_empty() || !n.bytes().all(|b| b.is_ascii_digit()) {
                return None;
            }
            n.parse().ok()
        })
}

fn action(value: String) -> Payload {
    Payload::from_iter([("action".to_string(), json!(value))])
}

/// `fzLocal.switch_inputs_events` (`only_first`: `one_switch_input_events`)
pub fn fz_switch_inputs_events(only_first: bool) -> FromZigbee {
    fz(
        "genOnOff",
        command_types(["on", "off", "toggle"]),
        vec![],
        Arc::new(move |msg, meta| {
            if crate::devices::converters::msg_processed(msg, meta) {
                return None;
            }
            let input = input_number(msg, meta)?;
            if only_first && input != 1 {
                return None;
            }
            let event = match msg.msg_type.command_name() {
                Some("on") => "on",
                Some("off") => "off",
                _ => "toggle",
            };
            Some(action(format!("input_{input}_{event}")))
        }),
    )
}

/// `fzLocal.switch_inputs_scene_events` (`only_first`: `one_switch_input_scene_events`)
pub fn fz_switch_inputs_scene_events(only_first: bool) -> FromZigbee {
    fz(
        "genScenes",
        command_types(["recall"]),
        vec![],
        Arc::new(move |msg, meta| {
            if crate::devices::converters::msg_processed(msg, meta) {
                return None;
            }
            let input = input_number(msg, meta)?;
            if only_first && input != 1 {
                return None;
            }
            let event = match msg.data.get("sceneid")?.as_u64()? {
                1 => "single",
                2 => "double",
                3 => "triple",
                4 | 11 => "hold",
                5 => "toggle",
                _ => return None,
            };
            Some(action(format!("input_{input}_{event}")))
        }),
    )
}

/// `fzLocal.switch_input_type`
pub fn fz_switch_input_type() -> FromZigbee {
    fz(
        "genOnOffSwitchCfg",
        REPORT,
        vec![],
        Arc::new(|msg, meta| {
            let t = match msg.data.get("switchType")?.as_u64()? {
                0 => "toggle",
                1 => "momentary",
                _ => return None,
            };
            Some(Payload::from_iter([(
                meta.postfix("switch_type", msg),
                json!(t),
            )]))
        }),
    )
}

/// `fzLocal.momentary_toggle_binding`
pub fn fz_momentary_toggle_binding() -> FromZigbee {
    fz(
        "genOnOffSwitchCfg",
        REPORT,
        vec![],
        Arc::new(|msg, meta| {
            let actions = msg.data.get("switchActions")?;
            let v = if actions.as_f64() == Some(2.0) {
                "ON"
            } else {
                "OFF"
            };
            Some(Payload::from_iter([(
                meta.postfix("momentary_toggle_binding", msg),
                json!(v),
            )]))
        }),
    )
}

pub(crate) fn require_rpc_endpoint(meta: &Meta) -> Result<()> {
    if !meta.device.ep_list.contains(&ENDPOINT) {
        anyhow::bail!("Shelly RPC endpoint {ENDPOINT} not found");
    }
    Ok(())
}

/// `tzLocal.switch_input_type`: the firmware has `switchType` read only, so the input type
/// is set with `Input.SetConfig` over RPC (input `swN` is RPC id N - 1).
pub fn tz_switch_input_type() -> ToZigbee {
    ToZigbee {
        keys: vec!["switch_type".into()],
        set: Some(SetImpl::Native(Arc::new(|key, value, meta| {
            let table = [
                ("toggle".to_string(), json!("switch")),
                ("momentary".to_string(), json!("button")),
            ];
            let shelly_type = crate::devices::converters::lookup(value, &table)?.clone();
            require_rpc_endpoint(meta)?;
            // Number(meta.endpoint_name?.replace("sw", "") ?? "1") - 1
            let id = meta
                .endpoint_name
                .map_or("1".to_string(), |n| n.replacen("sw", "", 1))
                .parse::<f64>()
                .map_or(Json::Null, |n| crate::devices::number_json(n - 1.0));
            Ok(SetResult {
                actions: rpc_send(
                    "Input.SetConfig",
                    &json!({"id": id, "config": {"type": shelly_type}}),
                ),
                state: Payload::from_iter([(key.to_string(), value.clone())]),
            })
        }))),
        get: Some(GetImpl::Native(Arc::new(|_, _| {
            Ok(vec![crate::devices::converters::read(
                "genOnOffSwitchCfg",
                &["switchType"],
            )])
        }))),
        ..Default::default()
    }
}

/// `tzLocal.momentary_toggle_binding`: needs the input in momentary mode (read first).
pub fn tz_momentary_toggle_binding() -> ToZigbee {
    ToZigbee {
        keys: vec!["momentary_toggle_binding".into()],
        set: Some(SetImpl::Native(Arc::new(|key, value, _| {
            let on = match value.as_str() {
                Some("ON") => true,
                Some("OFF") => false,
                _ => anyhow::bail!("'{value}' not allowed, expected one of: ON, OFF"),
            };
            let read = ZclAction::Read {
                endpoint: None,
                cluster: "genOnOffSwitchCfg".into(),
                attributes: vec!["switchType".into()],
                manufacturer_code: None,
            };
            Ok(SetResult {
                actions: vec![
                    Action::ExpectRead {
                        action: Box::new(read),
                        attribute: "switchType".into(),
                        value: json!(1),
                        error: "Momentary toggle binding requires the input to use the momentary switch type".into(),
                    },
                    crate::devices::converters::write(
                        "genOnOffSwitchCfg",
                        "switchActions",
                        json!(if on { 2 } else { 0 }),
                    ),
                ],
                state: Payload::from_iter([(key.to_string(), value.clone())]),
            })
        }))),
        get: Some(GetImpl::Native(Arc::new(|_, _| {
            Ok(vec![crate::devices::converters::read(
                "genOnOffSwitchCfg",
                &["switchActions"],
            )])
        }))),
        ..Default::default()
    }
}

/// The `switch_mode` exposes of the input mode features: one per input endpoint the device
/// has, only on a real device with the RPC endpoint.
pub(crate) fn switch_mode_exposes(
    endpoints: Vec<(&'static str, u8)>,
    values: &'static [&'static str],
) -> NativeExposes {
    Arc::new(move |device, _| {
        let Some(d) = device.filter(|d| d.ep_list.contains(&ENDPOINT)) else {
            return vec![];
        };
        endpoints
            .iter()
            .filter(|(_, ep)| d.ep_list.contains(ep))
            .map(|(name, _)| {
                Expose::enumeration(
                    "switch_mode",
                    access::STATE_SET,
                    values.iter().map(|v| json!(v)).collect(),
                )
                .with_description(&format!("Switch input mode. {WRITE_ONLY}"))
                .with_category("config")
                .with_endpoint(name)
            })
            .collect()
    })
}

/// `tz` of `switch_mode`: `Switch.SetConfig` with `in_mode` for the RPC switch `id(meta)`.
pub(crate) fn tz_switch_mode(id: fn(&Meta) -> i64) -> ToZigbee {
    ToZigbee {
        keys: vec!["switch_mode".into()],
        set: Some(SetImpl::Native(Arc::new(move |key, value, meta| {
            require_rpc_endpoint(meta)?;
            Ok(SetResult {
                actions: rpc_send(
                    "Switch.SetConfig",
                    &json!({"id": id(meta), "config": {"in_mode": value}}),
                ),
                state: Payload::from_iter([(key.to_string(), value.clone())]),
            })
        }))),
        ..Default::default()
    }
}
