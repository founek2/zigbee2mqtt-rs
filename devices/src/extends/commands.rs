//! `m.commandsOnOff()` / `m.commandsLevelCtrl()` / `m.commandsWindowCovering()`: actions of remotes.

use std::sync::Arc;

use serde_json::{Value as Json, json};

use crate::command_types;
use crate::converters::{fz, msg_processed, num, with_action_group};
use crate::exposes::{Expose, access, presets};
use crate::{
    Action, BrightnessMove, Extend, FromZigbee, Meta, Payload, RespondImpl, Responder, ZclAction,
    ZclMessage,
};

/// herdsman `setupConfigureForBinding(cluster, "output", endpointNames)` (without endpoint
/// names: the endpoint implementing the cluster, as before endpoints were supported).
pub(super) fn bind_output(cluster: &str, endpoint_names: Option<&[String]>) -> Action {
    match endpoint_names {
        Some(names) => Action::ForEachEndpoint {
            endpoints: crate::EndpointSelector::Names(names.to_vec()),
            actions: vec![bind_action(cluster)],
        },
        None => bind_action(cluster),
    }
}

/// `actions` with the endpoint names (`${command}_${endpoint}`).
pub(super) fn action_values(commands: &[String], endpoint_names: Option<&[String]>) -> Vec<Json> {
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
    let from_zigbee = fz_remote(
        "genOnOff",
        command_types(["on", "off", "offWithEffect", "toggle"]).to_vec(),
        |msg| {
            Some(match msg.msg_type.command_name() {
                Some("on") => "on".into(),
                Some("toggle") => "toggle".into(),
                _ => "off".into(),
            })
        },
    );
    remote_extend(expose, from_zigbee, bind, names)
}

/// A remote's command converter: `action(msg)` postfixed with the endpoint name, with
/// `action_group`, nothing for a frame already processed (`hasAlreadyProcessedMessage`).
fn fz_remote(
    cluster: &str,
    types: Vec<crate::MessageType>,
    action: fn(&ZclMessage) -> Option<String>,
) -> FromZigbee {
    fz(
        cluster,
        types,
        vec![],
        Arc::new(move |msg, meta| {
            if msg_processed(msg, meta) {
                return None;
            }
            let action = meta.postfix(&action(msg)?, msg);
            Some(with_action_group(
                msg,
                meta,
                Payload::from_iter([("action".to_string(), json!(action))]),
            ))
        }),
    )
}

/// `fz.command_cover_open` / `close` / `stop`: the closuresWindowCovering command as the action.
pub fn fz_command_cover(command: &'static str) -> FromZigbee {
    let (msg_type, action): (&str, fn(&ZclMessage) -> Option<String>) = match command {
        "open" => ("upOpen", |_| Some("open".into())),
        "close" => ("downClose", |_| Some("close".into())),
        _ => ("stop", |_| Some("stop".into())),
    };
    fz_remote(
        "closuresWindowCovering",
        command_types([msg_type]).to_vec(),
        action,
    )
}

/// `fz.command_emergency` / `fz.command_panic`: the IAS ACE command as the action.
pub fn fz_command_ias_ace(command: &'static str) -> FromZigbee {
    let action: fn(&ZclMessage) -> Option<String> = match command {
        "emergency" => |_| Some("emergency".into()),
        _ => |_| Some("panic".into()),
    };
    fz_remote("ssIasAce", command_types([command]).to_vec(), action)
}

/// A `m.commands*` extend: the action expose, the converter and the binding of its cluster
/// (`bind`, on `endpoint_names`).
fn remote_extend(
    expose: Expose,
    from_zigbee: FromZigbee,
    bind: bool,
    endpoint_names: Option<&[String]>,
) -> Extend {
    let configure = if bind {
        vec![bind_output(&from_zigbee.cluster, endpoint_names)]
    } else {
        vec![]
    };
    Extend {
        exposes: vec![expose],
        from_zigbee: vec![from_zigbee],
        configure,
        ..Default::default()
    }
}

