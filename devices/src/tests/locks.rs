//! Door locks (closuresDoorLock): `fz.lock` & co, `tz.lock`, `tz.pincode_lock`,
//! `tz.lock_userstatus`, `tz.lock_sound_volume`, `m.lock()` and Yale's `lockExtend`. Values from
//! herdsman-converters' JavaScript.

use serde_json::{Value as Json, json};

use super::*;
use crate::converters::cluster_command;
use protocol::zcl::specific::closures_door_lock::{
    ClearPinCode, GetPinCode, LockDoor, SetPinCode, SetUserStatus, UnlockDoor,
};

fn lock(command: &str, data: Json) -> ZclMessage {
    msg("closuresDoorLock", command, data)
}

/// The definition of a Yale lock (`lockExtend()`: pinCodeCount 250).
fn yale(reg: &Registry) -> (DeviceRecord, Arc<Definition>) {
    let dev = device("YRD430 TS");
    let def = reg.find_device(&dev).expect("YRD430-BLE");
    (dev, def)
}

fn set(
    reg: &Registry,
    def: &Definition,
    dev: &DeviceRecord,
    key: &str,
    value: Json,
) -> anyhow::Result<Vec<Action>> {
    Ok(set_with(reg, def, dev, json!({}), json!({ key: value }), key)?.actions)
}

fn get(
    reg: &Registry,
    def: &Definition,
    dev: &DeviceRecord,
    message: Json,
    key: &str,
) -> anyhow::Result<Vec<Action>> {
    let message = data(message);
    let dev = &Arc::new(dev.test_copy());
    let meta = Meta::new(def, dev, reg.store(), &EMPTY, &EMPTY).for_set(&message);
    Ok(reg.convert_get(def, key, &meta)?)
}

#[test]
fn lock_attributes() {
    let reg = registry();
    let (dev, def) = yale(&reg);
    let report = lock(
        "attributeReport",
        json!({"lockState": 1, "autoRelockTime": 30, "soundVolume": 2, "doorState": 255}),
    );
    assert_eq!(
        convert(&reg, &def, &dev, report),
        json!({"state": "LOCK", "lock_state": "locked", "auto_relock_time": 30,
               "sound_volume": "high_volume", "door_state": "undefined"})
    );
    // `lookup[3]` and `lockSoundVolume[3]` are undefined
    let report = lock(
        "readResponse",
        json!({"lockState": 3, "soundVolume": 3, "doorState": 2}),
    );
    assert_eq!(
        convert(&reg, &def, &dev, report),
        json!({"state": "UNLOCK", "door_state": "error_jammed"})
    );
}

#[test]
fn operation_and_programming_events() {
    let reg = registry();
    let (dev, def) = yale(&reg);
    let event = lock(
        "commandOperationEventNotification",
        json!({"opereventsrc": 0, "opereventcode": 2, "userid": 3, "pin": [], "zigbeelocaltime": 0, "data": []}),
    );
    assert_eq!(
        convert(&reg, &def, &dev, event),
        json!({"action": "unlock", "action_user": 3, "action_source": 0, "action_source_name": "keypad"})
    );
    // codes and sources herdsman's tables don't name are `undefined`
    let event = lock(
        "commandOperationEventNotification",
        json!({"opereventsrc": 7, "opereventcode": 20, "userid": 3, "pin": [], "zigbeelocaltime": 0, "data": []}),
    );
    assert_eq!(
        convert(&reg, &def, &dev, event),
        json!({"action_user": 3, "action_source": 7})
    );
    let event = lock(
        "commandProgrammingEventNotification",
        json!({"programeventsrc": 4, "programeventcode": 2, "userid": 9, "pin": [],
               "usertype": 0, "userstatus": 1, "zigbeelocaltime": 0, "data": []}),
    );
    assert_eq!(
        convert(&reg, &def, &dev, event),
        json!({"action": "pin_code_added", "action_user": 9, "action_source": 4,
               "action_source_name": "fingerprint"})
    );
}

