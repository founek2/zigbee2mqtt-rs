//! `ikeaLight()`: IKEA's defaults, `viaColor`, unfreezing, the announce handler, no OFF
//! transition on newer firmware and herdsman's IKEA brightness transition.

use serde_json::{Value as Json, json};

use super::*;
use crate::{DeviceEvent, Restore};

/// A TRADFRI white spectrum bulb (`ikeaLight({colorTemp: true})`) with its own IEEE address (the
/// converter store is shared).
fn ws_bulb(ieee: &str, sw_build_id: Option<&str>) -> (Arc<Definition>, DeviceRecord) {
    let model_id = "TRADFRI bulb E27 WS opal 980lm";
    let reg = registry();
    let def = reg.find(Some(model_id), None).expect(model_id);
    let dev = DeviceRecord {
        ieee_addr: ieee.parse().unwrap(),
        manuf_id: Some(0x117c),
        sw_build_id: sw_build_id.map(String::from),
        ..device(model_id)
    };
    (def, dev)
}

fn transtime(p: &[u8], at: usize) -> u16 {
    u16::from_le_bytes([p[at], p[at + 1]])
}

#[test]
fn ikea_light_defaults_and_unfreeze_option() {
    let reg = registry();
    let def = reg
        .find(Some("TRADFRI bulb E27 WS opal 980lm"), None)
        .expect("LED1545G12");
    assert!(def.ota.is_some());
    // `colorTemp: {range: [250, 454]}`, `light_color_options`, every converter with options
    // gets `unfreeze_support`
    let exposes = def.payload(Some(&device("TRADFRI bulb E27 WS opal 980lm")))["exposes"].clone();
    let light = &exposes[0]["features"];
    let color_temp = light
        .as_array()
        .and_then(|f| f.iter().find(|f| f["name"] == "color_temp"))
        .expect("color_temp");
    assert_eq!(
        (&color_temp["value_min"], &color_temp["value_max"]),
        (&json!(250), &json!(454))
    );
    assert!(names(&exposes).contains(&"color_options"));
    let onoff = &def.to_zigbee[reg.find_converter(&def, "state").expect("state")];
    let options: Vec<&str> = onoff
        .options
        .iter()
        .filter_map(|o| o.name.as_deref())
        .collect();
    assert_eq!(options, ["transition", "unfreeze_support"]);
}

/// `light_color_and_colortemp_via_color`: 300 mireds is `moveToColor` to herdsman's
/// `ColorXY.fromMireds(300)` (x 27211, y 25915).
#[test]
fn ikea_light_color_temp_via_color() {
    let reg = registry();
    let model_id = "TRADFRI bulb GU10 CWS 345lm";
    let def = reg.find(Some(model_id), None).expect("LED2110R3");
    let dev = device(model_id);
    let r = set_with(
        &reg,
        &def,
        &dev,
        json!({}),
        json!({"color_temp": 300}),
        "color_temp",
    )
    .expect("set");
    let (cluster, id, p) = command_of(&r.actions[0]);
    assert_eq!((cluster, id), ("lightingColorCtrl", 0x07));
    assert_eq!(
        (transtime(p, 0), transtime(p, 2), transtime(p, 4), &p[6..]),
        (27211, 25915, 0, &[0, 0][..])
    );
    assert_eq!(r.state["color_mode"], json!("color_temp"));
    assert_eq!(r.state["color_temp"], json!(300));
    // outside of the kelvin table herdsman reads a property of `undefined`
    let e = set_with(
        &reg,
        &def,
        &dev,
        json!({}),
        json!({"color_temp": 5}),
        "color_temp",
    )
    .expect_err("out of range");
    assert_eq!(
        e.to_string(),
        "Cannot read properties of undefined (reading 'x')"
    );
}

/// `noOffTransitionWhenOff`: firmware above 1.0.012 (loose semver) turns an OFF with transition
/// of an OFF light into a plain OFF.
#[test]
fn ikea_light_no_off_transition_on_new_firmware() {
    let reg = registry();
    let off = json!({"state": "OFF", "transition": 1});
    for (sw, plain_off) in [
        (Some("2.3.086"), true),
        (Some("1.0.012"), false),
        (Some("1.1.1.0-5.7.2.0"), false),
        (None, false),
    ] {
        let (def, dev) = ws_bulb("0x00158d00ee000001", sw);
        let r = set_with(
            &reg,
            &def,
            &dev,
            json!({"state": "OFF"}),
            off.clone(),
            "state",
        )
        .expect("set");
        let (cluster, id, _) = command_of(&r.actions[0]);
        let expected = if plain_off {
            ("genOnOff", 0x00)
        } else {
            ("genLevelCtrl", 0x04)
        };
        assert_eq!((cluster, id), expected, "{sw:?}");
    }
}

