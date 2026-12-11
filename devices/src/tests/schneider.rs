//! Schneider Electric's local extends (devices/schneider_electric.ts `schneiderElectricExtend`),
//! ported to `devices/schneider_electric/base/local.rhai`. Expected values follow
//! herdsman-converters 26.125.0.

use serde_json::{Value as Json, json};

use super::*;

fn load(reg: &Registry, model_id: &str) -> (DeviceRecord, Arc<Definition>) {
    let dev = device(model_id);
    let def = reg.find_device(&dev).expect("definition");
    (dev, def)
}

/// `dimmingMode()`: the configure reads wiserControlMode with Schneider's manufacturer code.
#[test]
fn schneider_dimming_mode_read_at_configure() {
    let reg = registry();
    let (_, def) = load(&reg, "NHROTARY/UNIDIM/1");
    let read = ZclAction::read("lightingBallastCfg", ["wiserControlMode"]).manufacturer(0x105e);
    assert!(flat_configure(&def).contains(&Action::Zcl(read)));
}

/// `occupancyConfiguration()`: the ambience light threshold's logarithmic lux scale
/// (`Math.round(10 ** ((value - 1) / 10000))`, `Math.round(10000 * Math.log10(value) + 1)`).
#[test]
fn schneider_ambience_light_threshold_scale() {
    let reg = registry();
    let (dev, def) = load(&reg, "NHMOTION/UNIDIM/1");
    let report = |raw: u32| {
        let m = msg(
            "occupancyConfiguration",
            "attributeReport",
            json!({"ambienceLightThreshold": raw}),
        );
        convert(&reg, &def, &dev, m)
    };
    assert_eq!(report(30001), json!({"ambience_light_threshold": 1000}));
    assert_eq!(report(1), json!({"ambience_light_threshold": 1}));
    let set = |value: Json| {
        let message = json!({ "ambience_light_threshold": value });
        set_with(
            &reg,
            &def,
            &dev,
            json!({}),
            message,
            "ambience_light_threshold",
        )
    };
    let r = set(json!(1000)).expect("set");
    let (cluster, (attribute, _, value), _) = write_of(&r.actions[0]);
    assert_eq!(
        (cluster, attribute.as_str(), value),
        (
            "occupancyConfiguration",
            "ambienceLightThreshold",
            &json!(30001)
        )
    );
    assert_eq!(r.state, data(json!({"ambience_light_threshold": 1000})));
    let e = format!("{:#}", set(json!("dark")).expect_err("an error"));
    assert!(
        e.contains("'ambience_light_threshold' is not a number, got string (dark)"),
        "{e}"
    );
    let read = ZclAction::read("occupancyConfiguration", ["ambienceLightThreshold"]);
    assert!(flat_configure(&def).contains(&Action::Zcl(read)));
}

/// `visaWiserCurtain(["l1"])`: position and transition time through genLevelCtrl.
#[test]
fn schneider_visa_curtain() {
    let reg = registry();
    let dev = with_endpoints(device("E8331SCN200ZB"), &[(10, &[0x0006, 0x0008], &[])]);
    let def = reg.find_device(&dev).expect("E8331SCN200ZB");
    let report = |tsn: u8, data: Json| {
        convert(
            &reg,
            &def,
            &dev,
            cmd("genLevelCtrl", "attributeReport", 10, tsn, data),
        )
    };
    // mapNumberRange(128, 0, 255, 0, 100) = 50.2, rounded
    assert_eq!(
        report(1, json!({"onOffTransitionTime": 25, "currentLevel": 128})),
        json!({"transition_l1": 2.5, "position_l1": 50})
    );
    // `Number(undefined) / 10` is NaN, published as null
    assert_eq!(
        report(2, json!({"currentLevel": 255})),
        json!({"transition_l1": null, "position_l1": 100})
    );
    let set = |key: &str, value: Json| {
        set_routed(&reg, &def, &dev, None, key, value)
            .expect("set")
            .0
    };
    let commands = |actions: Vec<Action>| -> Vec<(String, u8, Vec<u8>)> {
        actions
            .iter()
            .map(|a| {
                let (c, id, p) = command_of(a);
                (c.to_string(), id, p.to_vec())
            })
            .collect()
    };
    // level Math.round(127.5) = 128, transtime 0, optionsMask 0, optionsOverride 0
    assert_eq!(
        commands(set("position_l1", json!(50))),
        [("genLevelCtrl".into(), 0x04, vec![128, 0, 0, 0, 0])]
    );
    assert_eq!(
        commands(set("state_l1", json!("STOP"))),
        [("genLevelCtrl".into(), 0x03, vec![0, 0])]
    );
    assert_eq!(
        commands(set("state_l1", json!("OPEN"))),
        [("genOnOff".into(), 0x01, vec![])]
    );
    assert!(set("state_l1", json!("HALF")).is_empty());
    let actions = set("transition_l1", json!(2));
    let (cluster, (attribute, _, value), _) = write_of(&actions[0]);
    assert_eq!(
        (cluster, attribute.as_str(), value),
        ("genLevelCtrl", "onOffTransitionTime", &json!(20))
    );
}

