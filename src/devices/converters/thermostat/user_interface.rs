//! `hvacUserInterfaceCfg` (keypad lockout, temperature display mode) and `hvacFanCtrl`:
//! `fz.hvac_user_interface`, `fz.fan` and their `tz` converters.

use std::sync::Arc;

use serde_json::{Value as Json, json};

use super::key_of;
use crate::devices::converters::{fz, read};
use crate::devices::utils::{assert_string, get_from_lookup};
use crate::devices::{
    Action, FromZigbee, Payload, PayloadExt, REPORT, SetResult, ToZigbee, ZclAction,
};
use crate::types::OnOff;

const USER_INTERFACE: &str = "hvacUserInterfaceCfg";
const FAN: &str = "hvacFanCtrl";

/// `constants.keypadLockoutMode`
const KEYPAD_LOCKOUT: &[(u64, &str)] = &[
    (0, "unlock"),
    (1, "lock1"),
    (2, "lock2"),
    (3, "lock3"),
    (4, "lock4"),
    (5, "lock5"),
];
/// `constants.temperatureDisplayMode`
const TEMPERATURE_DISPLAY: &[(u64, &str)] = &[(0, "celsius"), (1, "fahrenheit")];
/// `constants.fanMode`
const FAN_MODES: [(&str, u64); 7] = [
    ("off", 0),
    ("low", 1),
    ("medium", 2),
    ("high", 3),
    ("on", 4),
    ("auto", 5),
    ("smart", 6),
];

/// The name of `v` in `table`, else the value as it is.
fn name_or_value(v: &Json, table: &[(u64, &str)]) -> Json {
    v.as_u64()
        .and_then(|v| table.iter().find(|(k, _)| *k == v))
        .map_or_else(|| v.clone(), |(_, n)| json!(n))
}

/// `fz.hvac_user_interface`
pub fn fz_hvac_user_interface() -> FromZigbee {
    fz(
        USER_INTERFACE,
        REPORT,
        vec![],
        Arc::new(|msg, _| {
            let mut result = Payload::new();
            if let Some(v) = msg.data.get("keypadLockout") {
                result.set("keypad_lockout", name_or_value(v, KEYPAD_LOCKOUT));
            }
            if let Some(v) = msg.data.get("tempDisplayMode") {
                result.set(
                    "temperature_display_mode",
                    name_or_value(v, TEMPERATURE_DISPLAY),
                );
            }
            Some(result)
        }),
    )
}

/// A converter of one `hvacUserInterfaceCfg` attribute: the name's key (`utils.getKey(table,
/// value, value, Number)`), else the value as it is.
fn user_interface(
    key: &'static str,
    attribute: &'static str,
    table: &'static [(u64, &str)],
) -> ToZigbee {
    ToZigbee::new([key])
        .on_set(move |key, value, _| {
            let v = key_of(table, value).map_or_else(|| value.clone(), |k| json!(k));
            Ok(SetResult {
                actions: vec![Action::Zcl(ZclAction::write(
                    USER_INTERFACE,
                    vec![(attribute.into(), None, v)],
                ))],
                state: Payload::from_iter([(key.to_string(), value.clone())]),
            })
        })
        .get_actions(vec![read(USER_INTERFACE, &[attribute])])
}

/// `tz.thermostat_keypad_lockout`
pub fn tz_keypad_lockout() -> ToZigbee {
    user_interface("keypad_lockout", "keypadLockout", KEYPAD_LOCKOUT)
}

/// `tz.thermostat_temperature_display_mode`
pub fn tz_temperature_display_mode() -> ToZigbee {
    user_interface(
        "temperature_display_mode",
        "tempDisplayMode",
        TEMPERATURE_DISPLAY,
    )
}

/// `fz.fan`: an unknown mode has no `fan_mode`, and is ON.
pub fn fz_fan() -> FromZigbee {
    fz(
        FAN,
        REPORT,
        vec![],
        Arc::new(|msg, _| {
            let mode = msg.data.get("fanMode")?.as_u64();
            let name = FAN_MODES.iter().find(|(_, v)| Some(*v) == mode);
            let mut result = Payload::new();
            if let Some((name, _)) = name {
                result.set("fan_mode", *name);
            }
            result.set(
                "fan_state",
                OnOff::from(name.is_none_or(|(n, _)| *n != "off")),
            );
            Some(result)
        }),
    )
}

/// `tz.fan_mode`
pub fn tz_fan_mode() -> ToZigbee {
    ToZigbee::new(["fan_mode", "fan_state"])
        .on_set(|key, value, _| {
            let mode = assert_string(value, Some(key))?.to_lowercase();
            let fan_mode = *get_from_lookup(value, &FAN_MODES)?;
            let mut state = Payload::new();
            state.set("fan_mode", mode.as_str());
            state.set("fan_state", OnOff::from(mode != "off"));
            Ok(SetResult {
                actions: vec![Action::Zcl(ZclAction::write(
                    FAN,
                    vec![("fanMode".into(), None, json!(fan_mode))],
                ))],
                state,
            })
        })
        .get_actions(vec![read(FAN, &["fanMode"])])
}
