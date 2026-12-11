//! Tuya buttons and scene switches on genOnOff: the operation mode (`tuyaOperationMode`,
//! `tuya.fz.operation_mode` / `tuya.tz.operation_mode`), the click and rotation commands
//! (`tuya.fz.multi_action`, `tuya.fz.switch_scene`) and `tuyaOnOffActionLegacy`.

use std::sync::Arc;

use serde_json::{Value as Json, json};

use super::fz_on_off_action;
use super::switch::fz_lookup;
use crate::converters::{fz, msg_processed};
use crate::exposes::presets;
use crate::utils::{assert_string, get_from_lookup};
use crate::{
    Action, Extend, Fields, FromZigbee, Payload, SetResult, ToZigbee, ZclAction, command_types,
};

const ON_OFF: &str = "genOnOff";
const OPERATION_MODE: &str = "tuyaOperationMode";

/// `tuya.fz.operation_mode`: 0 command, 1 event.
pub fn fz_operation_mode() -> FromZigbee {
    fz_lookup(
        ON_OFF,
        OPERATION_MODE,
        "operation_mode",
        &[(0, "command"), (1, "event")],
        false,
    )
}

/// `tuya.tz.operation_mode`: the mode written to and read from endpoint 1 (0: keys send
/// commands, useful for group control; 1: keys send events).
pub fn tz_operation_mode() -> ToZigbee {
    ToZigbee::new(["operation_mode"])
        .on_set(|key, value, _| {
            let mode = assert_string(value, Some(key))?;
            let id = *get_from_lookup(value, &[("command", 0), ("event", 1)])?;
            let write = ZclAction::write(ON_OFF, vec![(OPERATION_MODE.into(), None, json!(id))]);
            Ok(SetResult {
                actions: vec![Action::Zcl(write.endpoint(1))],
                state: Payload::from_iter([("operation_mode".into(), json!(mode.to_lowercase()))]),
            })
        })
        .on_get(|_, _| {
            let read = ZclAction::read(ON_OFF, [OPERATION_MODE]).endpoint(1);
            Ok(vec![Action::Zcl(read)])
        })
}

/// `tuya.fz.multi_action`: clicks (`tuyaAction`) and rotations (`tuyaAction2`).
pub fn fz_multi_action() -> FromZigbee {
    fz(
        ON_OFF,
        command_types(["tuyaAction", "tuyaAction2"]),
        vec![],
        Arc::new(|msg, meta| {
            if msg_processed(msg, meta) {
                return None;
            }
            let action = match (msg.msg_type.command_name(), msg.data.get_u64("value")) {
                (Some("tuyaAction"), Some(0)) => Some("single"),
                (Some("tuyaAction"), Some(1)) => Some("double"),
                (Some("tuyaAction"), Some(2)) => Some("hold"),
                (Some("tuyaAction2"), Some(0)) => Some("rotate_right"),
                (Some("tuyaAction2"), Some(1)) => Some("rotate_left"),
                _ => None,
            };
            // `{action: undefined}` publishes nothing
            Some(action.map_or_else(Payload::new, |a| {
                Payload::from_iter([("action".into(), json!(a))])
            }))
        }),
    )
}

/// `tuya.fz.switch_scene`: `switch_scene` with the scene number (`tuyaAction` `value`).
pub fn fz_switch_scene() -> FromZigbee {
    fz(
        ON_OFF,
        command_types(["tuyaAction"]),
        vec![],
        Arc::new(|msg, meta| {
            if msg_processed(msg, meta) {
                return None;
            }
            let scene = msg.data.get("value").cloned().unwrap_or(Json::Null);
            Some(Payload::from_iter([
                ("action".into(), json!("switch_scene")),
                ("action_scene".into(), scene),
            ]))
        }),
    )
}

/// `tuya.modernExtend.tuyaOnOffActionLegacy({actions, endpointNames})`: the actions (prefixed
/// with each endpoint name) and `tuya.fz.on_off_action`.
pub fn on_off_action_legacy(actions: &[String], endpoint_names: Option<&[String]>) -> Extend {
    let values = actions
        .iter()
        .flat_map(|a| match endpoint_names {
            Some(names) => names.iter().map(|e| json!(format!("{e}_{a}"))).collect(),
            None => vec![json!(a)],
        })
        .collect();
    Extend {
        exposes: vec![presets::action(values)],
        from_zigbee: vec![fz_on_off_action()],
        ..Default::default()
    }
}
