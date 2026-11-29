//! The converters of `tuyaOnOff` (`tuya.fz.*` / `tuya.tz.*`).

use std::sync::Arc;

use anyhow::{Result, bail};
use serde_json::{Value as Json, json};

use crate::devices::converters::{command, fz, lookup, read, table, write};
use crate::devices::{
    Action, FromZigbee, GetImpl, Meta, Payload, REPORT, SetImpl, SetResult, ToZigbee, ZclAction,
};
use crate::protocol::zcl::dt;

/// `tuya.fz.power_outage_memory` (genOnOff `moesStartUpOnOff`)
pub fn fz_power_outage_memory() -> FromZigbee {
    fz_lookup(
        "genOnOff",
        "moesStartUpOnOff",
        "power_outage_memory",
        &[(0, "off"), (1, "on"), (2, "restore")],
        true,
    )
}

/// `tuya.fz.switch_type` (manuSpecificTuya3 `switchType`)
pub fn fz_switch_type() -> FromZigbee {
    fz_lookup(
        "manuSpecificTuya3",
        "switchType",
        "switch_type",
        &[(0, "toggle"), (1, "state"), (2, "momentary")],
        false,
    )
}

/// `tuya.tz.switch_type`
pub fn tz_switch_type() -> ToZigbee {
    tz_lookup(
        "switch_type",
        "manuSpecificTuya3",
        "switchType",
        &[("toggle", 0), ("state", 1), ("momentary", 2)],
    )
}

/// An enum attribute as a state value (`tuya.fz.switch_type`, `power_on_behavior_1`, ...);
/// `postfix` adds the endpoint name. Unknown values publish nothing.
pub(super) fn fz_lookup(
    cluster: &str,
    attribute: &'static str,
    property: &'static str,
    values: &'static [(u64, &'static str)],
    postfix: bool,
) -> FromZigbee {
    fz(
        cluster,
        REPORT,
        vec![],
        Arc::new(move |msg, meta| {
            let v = msg.data.get(attribute)?.as_u64()?;
            let name = values.iter().find(|(k, _)| *k == v)?.1;
            let key = if postfix {
                meta.postfix(property, msg)
            } else {
                property.to_string()
            };
            Some(Payload::from_iter([(key, json!(name))]))
        }),
    )
}

/// A key written to an enum attribute through a lookup (`tuya.tz.switch_type`, ...).
pub(super) fn tz_lookup(
    key: &str,
    cluster: &'static str,
    attribute: &'static str,
    values: &[(&str, i64)],
) -> ToZigbee {
    let values = table(values);
    ToZigbee {
        keys: vec![key.into()],
        set: Some(SetImpl::Native(Arc::new(move |key, value, _| {
            Ok(SetResult {
                actions: vec![write(cluster, attribute, lookup(value, &values)?.clone())],
                state: Payload::from_iter([(key.to_string(), value.clone())]),
            })
        }))),
        get: Some(GetImpl::Native(Arc::new(move |_, _| {
            Ok(vec![read(cluster, &[attribute])])
        }))),
        ..Default::default()
    }
}

/// `tuya.tz.power_on_behavior_1`: `power_on_behavior` / `power_outage_memory` (genOnOff
/// `moesStartUpOnOff`).
pub fn tz_power_on_behavior_1() -> ToZigbee {
    let behavior = table(&[("off", 0), ("on", 1), ("previous", 2)]);
    let memory = table(&[("off", 0), ("on", 1), ("restore", 2)]);
    ToZigbee {
        keys: vec!["power_on_behavior".into(), "power_outage_memory".into()],
        set: Some(SetImpl::Native(Arc::new(move |key, value, _| {
            let values = if key == "power_on_behavior" {
                &behavior
            } else {
                &memory
            };
            Ok(SetResult {
                actions: vec![write(
                    "genOnOff",
                    "moesStartUpOnOff",
                    lookup(value, values)?.clone(),
                )],
                state: Payload::from_iter([(key.to_string(), value.clone())]),
            })
        }))),
        get: Some(GetImpl::Native(Arc::new(|_, _| {
            Ok(vec![read("genOnOff", &["moesStartUpOnOff"])])
        }))),
        ..Default::default()
    }
}

