//! `m.commandsOnOff()` / `m.commandsLevelCtrl()` / `m.commandsWindowCovering()`: actions of remotes.

use std::sync::Arc;

use serde_json::{Value as Json, json};

use crate::devices::command_types;
use crate::devices::converters::{fz, msg_processed, num};
use crate::devices::exposes::{Expose, access, presets};
use crate::devices::{Action, Extend, Meta, Payload, ZclAction, ZclMessage};

/// herdsman `setupConfigureForBinding(cluster, "output", endpointNames)` (without endpoint
/// names: the endpoint implementing the cluster, as before endpoints were supported).
fn bind_output(cluster: &str, endpoint_names: Option<&[String]>) -> Action {
    match endpoint_names {
        Some(names) => Action::ForEachEndpoint {
            endpoints: crate::devices::EndpointSelector::Names(names.to_vec()),
            actions: vec![bind_action(cluster)],
        },
        None => bind_action(cluster),
    }
}

/// `actions` with the endpoint names (`${command}_${endpoint}`).
fn action_values(commands: &[String], endpoint_names: Option<&[String]>) -> Vec<Json> {
    match endpoint_names {
        Some(names) => commands
            .iter()
            .flat_map(|c| names.iter().map(move |e| json!(format!("{c}_{e}"))))
            .collect(),
        None => commands.iter().map(|c| json!(c)).collect(),
    }
}

/// `m.commandsOnOff({commands, bind, endpointNames})`
pub fn commands_on_off(
    commands: Vec<String>,
    bind: bool,
    endpoint_names: Option<Vec<String>>,
) -> Extend {
    let names = endpoint_names.as_deref();
    let expose = Expose::enumeration("action", access::STATE, action_values(&commands, names))
        .with_description("Triggered action (e.g. a button click)");
    let from_zigbee = vec![fz(
        "genOnOff",
        command_types(["on", "off", "offWithEffect", "toggle"]),
        vec![],
        Arc::new(|msg, meta| {
            if msg_processed(msg, meta) {
                return None;
            }
            let action = match msg.msg_type.command_name() {
                Some("on") => "on",
                Some("toggle") => "toggle",
                _ => "off",
            };
            // `action_group` needs the frame's group id, which messages do not carry yet
            Some(Payload::from_iter([(
                "action".to_string(),
                json!(meta.postfix(action, msg)),
            )]))
        }),
    )];
    Extend {
        exposes: vec![expose],
        from_zigbee,
        configure: if bind {
            vec![bind_output("genOnOff", names)]
        } else {
            vec![]
        },
        ..Default::default()
    }
}

