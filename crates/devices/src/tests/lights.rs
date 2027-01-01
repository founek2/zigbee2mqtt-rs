//! Vendor variants of `m.light()`: Gledopto, LEDVANCE / OSRAM, Müller Licht.

use serde_json::{Value as Json, json};

use super::*;

fn transtime(p: &[u8], at: usize) -> u16 {
    u16::from_le_bytes([p[at], p[at + 1]])
}

#[test]
fn gledopto_light_stretches_transitions_and_turns_on_first() {
    let reg = registry();
    let def = reg.find(Some("GL-S-007ZS"), None).expect("GL-S-007ZS");
    let dev = device("GL-S-007ZS");
    let set = |state: Json, message: Json, key: &str| {
        set_with(&reg, &def, &dev, state, message, key).unwrap()
    };

    // gledopto_light_onoff_brightness: On, `await utils.sleep(1000)`, moveToLevelWithOnOff
    // with the transition ×3.3 (1 s → 33 tenths)
    let r = set(
        json!({"state": "OFF"}),
        json!({"state": "ON", "brightness": 100, "transition": 1}),
        "state",
    );
    assert_eq!(command_of(&r.actions[0]), ("genOnOff", 0x01, &[][..]));
    assert_eq!(r.actions[1], Action::Wait { ms: 1000 });
    let (cluster, id, p) = command_of(&r.actions[2]);
    assert_eq!(
        (cluster, id, p[0], transtime(p, 1)),
        ("genLevelCtrl", 0x04, 100, 33)
    );

    // a color without transition gets 0.4 s (CCT to RGB), reports ON and the matching
    // color temperature
    let r = set(json!({}), json!({"color": {"x": 0.3, "y": 0.3}}), "color");
    let (cluster, id, p) = command_of(&r.actions[0]);
    assert_eq!(
        (cluster, id, transtime(p, 4)),
        ("lightingColorCtrl", 0x07, 4)
    );
    assert_eq!(r.state["state"], json!("ON"));
    assert!(r.state["color_temp"].is_number(), "{:?}", r.state);

    // a color temperature reports ON and the matching color
    let r = set(json!({}), json!({"color_temp": 300}), "color_temp");
    assert_eq!(r.state["state"], json!("ON"));
    assert!(r.state["color"]["x"].is_number(), "{:?}", r.state);
}

#[test]
fn ledvance_light_commands() {
    let reg = registry();
    let def = reg
        .find(Some("Undercabinet TW Z3"), None)
        .expect("4058075173989");
    let dev = device("Undercabinet TW Z3");
    let set =
        |message: Json, key: &str| set_with(&reg, &def, &dev, json!({}), message, key).unwrap();

    // set_transition: half seconds in tenths (2.3 s → 2.5 s), 0.1 s up to a second
    for (value, tenths) in [(2.3, 25), (0.5, 1)] {
        let r = set(json!({"set_transition": value}), "set_transition");
        let Action::Zcl(ZclAction::Write {
            cluster,
            attributes,
            ..
        }) = &r.actions[0]
        else {
            panic!("write expected: {:?}", r.actions);
        };
        assert_eq!(cluster, "genLevelCtrl");
        let values: Vec<_> = attributes
            .iter()
            .map(|(a, _, v)| (a.as_str(), v.clone()))
            .collect();
        assert_eq!(values, [("18", json!(tenths)), ("19", json!(tenths))]);
        assert!(r.state.is_empty());
    }

    // remember_state: OSRAM save (0x01) / reset (0x02) with the OSRAM manufacturer code
    for (value, id) in [(true, 0x01), (false, 0x02)] {
        let r = set(json!({"remember_state": value}), "remember_state");
        let Action::Zcl(ZclAction::Command(ZclCommand {
            cluster,
            command,
            manufacturer_code,
            ..
        })) = &r.actions[0]
        else {
            panic!("command expected: {:?}", r.actions);
        };
        assert_eq!(
            (cluster.as_str(), command, *manufacturer_code),
            ("manuSpecificOsram", &CommandKey::Id(id), Some(0x110c))
        );
    }

    // addmanuSpecificOsramCluster: the commands herdsman's cluster names
    let osram = def
        .custom_clusters
        .iter()
        .find(|c| c.name == "manuSpecificOsram")
        .expect("manuSpecificOsram");
    let ids = |list: &[protocol::zcl::Command]| {
        list.iter()
            .map(|c| (c.name.clone(), c.id))
            .collect::<Vec<_>>()
    };
    assert_eq!(
        ids(&osram.commands),
        [
            ("saveStartupParams".into(), 0x01),
            ("resetStartupParams".into(), 0x02),
            ("setPowerOnState".into(), 0x0c)
        ]
    );
    assert_eq!(
        ids(&osram.commands_response),
        [("saveStartupParamsRsp".into(), 0x00)]
    );
}