/// `visaKeyEventNotification(key)`: a report of `key<N>EventNotification` is `scene_<N>`.
#[test]
fn schneider_visa_key_events() {
    let reg = registry();
    let (dev, def) = load(&reg, "E8334RWMZB");
    let m = msg(
        "visaConfiguration",
        "attributeReport",
        json!({"key3EventNotification": 1}),
    );
    assert_eq!(convert(&reg, &def, &dev, m), json!({"action": "scene_3"}));
}

#[test]
fn schneider_wiser_device_info() {
    let reg = registry();
    let (dev, def) = load(&reg, "iTRV");
    let info = |s: &str| {
        let m = msg(
            "wiserDeviceInfo",
            "attributeReport",
            json!({ "deviceInfo": s }),
        );
        convert(&reg, &def, &dev, m)
    };
    assert_eq!(
        info("ALG,1,2,215,203,5,6,7,8,9,42"),
        json!({"ALG": "1,2,215,203,5,6,7,8,9,42", "occupied_heating_setpoint": 21.5,
               "local_temperature": 20.3, "pi_heating_demand": 42})
    );
    // adc[5] is missing: NaN, published as null
    assert_eq!(
        info("ADC,1,2,215,4,2150"),
        json!({"ADC": "1,2,215,4,2150", "occupied_heating_setpoint": null, "local_temperature": 0.4})
    );
    assert_eq!(info("UI,BoostDown"), json!({"boost": "Down"}));
    assert_eq!(info("MOT,closing"), json!({"MOT": "closing"}));
    assert_eq!(info("MOT"), json!({}));
}

#[test]
fn schneider_fan_on_keypad_lockout_and_heating_demand() {
    let reg = registry();
    let (dev, def) = load(&reg, "CHFAN/SWITCH/1");
    let r = set_with(
        &reg,
        &def,
        &dev,
        json!({}),
        json!({"fan_mode": "ON"}),
        "fan_mode",
    )
    .unwrap();
    assert_eq!(
        write_of(&r.actions[0]),
        ("hvacFanCtrl", &("fanMode".into(), None, json!(1)), None)
    );
    assert_eq!(
        Json::Object(r.state),
        json!({"fan_mode": "low", "fan_state": "ON"})
    );

    let (dev, def) = load(&reg, "S520619");
    let key = "keypad_lockout";
    let r = set_with(&reg, &def, &dev, json!({}), json!({ key: "lock2" }), key).unwrap();
    assert_eq!(
        write_of(&r.actions[0]),
        (
            "hvacUserInterfaceCfg",
            &("keypadLockout".into(), Some(0x30), json!(2)),
            None
        )
    );
    assert!(
        matches!(r.actions[1], Action::Zcl(ZclAction::SaveAttributes { .. })),
        "{:?}",
        r.actions[1]
    );
    assert_eq!(Json::Object(r.state), json!({ key: "lock2" }));
    let demand = |v: u8| {
        msg(
            "hvacThermostat",
            "attributeReport",
            json!({ "pIHeatingDemand": v }),
        )
    };
    assert_eq!(
        convert(&reg, &def, &dev, demand(12)),
        json!({"pi_heating_demand": 5, "running_state": "heat"})
    );
    assert_eq!(
        convert(&reg, &def, &dev, demand(3)),
        json!({"pi_heating_demand": 1, "running_state": "idle"})
    );
}
