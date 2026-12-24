//! The W100 loses its bindings, reportings and subscription when it rejoins or reboots, and
//! sleeps: what is sent again, and when (`w100Thermostat`'s `onEvent`, `w100Restore`,
//! `w100OnWake`).

use std::sync::Arc;

use serde_json::json;

use super::super::helpers::{lumi, lumi_read, set_meta};
use super::external::write_external;
use super::frames::subscribe;
use super::set::detect_ha;
use super::{Kept, STORE, forced_protocol, ha_mode, is_ha};
use crate::utils::date_now;
use crate::{
    Action, ContinuationCx, DeviceEvent, EventHook, Fields, MessageType, Meta, Payload, Poll,
    RespondImpl, Responder, Restore, SetResult, ZclAction, ZclMessage,
};

const HOUR_MS: u64 = 3600 * 1000;

/// `w100Restore`: after a rejoin or a reboot the bindings and the reporting configuration
/// (without them it reports nothing on its own) and, `with_state` and 0x0174, the subscription
/// are sent again. The thermostat mode set by the user is used, the state can be changed by a
/// 0x0172 report sent before.
pub(super) fn restore(with_state: bool) -> Action {
    Action::computed(move |cx| {
        let device = cx.meta.device;
        let now = date_now();
        // a reconnection can trigger it several times
        let again = (cx.meta.store).with(device.ieee_addr, STORE, |k: &mut Kept| {
            let again = now.saturating_sub(k.last_restore) < 10_000;
            if !again {
                k.last_restore = now;
            }
            again
        });
        if again {
            return vec![];
        }
        let mut actions = vec![Action::Restore(Restore::Endpoint(1))];
        if with_state && subscribed(cx.meta) {
            actions.extend(subscribe(cx.meta, cx.meta.options));
        }
        actions.push(read_mode());
        vec![Action::Try {
            actions,
            fallback: vec![Action::warn(format!(
                "Aqara W100: failed to restore '{}' ({})",
                device.ieee_addr,
                Action::CAUGHT_ERROR
            ))],
        }]
    })
}

/// Whether the thermostat is on with 0x0174.
fn subscribed(meta: &Meta) -> bool {
    ha_mode(meta.device) == Some(&json!("ON")) && is_ha(meta.device, meta.options)
}

fn read_mode() -> Action {
    lumi(ZclAction::read("manuSpecificLumi", ["370"]).endpoint(1))
}

/// Detects a firmware update on `deviceAnnounce`, unless the protocol is forced.
fn detect_update(cx: &ContinuationCx) -> Vec<Action> {
    if forced_protocol(cx.meta.options).is_some() {
        return vec![];
    }
    let detect = detect_ha(|ha, cx| {
        let device = cx.meta.device;
        let mut actions = vec![];
        if ha != ha_mode(device).is_some() {
            let mode = (device.meta.get("w100ThermostatMode"))
                .or_else(|| cx.meta.state.get("thermostat_mode"))
                .filter(|v| !v.is_null())
                .cloned()
                .unwrap_or_else(|| json!("OFF"));
            let mode = if ha { mode } else { json!(null) };
            actions = vec![set_meta("w100HaMode", mode), Action::ExposesChanged];
        }
        Ok(SetResult {
            actions,
            state: Payload::new(),
        })
    });
    vec![Action::Optional(Box::new(detect.into()))]
}

/// The exposes depend on the options, a subscription holds them.
fn options_changed(cx: &ContinuationCx) -> Vec<Action> {
    let mut steps = vec![Action::ExposesChanged];
    if subscribed(cx.meta) {
        steps.push(Action::Try {
            actions: subscribe(cx.meta, cx.meta.options),
            fallback: vec![Action::warn(format!(
                "Aqara W100: failed to apply the options of '{}' ({})",
                cx.meta.device.ieee_addr,
                Action::CAUGHT_ERROR
            ))],
        });
    }
    steps
}

pub(super) fn hooks() -> Vec<EventHook> {
    let on = |events: &[DeviceEvent], action: Action| EventHook {
        events: events.to_vec(),
        actions: vec![action],
        ..Default::default()
    };
    let options = [
        "thermostat_protocol",
        "setpoint_step",
        "min_target_temp",
        "max_target_temp",
        "system_modes",
        "fan_modes",
    ];
    vec![
        on(&[DeviceEvent::Announce], Action::computed(detect_update)),
        on(
            &[
                DeviceEvent::Announce,
                DeviceEvent::Joined,
                DeviceEvent::NetworkAddressChanged,
            ],
            restore(true),
        ),
        // messages received during an interview (e.g. after an OTA update) are dropped
        on(
            &[DeviceEvent::InterviewSuccessful],
            Action::Optional(Box::new(read_mode())),
        ),
        EventHook {
            options: options.map(String::from).to_vec(),
            ..on(
                &[DeviceEvent::OptionsChanged],
                Action::computed(options_changed),
            )
        },
    ]
}

/// `w100OnWake`: requests that need the sleepy W100 awake, sent when it reports temperature or
/// humidity: the pending external values, and a read of 0x00F7 (battery) when it was not
/// received for 4 hours, some W100 never send it.
fn wake(_: &ZclMessage, meta: &Meta) -> Vec<Action> {
    let now = date_now();
    let external = meta.state.get_str("sensor") == Some("external");
    let (pending, read) = (meta.store).with(meta.device.ieee_addr, STORE, |k: &mut Kept| {
        k.last_report = Some(now);
        if !external {
            k.pending_external.clear();
        }
        let read = now.saturating_sub(k.struct_received) >= 4 * HOUR_MS;
        if read {
            // read again in an hour without answer
            k.struct_received = now.saturating_sub(3 * HOUR_MS);
        }
        (k.pending_external.clone(), read)
    });
    let mut steps: Vec<Action> = (pending.into_iter())
        .map(|(key, value)| write_external(key, value))
        .collect();
    if read {
        steps.push(Action::Optional(Box::new(lumi_read(0x00f7))));
    }
    steps
}

/// The W100 sends a genBasic `modelId` report when it reconnects without device announce; a
/// temperature or humidity report means it is awake.
pub(super) fn responders() -> Vec<Responder> {
    let report = |cluster: &str, respond: fn(&ZclMessage, &Meta) -> Vec<Action>| Responder {
        cluster: cluster.into(),
        types: vec![MessageType::AttributeReport],
        respond: RespondImpl::Native(Arc::new(respond)),
    };
    vec![
        report("genBasic", |msg, _| {
            let reconnected = msg.data.contains_key("modelId");
            reconnected.then(|| restore(true)).into_iter().collect()
        }),
        report("msTemperatureMeasurement", wake),
        report("msRelativeHumidity", wake),
    ]
}

/// A W100 can rejoin without any event (only a link key request) and then reports nothing:
/// every 30 minutes, restore it when it was silent for 2 hours.
pub(super) fn watchdog() -> Poll {
    let check = Action::computed(|cx| {
        let ieee = cx.meta.device.ieee_addr;
        let now = date_now();
        let silent = (cx.meta.store).with(ieee, STORE, |k: &mut Kept| {
            let last = k.last_report;
            if last.is_some_and(|last| now.saturating_sub(last) < 2 * HOUR_MS) {
                return false;
            }
            k.last_report = Some(now);
            last.is_some()
        });
        if !silent {
            return vec![];
        }
        vec![
            Action::warn(format!(
                "Aqara W100: '{ieee}' reported nothing for 2 hours, restoring it"
            )),
            restore(false),
        ]
    });
    Poll {
        interval_secs: 30 * 60,
        option: None,
        actions: vec![check],
    }
}