/// `m.light()` without arguments plus the tint converters: `muller_licht_light()` (404001).
#[test]
fn muller_licht_light_without_arguments() {
    let reg = registry();
    let dev = DeviceRecord {
        manuf_name: Some("MLI".into()),
        ..device("ZBT-DimmableLight")
    };
    let def = reg.find_device(&dev).expect("404001");
    assert_eq!(def.model, "404001");
    let r = set_with(
        &reg,
        &def,
        &dev,
        json!({}),
        json!({"tint_scene": 3}),
        "tint_scene",
    )
    .unwrap();
    assert!(
        matches!(&r.actions[0], Action::Zcl(ZclAction::Write { cluster, .. }) if cluster == "genBasic")
    );
}

#[test]
fn muller_licht_tint_scene() {
    let reg = registry();
    let def = reg
        .find(Some("ZBT-CCTLight-GU100000"), None)
        .expect("404024");
    let dev = device("ZBT-CCTLight-GU100000");
    let r = set_with(
        &reg,
        &def,
        &dev,
        json!({}),
        json!({"tint_scene": 3}),
        "tint_scene",
    )
    .unwrap();
    let Action::Zcl(ZclAction::Write {
        cluster,
        attributes,
        manufacturer_code,
        ..
    }) = &r.actions[0]
    else {
        panic!("write expected: {:?}", r.actions);
    };
    assert_eq!(cluster, "genBasic");
    assert_eq!(attributes[0].0, "16389");
    assert_eq!(attributes[0].2, json!(3));
    assert_eq!(*manufacturer_code, Some(0x121b));
    assert!(r.state.is_empty());
}

/// The commands are encoded from herdsman's parameter tables, `optionsMask` / `optionsOverride`
/// included (Hue LCT015: enhanced hue).
#[test]
fn light_commands_carry_their_parameters() {
    let reg = registry();
    let def = reg.find(Some("LCT015"), None).expect("LCT015");
    let dev = device("LCT015");
    let cases = [
        (
            json!({"color": {"x": 0.5, "y": 0.25}, "transition": 2}),
            "color",
            ("lightingColorCtrl", 7, &[0, 128, 0, 64, 20, 0, 0, 0][..]),
        ),
        (
            json!({"color": {"hue": 120, "saturation": 50}}),
            "color",
            ("lightingColorCtrl", 67, &[85, 85, 127, 0, 0, 0, 0]),
        ),
        (
            json!({"color_temp_move": "stop"}),
            "color_temp_move",
            ("lightingColorCtrl", 75, &[0, 1, 0, 153, 0, 114, 1, 0, 0]),
        ),
        (
            json!({"color_temp_step": -40, "transition": 1}),
            "color_temp_step",
            (
                "lightingColorCtrl",
                76,
                &[3, 40, 0, 10, 0, 0, 0, 88, 2, 0, 0],
            ),
        ),
        (
            json!({"brightness_step_onoff": -20, "transition": 1}),
            "brightness_step_onoff",
            ("genLevelCtrl", 6, &[1, 20, 10, 0, 0, 0]),
        ),
    ];
    for (message, key, expected) in cases {
        let r = set_with(&reg, &def, &dev, json!({"state": "ON"}), message, key).unwrap();
        assert_eq!(command_of(&r.actions[0]), expected, "{key}");
    }
}

