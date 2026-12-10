//! The toZigbee converters of door locks: `tz.lock`, `tz.lock_auto_relock_time`,
//! `tz.lock_sound_volume`, `tz.pincode_lock` and `tz.lock_userstatus`.

use anyhow::{Result, bail};
use serde_json::{Value as Json, json};

use super::{DOOR_LOCK, LOCK_USER_STATUSES, js_u16};
use crate::converters::{cluster_command, read, write};
use crate::exposes::presets;
use crate::utils::{assert_object, assert_string, get_from_lookup, get_key, table, validate_value};
use crate::{Action, Payload, SetMeta, SetResult, ToZigbee};
use protocol::js;
use protocol::js::buffer::{Endian, IntFormat, checked_int};
use protocol::zcl::specific::closures_door_lock::{
    ClearPinCode, GetPinCode, GetUserStatus, LockDoor, SetPinCode, SetUserStatus, ToggleDoor,
    UnlockDoor,
};

/// The `setPinCode` command
const SET_PIN_CODE: u8 = 0x05;

/// `tz.lock`: `"LOCK"`, `"UNLOCK"`, `"TOGGLE"` or `{state, code}`.
pub fn tz_lock() -> ToZigbee {
    ToZigbee::new(["state"])
        .on_set(|_, value, _| {
            let mut state = value.as_str().map(str::to_uppercase);
            let mut pincode = "";
            if let Some(o) = value.as_object() {
                if let Some(code) = o.get("code").filter(|c| js::truthy(c)) {
                    pincode = code.as_str().unwrap_or("");
                }
                if let Some(s) = o.get("state").filter(|s| js::truthy(s)) {
                    state = s.as_str().map(str::to_uppercase);
                }
            }
            let state = state.map_or(Json::Null, Json::String);
            validate_value(&state, &["LOCK", "UNLOCK", "TOGGLE"])?;
            // `Buffer.from(pincode, "ascii")`: the low byte of each UTF-16 unit
            let pincodevalue: Vec<u8> =
                pincode.encode_utf16().map(|u| u.to_le_bytes()[0]).collect();
            let action = match state.as_str() {
                Some("LOCK") => cluster_command(LockDoor { pincodevalue }),
                Some("UNLOCK") => cluster_command(UnlockDoor { pincodevalue }),
                _ => cluster_command(ToggleDoor { pincodevalue }),
            };
            Ok(SetResult::from(action))
        })
        .on_get(|_, _| Ok(vec![read(DOOR_LOCK, &["lockState"])]))
}

/// `tz.lock_auto_relock_time`
pub fn tz_lock_auto_relock_time() -> ToZigbee {
    ToZigbee::new(["auto_relock_time"])
        .on_set(|key, value, _| {
            Ok(SetResult {
                actions: vec![write(DOOR_LOCK, "autoRelockTime", value.clone())],
                state: Payload::from_iter([(key.to_string(), value.clone())]),
            })
        })
        .on_get(|_, _| Ok(vec![read(DOOR_LOCK, &["autoRelockTime"])]))
}

/// `tz.lock_sound_volume`
pub fn tz_lock_sound_volume() -> ToZigbee {
    ToZigbee::new(["sound_volume"])
        .on_set(|key, value, _| {
            let name = assert_string(value, Some(key))?;
            validate_value(value, &presets::LOCK_SOUND_VOLUMES)?;
            let index = presets::LOCK_SOUND_VOLUMES
                .iter()
                .position(|v| *v == name)
                .unwrap_or_default();
            Ok(SetResult {
                actions: vec![write(DOOR_LOCK, "soundVolume", json!(index))],
                state: Payload::from_iter([(key.to_string(), value.clone())]),
            })
        })
        .on_get(|_, _| Ok(vec![read(DOOR_LOCK, &["soundVolume"])]))
}

/// `utils.isInRange(0, pinCodeCount - 1, user)` (a missing user is `undefined`, never in range)
/// and the user ID to send.
fn user_in_range(user: Option<&Json>, set: &SetMeta, error: &str) -> Result<u16> {
    let count = set.pin_code_count().map_or(f64::NAN, f64::from);
    let n = user.map_or(f64::NAN, js::number);
    if !(n >= 0.0 && n <= count - 1.0) {
        bail!("{error}");
    }
    Ok(user.map_or(0, js_u16))
}

