//! `m.commandsColorCtrl()` and its legacy `fz.command_*` color converters: the color actions of
//! remotes (lightingColorCtrl commands).

use std::sync::Arc;

use serde_json::{Value as Json, json};

use super::commands::{action_values, bind_output};
use crate::devices::converters::{fz, msg_processed, num, with_action_group};
use crate::devices::exposes::{Expose, access};
use crate::devices::light::map_number_range;
use crate::devices::number::js_precision_round;
use crate::devices::{
    Extend, Fields, FromZigbee, Meta, Payload, PayloadExt, ZclMessage, command_types, number_json,
};

/// Builds the payload of one command (`None`: nothing published).
type Build = fn(&ZclMessage, &Meta) -> Option<Payload>;

/// A converter for `command` with `hasAlreadyProcessedMessage` and `addActionGroup`.
fn color_command(command: &'static str, build: Build) -> FromZigbee {
    fz(
        "lightingColorCtrl",
        command_types([command]),
        vec![],
        Arc::new(move |msg, meta| {
            if msg_processed(msg, meta) {
                return None;
            }
            Some(with_action_group(msg, build(msg, meta)?))
        }),
    )
}

/// `{action, ...fields}`: `fields` maps payload keys to message fields; fields the message
/// doesn't have stay out (undefined in JavaScript).
fn action_with(msg: &ZclMessage, meta: &Meta, action: &str, fields: &[(&str, &str)]) -> Payload {
    let mut p = Payload::from_iter([("action".into(), json!(meta.postfix(action, msg)))]);
    for (key, field) in fields {
        if let Some(v) = msg.data.get(*field) {
            p.insert((*key).into(), v.clone());
        }
    }
    p
}

/// `value / 10` (NaN, published as null, for a missing value)
fn tenths(msg: &ZclMessage, field: &str) -> Json {
    number_json(num(&msg.data, field).unwrap_or(f64::NAN) / 10.0)
}

fn up_down(msg: &ZclMessage) -> &'static str {
    if num(&msg.data, "stepmode") == Some(1.0) {
        "up"
    } else {
        "down"
    }
}

fn increment(msg: &ZclMessage) -> Json {
    json!(if num(&msg.data, "direction") == Some(0.0) {
        "decrement"
    } else {
        "increment"
    })
}

fn move_color_temperature(msg: &ZclMessage, meta: &Meta) -> Option<Payload> {
    // getFromLookup throws for other move modes
    let direction = match msg.data.get("movemode")?.as_u64()? {
        0 => "stop",
        1 => "up",
        3 => "down",
        _ => return None,
    };
    let fields = [
        ("action_rate", "rate"),
        ("action_minimum", "minimum"),
        ("action_maximum", "maximum"),
    ];
    Some(action_with(
        msg,
        meta,
        &format!("color_temperature_move_{direction}"),
        &fields,
    ))
}

fn step_color_temperature(msg: &ZclMessage, meta: &Meta) -> Option<Payload> {
    let direction = up_down(msg);
    let action = format!("color_temperature_step_{direction}");
    let mut p = action_with(msg, meta, &action, &[("action_step_size", "stepsize")]);
    let size = num(&msg.data, "stepsize").unwrap_or(f64::NAN);
    let delta = if direction == "up" { size } else { -size };
    p.set("action_color_temperature_delta", number_json(delta));
    if msg.data.contains_key("transtime") {
        p.set("action_transition_time", tenths(msg, "transtime"));
    }
    Some(p)
}

fn enhanced_move_to_hue_and_saturation(msg: &ZclMessage, meta: &Meta) -> Option<Payload> {
    let mut p = action_with(
        msg,
        meta,
        "enhanced_move_to_hue_and_saturation",
        &[("action_enhanced_hue", "enhancehue")],
    );
    let hue = num(&msg.data, "enhancehue").unwrap_or(f64::NAN);
    p.set(
        "action_hue",
        number_json(map_number_range(hue, 0.0, 65535.0, 0.0, 360.0, 1)),
    );
    for (key, field) in [
        ("action_saturation", "saturation"),
        ("action_transition_time", "transtime"),
    ] {
        if let Some(v) = msg.data.get(field) {
            p.insert(key.into(), v.clone());
        }
    }
    Some(p)
}

/// `color_hue_step_*` / `color_saturation_step_*`
fn step(kind: &str, msg: &ZclMessage, meta: &Meta) -> Payload {
    let action = format!("color_{kind}_step_{}", up_down(msg));
    let mut p = action_with(msg, meta, &action, &[("action_step_size", "stepsize")]);
    p.set("action_transition_time", tenths(msg, "transtime"));
    p
}