/// `meta.omitOptionalLevelAndColorParams` (Paul Neuhaus NLG-CCT light): level and color
/// commands without `optionsMask` / `optionsOverride`.
#[test]
fn omit_optional_level_and_color_params() {
    use protocol::zcl::specific::gen_level_ctrl::MoveToLevelWithOnOff;
    let reg = registry();
    let def = reg
        .find(Some("NLG-CCT light"), None)
        .expect("NLG-CCT light");
    let dev = device("NLG-CCT light");
    let r = set_with(
        &reg,
        &def,
        &dev,
        json!({}),
        json!({"brightness": 100}),
        "brightness",
    )
    .unwrap();
    assert_eq!(
        r.actions,
        [converters::cluster_command(MoveToLevelWithOnOff {
            level: 100,
            transtime: 0,
            ..Default::default()
        })]
    );
}

/// herdsman's legacy light converters in a script: they read the definition's meta from their
/// options (`supportsHueAndSaturation` sends hue and saturation, else the color goes as XY) and
/// send what `m.light()` sends (the LCT015 frames above; hue and saturation without
/// `supportsEnhancedHue` are herdsman's `moveToHueAndSaturation`, hue `round(120 * 254 / 360)`).
#[test]
fn legacy_light_converters_in_scripts() {
    let script = r#"
        device(#{ zigbee_model: ["HSV1"], model: "HSV1", vendor: "Acme", description: "Light",
            from_zigbee: [fz::on_off(), fz::brightness(), fz::color_colortemp()],
            to_zigbee: [tz::light_onoff_brightness(), tz::light_brightness_step(),
                tz::light_color(#{ supports_hue_and_saturation: true }), tz::light_colortemp_step(),
                tz::light_colortemp_move(), tz::light_color_mode(), tz::effect()],
        });
        device(#{ zigbee_model: ["XY1"], model: "XY1", vendor: "Acme", description: "Light",
            to_zigbee: [tz::light_color_colortemp(), tz::light_hue_saturation_step(),
                tz::light_hue_saturation_move(), tz::light_colortemp_startup(),
                tz::light_color_options(), tz::light_colortemp()],
        });
    "#;
    let dir = scripts_dir("legacy-lights", &[("acme/lights.rhai", script)]);
    let reg = Registry::load_dir(&dir).unwrap();
    let command = |model: &str, message: Json, key: &str| {
        let def = reg.find(Some(model), None).expect(model);
        let r = set_with(
            &reg,
            &def,
            &device(model),
            json!({"state": "ON"}),
            message,
            key,
        )
        .unwrap();
        let (cluster, id, payload) = command_of(&r.actions[0]);
        (cluster.to_string(), id, payload.to_vec())
    };
    let hsv = json!({"color": {"hue": 120, "saturation": 50}});
    assert_eq!(
        command("HSV1", hsv.clone(), "color"),
        ("lightingColorCtrl".into(), 6, vec![85, 127, 0, 0, 0, 0])
    );
    assert_eq!(command("XY1", hsv, "color").1, 7, "moveToColor");
    assert_eq!(
        command(
            "HSV1",
            json!({"brightness_step_onoff": -20, "transition": 1}),
            "brightness_step_onoff"
        ),
        ("genLevelCtrl".into(), 6, vec![1, 20, 10, 0, 0, 0])
    );
    assert_eq!(
        command(
            "HSV1",
            json!({"color_temp_step": -40, "transition": 1}),
            "color_temp_step"
        ),
        (
            "lightingColorCtrl".into(),
            76,
            vec![3, 40, 0, 10, 0, 0, 0, 88, 2, 0, 0]
        )
    );
    let _ = std::fs::remove_dir_all(&dir);
}

