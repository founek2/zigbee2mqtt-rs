//! Lumi modern extends with their own converters: `lumiSlider`, `lumiPreventLeave`,
//! `lumiKnobRotation`, `lumiCommandMode`, `lumiBattery`, `fp1eSpatialLearning`, `fp1eRestartDevice`.

use std::sync::Arc;

use serde_json::json;

use super::MANUFACTURER_CODE;
use super::attributes::numeric_attributes_lookup;
use super::settings::lumi_write;
use crate::devices::converters::{VoltageToPercentage, fz};
use crate::devices::exposes::{Expose, access, presets};
use crate::devices::utils::assert_number;
use crate::devices::{
    Action, Extend, MessageType, Payload, PayloadExt, REPORT, RespondImpl, Responder, SetImpl,
    SetResult, ToZigbee, ZclAction,
};
use crate::js;

/// `lumiSlider()`: the Z1 Pro switches' slider (the `slider_*` actions come from `lumiAction`'s
/// `extraActions`).
pub fn slider() -> Extend {
    let from_zigbee = fz(
        "manuSpecificLumi",
        REPORT,
        vec![],
        Arc::new(|msg, _| {
            let data = &msg.data;
            let kind = data.get("652")?;
            let action = match kind.as_i64() {
                Some(1) => Some("slider_single"),
                Some(2) => Some("slider_double"),
                Some(3) => Some("slider_hold"),
                Some(4) => Some("slider_up"),
                Some(5) => Some("slider_down"),
                _ => None,
            };
            // `undefined` values are left out
            let mut p = Payload::new();
            for (key, attr) in [
                ("action_slide_time", "561"),
                ("action_slide_speed", "562"),
                ("action_slide_relative_displacement", "563"),
                ("action", ""),
                ("action_slide_time_delta", "769"),
            ] {
                let value = if key == "action" {
                    action.map(|a| json!(a))
                } else {
                    data.get(attr).cloned()
                };
                if let Some(v) = value {
                    p.insert(key.into(), v);
                }
            }
            Some(p)
        }),
    );
    let numeric = |name: &str, unit: Option<&str>| {
        let e = Expose::numeric(name, access::STATE).with_category("diagnostic");
        match unit {
            Some(u) => e.with_unit(u),
            None => e,
        }
    };
    Extend {
        exposes: vec![
            numeric("action_slide_time", Some("ms")),
            numeric("action_slide_speed", Some("mm/s")),
            numeric("action_slide_relative_displacement", None),
            numeric("action_slide_time_delta", Some("ms")),
        ],
        from_zigbee: vec![from_zigbee],
        ..Default::default()
    }
}

/// `lumiPreventLeave()`: a report of `0x00FC = false` is answered by writing `true` to endpoint 1.
pub fn prevent_leave() -> Extend {
    let responder = Responder {
        cluster: "manuSpecificLumi".into(),
        types: vec![MessageType::AttributeReport],
        respond: RespondImpl::Native(Arc::new(|msg, _| {
            if msg.data.get("252") != Some(&json!(false)) {
                return vec![];
            }
            vec![Action::Zcl(
                ZclAction::write(
                    "manuSpecificLumi",
                    vec![("252".into(), Some(0x10), json!(true))],
                )
                .endpoint(1)
                .manufacturer(MANUFACTURER_CODE),
            )]
        })),
    };
    Extend {
        responders: vec![responder],
        ..Default::default()
    }
}

/// `lumiKnobRotation({withButtonState, pressedEndpoint})`
pub fn knob_rotation(with_button_state: bool, pressed_endpoint: Option<u8>) -> Extend {
    let numeric = |name: &str, unit: &str, description: &str| {
        Expose::numeric(name, access::STATE)
            .with_unit(unit)
            .with_description(description)
            .with_category("diagnostic")
    };
    let mut exposes = vec![
        presets::action(vec![
            json!("start_rotating"),
            json!("rotation"),
            json!("stop_rotating"),
        ]),
        numeric("action_rotation_angle", "*", "Rotation angle"),
        numeric("action_rotation_angle_speed", "*", "Rotation angle speed"),
        numeric("action_rotation_percent", "%", "Rotation percent"),
        numeric(
            "action_rotation_percent_speed",
            "%",
            "Rotation percent speed",
        ),
        numeric("action_rotation_time", "ms", "Rotation time"),
    ];
    if with_button_state {
        exposes.push(
            Expose::enumeration(
                "action_rotation_button_state",
                access::STATE,
                vec![json!("released"), json!("pressed")],
            )
            .with_description("Button state during rotation")
            .with_category("diagnostic"),
        );
    }
    let from_zigbee = fz(
        "manuSpecificLumi",
        REPORT,
        vec![],
        Arc::new(move |msg, _| {
            let data = &msg.data;
            let raw = data.get("570")?;
            // `msg.data[570] & ~128` / `& 128` on the 32 bit integer
            let code = raw.as_f64().map_or(0, js::to_int32);
            let mut p = Payload::new();
            let action = match code & !128 {
                1 => Some("start_rotating"),
                2 => Some("rotation"),
                3 => Some("stop_rotating"),
                _ => None,
            };
            if let Some(a) = action {
                p.set("action", a);
            }
            if with_button_state {
                let pressed = pressed_endpoint == Some(msg.endpoint) || code & 128 != 0;
                let state = if pressed { "pressed" } else { "released" };
                p.set("action_rotation_button_state", state);
            }
            for (key, attr) in [
                ("action_rotation_angle", "558"),
                ("action_rotation_angle_speed", "560"),
                ("action_rotation_percent", "563"),
                ("action_rotation_percent_speed", "562"),
                ("action_rotation_time", "561"),
            ] {
                if let Some(v) = data.get(attr) {
                    p.insert(key.into(), v.clone());
                }
            }
            Some(p)
        }),
    );
    Extend {
        exposes,
        from_zigbee: vec![from_zigbee],
        ..Default::default()
    }
}

