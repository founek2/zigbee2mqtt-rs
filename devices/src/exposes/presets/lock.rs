//! The door lock presets (`e.lock()`, `e.pincode()`, `e.lock_action()`, ..) and the
//! `expose_pin` option.

use serde_json::{Value as Json, json};

use super::{Expose, access};

fn names(values: &[&str]) -> Vec<Json> {
    values.iter().map(|v| json!(v)).collect()
}

/// herdsman `constants.lockSoundVolume`
pub const LOCK_SOUND_VOLUMES: [&str; 3] = ["silent_mode", "low_volume", "high_volume"];
/// The `lock_state` values by `lockState`
pub const LOCK_STATES: [&str; 3] = ["not_fully_locked", "locked", "unlocked"];

/// `e.lock()`: `new Lock().withState("state", "LOCK", "UNLOCK", ..).withLockState(..)`
pub fn lock() -> Expose {
    let state = Expose::binary("state", access::ALL, json!("LOCK"), json!("UNLOCK"))
        .with_description("State of the lock");
    let lock_state = Expose::enumeration("lock_state", access::STATE, names(&LOCK_STATES))
        .with_description("Actual state of the lock");
    Expose {
        kind: "lock".into(),
        features: Some(vec![state, lock_state]),
        ..Default::default()
    }
}

/// `e.pincode()`
pub fn pincode() -> Expose {
    let user_types = [
        "unrestricted",
        "year_day_schedule",
        "week_day_schedule",
        "master",
        "non_access",
    ];
    Expose::composite("pin_code", "pin_code", access::ALL)
        .with_feature(
            Expose::numeric("user", access::SET)
                .with_description("User ID to set or clear the pincode for"),
        )
        .with_feature(
            Expose::enumeration("user_type", access::SET, names(&user_types)).with_description(
                "Type of user, unrestricted: owner (default), (year|week)_day_schedule: user has \
                 ability to open lock based on specific time period, master: user has ability to \
                 both program and operate the door lock, non_access: user is recognized by the \
                 lock but does not have the ability to open the lock",
            ),
        )
        .with_feature(
            Expose::binary("user_enabled", access::SET, json!(true), json!(false))
                .with_description("Whether the user is enabled/disabled"),
        )
        .with_feature(
            Expose::numeric("pin_code", access::SET)
                .with_label("PIN code")
                .with_description("Pincode to set, set pincode to null to clear"),
        )
}

/// herdsman's operation event names (`fz.lock_operation_event`), also `e.lock_action()`'s values
pub const LOCK_ACTIONS: [&str; 16] = [
    "unknown",
    "lock",
    "unlock",
    "lock_failure_invalid_pin_or_id",
    "lock_failure_invalid_schedule",
    "unlock_failure_invalid_pin_or_id",
    "unlock_failure_invalid_schedule",
    "one_touch_lock",
    "key_lock",
    "key_unlock",
    "auto_lock",
    "schedule_lock",
    "schedule_unlock",
    "manual_lock",
    "manual_unlock",
    "non_access_user_operational_event",
];

/// `e.lock_action()`
pub fn lock_action() -> Expose {
    Expose::enumeration("action", access::STATE, names(&LOCK_ACTIONS))
        .with_description("Triggered action on the lock")
}

/// `e.lock_action_source_name()`
pub fn lock_action_source_name() -> Expose {
    Expose::enumeration(
        "action_source_name",
        access::STATE,
        names(&["keypad", "rfid", "manual", "rf"]),
    )
    .with_description("Source of the triggered action on the lock")
}

/// `e.lock_action_user()`
pub fn lock_action_user() -> Expose {
    Expose::numeric("action_user", access::STATE)
        .with_description("ID of user that triggered the action on the lock")
}

/// `e.auto_relock_time()`
pub fn auto_relock_time() -> Expose {
    Expose::numeric("auto_relock_time", access::ALL)
        .with_value_min(json!(0))
        .with_unit("s")
        .with_description(
            "The number of seconds to wait after unlocking a lock before it automatically locks \
             again. 0=disabled",
        )
}

/// `e.sound_volume()`
pub fn sound_volume() -> Expose {
    Expose::enumeration("sound_volume", access::ALL, names(&LOCK_SOUND_VOLUMES))
        .with_description("Sound volume of the lock")
}

/// `e.door_state()`
pub fn door_state() -> Expose {
    let values = [
        "open",
        "closed",
        "error_jammed",
        "error_forced_open",
        "error_unspecified",
        "undefined",
    ];
    Expose::enumeration("door_state", access::STATE, names(&values))
        .with_description("State of the door")
}

/// `exposes.options.expose_pin()`
pub fn expose_pin() -> Expose {
    Expose::binary("expose_pin", access::SET, json!(true), json!(false))
        .with_label("Expose PIN")
        .with_description("Expose pin of this lock in the published payload (default false).")
}
