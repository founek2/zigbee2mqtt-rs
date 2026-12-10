//! IAS ACE keypads and remotes (cluster ssIasAce): `fz.command_arm` /
//! `fz.command_arm_with_transaction`, `tz.arm_mode`, and the answers to the keypad
//! (`m.iasGetPanelStatusResponse`, `m.iasArmCommandDefaultResponse`).

use std::sync::Arc;
use std::time::{Duration, Instant};

use anyhow::{Result, bail};
use serde_json::{Value as Json, json};

use super::{fz, msg_processed};
use crate::store::PanelStatus;
use crate::utils::{assert_number, assert_object, get_key};
use crate::{
    Action, Answer, Extend, FromZigbee, Payload, PayloadExt, RespondImpl, Responder, SetResult,
    ToZigbee, ZclAction, command_types,
};
use protocol::js;
use protocol::js::buffer::{Endian, IntFormat, checked_int};

const IAS_ACE: &str = "ssIasAce";

/// herdsman `constants.armMode`
const ARM_MODES: [(u8, &str); 11] = [
    (0, "disarm"),
    (1, "arm_day_zones"),
    (2, "arm_night_zones"),
    (3, "arm_all_zones"),
    (4, "exit_delay"),
    (5, "entry_delay"),
    (6, "not_ready"),
    (7, "in_alarm"),
    (8, "arming_stay"),
    (9, "arming_night"),
    (10, "arming_away"),
];

/// herdsman `constants.armNotification`
const ARM_NOTIFICATIONS: [(u8, &str); 7] = [
    (0, "disarm"),
    (1, "arm_day_zones"),
    (2, "arm_night_zones"),
    (3, "arm_all_zones"),
    (4, "invalid_code"),
    (5, "not_ready"),
    (6, "already_disarmed"),
];

/// ssIasAce response commands (herdsman's `commandsResponse`)
const ARM_RSP: u8 = 0x00;
const PANEL_STATUS_CHANGED: u8 = 0x04;
const GET_PANEL_STATUS_RSP: u8 = 0x05;
/// The `arm` command
const ARM: u8 = 0x00;

/// `fz.command_arm` (`with_transaction`: `fz.command_arm_with_transaction`): the arm mode as the
/// action (postfixed with the endpoint's name), with the code and zone the keypad sent, the
/// group, and with `action_transaction` the frame's sequence number (for `tz.arm_mode`'s
/// `transaction`).
pub fn fz_command_arm(with_transaction: bool) -> FromZigbee {
    fz(
        IAS_ACE,
        command_types(["arm"]).to_vec(),
        vec![],
        Arc::new(move |msg, meta| {
            if msg_processed(msg, meta) {
                return None;
            }
            let mode = msg.data.get("armmode").and_then(Json::as_u64);
            let name = ARM_MODES
                .iter()
                .find(|(m, _)| Some(u64::from(*m)) == mode)
                .map(|(_, n)| *n);
            let mut p = Payload::new();
            // an unknown mode is `undefined`, which only a postfix turns into a string
            let action = meta.postfix(name.unwrap_or("undefined"), msg);
            if name.is_some() || action != "undefined" {
                p.set("action", action);
            }
            if let Some(code) = msg.data.get("code") {
                p.set("action_code", code.clone());
            }
            if let Some(zone) = msg.data.get("zoneid") {
                p.set("action_zone", zone.clone());
            }
            // herdsman checks `msg.groupID` itself here (no `disableActionGroup`)
            if msg.group_id != 0 {
                p.set("action_group", json!(msg.group_id));
            }
            if with_transaction {
                p.set("action_transaction", json!(msg.tsn));
            }
            Some(p)
        }),
    )
}

/// A response command of ssIasAce to `endpoint`.
fn respond(endpoint: u8, command: u8, payload: Vec<u8>, tsn: Option<u8>) -> Action {
    Action::Zcl(ZclAction::Response {
        endpoint: Some(endpoint),
        cluster: IAS_ACE.into(),
        answer: Answer::Command {
            command,
            payload,
            tsn,
        },
    })
}

/// `value.<key>` when it is `!= null`, a number in 0..=255 (else herdsman's errors), rounded.
fn byte_option(value: &serde_json::Map<String, Json>, key: &str) -> Result<Option<f64>> {
    let Some(v) = value.get(key).filter(|v| !v.is_null()) else {
        return Ok(None);
    };
    let n = assert_number(v, Some(key))?;
    if !(0.0..=255.0).contains(&n) {
        bail!("Invalid {key} value: {} (expected 0 to 255)", js::string(v));
    }
    Ok(Some(n))
}

