//! Door locks (cluster closuresDoorLock): `fz.lock`, `fz.lock_operation_event`,
//! `fz.lock_programming_event`, `fz.lock_programming_event_read_pincode`,
//! `fz.lock_set_pin_code_response`, `fz.lock_pin_code_response`,
//! `fz.lock_user_status_response`, `tz.lock`, `tz.pincode_lock`, `tz.lock_userstatus`,
//! `tz.lock_auto_relock_time`, `tz.lock_sound_volume` and `m.lock()`.

use std::sync::Arc;

use serde_json::{Map, Value as Json, json};

mod to_zigbee;

pub use to_zigbee::{
    tz_lock, tz_lock_auto_relock_time, tz_lock_sound_volume, tz_lock_userstatus, tz_pincode_lock,
};

use super::{ReportingConfig, expose_endpoints};
use crate::converters::fz;
use crate::exposes::{access, presets};
use crate::{
    Extend, Fields, FromZigbee, MessageType, Payload, PayloadExt, REPORT, RespondImpl, Responder,
    ZclAction, command_types,
};
use protocol::js;
use protocol::zcl::specific::closures_door_lock::GetPinCode;

const DOOR_LOCK: &str = "closuresDoorLock";

/// herdsman `constants.lockSourceName`
const LOCK_SOURCE_NAMES: [(u64, &str); 5] = [
    (0, "keypad"),
    (1, "rf"),
    (2, "manual"),
    (3, "rfid"),
    (4, "fingerprint"),
];

/// herdsman `constants.lockUserStatus`
const LOCK_USER_STATUSES: [(u8, &str); 3] = [(0, "available"), (1, "enabled"), (3, "disabled")];

/// `fz.lock_programming_event`'s event names
const PROGRAMMING_EVENTS: [&str; 7] = [
    "unknown",
    "master_code_changed",
    "pin_code_added",
    "pin_code_deleted",
    "pin_code_changed",
    "rfid_code_added",
    "rfid_code_deleted",
];

const DOOR_STATES: [(u64, &str); 6] = [
    (0, "open"),
    (1, "closed"),
    (2, "error_jammed"),
    (3, "error_forced_open"),
    (4, "error_unspecified"),
    (255, "undefined"),
];

