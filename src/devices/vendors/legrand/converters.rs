//! `fzLegrand.*` / `tzLegrand.*`

use std::sync::Arc;

use serde_json::{Value as Json, json};

use super::{MANUFACTURER_CODE, legrand_options};
use crate::devices::converters::{cluster_command, fz};
use crate::devices::exposes::{Expose, access};
use crate::devices::utils::{
    assert_string, get_from_lookup, get_from_lookup_by_value, validate_value,
};
use crate::devices::{
    Action, Extend, FromZigbee, GetImpl, MessageType, Payload, REPORT, RespondImpl, Responder,
    SetImpl, SetResult, ToZigbee, ZclAction,
};
use crate::js;
use crate::protocol::zcl::dt;
use crate::protocol::zcl::specific::{gen_identify, gen_poll_ctrl};

const DEVICES: &str = "manuSpecificLegrandDevices";

/// `deviceMode` of `manuSpecificLegrandDevices`, in the order of `tzLegrand.legrand_device_mode`.
const DEVICE_MODES: [(&str, u16); 6] = [
    ("dimmer_on", 0x0101),
    ("dimmer_off", 0x0100),
    ("switch", 0x0003),
    ("auto", 0x0004),
    ("pilot_on", 0x0002),
    ("pilot_off", 0x0001),
];

const PILOT_WIRE_MODES: [(&str, u8); 6] = [
    ("comfort", 0x00),
    ("comfort_-1", 0x01),
    ("comfort_-2", 0x02),
    ("eco", 0x03),
    ("frost_protection", 0x04),
    ("off", 0x05),
];

const LED_EFFECTS: [&str; 4] = ["blink 3", "fixed", "blink green", "blink blue"];
const LED_COLORS: [&str; 8] = [
    "default",
    "red",
    "green",
    "blue",
    "lightblue",
    "yellow",
    "pink",
    "white",
];

fn payload(key: &str, value: Json) -> Payload {
    Payload::from_iter([(key.to_string(), value)])
}

fn on_off(v: &Json) -> Json {
    json!(if js::truthy(v) { "ON" } else { "OFF" })
}

/// A `toZigbee` converter of `keys`.
fn converter(keys: &[&str], set: Option<SetImpl>, get: Option<GetImpl>) -> ToZigbee {
    ToZigbee {
        keys: keys.iter().map(|k| (*k).to_string()).collect(),
        set,
        get,
        ..Default::default()
    }
}

/// `fzLegrand.cluster_fc01`: the device mode and the LED settings (read responses only).
pub fn fz_cluster_fc01() -> FromZigbee {
    fz(
        DEVICES,
        [MessageType::ReadResponse],
        vec![],
        Arc::new(|msg, _| {
            let mut p = Payload::new();
            if let Some(mode) = msg.data.get("deviceMode") {
                let name = DEVICE_MODES
                    .iter()
                    .find(|(_, id)| mode.as_u64() == Some(u64::from(*id)))
                    .map_or_else(
                        || {
                            tracing::warn!("Device_mode {mode} not recognized, please fix me!");
                            "unknown"
                        },
                        |(name, _)| name,
                    );
                p.insert("device_mode".into(), json!(name));
            }
            if let Some(v) = msg.data.get("ledInDark") {
                p.insert("led_in_dark".into(), on_off(v));
            }
            if let Some(v) = msg.data.get("ledIfOn") {
                p.insert("led_if_on".into(), on_off(v));
            }
            Some(p)
        }),
    )
}

/// `tzLegrand.led_mode`: `led_in_dark` (attribute 1) and `led_if_on` (attribute 2).
pub fn tz_led_mode() -> ToZigbee {
    let attribute = |key: &str| if key == "led_in_dark" { "1" } else { "2" };
    converter(
        &["led_in_dark", "led_if_on"],
        Some(SetImpl::Native(Arc::new(move |key, value, _| {
            // `value === "ON" || (value === "OFF" ? false : !!value)`
            let on = value == "ON" || (value != "OFF" && js::truthy(value));
            let write = ZclAction::write(
                DEVICES,
                vec![(attribute(key).into(), Some(dt::BOOL), json!(on))],
            );
            Ok(SetResult {
                actions: vec![legrand_options(write)],
                state: payload(key, value.clone()),
            })
        }))),
        Some(GetImpl::Native(Arc::new(move |key, _| {
            Ok(vec![legrand_options(ZclAction::read(
                DEVICES,
                [attribute(key)],
            ))])
        }))),
    )
}