/// `tuya.tz.backlight_indicator_mode_1`: `backlight_mode` / `indicator_mode` (genOnOff
/// `tuyaBacklightMode`).
pub fn tz_backlight_indicator_mode() -> ToZigbee {
    let backlight = table(&[
        ("low", 0),
        ("medium", 1),
        ("high", 2),
        ("off", 0),
        ("normal", 1),
        ("inverted", 2),
    ]);
    let indicator = table(&[("off", 0), ("off/on", 1), ("on/off", 2), ("on", 3)]);
    ToZigbee {
        keys: vec!["backlight_mode".into(), "indicator_mode".into()],
        set: Some(SetImpl::Native(Arc::new(move |key, value, _| {
            let values = if key == "backlight_mode" {
                &backlight
            } else {
                &indicator
            };
            Ok(SetResult {
                actions: vec![write(
                    "genOnOff",
                    "tuyaBacklightMode",
                    lookup(value, values)?.clone(),
                )],
                state: Payload::from_iter([(key.to_string(), value.clone())]),
            })
        }))),
        get: Some(GetImpl::Native(Arc::new(|_, _| {
            Ok(vec![read("genOnOff", &["tuyaBacklightMode"])])
        }))),
        ..Default::default()
    }
}

/// `tuya.fz.child_lock`: genOnOff attribute 0x8000.
pub(super) fn fz_child_lock() -> FromZigbee {
    fz(
        "genOnOff",
        REPORT,
        vec![],
        Arc::new(|msg, _| {
            let v = msg.data.get("32768")?;
            let lock = if crate::util::js_truthy(v) {
                "LOCK"
            } else {
                "UNLOCK"
            };
            Some(Payload::from_iter([(
                "child_lock".to_string(),
                json!(lock),
            )]))
        }),
    )
}

/// `tuya.tz.child_lock` (publishes no state)
pub(super) fn tz_child_lock() -> ToZigbee {
    let values = vec![
        ("lock".to_string(), json!(true)),
        ("unlock".to_string(), json!(false)),
    ];
    ToZigbee {
        keys: vec!["child_lock".into()],
        set: Some(SetImpl::Native(Arc::new(move |_, value, _| {
            Ok(SetResult {
                actions: vec![Action::Zcl(ZclAction::Write {
                    endpoint: None,
                    cluster: "genOnOff".into(),
                    attributes: vec![(
                        "32768".into(),
                        Some(dt::BOOL),
                        lookup(value, &values)?.clone(),
                    )],
                    manufacturer_code: None,
                    disable_response: false,
                })],
                state: Payload::new(),
            })
        }))),
        ..Default::default()
    }
}

/// `tuya.fz.on_off_countdown` (`onTime`) and the `offWaitTime` variant.
pub(super) fn fz_countdown(attribute: &'static str) -> FromZigbee {
    fz(
        "genOnOff",
        REPORT,
        vec![],
        Arc::new(move |msg, meta| {
            let v = msg.data.get(attribute)?;
            Some(Payload::from_iter([(
                meta.postfix("countdown", msg),
                v.clone(),
            )]))
        }),
    )
}

/// `tuya.tz.on_off_countdown`: `state` (on / off / toggle, which cancels a countdown) and
/// `countdown` (`onWithTimedOff`), one call for both keys.
pub(super) fn tz_on_off_countdown() -> ToZigbee {
    ToZigbee {
        keys: vec!["state".into(), "countdown".into()],
        set: Some(SetImpl::Native(Arc::new(|_, _, meta| {
            on_off_countdown_set(meta)
        }))),
        get: Some(GetImpl::Native(Arc::new(|key, _| {
            Ok(vec![read(
                "genOnOff",
                &[if key == "state" { "onOff" } else { "onTime" }],
            )])
        }))),
        ..Default::default()
    }
}