fn lookup<K: PartialEq + Copy>(table: &[(K, &'static str)], key: K) -> Option<&'static str> {
    table.iter().find(|(k, _)| *k == key).map(|(_, n)| *n)
}

fn source_name(source: Option<u64>) -> Option<&'static str> {
    source.and_then(|s| lookup(&LOCK_SOURCE_NAMES, s))
}

/// `fz.lock`: the lock state, `auto_relock_time`, `sound_volume` and `door_state`, postfixed
/// with the endpoint's name.
pub fn fz_lock() -> FromZigbee {
    fz(
        DOOR_LOCK,
        REPORT,
        vec![],
        Arc::new(|msg, meta| {
            let d = &msg.data;
            let mut p = Payload::new();
            if let Some(state) = d.get("lockState") {
                let state = state.as_u64();
                let lock = if state == Some(1) { "LOCK" } else { "UNLOCK" };
                p.set(&meta.postfix("state", msg), lock);
                let name = state
                    .and_then(|s| usize::try_from(s).ok())
                    .and_then(|s| presets::LOCK_STATES.get(s));
                if let Some(name) = name {
                    p.set(&meta.postfix("lock_state", msg), *name);
                }
            }
            if let Some(time) = d.get("autoRelockTime") {
                p.set(&meta.postfix("auto_relock_time", msg), time.clone());
            }
            let volume = d
                .get_u64("soundVolume")
                .and_then(|v| usize::try_from(v).ok())
                .and_then(|v| presets::LOCK_SOUND_VOLUMES.get(v));
            if let Some(volume) = volume {
                p.set(&meta.postfix("sound_volume", msg), *volume);
            }
            if let Some(name) = d.get_u64("doorState").and_then(|s| lookup(&DOOR_STATES, s)) {
                p.set(&meta.postfix("door_state", msg), name);
            }
            Some(p)
        }),
    )
}

/// The payload of an event notification: the event's name (unknown codes are `undefined`), the
/// user and the source.
fn event_payload(name: Option<&str>, d: &Payload, source: &str) -> Payload {
    let mut p = Payload::new();
    if let Some(name) = name {
        p.set("action", name);
    }
    p.set(
        "action_user",
        d.get("userid").cloned().unwrap_or(Json::Null),
    );
    p.set(
        "action_source",
        d.get(source).cloned().unwrap_or(Json::Null),
    );
    if let Some(name) = source_name(d.get_u64(source)) {
        p.set("action_source_name", name);
    }
    p
}

/// `fz.lock_operation_event`
pub fn fz_lock_operation_event() -> FromZigbee {
    fz(
        DOOR_LOCK,
        command_types(["operationEventNotification"]).to_vec(),
        vec![],
        Arc::new(|msg, _| {
            let d = &msg.data;
            let name = d
                .get_u64("opereventcode")
                .and_then(|c| usize::try_from(c).ok())
                .and_then(|c| presets::LOCK_ACTIONS.get(c).copied());
            Some(event_payload(name, d, "opereventsrc"))
        }),
    )
}

/// `fz.lock_programming_event`
pub fn fz_lock_programming_event() -> FromZigbee {
    fz(
        DOOR_LOCK,
        command_types(["programmingEventNotification"]).to_vec(),
        vec![],
        Arc::new(|msg, _| {
            let d = &msg.data;
            let name = d
                .get_u64("programeventcode")
                .and_then(|c| usize::try_from(c).ok())
                .and_then(|c| PROGRAMMING_EVENTS.get(c).copied());
            Some(event_payload(name, d, "programeventsrc"))
        }),
    )
}

/// `fz.lock_programming_event_read_pincode`: reads the pincode of the user of a programming
/// event (`getPinCode`), unless it came over RF.
pub fn lock_programming_event_read_pincode() -> Responder {
    Responder {
        cluster: DOOR_LOCK.into(),
        types: command_types(["programmingEventNotification"]).to_vec(),
        respond: RespondImpl::Native(Arc::new(|msg, _| {
            let d = &msg.data;
            let Some(user) = d.get("userid") else {
                return vec![];
            };
            let source = d.get("programeventsrc");
            if source.is_some() && source_name(source.and_then(Json::as_u64)) == Some("rf") {
                return vec![];
            }
            let userid = js_u16(user);
            vec![
                ZclAction::cluster_command(&GetPinCode { userid })
                    .endpoint(msg.endpoint)
                    .into(),
            ]
        })),
    }
}

/// `fz.lock_set_pin_code_response`: the time of the last successful save / clear.
pub fn fz_lock_set_pin_code_response() -> FromZigbee {
    fz(
        DOOR_LOCK,
        command_types(["setPinCodeRsp", "clearPinCodeRsp"]).to_vec(),
        vec![],
        Arc::new(|msg, _| {
            if msg.data.get_u64("status") != Some(0) {
                return None;
            }
            let key = if msg.msg_type == MessageType::command("setPinCodeRsp") {
                "last_successful_pincode_save"
            } else {
                "last_successful_pincode_clear"
            };
            let now = crate::utils::date_now();
            Some(Payload::from_iter([(key.to_string(), json!(now))]))
        }),
    )
}

/// `{users: {<userid>: {status}}}` of a pincode or user status response (`not_supported_<n>` for
/// an unknown status).
fn user_payload(d: &Payload) -> (String, Map<String, Json>) {
    let status = d.get("userstatus");
    let name = status
        .and_then(Json::as_u64)
        .and_then(|s| u8::try_from(s).ok())
        .and_then(|s| lookup(&LOCK_USER_STATUSES, s));
    let status = match name {
        Some(name) => name.to_string(),
        None => format!("not_supported_{}", js_number_string(status)),
    };
    let user = js_number_string(d.get("userid"));
    (user, Map::from_iter([("status".into(), json!(status))]))
}

/// `value.toString()` of a number herdsman read (`NaN` for a non-value).
fn js_number_string(v: Option<&Json>) -> String {
    match v {
        Some(v @ Json::Number(_)) => js::string(v),
        _ => "NaN".into(),
    }
}

fn users(user: String, data: Map<String, Json>) -> Payload {
    Payload::from_iter([(
        "users".to_string(),
        Json::Object(Map::from_iter([(user, Json::Object(data))])),
    )])
}

/// `fz.lock_pin_code_response`: the user's status and, with the `expose_pin` option, its pincode.
pub fn fz_lock_pin_code_response() -> FromZigbee {
    fz(
        DOOR_LOCK,
        command_types(["getPinCodeRsp"]).to_vec(),
        vec![presets::expose_pin()],
        Arc::new(|msg, meta| {
            let (user, mut data) = user_payload(&msg.data);
            let expose = meta.options.get("expose_pin").is_some_and(js::truthy);
            if let Some(Json::Array(bytes)) = msg.data.get("pincodevalue").filter(|_| expose) {
                let bytes: Vec<u8> = bytes
                    .iter()
                    .filter_map(|b| b.as_u64().and_then(|b| u8::try_from(b).ok()))
                    .collect();
                let pin = String::from_utf8_lossy(&bytes).into_owned();
                data.insert("pin_code".into(), json!(pin));
            }
            Some(users(user, data))
        }),
    )
}

/// `fz.lock_user_status_response`
pub fn fz_lock_user_status_response() -> FromZigbee {
    fz(
        DOOR_LOCK,
        command_types(["getUserStatusRsp"]).to_vec(),
        vec![presets::expose_pin()],
        Arc::new(|msg, _| {
            let (user, data) = user_payload(&msg.data);
            Some(users(user, data))
        }),
    )
}

/// A user ID as `Buffer.writeUInt16LE` writes it (already checked to be in range).
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "Uint8Array stores of a value checked to be in 0..pinCodeCount"
)]
pub(super) fn js_u16(user: &Json) -> u16 {
    let n = js::number(user);
    if n.is_finite() { n.trunc() as u16 } else { 0 }
}

