//! Shelly BLU sensors, buttons and remotes.

use serde_json::{Value as Json, json};

use super::*;

#[test]
fn shelly_blu_door_window_handle_position() {
    let reg = registry();
    let def = reg
        .find(Some("BLU DoorWindow ZB"), Some("Shelly"))
        .expect("SBDW-103C");
    assert_eq!(def.model, "SBDW-103C");
    let dev = shelly_device("BLU DoorWindow ZB", "0x8c65a3fffe000001");
    for (status, contact, position, low) in [
        (0, true, "closed", false),
        (1, false, "tilted", false),
        (3, false, "open", false),
        (8, true, "closed", true),
    ] {
        assert_eq!(
            convert(
                &reg,
                &def,
                &dev,
                msg(
                    "ssIasZone",
                    "commandStatusChangeNotification",
                    json!({"zonestatus": status})
                )
            ),
            json!({"contact": contact, "handle_position": position, "battery_low": low}),
            "zone status {status}"
        );
    }
    // attribute reports use the attribute name
    assert_eq!(
        convert(
            &reg,
            &def,
            &dev,
            msg("ssIasZone", "readResponse", json!({"zoneStatus": 1}))
        )["handle_position"],
        "tilted"
    );
    // light level on the custom cluster
    assert_eq!(def.clusters().cluster_name(0xfc21), "shellyLightLevel");
    assert_eq!(
        convert(
            &reg,
            &def,
            &dev,
            msg(
                "shellyLightLevel",
                "attributeReport",
                json!({"lightLevel": 1, "darkThreshold": 50})
            )
        ),
        json!({"light_level": "twilight", "dark_threshold": 50})
    );
}

#[test]
fn shelly_blu_motion_and_flood() {
    let reg = registry();
    let def = reg
        .find(Some("BLU Motion ZB"), Some("Shelly"))
        .expect("SBMO-103Z");
    let dev = shelly_device("BLU Motion ZB", "0x8c65a3fffe000002");
    assert_eq!(
        convert(
            &reg,
            &def,
            &dev,
            msg(
                "ssIasZone",
                "commandStatusChangeNotification",
                json!({"zonestatus": 1})
            )
        ),
        json!({"occupancy": true, "battery_low": false})
    );
    assert_eq!(
        convert(
            &reg,
            &def,
            &dev,
            msg(
                "ssIasZone",
                "readResponse",
                json!({"currentZoneSensitivityLevel": 2})
            )
        ),
        json!({"motion_sensitivity": "medium"})
    );
    let r = set_with(
        &reg,
        &def,
        &dev,
        json!({}),
        json!({"motion_sensitivity": "high"}),
        "motion_sensitivity",
    )
    .unwrap();
    assert!(
        matches!(&r.actions[0], Action::Zcl(ZclAction::Write { cluster, attributes, .. })
            if cluster == "ssIasZone" && attributes[0].0 == "currentZoneSensitivityLevel" && attributes[0].2 == json!(3)),
        "{:?}",
        r.actions
    );

    let flood = reg.find(Some("Flood S"), Some("Shelly")).expect("Flood S");
    assert_eq!(
        (flood.model.as_str(), flood.description.as_str()),
        ("S4SN-0071Z", "Flood S Gen 4")
    );
    let dev = shelly_device("Flood S", "0x8c65a3fffe000003");
    // alarm_1 + trouble (bit 6)
    assert_eq!(
        convert(
            &reg,
            &flood,
            &dev,
            msg(
                "ssIasZone",
                "commandStatusChangeNotification",
                json!({"zonestatus": 0b100_0001})
            )
        ),
        json!({"water_leak": true, "tamper": false, "battery_low": false, "trouble": true})
    );
    // percentageReportingConfig: false -> the battery is read, not configured for reporting
    assert!(!flood.configure.iter().any(|a| matches!(a, Action::Zcl(ZclAction::ConfigureReporting { attribute, .. }) if attribute == "batteryPercentageRemaining")));
}

