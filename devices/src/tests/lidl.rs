use serde_json::{Value as Json, json};

use super::*;

#[test]
fn hg08007_light() {
    let reg = registry();
    let def = reg
        .find(Some("TS0505B"), Some("_TZ3210_zbabx9wh"))
        .expect("HG08007");
    let payload = def.payload(None);
    assert_eq!(
        names(&payload["exposes"]),
        [
            "light",
            "effect",
            "do_not_disturb",
            "color_power_on_behavior",
            "linkquality"
        ]
    );
    assert_eq!(
        names(&payload["options"]),
        ["transition", "color_sync", "state_action"]
    );
    let light: Vec<&str> = payload["exposes"][0]["features"]
        .as_array()
        .unwrap()
        .iter()
        .map(|f| f["name"].as_str().unwrap())
        .collect();
    assert_eq!(light, ["state", "brightness", "color_temp", "color_xy"]);

    let mut dev = tuya_device("TS0505B", "_TZ3210_zbabx9wh");
    dev.endpoint_mut(1).cache_attributes(
        "lightingColorCtrl",
        &data(json!({"colorTempPhysicalMin": 153, "colorTempPhysicalMax": 370})),
    );
    let set = |state: Json, message: Json, key: &str| {
        set_with(&reg, &def, &dev, state, message, key).unwrap()
    };

    // TS0505B fix: transition 0 is sent as 0.1 s and the state is read after the transition
    let r = set(
        json!({"state": "OFF"}),
        json!({"state": "ON", "brightness": 100}),
        "state",
    );
    assert_eq!(
        command_of(&r.actions[0]),
        ("genLevelCtrl", 0x04, &[100u8, 1, 0, 0, 0][..])
    );
    assert!(matches!(&r.actions[1], Action::Delayed { ms: 200, .. }));
    assert_eq!(
        Json::Object(r.state),
        json!({"brightness": 100, "state": "ON"})
    );
    let r = set(
        json!({"state": "ON", "brightness": 100}),
        json!({"state": "OFF"}),
        "state",
    );
    assert_eq!(command_of(&r.actions[0]), ("genOnOff", 0x00, &[][..]));
    assert_eq!(r.actions.len(), 1);
    // off with transition: moveToLevelWithOnOff 0, the next on restores the brightness
    let r = set(
        json!({"state": "ON", "brightness": 80}),
        json!({"state": "OFF", "transition": 2}),
        "state",
    );
    assert_eq!(
        command_of(&r.actions[0]),
        ("genLevelCtrl", 0x04, &[0u8, 20, 0, 0, 0][..])
    );
    // ... after reading onLevel, here unsupported (the light's endpoint remembers that)
    let state = json!({"state": "OFF", "brightness": 0});
    let r = set(state.clone(), json!({"state": "ON"}), "state");
    assert!(matches!(&r.actions[0], Action::ReadThen(r) if r.on_failure == ReadFailure::Continue));
    assert!(matches!(&r.actions[1], Action::Delayed { ms: 200, .. }));
    let r = continue_with(&reg, &def, &dev, state, &r.actions[0], json!({})).unwrap();
    assert_eq!(
        r.actions[0],
        Action::set_device_field(
            DeviceField::EntityMeta {
                endpoint: 1,
                key: "onLevelSupported".into()
            },
            false
        )
    );
    assert_eq!(
        command_of(&r.actions[1]),
        ("genLevelCtrl", 0x04, &[80u8, 1, 0, 0, 0][..])
    );
    assert_eq!(
        Json::Object(r.state),
        json!({"brightness": 80, "state": "ON"})
    );

    let r = set(json!({}), json!({"color": {"hex": "#FF0000"}}), "color");
    let (_, id, p) = command_of(&r.actions[0]);
    assert_eq!(
        (
            id,
            u16::from_le_bytes([p[0], p[1]]),
            u16::from_le_bytes([p[2], p[3]])
        ),
        (0x07, 45914, 19615)
    );
    assert_eq!(
        Json::Object(r.state),
        json!({"color_mode": "xy", "color": {"x": 0.7006, "y": 0.2993}})
    );
    // color temperature preset, clamped to the physical range
    let r = set(
        json!({"color": {"x": 0.3, "y": 0.3}}),
        json!({"color_temp": "warm"}),
        "color_temp",
    );
    assert_eq!(
        command_of(&r.actions[0]),
        ("lightingColorCtrl", 0x0a, &[0x72u8, 0x01, 0, 0, 0, 0][..])
    );
    assert_eq!(r.state["color_temp"], json!(370));
    assert_eq!(r.state["color_mode"], json!("color_temp"));

    let r = set(json!({}), json!({"effect": "colorloop"}), "effect");
    assert_eq!(
        command_of(&r.actions[0]),
        ("lightingColorCtrl", 0x01, &[1u8, 17, 0, 0][..])
    );
    let r = set(json!({}), json!({"effect": "breathe"}), "effect");
    assert_eq!(
        command_of(&r.actions[0]),
        ("genIdentify", 0x40, &[1u8, 0][..])
    );
    let r = set(json!({}), json!({"do_not_disturb": true}), "do_not_disturb");
    assert_eq!(
        command_of(&r.actions[0]),
        ("lightingColorCtrl", 0xfa, &[1u8][..])
    );
    let r = set(
        json!({}),
        json!({"color_power_on_behavior": "previous"}),
        "color_power_on_behavior",
    );
    assert_eq!(command_of(&r.actions[0]).2[..2], [0x00, 0x01]);

    // reports
    let out = convert(
        &reg,
        &def,
        &dev,
        msg(
            "lightingColorCtrl",
            "attributeReport",
            json!({"currentX": 45914, "currentY": 19615, "colorMode": 1}),
        ),
    );
    assert_eq!(
        out,
        json!({"color_mode": "xy", "color": {"x": 0.7006, "y": 0.2993}})
    );
    assert_eq!(
        convert(
            &reg,
            &def,
            &dev,
            msg(
                "genLevelCtrl",
                "attributeReport",
                json!({"currentLevel": 42})
            )
        ),
        json!({"brightness": 42})
    );
}