/// `lumiCommandMode({setEventMode})`: event / command `operation_mode` (endpoint 1 `mode`).
pub fn command_mode(set_event_mode: bool) -> Extend {
    let expose = Expose::enumeration(
        "operation_mode",
        access::ALL,
        vec![json!("event"), json!("command")],
    )
    .with_description("Command mode is useful for binding. Event mode is useful for processing.");
    let configure = if set_event_mode {
        vec![Action::Zcl(
            ZclAction::write("manuSpecificLumi", vec![("mode".into(), None, json!(1))])
                .endpoint(1)
                .manufacturer(MANUFACTURER_CODE)
                .disable_response(true),
        )]
    } else {
        vec![]
    };
    Extend {
        exposes: vec![expose],
        to_zigbee: vec![super::tz_operation_mode_opple()],
        configure,
        ..Default::default()
    }
}

/// `lumiBattery(args)`: battery percentage and voltage from numbered Lumi attributes of
/// `cluster` (with the `0x00F7` / `0xFF01` structs); with `voltage_to_percentage` the percentage
/// comes from the voltage.
pub struct BatteryArgs {
    pub cluster: String,
    pub percentage_attribute: u32,
    pub voltage_attribute: u32,
    pub voltage_to_percentage: Option<VoltageToPercentage>,
}

impl Default for BatteryArgs {
    fn default() -> Self {
        Self {
            cluster: "manuSpecificLumi".into(),
            percentage_attribute: 1,
            voltage_attribute: 1,
            voltage_to_percentage: None,
        }
    }
}

pub fn battery(args: BatteryArgs) -> Extend {
    let curve = args.voltage_to_percentage;
    let (percentage, voltage) = (
        args.percentage_attribute.to_string(),
        args.voltage_attribute.to_string(),
    );
    let convert = move |data: &Payload| -> anyhow::Result<Payload> {
        let lookup = numeric_attributes_lookup(data)?;
        let attribute = |key: &str| lookup.get(key).filter(|v| js::truthy(v));
        let mut p = Payload::new();
        if let Some(v) = attribute(&percentage) {
            let v = assert_number(v, None)?;
            if curve.is_none() {
                p.set("battery", crate::devices::number_json(v));
            }
        }
        if let Some(v) = attribute(&voltage) {
            let mv = assert_number(v, None)?;
            p.set("voltage", crate::devices::number_json(mv));
            if let Some(c) = curve {
                p.set("battery", json!(c.percentage(mv)));
            }
        }
        Ok(p)
    };
    let from_zigbee = fz(
        &args.cluster,
        REPORT,
        vec![],
        Arc::new(move |msg, meta| match convert(&msg.data) {
            Ok(p) => Some(p),
            Err(e) => {
                tracing::error!("{}: {} conversion failed: {e:#}", meta.model, msg.cluster);
                None
            }
        }),
    );
    Extend {
        exposes: vec![presets::battery(), presets::battery_voltage()],
        from_zigbee: vec![from_zigbee],
        ..Default::default()
    }
}

/// A write-only button: the enum `key` with its one `value`; setting it writes `written` to the
/// `manuSpecificLumi` attribute and publishes nothing.
fn trigger(
    key: &'static str,
    value: &str,
    description: &str,
    attribute: u16,
    data_type: u8,
    written: u8,
) -> Extend {
    Extend {
        exposes: vec![
            Expose::enumeration(key, access::SET, vec![json!(value)]).with_description(description),
        ],
        to_zigbee: vec![ToZigbee {
            keys: vec![key.into()],
            set: Some(SetImpl::Native(Arc::new(move |_, _, _| {
                Ok(SetResult {
                    actions: vec![lumi_write(attribute, data_type, json!(written))],
                    state: Payload::new(),
                })
            }))),
            ..Default::default()
        }],
        ..Default::default()
    }
}

/// `fp1eSpatialLearning()`: starts the AI spatial learning (0x0157 = 1).
pub fn fp1e_spatial_learning() -> Extend {
    trigger(
        "spatial_learning",
        "Start Learning",
        "Initiate AI Spatial Learning.",
        0x0157,
        0x20,
        1,
    )
}

/// `fp1eRestartDevice()`: restarts the device (0x00E8 = false).
pub fn fp1e_restart_device() -> Extend {
    trigger(
        "restart_device",
        "Restart Device",
        "Restarts the device.",
        0x00e8,
        0x10,
        0,
    )
}