/// `getTransition(entity, "brightness", ..)`: an IKEA device sets the brightness without
/// transition when the message has a color temperature.
#[test]
fn ikea_brightness_without_transition_with_color_temp() {
    let reg = registry();
    let (def, dev) = ws_bulb("0x00158d00ee000002", None);
    let message = json!({"brightness": 100, "color_temp": 300, "transition": 2});
    let r = set_with(&reg, &def, &dev, json!({}), message, "brightness").expect("set");
    let (cluster, id, p) = command_of(&r.actions[0]);
    assert_eq!(
        (cluster, id, p[0], transtime(p, 1)),
        ("genLevelCtrl", 0x04, 100, 0)
    );
    // the color temperature keeps it
    let message = json!({"brightness": 100, "color_temp": 300, "transition": 2});
    let r = set_with(&reg, &def, &dev, json!({}), message, "color_temp").expect("set");
    let (_, id, p) = command_of(&r.actions[0]);
    assert_eq!((id, transtime(p, 2)), (0x0a, 20));
    // another manufacturer keeps the brightness transition (another address: the color
    // temperature transition above froze this light)
    let other = DeviceRecord {
        ieee_addr: protocol::types::Ieee(0x00158d00ee000005),
        manuf_id: Some(0x100b),
        ..dev
    };
    let message = json!({"brightness": 100, "color_temp": 300, "transition": 2});
    let r = set_with(&reg, &def, &other, json!({}), message, "brightness").expect("set");
    assert_eq!(transtime(command_of(&r.actions[0]).2, 1), 20);
}

/// `trackFreezing`: a color temperature with a transition freezes the light; the next command
/// that doesn't unfreeze it is preceded by `genLevelCtrl` `stop`, a brightness step isn't.
#[test]
fn ikea_light_unfreezes_after_color_transition() {
    let reg = registry();
    let (def, dev) = ws_bulb("0x00158d00ee000003", None);
    let set = |message: Json, key: &str| {
        set_with(&reg, &def, &dev, json!({"state": "ON"}), message, key).expect("set")
    };
    let r = set(json!({"color_temp": 300, "transition": 60}), "color_temp");
    assert_eq!(r.actions.len(), 1);
    // frozen for 6 s: the brightness step unfreezes it by itself
    let r = set(json!({"brightness_step": 10}), "brightness_step");
    assert_ne!(
        command_of(&r.actions[0]),
        ("genLevelCtrl", 0x03, &[0, 0][..])
    );
    // ... and clears the mark: a state change is sent as it is
    let r = set(json!({"state": "OFF"}), "state");
    assert_eq!(command_of(&r.actions[0]).0, "genOnOff");

    set(json!({"color_temp": 300, "transition": 60}), "color_temp");
    let r = set(json!({"state": "OFF"}), "state");
    assert_eq!(
        command_of(&r.actions[0]),
        ("genLevelCtrl", 0x03, &[0, 0][..])
    );
    assert_eq!(command_of(&r.actions[1]).0, "genOnOff");
    // unfrozen now
    let r = set(json!({"state": "OFF"}), "state");
    assert_eq!(command_of(&r.actions[0]).0, "genOnOff");
}

/// `bulbOnEvent`: on announce, reporting (not binds) is configured again, `execute_if_off`
/// written when `true` in the state, and `on_level` ("previous" is 255).
#[test]
fn ikea_light_restores_options_on_announce() {
    let (def, dev) = ws_bulb("0x00158d00ee000004", None);
    let dev = with_endpoints(dev, &[(1, &[0x0008, 0x0300], &[]), (242, &[], &[0x0021])]);
    let hook = &def.on_event[0];
    assert_eq!(hook.events, [DeviceEvent::Announce]);
    let [step] = &hook.actions[..] else {
        panic!("one device step expected: {:?}", hook.actions);
    };
    let state = data(json!({
        "color_options": {"execute_if_off": true},
        "level_config": {"execute_if_off": false, "on_level": "previous"},
    }));
    let actions = device_actions(&registry(), &def, &dev, &state, step);
    let writes: Vec<_> = actions[1..]
        .iter()
        .map(|a| match a {
            Action::Zcl(ZclAction::Write {
                endpoint,
                cluster,
                attributes,
                ..
            }) => (
                *endpoint,
                cluster.as_str(),
                attributes[0].0.as_str(),
                attributes[0].2.clone(),
            ),
            other => panic!("write expected: {other:?}"),
        })
        .collect();
    assert_eq!(actions[0], Action::Restore(Restore::Reporting(None)));
    assert_eq!(
        writes,
        [
            (Some(1), "lightingColorCtrl", "options", json!(1)),
            (Some(1), "genLevelCtrl", "onLevel", json!(255)),
        ]
    );
    assert_eq!(
        device_actions(&registry(), &def, &dev, &Payload::new(), step),
        [Action::Restore(Restore::Reporting(None))]
    );
}

