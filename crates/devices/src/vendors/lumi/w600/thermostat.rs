//! `w600Thermostat()`: `m.thermostat` with the W600's own mode, schedule, preset and manual
//! override (`tempSetpointHold`).

use std::sync::Arc;

use anyhow::{Result, bail};
use serde_json::{Value as Json, json};

use super::super::helpers::lumi_read;
use super::{
    LUMI, PRESETS, Suppression, THERMOSTAT, attr, attribute, heating_enabled, is_one, parse_name,
    requested_schedule, safe_read, schedule_enabled, system_mode, write_hold, write_lumi,
};
use crate::converters::{fz, read, thermostat as t};
use crate::exposes::{Expose, access};
use crate::extends::{Range, ThermostatArgs, ThermostatPart};
use crate::{
    Action, Extend, Fields, Meta, Payload, PayloadExt, REPORT, RespondImpl, Responder, SetMeta,
    SetResult, ToZigbee, ZclAction, ZclMessage, ZclOptions, number_json,
};
use protocol::js;
use protocol::zcl::dt;

const HOLD_DURATION: &str = "temperature_setpoint_hold_duration";

fn state(value: Json) -> Payload {
    match value {
        Json::Object(state) => state,
        _ => Payload::new(),
    }
}

/// The `convertSet` of `system_mode` once the mode is known.
fn switch_to(mode: &str) -> SetResult {
    let on = mode != "off";
    let auto = mode == "auto";
    let mut state = state(json!({
        "system_mode": mode,
        "schedule": if auto { "ON" } else { "OFF" },
        "override_active": false,
    }));
    if !on {
        state.set("running_state", "idle");
    }
    SetResult {
        actions: vec![
            write_lumi(attr::SYSTEM_MODE, on.into()),
            Suppression::action(false),
            write_lumi(attr::SCHEDULE, auto.into()),
            write_hold(false).into(),
        ],
        state,
    }
}

fn tz_system_mode() -> ToZigbee {
    ToZigbee::new(["system_mode"])
        .on_set(|key, value, set| {
            set.assert_endpoint()?;
            Ok(switch_to(parse_name(value, &["off", "heat", "auto"], key)?))
        })
        .get_actions(vec![
            lumi_read(attr::SYSTEM_MODE),
            lumi_read(attr::SCHEDULE),
            read(THERMOSTAT, &["tempSetpointHold"]),
        ])
}

/// What a manual change during the schedule publishes: it overrides the schedule until its next
/// entry.
fn overridden(state: &mut Payload) {
    state.set("system_mode", "auto");
    state.set("schedule", "ON");
    state.set("override_active", true);
}

/// Writing a target while off starts the valve, so it is skipped on an explicit off, and
/// otherwise heating is enabled first.
fn set_setpoint(setpoint: &ToZigbee, key: &str, value: &Json, set: &SetMeta) -> Result<SetResult> {
    set.assert_endpoint()?;
    if set.message.get_str("system_mode") == Some("off") {
        return Ok(SetResult::default());
    }
    let wake = set.meta.state.get_str("system_mode") == Some("off");
    let mut result = if wake {
        switch_to("heat")
    } else {
        SetResult::default()
    };
    let native = (setpoint.native_set()).expect("`m.thermostat`'s converters are native");
    let written = native(key, value, set)?;
    result.actions.extend(written.actions);
    result.state.extend(written.state);
    if !wake && requested_schedule(set)? != Some(false) {
        result.actions.push(write_hold(true).into());
        overridden(&mut result.state);
    }
    result.actions.push(Suppression::action(true));
    result.state.set("preset", "none");
    Ok(result)
}

fn tz_preset() -> ToZigbee {
    ToZigbee::new(["preset"])
        .on_set(|key, value, set| {
            set.assert_endpoint()?;
            let mut names = vec!["none"];
            names.extend(PRESETS.map(|(name, _)| name));
            let name = parse_name(value, &names, key)?;
            let id = PRESETS.iter().find(|(n, _)| *n == name).map(|(_, id)| *id);
            let mut result = SetResult::default();
            result.actions.push(Suppression::action(id.is_none()));
            if let Some(id) = id {
                result.actions.push(write_lumi(attr::PRESET, id));
            }
            if requested_schedule(set)? != Some(false) {
                result.actions.push(write_hold(true).into());
                overridden(&mut result.state);
            }
            result.state.set("preset", name);
            Ok(result)
        })
        .get_actions(vec![lumi_read(attr::PRESET)])
}