/// The `identity_effect` option of `tzLegrand.identify`.
fn identity_effect() -> Expose {
    let values = |list: &[&str]| list.iter().map(|v| json!(v)).collect();
    Expose::composite("Identity effect", "identity_effect", access::SET)
        .with_description(
            "Defines the identification effect to simplify the device identification.",
        )
        .with_feature(
            Expose::enumeration("effect", access::SET, values(&LED_EFFECTS)).with_label("Effect"),
        )
        .with_feature(
            Expose::enumeration("color", access::SET, values(&LED_COLORS)).with_label("Color"),
        )
}

/// The index of `selected` in `list`, as `parseInt(getFromLookupByValue(selected, lookup, "0"))`.
fn index_of(selected: &Json, list: &[&str]) -> u8 {
    let lookup: Vec<(u8, Json)> = (0u8..).zip(list.iter().map(|v| json!(v))).collect();
    get_from_lookup_by_value(selected, &lookup)
        .copied()
        .unwrap_or(0)
}

/// `tzLegrand.identify`: the configured LED effect, then identify for 10 s.
pub fn tz_identify() -> ToZigbee {
    let mut tz = converter(
        &["identify"],
        Some(SetImpl::Native(Arc::new(|_, _, meta| {
            let effect = meta.meta.options.get("identity_effect");
            let selected = |key: &str, default: &str| {
                effect
                    .and_then(|e| e.get(key))
                    .filter(|v| !v.is_null())
                    .cloned()
                    .unwrap_or_else(|| json!(default))
            };
            Ok(SetResult {
                actions: vec![
                    cluster_command(gen_identify::TriggerEffect {
                        effectid: index_of(&selected("effect", LED_EFFECTS[0]), &LED_EFFECTS),
                        effectvariant: index_of(&selected("color", LED_COLORS[0]), &LED_COLORS),
                    }),
                    cluster_command(gen_identify::Identify { identifytime: 10 }),
                ],
                state: Payload::new(),
            })
        }))),
        None,
    );
    tz.options = vec![identity_effect()];
    tz
}

/// `tzLegrand.legrand_device_mode`
pub fn tz_legrand_device_mode() -> ToZigbee {
    converter(
        &["device_mode"],
        Some(SetImpl::Native(Arc::new(|key, value, _| {
            let mode = assert_string(value, Some(key))?.to_lowercase();
            let names = DEVICE_MODES.map(|(name, _)| name);
            validate_value(&json!(mode), &names)?;
            let id = *get_from_lookup(&json!(mode), &DEVICE_MODES)?;
            let write = ZclAction::write(
                DEVICES,
                vec![("deviceMode".into(), Some(dt::DATA16), json!(id))],
            );
            Ok(SetResult {
                actions: vec![legrand_options(write)],
                state: payload("device_mode", json!(mode)),
            })
        }))),
        Some(GetImpl::Native(Arc::new(|_, _| {
            Ok(vec![legrand_options(ZclAction::read(
                DEVICES,
                ["0", "1", "2"],
            ))])
        }))),
    )
}

/// `command0` of a Legrand cluster with a one byte buffer (`{data: Buffer.from([byte])}`); the
/// cluster's manufacturer code, as herdsman sends commands of custom clusters.
fn command0(cluster: &str, byte: u8) -> Action {
    Action::Zcl(ZclAction::command(cluster, 0x00, vec![byte]).manufacturer(MANUFACTURER_CODE))
}

