//! The Aqara door locks: herdsman `lumi_door_lock_report` and `lumi_door_lock_low_battery`.
//!
//! The reports are hex digits read at fixed offsets, with herdsman's JavaScript semantics:
//! `substr` past the end is shorter, `parseInt("", 16)` is NaN, a missing lookup entry prints as
//! `undefined`.

use std::sync::Arc;

use serde_json::{Value as Json, json};

use crate::devices::converters::fz;
use crate::devices::{FromZigbee, MessageType, Payload, number_json};
use protocol::js;

const TYPES: [MessageType; 2] = [MessageType::AttributeReport, MessageType::ReadResponse];

/// `lockStatusLookup`
fn status(n: f64) -> Option<&'static str> {
    const NAMES: [&str; 17] = [
        "finger_not_match",
        "password_not_match",
        "reverse_lock",
        "reverse_lock_cancel",
        "locked",
        "lock_opened",
        "finger_add",
        "finger_delete",
        "password_add",
        "password_delete",
        "lock_opened_inside",
        "lock_opened_outside",
        "ring_bell",
        "change_language_to",
        "finger_open",
        "password_open",
        "door_closed",
    ];
    if n.fract() != 0.0 || !(1.0..=17.0).contains(&n) {
        return None;
    }
    NAMES
        .iter()
        .zip(1..)
        .find(|(_, i)| f64::from(*i) == n)
        .map(|(s, _)| *s)
}

/// `String(lookup[n])`
fn status_str(n: f64) -> String {
    status(n).unwrap_or("undefined").to_string()
}

/// `str.substr(start, len)`
fn substr(s: &str, start: usize, len: usize) -> String {
    s.chars().skip(start).take(len).collect()
}

/// `Number.parseInt(s, 16)`: the leading hex digits, NaN without any.
#[expect(
    clippy::cast_precision_loss,
    reason = "at most two hex digits are read"
)]
fn hex(s: &str) -> f64 {
    let digits: String = s.chars().take_while(char::is_ascii_hexdigit).collect();
    u64::from_str_radix(&digits, 16).map_or(f64::NAN, |v| v as f64)
}

/// `value.toString(16)` of a number, the value itself for a string.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "a non-negative integer below 2^53"
)]
fn to_hex_string(v: &Json) -> String {
    match v {
        Json::Number(_) => {
            let n = js::number(v);
            if n.fract() == 0.0 && (0.0..9.0e15).contains(&n) {
                format!("{:x}", n as u64)
            } else {
                js::string(v)
            }
        }
        other => js::string(other),
    }
}

/// `Buffer.from(value, "ascii").toString("hex")`: the low byte of each character.
fn ascii_hex(v: &Json) -> String {
    js::string(v)
        .encode_utf16()
        .map(|c| format!("{:02x}", c & 0xff))
        .collect()
}

fn opened_action(command: &str, user_type: &str, user: f64) -> String {
    let role = if user_type == "1" { "_admin" } else { "_user" };
    format!(
        "{}{role}_id{}",
        status_str(14.0 + hex(command)),
        js::number_to_string(user)
    )
}

fn insert(p: &mut Payload, key: &str, v: Json) {
    p.insert(key.into(), v);
}

/// ZNMS11LM: numbers printed in hex.
fn report_znms11lm(data: &Payload, p: &mut Payload) {
    let truthy = |k: &str| data.get(k).filter(|v| js::truthy(v));
    if let Some(v) = truthy("65296") {
        // finger / password success
        let d = to_hex_string(v);
        let user = hex(&substr(&d, 5, 2));
        insert(p, "data", json!(d));
        let action = opened_action(&substr(&d, 0, 1), &substr(&d, 1, 1), user);
        insert(p, "action", json!(action));
        insert(p, "action_user", number_json(user));
    } else if let Some(v) = truthy("65297") {
        // finger, password failed or bell
        let d = to_hex_string(v);
        let times = hex(&substr(&d, 0, 1));
        insert(p, "data", json!(d));
        match substr(&d, 5, 2).as_str() {
            "40" => {
                insert(p, "action_action", json!(status_str(1.0)));
                insert(p, "action_repeat", number_json(times));
            }
            "02" => {
                insert(p, "action", json!(status_str(2.0)));
                insert(p, "action_repeat", number_json(times));
            }
            "00" => insert(p, "action", json!(status_str(13.0))),
            _ => {}
        }
    } else if let Some(v) = data
        .get("65281")
        .and_then(|s| s.get("1"))
        .filter(|v| js::truthy(v))
    {
        // user added / deleted
        let d = to_hex_string(v);
        insert(p, "action", json!(status_str(6.0 + hex(&substr(&d, 0, 1)))));
        insert(p, "action_user", number_json(hex(&substr(&d, 5, 2))));
    }
}