fn tz_hold_duration() -> ToZigbee {
    ToZigbee::new([HOLD_DURATION])
        .on_set(|key, value, set| {
            set.assert_endpoint()?;
            let duration = js::number(value);
            if duration.fract() != 0.0 || !(0.0..=65535.0).contains(&duration) {
                bail!("{key} must be an integer between 0 and 65535");
            }
            let duration = number_json(duration);
            // `tempSetpointHoldDuration` by its ID
            let attributes = vec![("36".into(), Some(dt::UINT16), duration.clone())];
            let write = Action::WithOptions {
                options: ZclOptions {
                    write_undivided: true,
                    ..Default::default()
                },
                action: Box::new(ZclAction::write(THERMOSTAT, attributes)),
            };
            Ok(SetResult {
                actions: vec![write],
                state: Payload::from_iter([(key.to_string(), duration)]),
            })
        })
        .get_actions(vec![read(THERMOSTAT, &["tempSetpointHoldDuration"])])
}

/// What `fz.thermostat` gives: the local temperature of endpoint 2 is the internal sensor's,
/// and the hold is called `override_active`.
fn own_names(mut result: Payload, msg: &ZclMessage) -> Option<Payload> {
    if msg.endpoint == 2 {
        let temperature = result.remove("local_temperature")?;
        return Some(Payload::from_iter([(
            "local_temperature_internal".into(),
            temperature,
        )]));
    }
    if let Some(hold) = result.remove("temperature_setpoint_hold") {
        result.set("override_active", hold);
    }
    Some(result)
}

/// `getW600OverrideActiveState`
fn override_active(state: &Payload) -> Option<bool> {
    let hold = |key: &str| match state.get(key)? {
        Json::Bool(b) => Some(*b),
        v if v.as_f64() == Some(1.0) || v == "true" => Some(true),
        v if v.as_f64() == Some(0.0) || v == "false" => Some(false),
        _ => None,
    };
    hold("override_active").or_else(|| hold("temperature_setpoint_hold"))
}

/// The hold and the mode it means, and "none" as the preset while a manual setpoint is new.
fn convert_hold(msg: &ZclMessage, meta: &Meta) -> Option<Payload> {
    let mut p = Payload::new();
    let reported = msg.data.get("tempSetpointHold").map(Json::as_f64);
    let hold = match reported {
        Some(value) => Some(value == Some(1.0)),
        None => override_active(meta.state),
    };
    if reported == Some(Some(0.0)) {
        Suppression::set(meta, false);
    }
    if reported.is_some() {
        p.set("override_active", hold);
        if let Some(mode) = system_mode(heating_enabled(meta.state), schedule_enabled(meta.state)) {
            p.set("system_mode", mode);
        }
    }
    if Suppression::active(meta)
        && (msg.data.contains_key("occupiedHeatingSetpoint") || hold == Some(true))
    {
        p.set("preset", "none");
    }
    (!p.is_empty()).then_some(p)
}

/// Whether the message says that heating is off, as herdsman derives it from the mode or (when
/// only the schedule is reported) the state.
fn turned_off(msg: &ZclMessage, meta: &Meta) -> bool {
    let reported = is_one(msg, attr::SYSTEM_MODE);
    let heating = reported.or_else(|| heating_enabled(meta.state));
    heating == Some(false) && (reported.is_some() || attribute(msg, attr::SCHEDULE).is_some())
}

/// The mode, the valve and the preset in the Lumi cluster.
fn convert_lumi(msg: &ZclMessage, meta: &Meta) -> Option<Payload> {
    let mut p = Payload::new();
    // `deriveW600RunningStateFromValvePosition`
    match attribute(msg, attr::VALVE_POSITION).and_then(Json::as_f64) {
        Some(position) if position > 0.0 => p.set("running_state", "heat"),
        Some(0.0) => p.set("running_state", "idle"),
        _ => {}
    }
    let mode = is_one(msg, attr::SYSTEM_MODE);
    let schedule = is_one(msg, attr::SCHEDULE);
    if mode.is_some() || schedule.is_some() {
        let heating = mode.or_else(|| heating_enabled(meta.state));
        let schedule = schedule.or_else(|| schedule_enabled(meta.state));
        if let Some(mode) = system_mode(heating, schedule) {
            p.set("system_mode", mode);
        }
    }
    if turned_off(msg, meta) {
        Suppression::set(meta, false);
        p.set("schedule", "OFF");
        p.set("override_active", false);
        p.set("running_state", "idle");
    }
    let preset = attribute(msg, attr::PRESET).and_then(Json::as_u64);
    if preset == Some(255) {
        Suppression::set(meta, true);
        p.set("preset", "none");
    } else if let Some((name, _)) = PRESETS.iter().find(|(_, id)| Some((*id).into()) == preset) {
        let name = if Suppression::active(meta) {
            "none"
        } else {
            name
        };
        p.set("preset", name);
    }
    (!p.is_empty()).then_some(p)
}