/// `tzLegrand.auto_mode` (`manuSpecificLegrandDevices3`)
pub fn tz_auto_mode() -> ToZigbee {
    const MODES: [(&str, u8); 3] = [("off", 0x00), ("auto", 0x02), ("on_override", 0x03)];
    converter(
        &["auto_mode"],
        Some(SetImpl::Native(Arc::new(|key, value, _| {
            let mode = *get_from_lookup(value, &MODES)?;
            Ok(SetResult {
                actions: vec![command0("manuSpecificLegrandDevices3", mode)],
                state: payload(key, value.clone()),
            })
        }))),
        None,
    )
}

/// `tzLegrand.pilot_wire_mode` (`manuSpecificLegrandDevices2`)
pub fn tz_pilot_wire_mode() -> ToZigbee {
    converter(
        &["pilot_wire_mode"],
        Some(SetImpl::Native(Arc::new(|key, value, _| {
            validate_value(value, &PILOT_WIRE_MODES.map(|(name, _)| name))?;
            let mode = *get_from_lookup(value, &PILOT_WIRE_MODES)?;
            Ok(SetResult {
                actions: vec![command0("manuSpecificLegrandDevices2", mode)],
                state: payload(key, value.clone()),
            })
        }))),
        Some(GetImpl::Native(Arc::new(|_, _| {
            Ok(vec![legrand_options(ZclAction::read(
                "manuSpecificLegrandDevices2",
                ["0"],
            ))])
        }))),
    )
}

/// `fzLegrand.pilot_wire_mode`
pub fn fz_pilot_wire_mode() -> FromZigbee {
    fz(
        "manuSpecificLegrandDevices2",
        [MessageType::ReadResponse],
        vec![],
        Arc::new(|msg, _| {
            let mode = msg.data.get("pilotWireMode")?;
            let name = PILOT_WIRE_MODES
                .iter()
                .find(|(_, id)| mode.as_u64() == Some(u64::from(*id)))
                .map_or_else(
                    || {
                        tracing::warn!("Pilot_wire_mode {mode} not recognized, please fix me!");
                        "unknown"
                    },
                    |(name, _)| name,
                );
            Some(payload("pilot_wire_mode", json!(name)))
        }),
    )
}

/// `tzLegrand.power_alarm`: the threshold, then the enable flag, then a read of all three.
pub fn tz_power_alarm() -> ToZigbee {
    const CLUSTER: &str = "haElectricalMeasurement";
    converter(
        &["power_alarm"],
        Some(SetImpl::Native(Arc::new(|_, value, _| {
            let enable = !(value == "DISABLE" || *value == json!(false));
            let write = |id: &str, data_type: u8, v: Json| {
                Action::Zcl(ZclAction::write(
                    CLUSTER,
                    vec![(id.into(), Some(data_type), v)],
                ))
            };
            Ok(SetResult {
                actions: vec![
                    write("61442", dt::INT16, value.clone()),
                    write("61441", dt::BOOL, json!(u8::from(enable))),
                    Action::Zcl(ZclAction::read(CLUSTER, ["61440", "61441", "61442"])),
                ],
                state: Payload::new(),
            })
        }))),
        Some(GetImpl::Native(Arc::new(|_, _| {
            Ok(vec![Action::Zcl(ZclAction::read(
                CLUSTER,
                ["61440", "powerAlarmEnabled", "powerAlarmWhThreshold"],
            ))])
        }))),
    )
}

/// `fzLegrand.power_alarm`
pub fn fz_power_alarm() -> FromZigbee {
    fz(
        "haElectricalMeasurement",
        REPORT,
        vec![],
        Arc::new(|msg, _| {
            let mut p = Payload::new();
            if let Some(v) = msg.data.get("61440") {
                p.insert("power_alarm_active_value".into(), v.clone());
                p.insert("power_alarm_active".into(), json!(js::number(v) > 0.0));
            }
            if let Some(v) = msg.data.get("powerAlarmEnabled") {
                p.insert("power_alarm_enabled".into(), v.clone());
            }
            if let Some(v) = msg.data.get("powerAlarmWhThreshold") {
                p.insert("power_alarm_wh_threshold".into(), v.clone());
            }
            Some(p)
        }),
    )
}