/// The `user` of `meta.message[key]` (`undefined` unless the value is truthy).
fn requested_user<'a>(set: &'a SetMeta, key: &str) -> Option<&'a Json> {
    let value = set.message.get(key).filter(|v| js::truthy(v))?;
    value.get("user")
}

/// A `convertGet` asking for one user, or for each of the `pinCodeCount` users.
fn get_users(key: &str, set: &SetMeta, request: fn(u16) -> Action) -> Result<Vec<Action>> {
    match requested_user(set, key) {
        None => {
            let count = set.pin_code_count().unwrap_or(0);
            Ok((0..count).map(request).collect())
        }
        Some(user) => {
            let user = user_in_range(Some(user), set, "userId must be in range for device")?;
            Ok(vec![request(user)])
        }
    }
}

/// `tz.pincode_lock`: sets (`setPinCode`) or clears (`pin_code: null`) the pincode of a user.
pub fn tz_pincode_lock() -> ToZigbee {
    ToZigbee::new(["pin_code"])
        .on_set(|key, value, set| {
            let value = assert_object(value, Some(key))?;
            let user_type = value
                .get("user_type")
                .filter(|t| js::truthy(t))
                .cloned()
                .unwrap_or_else(|| json!("unrestricted"));
            let enabled = value
                .get("user_enabled")
                .filter(|e| !e.is_null())
                .is_none_or(js::truthy);
            let userid = user_in_range(value.get("user"), set, "user must be in range for device")?;
            let Some(pin) = value.get("pin_code").filter(|p| !p.is_null()) else {
                return Ok(SetResult::from(cluster_command(ClearPinCode { userid })));
            };
            let types = table(&[
                ("unrestricted", 0),
                ("year_day_schedule", 1),
                ("week_day_schedule", 2),
                ("master", 3),
                ("non_access", 4),
            ]);
            let usertype = get_from_lookup(&user_type, &types)?
                .as_u64()
                .unwrap_or_default();
            let command = SetPinCode {
                userid,
                userstatus: if enabled { 1 } else { 3 },
                usertype: u8::try_from(usertype)?,
                pincodevalue: js::string(pin).into_bytes(),
            };
            Ok(SetResult::from(set_pin_code(command)?))
        })
        .on_get(|key, set| get_users(key, set, |userid| cluster_command(GetPinCode { userid })))
}

/// `setPinCode` with `pinCode.toString()` as its octet string: herdsman writes an empty string
/// as the non-value length (0xff), and a longer one than 255 fails in `writeUInt8`.
fn set_pin_code(command: SetPinCode) -> Result<Action> {
    let length = command.pincodevalue.len();
    checked_int(&json!(length), IntFormat::unsigned(1, Endian::Little))?;
    if length > 0 {
        return Ok(cluster_command(command));
    }
    let mut payload = command.userid.to_le_bytes().to_vec();
    payload.extend([command.userstatus, command.usertype, 0xff]);
    Ok(crate::converters::command(DOOR_LOCK, SET_PIN_CODE, payload))
}

/// `tz.lock_userstatus`: sets the status of a user (`available`, `enabled`, `disabled`).
pub fn tz_lock_userstatus() -> ToZigbee {
    ToZigbee::new(["user_status"])
        .on_set(|key, value, set| {
            let value = assert_object(value, Some(key))?;
            let userid = user_in_range(value.get("user"), set, "user must be in range for device")?;
            let status = value.get("status");
            let Some(&userstatus) = status.and_then(|s| get_key(&LOCK_USER_STATUSES, s)) else {
                bail!(
                    "Unsupported status: '{}', should be one of: available,enabled,disabled",
                    status.map_or_else(|| "undefined".to_string(), js::string)
                );
            };
            Ok(SetResult::from(cluster_command(SetUserStatus {
                userid,
                userstatus,
            })))
        })
        .on_get(|key, set| get_users(key, set, |userid| cluster_command(GetUserStatus { userid })))
}