fn on_off_countdown_set(meta: &Meta) -> Result<SetResult> {
    let state = meta
        .message
        .get("state")
        .and_then(Json::as_str)
        .map(str::to_lowercase);
    let countdown = meta.message.get("countdown").filter(|c| !c.is_null());
    let countdown = match countdown {
        None => None,
        Some(c) => match c
            .as_f64()
            .filter(|v| v.fract() == 0.0 && (0.0..=43200.0).contains(v))
        {
            #[expect(
                clippy::cast_possible_truncation,
                clippy::cast_sign_loss,
                reason = "checked to be an integer in 0..=43200"
            )]
            Some(v) => Some(v as u16),
            None => {
                bail!("countdown must be an integer between 1 and 43200 (12 hours) or 0 to cancel")
            }
        },
    };
    let mut actions = vec![];
    let mut state_out = Payload::new();
    // the order matters: on / off / toggle cancels onWithTimedOff
    if let Some(state) = &state {
        let id = match state.as_str() {
            "off" => 0x00,
            "on" => 0x01,
            "toggle" => 0x02,
            other => bail!("'{other}' not allowed, expected one of: toggle, off, on"),
        };
        actions.push(command("genOnOff", id, vec![]));
        if state == "toggle" {
            let key = meta
                .endpoint_name
                .map_or_else(|| "state".to_string(), |ep| format!("state_{ep}"));
            if let Some(current) = meta
                .state
                .get(&key)
                .and_then(Json::as_str)
                .filter(|s| !s.is_empty())
            {
                state_out.insert(
                    "state".into(),
                    json!(if current == "OFF" { "ON" } else { "OFF" }),
                );
            }
        } else {
            state_out.insert("state".into(), json!(state.to_uppercase()));
        }
        // setting the state cancels a running countdown
        state_out.insert("countdown".into(), json!(0));
    }
    if let Some(c) = countdown {
        // offwaittime should be the same as ontime according to Tuya
        let mut payload = vec![0u8];
        payload.extend_from_slice(&c.to_le_bytes());
        payload.extend_from_slice(&c.to_le_bytes());
        actions.push(command("genOnOff", 0x42, payload));
        if state_out.contains_key("state") {
            state_out.insert("countdown".into(), json!(c));
        }
    }
    Ok(SetResult {
        actions,
        state: state_out,
    })
}

/// `tuya.fz.power_on_behavior_2` (manuSpecificTuya3 `powerOnBehavior`, postfixed)
pub fn fz_power_on_behavior_2() -> FromZigbee {
    fz_lookup(
        "manuSpecificTuya3",
        "powerOnBehavior",
        "power_on_behavior",
        &[(0, "off"), (1, "on"), (2, "previous")],
        true,
    )
}

/// `tuya.tz.power_on_behavior_2`
pub fn tz_power_on_behavior_2() -> ToZigbee {
    tz_lookup(
        "power_on_behavior",
        "manuSpecificTuya3",
        "powerOnBehavior",
        &[("off", 0), ("on", 1), ("previous", 2)],
    )
}

/// `tuya.fz.power_on_behavior_1` (genOnOff `moesStartUpOnOff`, postfixed)
pub fn fz_power_on_behavior_1() -> FromZigbee {
    fz_lookup(
        "genOnOff",
        "moesStartUpOnOff",
        "power_on_behavior",
        &[(0, "off"), (1, "on"), (2, "previous")],
        true,
    )
}

/// `tuya.fz.indicator_mode` (genOnOff `tuyaBacklightMode`)
pub fn fz_indicator_mode() -> FromZigbee {
    fz_lookup(
        "genOnOff",
        "tuyaBacklightMode",
        "indicator_mode",
        &[(0, "off"), (1, "off/on"), (2, "on/off"), (3, "on")],
        false,
    )
}

/// `tuya.tz.backlight_indicator_mode_2`: `backlight_mode` off / on in `tuyaBacklightSwitch`
pub fn tz_backlight_indicator_mode_2() -> ToZigbee {
    tz_lookup(
        "backlight_mode",
        "genOnOff",
        "tuyaBacklightSwitch",
        &[("off", 0), ("on", 1)],
    )
}

/// `tuya.fz.relay_din_led_indicator`: reads `msg.data[0x8001]`, which herdsman names
/// `tuyaBacklightMode`, so it only fires for a report keyed by the number.
pub fn fz_relay_din_led_indicator() -> FromZigbee {
    fz_lookup(
        "genOnOff",
        "32769",
        "indicator_mode",
        &[(0, "off"), (1, "on_off"), (2, "off_on")],
        true,
    )
}

/// `tuya.tz.relay_din_led_indicator` (set only): genOnOff 0x8001 as enum8, lower case.
pub fn tz_relay_din_led_indicator() -> ToZigbee {
    let values = table(&[("off", 0), ("on_off", 1), ("off_on", 2)]);
    ToZigbee {
        keys: vec!["indicator_mode".into()],
        set: Some(SetImpl::Native(Arc::new(move |key, value, _| {
            let Some(s) = value.as_str() else {
                bail!("'{key}' is not a string, got {value}");
            };
            let s = s.to_lowercase();
            let code = lookup(&json!(s), &values)?.clone();
            Ok(SetResult {
                actions: vec![Action::Zcl(ZclAction::Write {
                    endpoint: None,
                    cluster: "genOnOff".into(),
                    attributes: vec![("32769".into(), Some(0x30), code)],
                    manufacturer_code: None,
                    disable_response: false,
                })],
                state: Payload::from_iter([(key.to_string(), json!(s))]),
            })
        }))),
        ..Default::default()
    }
}