/// `m.commandsLevelCtrl({commands, bind})` (without endpoint names): fz.command_move_to_level /
/// command_move / command_step / command_stop. `simulated_brightness` is applied to move to
/// level and step; brightness moves are not simulated (herdsman publishes them from a timer).
#[expect(
    clippy::cast_possible_truncation,
    reason = "float to integer conversion of converter math, saturating like JavaScript numbers"
)]
pub fn commands_level_ctrl(
    commands: Vec<String>,
    bind: bool,
    endpoint_names: Option<Vec<String>>,
) -> Extend {
    let names = endpoint_names.as_deref();
    let expose = Expose::enumeration("action", access::STATE, action_values(&commands, names))
        .with_description("Triggered action (e.g. a button click)")
        .with_category("diagnostic");
    let opt = || vec![presets::simulated_brightness()];
    let simulate = |msg: &ZclMessage, meta: &Meta, p: &mut Payload, f: &dyn Fn(f64) -> f64| {
        if meta
            .options
            .get("simulated_brightness")
            .is_some_and(|v| !v.is_null() && v != &json!(false))
        {
            let (current, next) =
                meta.store
                    .simulated_brightness(&meta.device.ieee_addr, msg.endpoint, f);
            p.insert(meta.postfix("brightness", msg), json!(next as i64));
            p.insert(
                meta.postfix("action_brightness_delta", msg),
                json!((next - current) as i64),
            );
        }
    };
    let from_zigbee = vec![
        fz(
            "genLevelCtrl",
            command_types(["moveToLevel", "moveToLevelWithOnOff"]),
            opt(),
            Arc::new(move |msg, meta| {
                if msg_processed(msg, meta) {
                    return None;
                }
                let level = num(&msg.data, "level")?;
                let mut p = Payload::from_iter([
                    (
                        "action".to_string(),
                        json!(meta.postfix("brightness_move_to_level", msg)),
                    ),
                    ("action_level".to_string(), json!(level as i64)),
                    (
                        "action_transition_time".to_string(),
                        json!(num(&msg.data, "transtime").unwrap_or(0.0) / 10.0),
                    ),
                ]);
                simulate(msg, meta, &mut p, &|_| level);
                Some(p)
            }),
        ),
        fz(
            "genLevelCtrl",
            command_types(["move", "moveWithOnOff"]),
            opt(),
            Arc::new(|msg, meta| {
                if msg_processed(msg, meta) {
                    return None;
                }
                let direction = if num(&msg.data, "movemode") == Some(1.0) {
                    "down"
                } else {
                    "up"
                };
                Some(Payload::from_iter([
                    (
                        "action".to_string(),
                        json!(meta.postfix(&format!("brightness_move_{direction}"), msg)),
                    ),
                    (
                        "action_rate".to_string(),
                        msg.data.get("rate").cloned().unwrap_or(Json::Null),
                    ),
                ]))
            }),
        ),
        fz(
            "genLevelCtrl",
            command_types(["step", "stepWithOnOff"]),
            opt(),
            Arc::new(move |msg, meta| {
                if msg_processed(msg, meta) {
                    return None;
                }
                let down = num(&msg.data, "stepmode") == Some(1.0);
                let size = num(&msg.data, "stepsize").unwrap_or(0.0);
                let mut p = Payload::from_iter([
                    (
                        "action".to_string(),
                        json!(meta.postfix(
                            if down {
                                "brightness_step_down"
                            } else {
                                "brightness_step_up"
                            },
                            msg
                        )),
                    ),
                    ("action_step_size".to_string(), json!(size as i64)),
                    (
                        "action_transition_time".to_string(),
                        json!(num(&msg.data, "transtime").unwrap_or(0.0) / 10.0),
                    ),
                ]);
                let delta = if down { -size } else { size };
                simulate(msg, meta, &mut p, &|b| (b + delta).clamp(0.0, 255.0));
                Some(p)
            }),
        ),
        fz(
            "genLevelCtrl",
            command_types(["stop", "stopWithOnOff"]),
            opt(),
            Arc::new(|msg, meta| {
                if msg_processed(msg, meta) {
                    return None;
                }
                Some(Payload::from_iter([(
                    "action".to_string(),
                    json!(meta.postfix("brightness_stop", msg)),
                )]))
            }),
        ),
    ];
    Extend {
        exposes: vec![expose],
        from_zigbee,
        configure: if bind {
            vec![bind_output("genLevelCtrl", names)]
        } else {
            vec![]
        },
        ..Default::default()
    }
}

/// `m.commandsWindowCovering({commands, bind, endpointNames})`
pub fn commands_window_covering(
    commands: Vec<String>,
    bind: bool,
    endpoint_names: Option<Vec<String>>,
) -> Extend {
    let names = endpoint_names.as_deref();
    let expose = Expose::enumeration("action", access::STATE, action_values(&commands, names))
        .with_description("Triggered action (e.g. a button click)")
        .with_category("diagnostic");
    let from_zigbee = vec![fz(
        "closuresWindowCovering",
        command_types(["upOpen", "downClose", "stop"]),
        vec![],
        Arc::new(|msg, meta| {
            if msg_processed(msg, meta) {
                return None;
            }
            let action = match msg.msg_type.command_name() {
                Some("upOpen") => "open",
                Some("downClose") => "close",
                _ => "stop",
            };
            // `action_group` needs the frame's group id, which messages do not carry yet
            Some(Payload::from_iter([(
                "action".to_string(),
                json!(meta.postfix(action, msg)),
            )]))
        }),
    )];
    Extend {
        exposes: vec![expose],
        from_zigbee,
        configure: if bind {
            vec![bind_output("closuresWindowCovering", names)]
        } else {
            vec![]
        },
        ..Default::default()
    }
}

pub(crate) fn bind_action(cluster: &str) -> Action {
    Action::Zcl(ZclAction::Bind {
        endpoint: None,
        cluster: cluster.into(),
    })
}