#[test]
fn pin_code_and_user_status_responses() {
    let reg = registry();
    let (dev, def) = yale(&reg);
    let response = || {
        lock(
            "commandGetPinCodeRsp",
            json!({"userid": 5, "userstatus": 1, "usertype": 0, "pincodevalue": [0x31, 0x32, 0x33, 0x34]}),
        )
    };
    assert_eq!(
        convert(&reg, &def, &dev, response()),
        json!({"users": {"5": {"status": "enabled"}}})
    );
    assert_eq!(
        convert_with(&reg, &def, &dev, json!({"expose_pin": true}), response()),
        json!({"users": {"5": {"status": "enabled", "pin_code": "1234"}}})
    );
    let status = lock(
        "commandGetUserStatusRsp",
        json!({"userid": 0, "userstatus": 2}),
    );
    assert_eq!(
        convert(&reg, &def, &dev, status),
        json!({"users": {"0": {"status": "not_supported_2"}}})
    );
    // `fz.lock_set_pin_code_response`: the time of a successful save, nothing on a failure
    let saved = convert(
        &reg,
        &def,
        &dev,
        lock("commandSetPinCodeRsp", json!({"status": 0})),
    );
    assert!(
        saved["last_successful_pincode_save"]
            .as_u64()
            .is_some_and(|t| t > 1_700_000_000_000)
    );
    let failed = convert(
        &reg,
        &def,
        &dev,
        lock("commandClearPinCodeRsp", json!({"status": 1})),
    );
    assert!(failed.get("last_successful_pincode_clear").is_none());
}

#[test]
fn lock_and_unlock() {
    let reg = registry();
    let (dev, def) = yale(&reg);
    assert_eq!(
        set(&reg, &def, &dev, "state", json!("lock")).unwrap(),
        [cluster_command(LockDoor {
            pincodevalue: vec![]
        })]
    );
    assert_eq!(
        set(
            &reg,
            &def,
            &dev,
            "state",
            json!({"state": "unlock", "code": "1234"})
        )
        .unwrap(),
        [cluster_command(UnlockDoor {
            pincodevalue: b"1234".to_vec()
        })]
    );
    assert_eq!(
        set(&reg, &def, &dev, "state", json!("open"))
            .unwrap_err()
            .to_string(),
        "'OPEN' not allowed, choose between: LOCK,UNLOCK,TOGGLE"
    );
    // an object without a state
    assert_eq!(
        set(&reg, &def, &dev, "state", json!({"code": "1234"}))
            .unwrap_err()
            .to_string(),
        "'null' not allowed, choose between: LOCK,UNLOCK,TOGGLE"
    );
    assert_eq!(
        set(&reg, &def, &dev, "sound_volume", json!("low_volume")).unwrap(),
        [converters::write(
            "closuresDoorLock",
            "soundVolume",
            json!(1)
        )]
    );
    assert_eq!(
        set(&reg, &def, &dev, "sound_volume", json!("loud"))
            .unwrap_err()
            .to_string(),
        "'loud' not allowed, choose between: silent_mode,low_volume,high_volume"
    );
}

#[test]
fn pin_codes() {
    let reg = registry();
    let (dev, def) = yale(&reg);
    let pin = |value: Json| set(&reg, &def, &dev, "pin_code", value);
    assert_eq!(
        pin(json!({"user": 1, "user_type": "master", "user_enabled": false, "pin_code": 1234}))
            .unwrap(),
        [cluster_command(SetPinCode {
            userid: 1,
            userstatus: 3,
            usertype: 3,
            pincodevalue: b"1234".to_vec(),
        })]
    );
    assert_eq!(
        pin(json!({"user": 249, "pin_code": null})).unwrap(),
        [cluster_command(ClearPinCode { userid: 249 })]
    );
    // pinCodeCount 250: users 0 to 249
    assert_eq!(
        pin(json!({"user": 250, "pin_code": "1234"}))
            .unwrap_err()
            .to_string(),
        "user must be in range for device"
    );
    assert_eq!(
        pin(json!({"pin_code": "1234"})).unwrap_err().to_string(),
        "user must be in range for device"
    );
    // an empty string is written as the octet string's non-value length
    assert_eq!(
        command_of(&pin(json!({"user": 2, "pin_code": ""})).unwrap()[0]),
        ("closuresDoorLock", 0x05, &[2, 0, 1, 0, 0xff][..])
    );
    assert_eq!(
        get(
            &reg,
            &def,
            &dev,
            json!({"pin_code": {"user": 3}}),
            "pin_code"
        )
        .unwrap(),
        [cluster_command(GetPinCode { userid: 3 })]
    );
    assert_eq!(
        get(
            &reg,
            &def,
            &dev,
            json!({"pin_code": {"user": 300}}),
            "pin_code"
        )
        .unwrap_err()
        .to_string(),
        "userId must be in range for device"
    );
    let all = get(&reg, &def, &dev, json!({"pin_code": ""}), "pin_code").unwrap();
    assert_eq!(all.len(), 250);
    assert_eq!(all[249], cluster_command(GetPinCode { userid: 249 }));
}

