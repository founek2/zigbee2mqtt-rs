//! Tuya lights, dimmers and LED controllers.

use serde_json::{Value as Json, json};

use super::*;
use crate::CommandKey;

#[test]
fn ts0726_scenes_and_on_off_options() {
    let reg = registry();
    let tdev = |model: &str, man: &str| {
        let d = tuya_device(model, man);
        (reg.find_device(&d).expect("definition"), d)
    };
    let (def, dev) = tdev("TS0726", "_TZ3002_1s0vfmtv");
    assert_eq!(def.model, "TS0726_2_gang");
    let scene = cmd("genOnOff", "commandTuyaAction", 2, 1, json!({}));
    assert_eq!(
        convert(&reg, &def, &dev, scene),
        json!({"action": "scene_2"})
    );
    let message = data(json!({"switch_mode": "scene"}));
    let dev = &Arc::new(dev.test_copy());
    let m = tuya_meta(&reg, &def, dev, &message, Some("l1"));
    let r = reg
        .convert_set(&def, "switch_mode", &json!("scene"), &m)
        .unwrap();
    assert_eq!(
        r.actions,
        vec![Action::Zcl(ZclAction::Write {
            endpoint: None,
            cluster: "manuSpecificTuya3".into(),
            attributes: vec![("53280".into(), Some(0x30), json!(1))],
            manufacturer_code: None,
            disable_response: false,
        })]
    );
    // tuyaOnOff switchMode per endpoint
    let (def, dev) = tdev("TS0726", "_TZ3002_sal078g8");
    let report = cmd(
        "manuSpecificTuya3",
        "attributeReport",
        2,
        1,
        json!({"switchMode": 1}),
    );
    assert_eq!(
        convert(&reg, &def, &dev, report),
        json!({"switch_mode_l2": "scene"})
    );
    // powerOnBehavior3: manuSpecificTuya 0x4002 per endpoint
    let (def, dev) = tdev("TS0004", "_TZ3210_iymfxdis");
    let message = data(json!({"power_on_behavior": "previous"}));
    let dev = &Arc::new(dev.test_copy());
    let m = tuya_meta(&reg, &def, dev, &message, Some("l1"));
    let r = reg
        .convert_set(&def, "power_on_behavior", &json!("previous"), &m)
        .unwrap();
    assert!(
        matches!(&r.actions[0], Action::Zcl(ZclAction::Write { cluster, attributes, .. })
        if cluster == "manuSpecificTuya" && attributes[0] == ("16386".into(), Some(0x30), json!(2)))
    );
    // backlightModeLowMediumHigh
    let (def, dev) = tdev("TS011F", "_TZ3000_mvn6jl7x");
    let report = msg(
        "genOnOff",
        "attributeReport",
        json!({"tuyaBacklightMode": 2}),
    );
    assert_eq!(
        convert(&reg, &def, &dev, report),
        json!({"backlight_mode": "high"})
    );
}