/// `fzLegrand.binary_input_on_off`: `state` (postfixed for multi endpoint definitions).
pub fn fz_binary_input_on_off() -> FromZigbee {
    fz(
        "genBinaryInput",
        REPORT,
        vec![],
        Arc::new(|msg, meta| {
            let value = msg.data.get("presentValue").unwrap_or(&Json::Null);
            let property = if meta.endpoints.multi_endpoint {
                meta.postfix("state", msg)
            } else {
                "state".into()
            };
            Some(payload(&property, on_off(value)))
        }),
    )
}

/// `fzLegrand.binary_input_moving`
pub fn fz_binary_input_moving() -> FromZigbee {
    fz(
        "genBinaryInput",
        REPORT,
        vec![],
        Arc::new(|msg, _| {
            let moving = msg.data.get("presentValue").is_some_and(js::truthy);
            Some(payload(
                "action",
                json!(if moving { "moving" } else { "stopped" }),
            ))
        }),
    )
}

/// `fzLegrand.scenes`: scene recalls of the wireless scene switches, by group ID.
pub fn fz_scenes() -> FromZigbee {
    const SCENES: [(u64, &str); 7] = [
        (65527, "enter"),
        (65526, "leave"),
        (65524, "sleep"),
        (65525, "wakeup"),
        (65518, "ambiance_I"),
        (65519, "ambiance_II"),
        (65520, "ambiance_III"),
    ];
    fz(
        "genScenes",
        [MessageType::command("recall")],
        vec![],
        Arc::new(|msg, _| {
            let group = msg.data.get("groupid").and_then(Json::as_u64);
            let action = SCENES
                .iter()
                .find(|(id, _)| Some(*id) == group)
                .map_or("default", |(_, name)| name);
            Some(payload("action", json!(action)))
        }),
    )
}

/// `fzLegrand.master_switch_center`: the center button of the master switch arrives as a raw
/// frame.
pub fn fz_master_switch_center() -> FromZigbee {
    const CENTER: [u8; 6] = [0x15, 0x21, 0x10, 0x00, 0x03, 0xff];
    fz(
        DEVICES,
        [MessageType::Raw],
        vec![],
        Arc::new(|msg, meta| {
            (msg.frame()? == CENTER).then(|| payload("action", json!(meta.postfix("center", msg))))
        }),
    )
}

/// `fzLegrand.stop_poll_on_checkin`: answers a check-in with `fastPollStop` on endpoint 1
/// (failures only logged).
pub fn stop_poll_on_checkin() -> Extend {
    Extend {
        responders: vec![Responder {
            cluster: "genPollCtrl".into(),
            types: vec![MessageType::command("checkin")],
            respond: RespondImpl::Native(Arc::new(|_, _| {
                let stop = ZclAction::cluster_command(&gen_poll_ctrl::FastPollStop).endpoint(1);
                vec![Action::Optional(Box::new(legrand_options(stop)))]
            })),
        }],
        ..Default::default()
    }
}

#[cfg(test)]
mod tests {
    use anyhow::Result;

    use super::*;

    #[test]
    fn identity_effect_index() {
        assert_eq!(index_of(&json!("blink blue"), &LED_EFFECTS), 3);
        assert_eq!(index_of(&json!("pink"), &LED_COLORS), 6);
        assert_eq!(index_of(&json!("nope"), &LED_COLORS), 0);
    }

    #[test]
    fn validate_device_mode() -> Result<()> {
        let names = DEVICE_MODES.map(|(name, _)| name);
        validate_value(&json!("auto"), &names)?;
        assert_eq!(
            validate_value(&json!("x"), &names).unwrap_err().to_string(),
            "'x' not allowed, choose between: dimmer_on,dimmer_off,switch,auto,pilot_on,pilot_off"
        );
        Ok(())
    }
}