/// `m.commandsScenes({commands, bind, endpointNames})`: `recall_<scene>`, `store_<scene>`, `add`,
/// `remove`, `remove_all`.
pub fn commands_scenes(
    commands: Vec<String>,
    bind: bool,
    endpoint_names: Option<Vec<String>>,
) -> Extend {
    let names = endpoint_names.as_deref();
    let expose = Expose::enumeration("action", access::STATE, action_values(&commands, names))
        .with_description("Triggered scene action (e.g. recall a scene)");
    let from_zigbee = fz_remote(
        "genScenes",
        command_types(["recall", "store", "add", "remove", "removeAll"]).to_vec(),
        |msg| {
            let command = msg.msg_type.command_name()?;
            Some(match command {
                // `assert("sceneid" in msg.data)`
                "recall" | "store" => format!("{command}_{}", msg.data.get("sceneid")?),
                "removeAll" => "remove_all".into(),
                other => other.into(),
            })
        },
    );
    remote_extend(expose, from_zigbee, bind, names)
}

/// The `simulated_brightness` option: `None` when off, else `(delta, interval ms)` (defaults 20
/// and 200).
fn simulated_brightness(meta: &Meta) -> Option<(f64, u64)> {
    let opts = meta
        .options
        .get("simulated_brightness")
        .filter(|v| !v.is_null() && *v != &json!(false))?;
    let get = |k: &str| opts.get(k).and_then(Json::as_f64).filter(|v| v.is_finite());
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a millisecond interval from the device options"
    )]
    let interval = get("interval").map_or(200, |v| v.max(0.0) as u64);
    Some((get("delta").unwrap_or(20.0), interval))
}

/// `fz.command_move` / `command_stop` with `simulated_brightness`: a move starts a timer that
/// publishes a changing `brightness` (direction from the latest move), a stop cancels it.
pub fn brightness_move_responder() -> Responder {
    Responder {
        cluster: "genLevelCtrl".into(),
        types: command_types(["move", "moveWithOnOff", "stop", "stopWithOnOff"]).to_vec(),
        respond: RespondImpl::Native(Arc::new(|msg, meta| {
            let Some((delta, interval_ms)) = simulated_brightness(meta) else {
                return vec![];
            };
            let ieee = meta.device.ieee_addr;
            let timer_key = format!("simulated_brightness_{}", msg.endpoint);
            if matches!(msg.msg_type.command_name(), Some("stop" | "stopWithOnOff")) {
                meta.store.stop_brightness_move(ieee, msg.endpoint);
                return vec![Action::CancelTimers { key: timer_key }];
            }
            let up = num(&msg.data, "movemode") != Some(1.0);
            if !meta.store.start_brightness_move(ieee, msg.endpoint, up) {
                return vec![];
            }
            let step = BrightnessMove {
                endpoint: msg.endpoint,
                delta,
                interval_ms,
                brightness_key: meta.postfix("brightness", msg),
                delta_key: meta.postfix("action_brightness_delta", msg),
                timer_key: timer_key.clone(),
            };
            vec![Action::Timer {
                key: timer_key,
                ms: interval_ms,
                action: Box::new(step.step()),
            }]
        })),
    }
}