/// `ikeaBattery()` (lib/ikea.ts): `batteryPercentageRemaining / 2`, except on firmware that
/// reports 100 for full (E2103 below 24.4.13, others below 2.4.0); unknown firmware divides.
#[test]
fn ikea_battery_percentage() {
    let reg = registry();
    let battery = |model_id: &str, sw: Option<&str>| {
        let def = reg.find(Some(model_id), None).expect(model_id);
        let dev = DeviceRecord {
            sw_build_id: sw.map(String::from),
            ..device(model_id)
        };
        let report = json!({"batteryPercentageRemaining": 120});
        convert(
            &reg,
            &def,
            &dev,
            msg("genPowerCfg", "attributeReport", report),
        )
    };
    let blind = "FYRTUR block-out roller blind";
    assert_eq!(battery(blind, Some("2.3.088")), json!({"battery": 120}));
    assert_eq!(battery(blind, Some("2.4.0")), json!({"battery": 60}));
    assert_eq!(battery(blind, Some("abc")), json!({"battery": 60}));
    assert_eq!(battery(blind, None), json!({"battery": 60}));
    let tredansen = "TREDANSEN block-out cellul blind";
    assert_eq!(battery(tredansen, Some("24.4.5")), json!({"battery": 120}));
    assert_eq!(battery(tredansen, Some("24.4.13")), json!({"battery": 60}));
}

/// `ikeaConfigureGenPollCtrl()`: firmware 24 and above gets a 48 hour check-in interval.
#[test]
fn ikea_configure_gen_poll_ctrl() {
    let reg = registry();
    let model_id = "FYRTUR block-out roller blind";
    let def = reg.find(Some(model_id), None).expect(model_id);
    let actions = |sw: &str| -> Vec<Action> {
        let dev = DeviceRecord {
            sw_build_id: Some(sw.into()),
            ..device(model_id)
        };
        def.configure
            .iter()
            .filter(|a| is_for_device(a))
            .flat_map(|a| device_actions(&reg, &def, &dev, &EMPTY, a))
            .collect()
    };
    let write = ZclAction::write(
        "genPollCtrl",
        vec![("checkinInterval".into(), None, json!(172_800))],
    )
    .endpoint(1);
    assert_eq!(actions("24.4.6"), [Action::Zcl(write)]);
    assert_eq!(actions("2.3.088"), []);
}

/// `ikeaConfigureRemote()`: genOnOff bound to the coordinator from firmware 2.3.075, before to
/// herdsman's default bind group 901; nothing without a firmware.
#[test]
fn ikea_configure_remote() {
    use model::database::BindTarget;
    let reg = registry();
    let model_id = "TRADFRI on/off switch";
    let def = reg.find(Some(model_id), None).expect(model_id);
    let actions = |sw: Option<&str>| -> Vec<Action> {
        let dev = DeviceRecord {
            sw_build_id: sw.map(Into::into),
            ..device(model_id)
        };
        def.configure
            .iter()
            .filter(|a| is_for_device(a))
            .flat_map(|a| device_actions(&reg, &def, &dev, &EMPTY, a))
            .collect()
    };
    let bind = |to| {
        Action::Zcl(ZclAction::Bind {
            endpoint: Some(1),
            cluster: "genOnOff".into(),
            to,
        })
    };
    assert_eq!(actions(Some("2.3.075")), [bind(None)]);
    let group = BindTarget::Group { id: 901 };
    assert_eq!(actions(Some("2.3.014")), [bind(Some(group))]);
    assert_eq!(actions(None), []);
}