fn color_loop_set(msg: &ZclMessage, meta: &Meta) -> Option<Payload> {
    let flags = num(&msg.data, "updateflags").map_or(0, protocol::js::to_uint32);
    let mut p = action_with(msg, meta, "color_loop_set", &[]);
    p.set(
        "action_update_flags",
        json!({
            "action": flags & 1 != 0,
            "direction": flags & 2 != 0,
            "time": flags & 4 != 0,
            "start_hue": flags & 8 != 0,
        }),
    );
    let action = match msg.data.get_u64("action") {
        Some(0) => Some("deactivate"),
        Some(1) => Some("activate_from_color_loop_start_enhanced_hue"),
        Some(2) => Some("activate_from_enhanced_current_hue"),
        _ => None,
    };
    if let Some(a) = action {
        p.set("action_action", a);
    }
    p.set("action_direction", increment(msg));
    for (key, field) in [("action_time", "time"), ("action_start_hue", "starthue")] {
        if let Some(v) = msg.data.get(field) {
            p.insert(key.into(), v.clone());
        }
    }
    Some(p)
}

fn move_to_color(msg: &ZclMessage, meta: &Meta) -> Option<Payload> {
    let mut p = action_with(msg, meta, "color_move", &[]);
    let coord = |f: &str| {
        number_json(js_precision_round(
            num(&msg.data, f).unwrap_or(f64::NAN) / 65535.0,
            3,
        ))
    };
    p.set(
        "action_color",
        json!({"x": coord("colorx"), "y": coord("colory")}),
    );
    if let Some(v) = msg.data.get("transtime") {
        p.set("action_transition_time", v.clone());
    }
    Some(p)
}

fn move_hue(msg: &ZclMessage, meta: &Meta) -> Option<Payload> {
    let movestop = match num(&msg.data, "movemode") {
        Some(1.0) => "move",
        Some(3.0) => "down",
        _ => "stop",
    };
    Some(action_with(
        msg,
        meta,
        &format!("hue_{movestop}"),
        &[("action_rate", "rate")],
    ))
}

fn move_to_hue(msg: &ZclMessage, meta: &Meta) -> Option<Payload> {
    let mut p = action_with(msg, meta, "move_to_hue", &[("action_hue", "hue")]);
    p.set("action_transition_time", tenths(msg, "transtime"));
    p.set("action_direction", increment(msg));
    Some(p)
}

/// The converters of `m.commandsColorCtrl()`, in herdsman's order (that of [`LEGACY_NAMES`]).
fn color_ctrl_converters() -> [FromZigbee; LEGACY_NAMES.len()] {
    [
        color_command("moveColorTemp", move_color_temperature),
        color_command("stepColorTemp", step_color_temperature),
        color_command(
            "enhancedMoveToHueAndSaturation",
            enhanced_move_to_hue_and_saturation,
        ),
        color_command("moveToHueAndSaturation", |msg, meta| {
            let fields = [
                ("action_hue", "hue"),
                ("action_saturation", "saturation"),
                ("action_transition_time", "transtime"),
            ];
            Some(action_with(
                msg,
                meta,
                "move_to_hue_and_saturation",
                &fields,
            ))
        }),
        color_command("stepHue", |msg, meta| Some(step("hue", msg, meta))),
        color_command("stepSaturation", |msg, meta| {
            Some(step("saturation", msg, meta))
        }),
        color_command("colorLoopSet", color_loop_set),
        crate::devices::converters::fz_command_move_to_color_temp(),
        color_command("moveToColor", move_to_color),
        color_command("moveHue", move_hue),
        color_command("moveToSaturation", |msg, meta| {
            let fields = [
                ("action_saturation", "saturation"),
                ("action_transition_time", "transtime"),
            ];
            Some(action_with(msg, meta, "move_to_saturation", &fields))
        }),
        color_command("moveToHue", move_to_hue),
        color_command("stopMoveStep", |msg, meta| {
            Some(action_with(msg, meta, "stop_move_step", &[]))
        }),
    ]
}

/// The names of the legacy `fz.<name>` converters of the color commands, one per converter of
/// [`color_ctrl_converters`] (same length by type).
const LEGACY_NAMES: [&str; 13] = [
    "command_move_color_temperature",
    "command_step_color_temperature",
    "command_enhanced_move_to_hue_and_saturation",
    "command_move_to_hue_and_saturation",
    "command_step_hue",
    "command_step_saturation",
    "command_color_loop_set",
    "command_move_to_color_temp",
    "command_move_to_color",
    "command_move_hue",
    "command_move_to_saturation",
    "command_move_to_hue",
    "command_stop_move_step",
];

/// The legacy converters `fz.<name>` of the color commands with their names.
pub fn fz_color_commands() -> impl Iterator<Item = (&'static str, FromZigbee)> {
    LEGACY_NAMES.into_iter().zip(color_ctrl_converters())
}

/// `m.commandsColorCtrl({commands, bind, endpointNames})`
pub fn commands_color_ctrl(
    commands: Vec<String>,
    bind: bool,
    endpoint_names: Option<Vec<String>>,
) -> Extend {
    let names = endpoint_names.as_deref();
    let expose = Expose::enumeration("action", access::STATE, action_values(&commands, names))
        .with_description("Triggered action (e.g. a button click)")
        .with_category("diagnostic");
    Extend {
        exposes: vec![expose],
        from_zigbee: color_ctrl_converters().into(),
        configure: if bind {
            vec![bind_output("lightingColorCtrl", names)]
        } else {
            vec![]
        },
        ..Default::default()
    }
}
