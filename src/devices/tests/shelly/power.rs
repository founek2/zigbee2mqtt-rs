//! Power strip, 0-10 V dimmer and energy meter.

use serde_json::{Value as Json, json};

use super::*;

#[test]
fn shelly_power_strip_sockets_and_rpc_settings() {
    let reg = registry();
    let dev = with_endpoints(
        shelly_device("Power Strip", "0x8c65a3fffe000107"),
        &[
            (1, &[0, 3, 4, 5, 6, 2820, 1794], &[]),
            (2, &[4, 5, 6, 2820, 1794], &[]),
            (3, &[4, 5, 6, 2820, 1794], &[]),
            (4, &[4, 5, 6, 2820, 1794], &[]),
            (239, &[64513, 64514], &[]),
        ],
    );
    let def = reg.find_device(&dev).expect("S4PL-00416EU");
    assert_eq!(
        convert(
            &reg,
            &def,
            &dev,
            cmd(
                "seMetering",
                "attributeReport",
                3,
                1,
                json!({"currentSummDelivered": 5})
            )
        ),
        json!({"energy_3": 5})
    );
    let (actions, state) = set_routed(
        &reg,
        &def,
        &dev,
        None,
        "power_on_behavior_3",
        json!("previous"),
    )
    .unwrap();
    assert_eq!(
        rpc_message(&actions)["params"],
        json!({"id": 2, "config": {"initial_state": "restore_last"}})
    );
    assert_eq!(
        Json::Object(state),
        json!({"power_on_behavior_3": "previous"})
    );
    let (actions, state) = set_routed(
        &reg,
        &def,
        &dev,
        None,
        "led_night_mode",
        json!({"enable": true, "brightness": 20, "from": "22:00", "until": "06:30"}),
    )
    .unwrap();
    assert_eq!(
        rpc_message(&actions),
        json!({"id": 1, "method": "POWERSTRIP_UI.SetConfig", "params": {"config": {"leds": {"night_mode": {
            "enable": true, "brightness": 20, "active_between": ["22:00", "06:30"]}}}}})
    );
    assert!(state.is_empty());
    let e = set_routed(
        &reg,
        &def,
        &dev,
        None,
        "led_night_mode",
        json!({"from": "24:00", "until": "06:30"}),
    )
    .unwrap_err();
    assert_eq!(e.to_string(), "Invalid time \"24:00\"");
    let (actions, _) = set_routed(
        &reg,
        &def,
        &dev,
        None,
        "led_colors",
        json!({"on_r": 100, "on_brightness": 50}),
    )
    .unwrap();
    assert_eq!(
        rpc_message(&actions)["params"]["config"]["leds"]["colors"]["switch:0"],
        json!({"on": {"rgb": [100, 0, 0], "brightness": 50}, "off": {"rgb": [0, 0, 0], "brightness": 0}})
    );
    // forced reporting changes are sent as they are, per endpoint with the cluster
    let configure = flat_configure(&def);
    assert!(
        configure.contains(&Action::Zcl(ZclAction::ConfigureReporting {
            endpoint: None,
            cluster: "haElectricalMeasurement".into(),
            attribute: "activePower".into(),
            min: 10,
            max: 65000,
            change: json!(6),
        }))
    );
    assert!(def.configure.iter().any(|a| matches!(
        a,
        Action::ForEachEndpoint { endpoints: EndpointSelector::InputCluster(c), .. } if c == "seMetering"
    )));
}

#[test]
fn shelly_dimmer_0_10v_commands_per_endpoint() {
    let reg = registry();
    let dev = shelly_device("Dimmer 0-1/10", "0x8c65a3fffe000108");
    let def = reg.find_device(&dev).expect("S4DM-0010WW");
    let dev = with_endpoints(
        dev,
        &[
            (1, &[0, 3, 4, 5, 6, 8, 2820, 1794], &[]),
            (2, &[], &[6]),
            (3, &[], &[6]),
            (4, &[], &[6, 8, 258]),
            (239, &[64513, 64514], &[]),
        ],
    );
    assert_eq!(
        convert(
            &reg,
            &def,
            &dev,
            cmd("genOnOff", "commandToggle", 3, 1, json!({}))
        ),
        json!({"action": "toggle_3"})
    );
    assert_eq!(
        convert(
            &reg,
            &def,
            &dev,
            cmd("closuresWindowCovering", "commandUpOpen", 4, 2, json!({}))
        ),
        json!({"action": "open_4"})
    );
    assert_eq!(
        convert(
            &reg,
            &def,
            &dev,
            cmd(
                "genLevelCtrl",
                "commandStep",
                4,
                3,
                json!({"stepmode": 0, "stepsize": 10, "transtime": 0})
            )
        )["action"],
        "brightness_step_up_4"
    );
    // like zigbee2mqtt: the light's reports carry the endpoint name, skipped properties do not
    assert_eq!(
        convert(
            &reg,
            &def,
            &dev,
            cmd(
                "genLevelCtrl",
                "attributeReport",
                1,
                4,
                json!({"currentLevel": 100})
            )
        ),
        json!({"brightness_1": 100})
    );
    assert_eq!(
        convert(
            &reg,
            &def,
            &dev,
            cmd(
                "haElectricalMeasurement",
                "attributeReport",
                1,
                5,
                json!({"activePower": 7})
            )
        ),
        json!({"power": 7})
    );
}

#[test]
fn shelly_em_contactor_and_channels() {
    let reg = registry();
    let dev = shelly_device("EM", "0x8c65a3fffe000109");
    let def = reg.find_device(&dev).expect("S4EM-002CXCEU");
    assert_eq!(
        convert(
            &reg,
            &def,
            &dev,
            cmd("genOnOff", "attributeReport", 1, 1, json!({"onOff": 1}))
        ),
        json!({"state_1": "ON"})
    );
    let dev = with_endpoints(
        dev,
        &[
            (1, &[6], &[]),
            (2, &[2820, 1794], &[]),
            (3, &[2820, 1794], &[]),
        ],
    );
    let (actions, state) = set_routed(&reg, &def, &dev, None, "state_1", json!("ON")).unwrap();
    assert_eq!(zcl_endpoint(&actions[0]), Some(1));
    assert_eq!(Json::Object(state), json!({"state_1": "ON"}));
}