#[test]
fn tuya_light_min_brightness_power_on_behavior_and_move_condition() {
    let reg = registry();
    let tdev = |model: &str, man: &str| {
        let d = tuya_device(model, man);
        (reg.find_device(&d).expect("definition"), d)
    };
    // TS0052: minBrightness "attribute", powerOnBehavior, switchType
    let (def, dev) = tdev("TS0052", "_TZ3000_xxxxxxxx");
    assert_eq!(def.model, "TS0052");
    // herdsman parses the first two hex digits: 0x20ff -> 32, but 0x0aff ("aff") -> 0xaf
    for (raw, min) in [(0x20ff, 32), (0x0aff, 0xaf)] {
        let report = msg("genLevelCtrl", "attributeReport", json!({"64512": raw}));
        assert_eq!(
            convert(&reg, &def, &dev, report),
            json!({ "min_brightness": min })
        );
    }
    let message = data(json!({"min_brightness": 10}));
    let dev = &Arc::new(dev.test_copy());
    let m = tuya_meta(&reg, &def, dev, &message, None);
    let r = reg
        .convert_set(&def, "min_brightness", &json!(10), &m)
        .unwrap();
    assert_eq!(
        r.actions,
        vec![Action::Zcl(ZclAction::Write {
            endpoint: None,
            cluster: "genLevelCtrl".into(),
            attributes: vec![("64512".into(), Some(0x21), json!(0x0aff))],
            manufacturer_code: None,
            // `{disableDefaultResponse: true}`: herdsman's default for a write, which it waits for
            disable_response: false,
        })]
    );
    let r = reg
        .convert_set(&def, "power_on_behavior", &json!("previous"), &m)
        .unwrap();
    assert!(
        matches!(&r.actions[0], Action::Zcl(ZclAction::Write { cluster, attributes, .. })
        if cluster == "manuSpecificTuya3" && attributes[0].0 == "powerOnBehavior" && attributes[0].2 == json!(2))
    );

    // TS0505B_1: moveToLevelWithOnOffDisable only for the listed manufacturers
    let level_command = |man: &str| {
        let (def, dev) = tdev("TS0505B", man);
        let message = data(json!({"brightness": 100}));
        let state = data(json!({"state": "ON"}));
        let dev = Arc::new(dev.test_copy());
        let m = Meta::new(&def, &dev, reg.store(), &message, &state).for_set(&message);
        let r = reg
            .convert_set(&def, "brightness", &json!(100), &m)
            .unwrap();
        match &r.actions[0] {
            Action::Zcl(ZclAction::Command(c)) if c.cluster == "genLevelCtrl" => wire(c).0,
            a => panic!("{a:?}"),
        }
    };
    // moveToLevel without on/off, and moveToLevelWithOnOff otherwise
    assert_eq!(level_command("_TZB210_uoiqhjqe"), 0x00);
    assert_eq!(level_command("_TZ3210_xxxxxxxx"), 0x04);
}

#[test]
fn ts110e_dimmer_converters() {
    let reg = registry();
    let dev = tuya_device("TS110E", "_TZ3210_guijtl8k");
    let def = reg.find_device(&dev).expect("QS-Zigbee-D04");
    assert_eq!(def.model, "QS-Zigbee-D04");
    // 500 / 1000 -> 127.5 -> 128 (precisionRound), min brightness 0..1000 -> 1..255
    let report = msg(
        "genLevelCtrl",
        "attributeReport",
        json!({"61440": 500, "64515": 0}),
    );
    assert_eq!(
        convert(&reg, &def, &dev, report),
        json!({"brightness": 128, "min_brightness": 1})
    );
    let set = |message: Json, state: Json| {
        let message = data(message);
        let state = data(state);
        let dev = Arc::new(dev.test_copy());
        let m = Meta::new(&def, &dev, reg.store(), &message, &state).for_set(&message);
        let key = message.keys().next().unwrap().clone();
        reg.convert_set(&def, &key, &message[&key], &m).unwrap()
    };
    // unchanged brightness while off: just On
    let r = set(
        json!({"brightness": 100}),
        json!({"state": "OFF", "brightness": 100}),
    );
    assert!(
        matches!(&r.actions[..], [Action::Zcl(ZclAction::Command(ZclCommand { cluster, command: CommandKey::Id(0x01), .. }))] if cluster == "genOnOff")
    );
    // moveToLevelTuya: 200 / 254 * 1000 = 787, transtime 100
    let r = set(
        json!({"brightness": 200}),
        json!({"state": "ON", "brightness": 100}),
    );
    assert!(
        matches!(&r.actions[..], [Action::Zcl(ZclAction::Command(ZclCommand { cluster, command: CommandKey::Id(0xf0), payload, .. }))]
            if cluster == "genLevelCtrl" && payload == &[0x13, 0x03, 100, 0]),
        "{:?}",
        r.actions
    );
    assert_eq!(r.state, data(json!({"state": "ON", "brightness": 200})));
    // min brightness 128 -> 500 as uint16 0xFC03
    let r = set(json!({"min_brightness": 128}), json!({}));
    assert!(
        matches!(&r.actions[..], [Action::Zcl(ZclAction::Write { attributes, .. })]
            if attributes[0] == ("64515".into(), Some(0x21), json!(500))),
        "{:?}",
        r.actions
    );
}