/// A rounded value of [`byte_option`].
#[expect(
    clippy::cast_possible_truncation,
    reason = "a value in 0..=255, checked by `byte_option` and clamped"
)]
fn round_byte(n: f64) -> u8 {
    // in 0..=255, checked by `byte_option`
    js::math_round(n).clamp(0.0, 255.0) as u8
}

/// `tz.arm_mode`: `{mode, transaction}` answers the keypad's `arm` command (`armRsp` with the
/// notification `mode` and the command's `transaction`), `{mode, delay, audiblenotif}` sets
/// the panel status (`panelStatusChanged`), which also answers the keypad's later
/// `getPanelStatus` ([`ias_get_panel_status_response`]).
pub fn tz_arm_mode() -> ToZigbee {
    ToZigbee::new(["arm_mode"]).on_set(|key, value, set| {
        set.assert_endpoint()?;
        let value = assert_object(value, Some(key))?;
        let transaction = value.get("transaction").filter(|t| !t.is_null());
        let table: &[(u8, &str)] = if transaction.is_some() {
            &ARM_NOTIFICATIONS
        } else {
            &ARM_MODES
        };
        let requested = value.get("mode");
        let Some(&mode) = requested.and_then(|m| get_key(table, m)) else {
            let names: Vec<&str> = table.iter().map(|(_, n)| *n).collect();
            bail!(
                "Unsupported mode: '{}', should be one of: {}",
                requested.map_or_else(|| "undefined".to_string(), js::string),
                names.join(",")
            );
        };
        let endpoint = set.endpoint_id();
        if let Some(tsn) = transaction {
            let tsn = u8::try_from(checked_int(tsn, IntFormat::unsigned(1, Endian::Little))?)?;
            // no panel status: the server sends the next `arm_mode` itself
            let rsp = respond(endpoint, ARM_RSP, vec![mode], Some(tsn));
            return Ok(SetResult::from(rsp));
        }
        let status = match set.meta.model {
            "3400-D" if mode != 0 && mode != 4 => 0x80,
            "3400-D" => 0x00,
            _ => mode,
        };
        let delay = if mode == 4 || mode == 5 {
            byte_option(value, "delay")?
        } else {
            None
        };
        let audible_notif = byte_option(value, "audiblenotif")?.map_or(0, round_byte);
        let panel = PanelStatus {
            status,
            delay_until: delay.map(|d| Instant::now() + Duration::from_secs_f64(d)),
            audible_notif,
        };
        set.meta
            .store
            .set_panel_status(set.meta.device.ieee_addr, endpoint, panel);
        let seconds_remain = delay.map_or(0, round_byte);
        let payload = vec![status, seconds_remain, audible_notif, 0];
        Ok(SetResult::from(respond(
            endpoint,
            PANEL_STATUS_CHANGED,
            payload,
            None,
        )))
    })
}

/// `m.iasGetPanelStatusResponse()`: answers a keypad's `getPanelStatus` with the panel status
/// `tz.arm_mode` set on the endpoint (nothing before it set one), the seconds left of its
/// delay. (herdsman's `audiblenotif` option is the default of a value `tz.arm_mode` always
/// stores, so it never applies.)
pub fn ias_get_panel_status_response() -> Extend {
    let responder = Responder {
        cluster: IAS_ACE.into(),
        types: command_types(["getPanelStatus"]).to_vec(),
        respond: RespondImpl::Native(Arc::new(|msg, meta| {
            let ieee = meta.device.ieee_addr;
            let Some(panel) = meta.store.panel_status(ieee, msg.endpoint) else {
                return vec![];
            };
            let seconds = panel.seconds_remain(Instant::now());
            let payload = vec![panel.status, seconds, panel.audible_notif, 0];
            vec![respond(
                msg.endpoint,
                GET_PANEL_STATUS_RSP,
                payload,
                Some(msg.tsn),
            )]
        })),
    };
    Extend {
        responders: vec![responder],
        ..Default::default()
    }
}

/// `m.iasArmCommandDefaultResponse()`: a default response to the `arm` command, which
/// zigbee-herdsman doesn't send itself (the command has a response), so the remote stops
/// repeating it.
pub fn ias_arm_command_default_response() -> Extend {
    let responder = Responder {
        cluster: IAS_ACE.into(),
        types: command_types(["arm"]).to_vec(),
        respond: RespondImpl::Native(Arc::new(|msg, _| {
            vec![Action::Zcl(ZclAction::Response {
                endpoint: Some(msg.endpoint),
                cluster: IAS_ACE.into(),
                answer: Answer::Default {
                    command: ARM,
                    status: 0,
                    tsn: msg.tsn,
                },
            })]
        })),
    };
    Extend {
        responders: vec![responder],
        ..Default::default()
    }
}