#[test]
fn user_status() {
    let reg = registry();
    let (dev, def) = yale(&reg);
    assert_eq!(
        set(
            &reg,
            &def,
            &dev,
            "user_status",
            json!({"user": 2, "status": "disabled"})
        )
        .unwrap(),
        [cluster_command(SetUserStatus {
            userid: 2,
            userstatus: 3
        })]
    );
    assert_eq!(
        set(
            &reg,
            &def,
            &dev,
            "user_status",
            json!({"user": 2, "status": "gone"})
        )
        .unwrap_err()
        .to_string(),
        "Unsupported status: 'gone', should be one of: available,enabled,disabled"
    );
}

/// `meta.pinCodeCount` of the definition (Kwikset 99100-045: 30) and of `m.lock()` (Weiser:
/// 30); without one no user is in range and a get asks for none.
#[test]
fn pin_code_counts() {
    let reg = registry();
    for model in ["SMARTCODE_DEADBOLT_5", "SMARTCODE_DEADBOLT_10"] {
        let dev = device(model);
        let def = reg.find_device(&dev).expect(model);
        assert_eq!(def.flags.pin_code_count, Some(30), "{model}");
        let all = get(&reg, &def, &dev, json!({}), "pin_code").unwrap();
        assert_eq!(all.len(), 30, "{model}");
    }
}

/// `m.lock({readPinCodeOnProgrammingEvent: true})`: a programming event asks for the user's
/// pincode, unless it came over RF.
#[test]
fn programming_event_reads_the_pincode() {
    let reg = registry();
    let dev = device("SMARTCODE_DEADBOLT_10");
    let def = reg.find_device(&dev).expect("9GED18000-009");
    let event = |source: u8| {
        lock(
            "commandProgrammingEventNotification",
            json!({"programeventsrc": source, "programeventcode": 2, "userid": 4, "pin": [],
                   "usertype": 0, "userstatus": 1, "zigbeelocaltime": 0, "data": []}),
        )
    };
    let d = Arc::new(dev.test_copy());
    let meta = Meta::new(&def, &d, reg.store(), &EMPTY, &EMPTY);
    assert_eq!(
        reg.respond(&def, &event(0), &meta),
        [Action::Zcl(
            ZclAction::cluster_command(&GetPinCode { userid: 4 }).endpoint(1)
        )]
    );
    assert!(reg.respond(&def, &event(1), &meta).is_empty());
}

/// Yale's `lockExtend`: binds, lockState reporting (with `lockStateOptions`' max), battery
/// percentage, and the battery alarm state in a `try`.
#[test]
fn yale_lock_extend_configure() {
    let reg = registry();
    let reports = |model: &str| -> Vec<(String, String, u16)> {
        let dev = device(model);
        let def = reg.find_device(&dev).expect(model);
        flat_configure(&def)
            .iter()
            .filter_map(|a| match a {
                Action::Zcl(ZclAction::ConfigureReporting {
                    cluster,
                    attribute,
                    max,
                    ..
                }) => Some((cluster.clone(), attribute.clone(), *max)),
                _ => None,
            })
            .collect()
    };
    let lock_state = |max| ("closuresDoorLock".to_string(), "lockState".to_string(), max);
    assert!(reports("YRD430 TS").contains(&lock_state(3600)));
    // YDF40: lockExtend({battery: ..}, {max: 900}, ["closuresDoorLock"])
    assert!(reports("c700000202").contains(&lock_state(900)));
}