/// `ikeaBilresaDouble()`: an arrow command of the BILRESA buttons is a double press, 257 the
/// "off" button; `addIkeaGenScenesCluster()` declares the commands.
#[test]
fn ikea_bilresa_double() {
    let reg = registry();
    for model_id in ["09B9", "09BA"] {
        let def = reg.find(Some(model_id), None).expect(model_id);
        let dev = device(model_id);
        let arrow = |value: u16| {
            msg(
                "genScenes",
                "commandTradfriArrowSingle",
                json!({"value": value, "value2": 0}),
            )
        };
        assert_eq!(
            convert(&reg, &def, &dev, arrow(257)),
            json!({"action": "off_double"})
        );
        assert_eq!(
            convert(&reg, &def, &dev, arrow(256)),
            json!({"action": "on_double"})
        );
        let scenes = def.custom_clusters.iter().find(|c| c.name == "genScenes");
        assert!(scenes.is_some(), "{model_id}");
    }
}

/// `ikeaModernExtend.smartPlugLedEnable()`: the LED switch of the TRETAKT / INSPELNING plugs,
/// written with IKEA's manufacturer code; labelled "Led disable" before firmware 2.4.25.
#[test]
fn ikea_smart_plug_led_enable() {
    let reg = registry();
    let model_id = "TRETAKT Smart plug";
    let def = reg.find(Some(model_id), None).expect(model_id);
    let label = |sw: Option<&str>| {
        let dev = DeviceRecord {
            sw_build_id: sw.map(Into::into),
            ..device(model_id)
        };
        let payload = def.payload(Some(&dev));
        let exposes = payload["exposes"].as_array().unwrap().clone();
        let led = exposes.iter().find(|e| e["name"] == "led_enable").unwrap();
        led["label"].clone()
    };
    assert_eq!(label(Some("2.4.25")), json!("Led enable"));
    assert_eq!(label(Some("2.4.4")), json!("Led disable"));
    assert_eq!(label(None), json!("Led disable"));

    let dev = device(model_id);
    let report = msg(
        "manuSpecificIkeaSmartPlug",
        "attributeReport",
        json!({"1": 1}),
    );
    assert_eq!(
        convert(&reg, &def, &dev, report),
        json!({"led_enable": "TRUE"})
    );
    let r = set_with(
        &reg,
        &def,
        &dev,
        json!({}),
        json!({"led_enable": "FALSE"}),
        "led_enable",
    )
    .unwrap();
    let Action::Zcl(ZclAction::Write {
        attributes,
        manufacturer_code,
        ..
    }) = &r.actions[0]
    else {
        panic!("{:?}", r.actions);
    };
    assert_eq!(attributes, &[("1".to_string(), Some(0x10), json!(0))]);
    assert_eq!(*manufacturer_code, Some(0x117c));
}

/// `ikeaDotsClick({endpointNames: ["1", "2"]})` (E2213 SOMRIG): raw frames of cluster 64639
/// (button at byte 5, action at 6) and `tradfriButton` commands by their endpoint's name.
#[test]
fn ikea_dots_click() {
    let reg = registry();
    let def = reg
        .find(Some("SOMRIG shortcut button"), None)
        .expect("E2213");
    let dev = device("SOMRIG shortcut button");
    let raw = |frame: &[u8]| {
        let msg = ZclMessage {
            raw: frame.to_vec(),
            ..msg("64639", "raw", json!({}))
        };
        convert(&reg, &def, &dev, msg)
    };
    // frame control, manufacturer code, tsn, command, button, action
    assert_eq!(
        raw(&[0x05, 0x7c, 0x11, 1, 1, 2, 3]),
        json!({"action": "2_long_press"})
    );
    assert_eq!(
        raw(&[0x05, 0x7c, 0x11, 1, 1, 1, 9]),
        json!({"action": "1_undefined"})
    );
    let command = |ep: u8, t: &str| {
        let msg = ZclMessage {
            endpoint: ep,
            ..msg("tradfriButton", t, json!({"data": 0}))
        };
        convert(&reg, &def, &dev, msg)
    };
    assert_eq!(
        command(2, "commandAction6"),
        json!({"action": "2_double_press"})
    );
    assert_eq!(
        command(1, "commandAction3"),
        json!({"action": "1_short_release"})
    );
    let exposes = format!("{:?}", def.exposes);
    assert!(exposes.contains("1_initial_press") && exposes.contains("2_double_press"));
}