/// `m.commandsLevelCtrl({commands, bind})` (without endpoint names): fz.command_move_to_level /
/// command_move / command_step / command_stop. `simulated_brightness` is applied to move to
/// level and step; brightness moves publish from a timer (`brightness_move_responder`).
pub fn commands_level_ctrl(
    commands: Vec<String>,
    bind: bool,
    endpoint_names: Option<Vec<String>>,
) -> Extend {
    let names = endpoint_names.as_deref();
    let expose = Expose::enumeration("action", access::STATE, action_values(&commands, names))
        .with_description("Triggered action (e.g. a button click)")
        .with_category("diagnostic");
    let from_zigbee = level_ctrl_converters();
    Extend {
        exposes: vec![expose],
        from_zigbee,
        responders: vec![brightness_move_responder()],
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
    let from_zigbee = fz_remote(
        "closuresWindowCovering",
        command_types(["upOpen", "downClose", "stop"]).to_vec(),
        |msg| {
            Some(match msg.msg_type.command_name() {
                Some("upOpen") => "open".into(),
                Some("downClose") => "close".into(),
                _ => "stop".into(),
            })
        },
    );
    remote_extend(expose, from_zigbee, bind, names)
}

pub(crate) fn bind_action(cluster: &str) -> Action {
    Action::Zcl(ZclAction::Bind {
        endpoint: None,
        cluster: cluster.into(),
        to: None,
    })
}

/// `fz.command_move_to_level`, `command_move`, `command_step`, `command_stop` (in this order),
/// with `simulated_brightness` (the moves also need [`brightness_move_responder`]).
#[expect(
    clippy::cast_possible_truncation,
    reason = "float to integer conversion of converter math, saturating like JavaScript numbers"
)]
pub fn level_ctrl_converters() -> Vec<FromZigbee> {
    let opt = || vec![presets::simulated_brightness()];
    let simulate = |msg: &ZclMessage, meta: &Meta, p: &mut Payload, f: &dyn Fn(f64) -> f64| {
        if meta
            .options
            .get("simulated_brightness")
            .is_some_and(|v| !v.is_null() && v != &json!(false))
        {
            let (current, next) =
                meta.store
                    .simulated_brightness(meta.device.ieee_addr, msg.endpoint, f);
            p.insert(meta.postfix("brightness", msg), json!(next as i64));
            p.insert(
                meta.postfix("action_brightness_delta", msg),
                json!((next - current) as i64),
            );
        }
    };
    vec![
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
                Some(with_action_group(msg, meta, p))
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
                Some(with_action_group(
                    msg,
                    meta,
                    Payload::from_iter([
                        (
                            "action".to_string(),
                            json!(meta.postfix(&format!("brightness_move_{direction}"), msg)),
                        ),
                        (
                            "action_rate".to_string(),
                            msg.data.get("rate").cloned().unwrap_or(Json::Null),
                        ),
                    ]),
                ))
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
                Some(with_action_group(msg, meta, p))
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
                Some(with_action_group(
                    msg,
                    meta,
                    Payload::from_iter([(
                        "action".to_string(),
                        json!(meta.postfix("brightness_stop", msg)),
                    )]),
                ))
            }),
        ),
    ]
}

/// A legacy command converter publishing `action` (postfixed, with `action_group`):
/// `fz.command_on` / `command_off` / `command_off_with_effect` / `command_toggle` and the like.
pub fn fz_command_action(cluster: &str, command: &str, action: &'static str) -> FromZigbee {
    fz(
        cluster,
        command_types([command]),
        vec![],
        Arc::new(move |msg, meta| {
            if msg_processed(msg, meta) {
                return None;
            }
            Some(with_action_group(
                msg,
                meta,
                Payload::from_iter([("action".to_string(), json!(meta.postfix(action, msg)))]),
            ))
        }),
    )
}

/// `fz.command_recall` / `command_store`: `recall_<scene>` / `store_<scene>`.
pub fn fz_command_scene(command: &'static str) -> FromZigbee {
    fz(
        "genScenes",
        command_types([command]),
        vec![],
        Arc::new(move |msg, meta| {
            if msg_processed(msg, meta) {
                return None;
            }
            let scene = msg.data.get("sceneid")?;
            let action = format!(
                "{}_{scene}",
                if command == "recall" {
                    "recall"
                } else {
                    "store"
                }
            );
            Some(with_action_group(
                msg,
                meta,
                Payload::from_iter([("action".to_string(), json!(meta.postfix(&action, msg)))]),
            ))
        }),
    )
}
