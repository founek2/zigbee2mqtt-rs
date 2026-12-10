//! Covers and fans driven through genLevelCtrl / genOnOff (`fz.cover_position_via_brightness`,
//! `fz.cover_state_via_onoff`, `tz.cover_via_brightness`, `fz.fan_speed`, `tz.fan_speed`) and the
//! closuresWindowCovering command actions (`fz.command_cover_open` / `close` / `stop`).

use serde_json::{Value as Json, json};

use super::*;

fn level(data: Json) -> ZclMessage {
    msg("genLevelCtrl", "attributeReport", data)
}

#[test]
fn position_from_level() {
    let reg = registry();
    let dev = device("SCM_00.00.03.11TC");
    let def = reg.find_device(&dev).expect("12031");
    let at = |options: Json, data: Json| convert_with(&reg, &def, &dev, options, level(data));
    // mapNumberRange(128, 0, 255, 0, 100) = 50
    assert_eq!(
        at(json!({}), json!({"currentLevel": 128})),
        json!({"position": 50, "state": "OPEN"})
    );
    assert_eq!(
        at(json!({}), json!({"currentLevel": 0})),
        json!({"position": 0, "state": "CLOSE"})
    );
    // inverted: 100 - position, and closed while the position is above 0
    let inverted = json!({"invert_cover": true});
    assert_eq!(
        at(inverted.clone(), json!({"currentLevel": 128})),
        json!({"position": 50, "state": "CLOSE"})
    );
    assert_eq!(
        at(inverted.clone(), json!({"currentLevel": 255})),
        json!({"position": 0, "state": "OPEN"})
    );
    // without currentLevel: Number(undefined) is NaN, which JSON.stringify writes as null
    assert_eq!(
        at(json!({}), json!({"onOffTransitionTime": 5})),
        json!({"position": null, "state": "CLOSE"})
    );
    assert_eq!(
        at(inverted, json!({"onOffTransitionTime": 5})),
        json!({"position": null, "state": "OPEN"})
    );
}

#[test]
fn state_from_on_off() {
    let reg = registry();
    let dev = device("SCM_00.00.03.11TC");
    let def = reg.find_device(&dev).expect("12031");
    let on_off = |data: Json| convert(&reg, &def, &dev, msg("genOnOff", "attributeReport", data));
    assert_eq!(on_off(json!({"onOff": 1})), json!({"state": "OPEN"}));
    assert_eq!(on_off(json!({"onOff": 0})), json!({"state": "CLOSE"}));
    assert_eq!(on_off(json!({"globalSceneCtrl": 1})), json!({}));
}

fn command(r: &SetResult) -> (u8, &'static [u8]) {
    match &r.actions[..] {
        [a] => {
            let (cluster, id, payload) = command_of(a);
            assert_eq!(cluster, "genLevelCtrl");
            (id, payload)
        }
        other => panic!("{other:?}"),
    }
}

#[test]
fn set_position_and_state() {
    let reg = registry();
    let dev = device("SCM_00.00.03.11TC");
    let def = reg.find_device(&dev).expect("12031");
    let set = |options: Json, key: &str, value: Json| {
        let (options, message) = (data(options), data(json!({ key: value.clone() })));
        let dev = &Arc::new(dev.test_copy());
        let meta = Meta::new(&def, dev, reg.store(), &options, &EMPTY).for_set(&message);
        reg.convert_set(&def, key, &value, &meta).unwrap()
    };
    // moveToLevelWithOnOff (0x04): level mapNumberRange(40, 0, 100, 0, 255) = 102, transtime 0,
    // optionsMask 0, optionsOverride 0
    let r = set(json!({}), "position", json!(40));
    assert_eq!(command(&r), (0x04, &[102, 0, 0, 0, 0][..]));
    assert_eq!(r.state, data(json!({"position": 40})));
    // inverted: the level of 100 - 40, the state keeps the value given
    let r = set(json!({"invert_cover": true}), "position", json!(40));
    assert_eq!(command(&r), (0x04, &[153, 0, 0, 0, 0][..]));
    assert_eq!(r.state, data(json!({"position": 40})));
    // open / close through the lookup, in any case
    let r = set(json!({}), "state", json!("OPEN"));
    assert_eq!(command(&r), (0x04, &[255, 0, 0, 0, 0][..]));
    assert_eq!(r.state, data(json!({"position": 100})));
    let r = set(json!({}), "state", json!("close"));
    assert_eq!(command(&r), (0x04, &[0, 0, 0, 0, 0][..]));
    // stop (0x03) with optionsMask / optionsOverride 0, no state
    let r = set(json!({}), "state", json!("Stop"));
    assert_eq!(command(&r), (0x03, &[0, 0][..]));
    assert!(r.state.is_empty());
}

#[test]
fn cover_command_actions() {
    let reg = registry();
    let dev = device("57004000");
    let def = reg.find_device(&dev).expect("57004000");
    for (msg_type, action) in [
        ("commandUpOpen", "open_cover"),
        ("commandDownClose", "close_cover"),
        ("commandStop", "stop_cover"),
    ] {
        // endpoint 7 is the definition's `cover`
        let m = ZclMessage {
            endpoint: 7,
            ..msg("closuresWindowCovering", msg_type, json!({}))
        };
        assert_eq!(convert(&reg, &def, &dev, m), json!({"action": action}));
    }
}

#[test]
fn fan_speed() {
    let reg = registry();
    let dev = device("FanBee1");
    let def = reg.find_device(&dev).expect("FanBee");
    assert_eq!(
        convert(&reg, &def, &dev, level(json!({"currentLevel": 100}))),
        json!({"speed": 100})
    );
    assert_eq!(
        convert(&reg, &def, &dev, level(json!({"remainingTime": 0}))),
        json!({})
    );
    let set = |value: Json| {
        let message = data(json!({ "speed": value.clone() }));
        let dev = &Arc::new(dev.test_copy());
        let meta = Meta::new(&def, dev, reg.store(), &EMPTY, &EMPTY).for_set(&message);
        reg.convert_set(&def, "speed", &value, &meta)
    };
    // moveToLevel (0x00): level, transtime 0, optionsMask 0, optionsOverride 0
    let r = set(json!(120)).unwrap();
    assert_eq!(command(&r), (0x00, &[120, 0, 0, 0, 0][..]));
    assert_eq!(r.state, data(json!({"speed": 120})));
    // the level is a uint8: Node's RangeError
    let error = set(json!(300)).unwrap_err().to_string();
    assert_eq!(
        error,
        r#"The value of "value" is out of range. It must be >= 0 and <= 255. Received 300"#
    );
}