/// Heating turned off on the device also ends its schedule and the manual override.
fn end_schedule(msg: &ZclMessage, meta: &Meta) -> Vec<Action> {
    if !turned_off(msg, meta) || schedule_enabled(meta.state) == Some(false) {
        return vec![];
    }
    let write = |write: Action, what: &str| Action::Try {
        actions: vec![write.with_default_endpoint(msg.endpoint)],
        fallback: vec![Action::warn(format!(
            "Failed to {what} after heating was turned off for '{}': {}",
            meta.device.ieee_addr,
            Action::CAUGHT_ERROR
        ))],
    };
    vec![
        write(write_lumi(attr::SCHEDULE, 0), "disable W600 schedule"),
        write(write_hold(false).into(), "clear W600 manual override"),
    ]
}

/// The `m.thermostat` the W600's converters replace some of.
fn args() -> ThermostatArgs {
    let names = |names: &[&str]| names.iter().map(ToString::to_string).collect::<Vec<_>>();
    let range = |min, max, step| Range { min, max, step };
    ThermostatArgs {
        local_temperature: (
            ThermostatPart::default(),
            Some("Current temperature used by the thermostat".into()),
        ),
        setpoints: (
            ThermostatPart::default(),
            vec![("occupiedHeatingSetpoint".into(), range(5.0, 30.0, 0.5))],
        ),
        local_temperature_calibration: Some((ThermostatPart::default(), range(-5.0, 5.0, 0.1))),
        setpoint_hold_duration: true,
        system_mode: Some((
            ThermostatPart {
                configure_skip: true,
                ..Default::default()
            },
            names(&["off", "heat", "auto"]),
        )),
        running_state: Some((
            ThermostatPart {
                to_zigbee_skip: true,
                configure_skip: true,
                ..Default::default()
            },
            names(&["idle", "heat"]),
        )),
        ..Default::default()
    }
}

/// The exposes of `m.thermostat` with the preset, the override and the internal sensor.
fn exposes(base: Vec<Expose>) -> Vec<Expose> {
    let mut exposes: Vec<Expose> = (base.into_iter())
        .map(|e| {
            if e.kind == "climate" {
                let presets = PRESETS.map(|(name, _)| name.to_string());
                e.with_climate_enum("preset", &presets, access::ALL, "Selected preset scene")
            } else {
                e.with_label("Manual Override Duration")
                    .with_unit("min")
                    .with_category("config")
                    .with_description(
                        "Duration in minutes for the current manual override. 0 means until next \
                         schedule event, 65535 means indefinitely.",
                    )
            }
        })
        .collect();
    exposes.extend([
        Expose::binary("override_active", access::STATE, true.into(), false.into())
            .with_label("Manual Override")
            .with_description("Temporary manual override active"),
        Expose::numeric("local_temperature_internal", access::STATE)
            .with_unit("°C")
            .with_label("Internal sensor temperature")
            .with_description("Temperature measured by the thermostat's internal sensor")
            .with_category("diagnostic")
            .with_homeassistant(
                json!({"deviceClass": "temperature", "name": "Internal sensor temperature"}),
            ),
    ]);
    exposes
}

pub fn thermostat() -> Extend {
    let mut extend =
        crate::extends::thermostat(&args()).expect("the W600's thermostat arguments are known");
    extend.exposes = exposes(extend.exposes);
    for converter in &mut extend.to_zigbee {
        let replaced = match converter.keys[0].as_str() {
            "occupied_heating_setpoint" => {
                let setpoint = converter.clone();
                (converter.clone())
                    .on_set(move |key, value, set| set_setpoint(&setpoint, key, value, set))
            }
            "system_mode" => tz_system_mode(),
            HOLD_DURATION => tz_hold_duration(),
            _ => continue,
        };
        *converter = replaced;
    }
    extend.to_zigbee.extend([
        tz_preset(),
        ToZigbee::new(["running_state"]).get_actions(vec![lumi_read(attr::VALVE_POSITION)]),
    ]);
    let thermostat = t::fz_thermostat(false);
    let convert = thermostat.native().expect("a native converter").clone();
    extend.from_zigbee = vec![
        thermostat.with_convert(move |msg, meta| own_names(convert(msg, meta)?, msg)),
        fz(THERMOSTAT, REPORT, vec![], Arc::new(convert_hold)),
        fz(LUMI, REPORT, vec![], Arc::new(convert_lumi)),
    ];
    extend.responders.push(Responder {
        cluster: LUMI.into(),
        types: REPORT.to_vec(),
        respond: RespondImpl::Native(Arc::new(end_schedule)),
    });
    let hold = ZclAction::read(THERMOSTAT, ["tempSetpointHold"]).endpoint(1);
    extend.configure.extend([
        safe_read(&[attr::SYSTEM_MODE, attr::SCHEDULE, attr::PRESET]),
        Action::Optional(Box::new(hold.into())),
    ]);
    extend
}