/// Yale's operation events in raw frames (`fzLocal.ymc_action`, `solis_action`, `lia_action`):
/// the frame's header is bytes 0 to 2.
#[test]
fn yale_raw_operation_events() {
    let reg = registry();
    let event = |model: &str, raw: &[u8]| {
        let dev = device(model);
        let def = reg.find_device(&dev).expect(model);
        convert(&reg, &def, &dev, raw_msg("closuresDoorLock", raw))
    };
    // YMC420-W: the action from byte 3, the user from byte 5
    assert_eq!(
        event("YMC420 W", &[0x09, 0x10, 0x20, 4, 2, 7]),
        json!({"action": "fingerprint_unlock", "action_source_user": 7})
    );
    assert_eq!(
        event("YMC420 W", &[0x09, 0x10, 0x20, 30]),
        json!({"action": "unknown"})
    );
    // SOLIS01: source in byte 3, code in byte 4, user LE in bytes 5..6
    assert_eq!(
        event("SOLIS01", &[0x09, 0x10, 0x20, 2, 2, 0x01, 0x01]),
        json!({"action": "unlock", "action_source_name": "manual", "action_user": 257})
    );
    assert_eq!(
        event("SOLIS01", &[0x09, 0x10, 0x20, 9]),
        json!({"action": "unknown_undefined", "action_source_name": "unknown_9", "action_user": 0})
    );
    // LIA: also action_source, source 4 is the fingerprint
    assert_eq!(
        event("LIA", &[0x09, 0x10, 0x20, 4, 2, 3, 0]),
        json!({"action": "unlock", "action_source": 4, "action_source_name": "fingerprint",
               "action_user": 3})
    );
}

/// YAYRD256HA2619: lock events from genAlarms alarm codes of cluster 0xFC00; an unknown code
/// reads the lock state.
#[test]
fn yale_alarm_codes() {
    let reg = registry();
    let dev = device("YRD256-TSDB");
    let def = reg.find_device(&dev).expect("YAYRD256HA2619");
    let alarm = |code: u8, cluster: u16| {
        lock(
            "commandAlarm",
            json!({"alarmcode": code, "clusterid": cluster}),
        )
    };
    let mut m = alarm(24, 0xfc00);
    m.cluster = "genAlarms".into();
    assert_eq!(
        convert(&reg, &def, &dev, m.clone()),
        json!({"action": "lock", "state": "LOCK", "lock_state": "locked"})
    );
    let d = Arc::new(dev.test_copy());
    let meta = Meta::new(&def, &d, reg.store(), &EMPTY, &EMPTY);
    assert!(reg.respond(&def, &m, &meta).is_empty());
    let mut unknown = alarm(99, 0xfc00);
    unknown.cluster = "genAlarms".into();
    assert_eq!(
        convert(&reg, &def, &dev, unknown.clone()),
        json!({"action": "unknown"})
    );
    assert_eq!(
        reg.respond(&def, &unknown, &meta),
        [Action::Optional(Box::new(
            ZclAction::read("closuresDoorLock", ["lockState"])
                .endpoint(1)
                .into()
        ))]
    );
    let mut other = alarm(24, 0x0101);
    other.cluster = "genAlarms".into();
    assert_eq!(convert(&reg, &def, &dev, other), json!({}));
}

/// EasyCode903G2.1: the lock / zigbee unlock from byte 4 of raw frames, else the source's action
/// from byte 3; `auto_relock` writes autoRelockTime 1 or 0.
#[test]
fn easycode_raw_actions_and_auto_relock() {
    let reg = registry();
    let dev = device("EasyCode903G2.1");
    let def = reg.find_device(&dev).expect("EasyCode903G2.1");
    let event = |raw: &[u8]| convert(&reg, &def, &dev, raw_msg("closuresDoorLock", raw));
    assert_eq!(event(&[0x09, 1, 0x20, 0, 13]), json!({"action": "lock"}));
    assert_eq!(
        event(&[0x09, 1, 0x20, 3, 2]),
        json!({"action": "rfid_unlock"})
    );
    assert_eq!(event(&[0x09, 1, 0x20, 9, 2]), json!({}));
    let result = set_with(
        &reg,
        &def,
        &dev,
        json!({}),
        json!({"auto_relock": true}),
        "auto_relock",
    )
    .unwrap();
    assert_eq!(result.state, data(json!({"auto_relock": true})));
    assert_eq!(
        write_of(&result.actions[0]).1,
        &("autoRelockTime".to_string(), Some(0x23), json!(1))
    );
}