/// The lock state of a ZNMS12LM / ZNMS13LM `65526` report: `(action, state, reverse)`.
fn final_status(command: &str) -> Option<(f64, &'static str, &'static str)> {
    Some(match command {
        "0301" | "0341" => (4.0, "UNLOCK", "UNLOCK"),
        "0311" | "0351" => (4.0, "LOCK", "UNLOCK"),
        "0205" | "0245" => (3.0, "UNLOCK", "LOCK"),
        "0215" | "0255" | "1355" => (3.0, "LOCK", "LOCK"),
        "0111" | "1351" | "1451" => (5.0, "LOCK", "UNLOCK"),
        "0b00" | "0640" | "0600" => (12.0, "UNLOCK", "UNLOCK"),
        "0c00" | "2300" | "0540" | "0440" => (11.0, "UNLOCK", "UNLOCK"),
        "2400" | "2401" => (17.0, "UNLOCK", "UNLOCK"),
        _ => return None,
    })
}

/// ZNMS12LM / ZNMS13LM: strings whose characters are the bytes.
fn report_znms12lm(data: &Payload, p: &mut Payload) {
    let truthy = |k: &str| data.get(k).filter(|v| js::truthy(v)).map(ascii_hex);
    if let Some(d) = truthy("65526") {
        if let Some((action, state, reverse)) = final_status(&substr(&d, 6, 4)) {
            insert(p, "action", json!(status_str(action)));
            insert(p, "state", json!(state));
            insert(p, "reverse", json!(reverse));
        }
    } else if let Some(d) = truthy("65296") {
        let user = hex(&substr(&d, 12, 2));
        let action = opened_action(&substr(&d, 6, 2), &substr(&d, 8, 1), user);
        insert(p, "action", json!(action));
        insert(p, "action_user", number_json(user));
    } else if let Some(d) = truthy("65297") {
        let times = hex(&substr(&d, 6, 2));
        match substr(&d, 12, 2).as_str() {
            "40" => {
                insert(p, "action", json!(status_str(1.0)));
                insert(p, "action_repeat", number_json(times));
            }
            "00" => {
                insert(p, "action", json!(status_str(13.0)));
                insert(p, "action_repeat", Json::Null);
            }
            "02" => {
                insert(p, "action", json!(status_str(2.0)));
                insert(p, "action_repeat", number_json(times));
            }
            _ => {}
        }
    } else if let Some(d) = truthy("65281") {
        insert(
            p,
            "action",
            json!(status_str(6.0 + hex(&substr(&d, 18, 2)))),
        );
        insert(p, "action_user", number_json(hex(&substr(&d, 12, 2))));
    } else if let Some(d) = truthy("65522") {
        let language = if substr(&d, 6, 2) == "2" {
            "_english"
        } else {
            "_chinese"
        };
        insert(
            p,
            "action",
            json!(format!("{}{language}", status_str(14.0))),
        );
    }
}

/// `lumi_door_lock_report`
pub fn fz_door_lock_report() -> FromZigbee {
    fz(
        "closuresDoorLock",
        TYPES,
        vec![],
        Arc::new(|msg, meta| {
            let mut p = Payload::new();
            match meta.model {
                "ZNMS11LM" => report_znms11lm(&msg.data, &mut p),
                "ZNMS12LM" | "ZNMS13LM" => report_znms12lm(&msg.data, &mut p),
                _ => {}
            }
            Some(p)
        }),
    )
}

/// `lumi_door_lock_low_battery`: genPowerCfg `batteryAlarmMask`.
pub fn fz_door_lock_low_battery() -> FromZigbee {
    fz(
        "genPowerCfg",
        TYPES,
        vec![],
        Arc::new(|msg, _| {
            let mask = msg.data.get("batteryAlarmMask")?;
            Some(Payload::from_iter([(
                "battery_low".into(),
                json!(js::strict_eq(mask, &json!(1))),
            )]))
        }),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Strings worked out from herdsman's `lumi_door_lock_report`.
    #[test]
    fn hex_reading_and_actions() {
        assert_eq!(to_hex_string(&json!(0x1100_0102)), "11000102");
        assert_eq!(ascii_hex(&json!("\u{1}A")), "0141");
        assert_eq!(opened_action("1", "1", 2.0), "finger_open_admin_id2");
        assert_eq!(opened_action("", "2", f64::NAN), "undefined_user_idNaN");
        assert_eq!(final_status("0311"), Some((4.0, "LOCK", "UNLOCK")));
        assert!(hex("").is_nan());
        assert_eq!(hex("1g"), 1.0);
    }
}