/// `m.lock({endpointNames, pinCodeCount, readPinCodeOnProgrammingEvent})`
#[derive(Clone, Debug, Default)]
pub struct LockArgs {
    pub endpoint_names: Option<Vec<String>>,
    pub pin_code_count: Option<u16>,
    pub read_pin_code_on_programming_event: bool,
}

/// `m.lock()`
pub fn lock(args: &LockArgs) -> Extend {
    let mut state = tz_lock();
    state.endpoints.clone_from(&args.endpoint_names);
    let exposes = [
        presets::lock(),
        presets::pincode(),
        presets::lock_action(),
        presets::lock_action_source_name(),
        presets::lock_action_user(),
        presets::auto_relock_time()
            .with_value_min(json!(0))
            .with_value_max(json!(3600)),
        presets::sound_volume(),
    ];
    let reporting = ReportingConfig {
        min: 0,
        max: 3600,
        change: Some(0.0),
    };
    let names = args.endpoint_names.as_deref();
    Extend {
        exposes: exposes
            .into_iter()
            .flat_map(|e| expose_endpoints(e, names))
            .collect(),
        from_zigbee: vec![
            fz_lock(),
            fz_lock_operation_event(),
            fz_lock_programming_event(),
            fz_lock_pin_code_response(),
            fz_lock_user_status_response(),
        ],
        to_zigbee: vec![
            state,
            tz_pincode_lock(),
            tz_lock_userstatus(),
            tz_lock_auto_relock_time(),
            tz_lock_sound_volume(),
        ],
        configure: super::configure_for_reporting(
            DOOR_LOCK,
            "lockState",
            Some(reporting),
            access::STATE_GET,
            None,
        )
        .into_iter()
        .collect(),
        responders: if args.read_pin_code_on_programming_event {
            vec![lock_programming_event_read_pincode()]
        } else {
            vec![]
        },
        flags: crate::DefinitionFlags {
            pin_code_count: args.pin_code_count,
            ..Default::default()
        },
        ..Default::default()
    }
}