#[test]
fn shelly_blu_buttons() {
    let reg = registry();
    let def = reg
        .find(Some("BLU Button Tough 1 ZB"), Some("Shelly"))
        .expect("SBBT-102C");
    let dev = shelly_device("BLU Button Tough 1 ZB", "0x8c65a3fffe000004");
    let action = |m: ZclMessage| convert(&reg, &def, &dev, m);
    assert_eq!(
        action(cmd("genOnOff", "commandToggle", 2, 10, json!({}))),
        json!({"action": "double"})
    );
    // the same transaction again (a retransmission) is ignored, like herdsman
    assert_eq!(
        action(cmd("genOnOff", "commandToggle", 2, 10, json!({}))),
        json!({})
    );
    assert_eq!(
        action(cmd(
            "genScenes",
            "commandRecall",
            3,
            11,
            json!({"groupid": 0, "sceneid": 1})
        )),
        json!({"action": "triple_long"})
    );

    let def = reg
        .find(Some("BLU Wall Switch 4 ZB"), None)
        .expect("SBBT-004CEU");
    assert_eq!(def.model, "SBBT-004CEU");
    let dev = shelly_device("BLU Wall Switch 4 ZB", "0x8c65a3fffe000005");
    let action = |m: ZclMessage| convert(&reg, &def, &dev, m);
    assert_eq!(
        action(cmd("genOnOff", "commandOff", 1, 1, json!({}))),
        json!({"action": "2_single"})
    );
    assert_eq!(
        action(cmd("genOnOff", "commandToggle", 4, 2, json!({}))),
        json!({"action": "4_single"})
    );
    assert_eq!(
        action(cmd(
            "genLevelCtrl",
            "commandStep",
            2,
            3,
            json!({"stepmode": 1, "stepsize": 0, "transtime": 0})
        )),
        json!({"action": "4_hold"})
    );
    assert_eq!(
        action(cmd(
            "genScenes",
            "commandRecall",
            4,
            4,
            json!({"groupid": 0, "sceneid": 12})
        )),
        json!({"action": "4_double_long"})
    );
    assert_eq!(
        action(cmd(
            "genScenes",
            "commandRecall",
            4,
            5,
            json!({"groupid": 0, "sceneid": 7})
        )),
        json!({})
    );
}

#[test]
fn shelly_blu_remote_commands() {
    let reg = registry();
    let def = reg
        .find(Some("BLU Remote Control ZB"), Some("Shelly"))
        .expect("SBRC-005B-B");
    let dev = shelly_device("BLU Remote Control ZB", "0x8c65a3fffe000006");
    let action = |m: ZclMessage| convert(&reg, &def, &dev, m);
    assert_eq!(
        action(cmd("genOnOff", "commandOn", 1, 1, json!({}))),
        json!({"action": "on"})
    );
    assert_eq!(
        action(cmd(
            "genLevelCtrl",
            "commandStepWithOnOff",
            1,
            2,
            json!({"stepmode": 1, "stepsize": 30, "transtime": 5})
        )),
        json!({"action": "brightness_step_down", "action_step_size": 30, "action_transition_time": 0.5})
    );
    // a command sent to a group carries the group (utils.addActionGroup)
    let grouped = ZclMessage {
        group_id: 5,
        ..cmd("genOnOff", "commandOff", 1, 3, json!({}))
    };
    assert_eq!(action(grouped), json!({"action": "off", "action_group": 5}));

    // simulated_brightness: a move starts a timer stepping brightness, a stop cancels it
    let options = data(json!({"simulated_brightness": {"delta": 30, "interval": 100}}));
    let dev = &Arc::new(dev.test_copy());
    let meta = Meta {
        options: &options,
        ..plain_meta(&reg, &def, dev)
    };
    let mv = cmd(
        "genLevelCtrl",
        "commandMove",
        1,
        4,
        json!({"movemode": 1, "rate": 50}),
    );
    let step = match &reg.respond(&def, &mv, &meta)[..] {
        [
            Action::Timer {
                key,
                ms: 100,
                action,
            },
        ] if key == "simulated_brightness_1" => match &**action {
            Action::ForDevice(step) => step.clone(),
            a => panic!("{a:?}"),
        },
        a => panic!("{a:?}"),
    };
    // a step moves the stored brightness (255 at first) down, publishes it, schedules the next
    match &(step.0)(dev, reg.store(), &Payload::new())[..] {
        [Action::PublishState(p), Action::Timer { key, ms: 100, .. }]
            if key == "simulated_brightness_1" =>
        {
            assert_eq!(
                Json::Object(p.clone()),
                json!({"brightness": 225, "action_brightness_delta": -30})
            );
        }
        a => panic!("{a:?}"),
    }
    assert_eq!(reg.store().brightness_move(dev.ieee_addr, 1), Some(false));
    // a second move only changes the direction of the running one
    let up = cmd(
        "genLevelCtrl",
        "commandMove",
        1,
        5,
        json!({"movemode": 0, "rate": 50}),
    );
    assert!(reg.respond(&def, &up, &meta).is_empty());
    assert_eq!(reg.store().brightness_move(dev.ieee_addr, 1), Some(true));
    let stop = cmd("genLevelCtrl", "commandStop", 1, 6, json!({}));
    assert_eq!(
        reg.respond(&def, &stop, &meta),
        vec![Action::CancelTimers {
            key: "simulated_brightness_1".into()
        }]
    );
    assert_eq!(reg.store().brightness_move(dev.ieee_addr, 1), None);

    // the simulated brightness option comes with the level control commands
    let options = def.payload(None)["options"].clone();
    assert!(
        options
            .as_array()
            .unwrap()
            .iter()
            .any(|o| o["name"] == "simulated_brightness")
    );
    let configure: Vec<String> = def
        .configure
        .iter()
        .filter_map(|a| match a {
            Action::Zcl(ZclAction::Bind { cluster, .. }) => Some(cluster.clone()),
            _ => None,
        })
        .collect();
    assert!(
        configure.contains(&"genOnOff".to_string())
            && configure.contains(&"genLevelCtrl".to_string())
    );
}