/// Control4's `vibrantLight` (hc 26.139.0): genLevelCtrl on a 0-100 scale, the state on
/// zigbee2mqtt's 0-254; a plain ON keeps the previous brightness. Herdsman's commands and state
/// for the same messages, run through node.
#[test]
fn control4_vibrant_brightness_scale() {
    let reg = registry();
    let dev = device("C4-VB-FTW-A19");
    let def = def_of(&reg, &dev, "VB-FTW-A19");
    let set = |state: serde_json::Value, message: serde_json::Value| {
        let key = message.as_object().unwrap().keys().next().unwrap().clone();
        let r = set_with(&reg, &def, &dev, state, message, &key).unwrap();
        let commands: Vec<(String, u8, Vec<u8>)> = r
            .actions
            .iter()
            .map(command_of)
            .map(|(c, id, p)| (c.to_string(), id, p.to_vec()))
            .collect();
        (commands, serde_json::Value::Object(r.state))
    };
    let level = |l: u8| ("genLevelCtrl".to_string(), 4, vec![l, 0, 0, 0, 0]);
    let check = |(commands, state): (Vec<(String, u8, Vec<u8>)>, Json),
                 expected: (String, u8, Vec<u8>),
                 expected_state: Json| {
        assert_eq!(commands, [expected]);
        assert_eq!(state, expected_state);
    };
    check(
        set(json!({}), json!({"brightness": 254})),
        level(100),
        json!({"brightness": 254, "state": "ON"}),
    );
    check(
        set(
            json!({"state": "OFF", "brightness": 127}),
            json!({"state": "ON"}),
        ),
        level(50),
        json!({"brightness": 127, "state": "ON"}),
    );
    check(
        set(
            json!({"state": "OFF", "brightness": 50}),
            json!({"state": "TOGGLE"}),
        ),
        level(20),
        json!({"brightness": 51, "state": "ON"}),
    );
    check(
        set(json!({}), json!({"brightness_percent": 50})),
        level(50),
        json!({"brightness": 127, "state": "ON"}),
    );
    check(
        set(
            json!({"state": "ON", "brightness": 200}),
            json!({"state": "OFF"}),
        ),
        ("genOnOff".to_string(), 0, vec![]),
        json!({"state": "OFF"}),
    );
    let report = msg(
        "genLevelCtrl",
        "attributeReport",
        json!({"currentLevel": 50}),
    );
    assert_eq!(
        convert(&reg, &def, &dev, report),
        json!({"brightness": 127})
    );
}

/// `utils.getTransition`: `utils.toNumber` (`parseFloat`) of the transition, times 10, written
/// with Node's `writeUInt16LE` (a fraction is cut off, a time out of range is its `RangeError`).
#[test]
fn transitions_are_read_like_herdsman() {
    let reg = registry();
    let def = reg
        .find(Some("Undercabinet TW Z3"), None)
        .expect("4058075173989");
    let dev = device("Undercabinet TW Z3");
    let set = |transition: Json| {
        let message = json!({"brightness": 100, "transition": transition});
        set_with(&reg, &def, &dev, json!({}), message, "brightness")
    };
    let time = |transition: Json| {
        let r = set(transition).unwrap();
        let (cluster, _, p) = command_of(&r.actions[0]);
        assert_eq!(cluster, "genLevelCtrl");
        transtime(p, 1)
    };
    assert_eq!(time(json!("1.5s")), 15);
    assert_eq!(time(json!(1.55)), 15);
    assert_eq!(time(json!("2")), 20);
    let error = |transition: Json| format!("{:#}", set(transition).unwrap_err());
    assert_eq!(
        error(json!("fast")),
        "'transition' is not a number, got string (fast)"
    );
    assert!(
        error(json!(7000)).contains("It must be >= 0 and <= 65535. Received 70000"),
        "{}",
        error(json!(7000))
    );
}