#[test]
fn tuya_led_controllers() {
    let reg = registry();
    // TYZS1L: hue 127 / 254 -> 180, saturation 254 -> 100
    let dev = tuya_device("TS0503A", "_TZ3000_unknown");
    let def = reg.find(Some("TS0503A"), None).expect("TYZS1L");
    let report = msg(
        "lightingColorCtrl",
        "attributeReport",
        json!({"currentHue": 127, "currentSaturation": 254}),
    );
    // (herdsman's output for the same message, run through node)
    assert_eq!(
        convert(&reg, &def, &dev, report),
        json!({"color": {"hue": 180, "saturation": 100}, "color_mode": "hs"})
    );
    // TS0504B: white switches the RGB channels off
    let def = reg.find(Some("TS0504B"), None).expect("TS0504B");
    let dev = tuya_device("TS0504B", "_TZ3000_unknown");
    let message = data(json!({"color": {"r": 255, "g": 255, "b": 255}}));
    let dev = &Arc::new(dev.test_copy());
    let m = tuya_meta(&reg, &def, dev, &message, None);
    let r = reg
        .convert_set(&def, "color", &message["color"], &m)
        .unwrap();
    assert!(
        matches!(&r.actions[..], [Action::Zcl(ZclAction::Command(ZclCommand { cluster, command: CommandKey::Id(0xf0), payload, .. }))] if cluster == "lightingColorCtrl" && payload == &[0])
    );
    assert_eq!(r.state["color_mode"], json!("xy"));
}

#[test]
fn tuya_dimmer_datapoints_scale_and_skip() {
    let reg = registry();
    let dev = tuya_device("TS0601", "_TZE204_dcnsggvz");
    let def = reg.find_device(&dev).expect("TS0601_dimmer_5");
    assert_eq!(def.model, "TS0601_dimmer_5");
    let report = |dps: Json| {
        msg(
            "manuSpecificTuya",
            "commandDataReport",
            json!({"seq": 1, "dpValues": dps}),
        )
    };
    let dp =
        |dp: u8, datatype: u8, data: Json| json!({"dp": dp, "datatype": datatype, "data": data});
    // scale0_254to0_1000: 500 -> 127; switch type enum 2 -> momentary
    assert_eq!(
        convert(
            &reg,
            &def,
            &dev,
            report(json!([
                dp(2, 2, json!([0, 0, 1, 244])),
                dp(57, 4, json!([2]))
            ]))
        ),
        json!({"brightness": 127, "switch_type": "momentary"})
    );
    // tuya.skip.stateOnAndBrightnessPresent: already ON, only the brightness is sent
    let message = data(json!({"state": "ON", "brightness": 127}));
    let state = data(json!({"state": "ON"}));
    let dev = Arc::new(dev.test_copy());
    let m = Meta::new(&def, &dev, reg.store(), &message, &state).for_set(&message);
    let r = reg.convert_set(&def, "state", &json!("ON"), &m).unwrap();
    let sent: Vec<(u8, Vec<u8>)> = r
        .actions
        .iter()
        .map(|a| match a {
            Action::Zcl(ZclAction::Command(ZclCommand {
                command: CommandKey::Id(0x00),
                payload,
                ..
            })) => {
                let payload = payload.as_bytes().expect("encoded");
                (payload[2], payload[6..].to_vec())
            }
            a => panic!("{a:?}"),
        })
        .collect();
    // 127 / 254 * 1000 = 500
    assert_eq!(sent, vec![(2, vec![0, 0, 1, 244])]);
    assert_eq!(r.state, data(json!({"brightness": 127})));
}
