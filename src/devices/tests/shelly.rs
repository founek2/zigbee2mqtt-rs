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
    let meta = Meta {
        options: &options,
        ..plain_meta(&reg, &def, &dev)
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
            Action::BrightnessMoveStep(step) => step.clone(),
            a => panic!("{a:?}"),
        },
        a => panic!("{a:?}"),
    };
    assert_eq!(
        (
            step.delta,
            step.brightness_key.as_str(),
            step.delta_key.as_str()
        ),
        (30.0, "brightness", "action_brightness_delta")
    );
    assert_eq!(reg.store().brightness_move(&dev.ieee_addr, 1), Some(false));
    // a second move only changes the direction of the running one
    let up = cmd(
        "genLevelCtrl",
        "commandMove",
        1,
        5,
        json!({"movemode": 0, "rate": 50}),
    );
    assert!(reg.respond(&def, &up, &meta).is_empty());
    assert_eq!(reg.store().brightness_move(&dev.ieee_addr, 1), Some(true));
    let stop = cmd("genLevelCtrl", "commandStop", 1, 6, json!({}));
    assert_eq!(
        reg.respond(&def, &stop, &meta),
        vec![Action::CancelTimers {
            key: "simulated_brightness_1".into()
        }]
    );
    assert_eq!(reg.store().brightness_move(&dev.ieee_addr, 1), None);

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

#[test]
fn shelly_wifi_setup_cluster() {
    let reg = registry();
    let def = reg
        .find(Some("Plug US"), Some("Shelly"))
        .expect("S4PL-00116US");
    let dev = shelly_device("Plug US", "0x8c65a3fffe000010");
    assert_eq!(
        def.clusters().cluster_name(0xfc02),
        "shellyWiFiSetupCluster"
    );
    // reports come manufacturer specific (0x1490) from endpoint 239
    assert_eq!(
        Json::Object(def.clusters().named_data(
            0xfc02,
            Some(0x1490),
            [(0x0000, json!("got ip")), (0x0003, json!(1))]
        )),
        json!({"status": "got ip", "dhcp": 1})
    );
    assert_eq!(
        convert(
            &reg,
            &def,
            &dev,
            msg(
                "shellyWiFiSetupCluster",
                "readResponse",
                json!({"status": "got ip", "ip": "192.168.1.20", "enabled": 1, "dhcp": 1, "ssid": "Home"})
            )
        ),
        json!({"wifi_status": "got ip", "ip_address": "192.168.1.20", "dhcp_enabled": true,
               "wifi_config": {"enabled": true, "ssid": "Home"}})
    );
    // a shortened SSID is completed from the shelly_wifi_ssid option
    let options = data(json!({"shelly_wifi_ssid": "HomeNetwork5G"}));
    let meta = Meta {
        store: reg.store(),
        endpoint_name: None,
        endpoints: &NO_ENDPOINTS,
        model: &def.model,
        device: &dev,
        options: &options,
        state: &Payload::new(),
        message: &Payload::new(),
    };
    let out = reg.convert_from_zigbee(
        &def,
        &msg(
            "shellyWiFiSetupCluster",
            "attributeReport",
            json!({"ssid": "HomeNet", "staticIp": ""}),
        ),
        &meta,
    );
    assert_eq!(
        Json::Object(out),
        json!({"wifi_config": {"ssid": "HomeNetwork5G", "static_ip": null}})
    );

    // set: only the given fields, herdsman's write groups, then actionCode 1
    let r = set_with(
        &reg,
        &def,
        &dev,
        json!({}),
        json!({"wifi_config": {"ssid": "Home", "password": "secret", "gateway": "192.168.1.1", "enabled": true}}),
        "wifi_config",
    )
    .unwrap();
    let writes: Vec<Vec<(String, Json)>> = r
        .actions
        .iter()
        .map(|a| match shelly_zcl(a) {
            ZclAction::Write {
                endpoint,
                cluster,
                attributes,
                ..
            } => {
                assert_eq!(
                    (*endpoint, cluster.as_str()),
                    (Some(239), "shellyWiFiSetupCluster")
                );
                attributes
                    .iter()
                    .map(|(n, _, v)| (n.clone(), v.clone()))
                    .collect()
            }
            other => panic!("{other:?}"),
        })
        .collect();
    assert_eq!(
        writes,
        vec![
            vec![
                ("enabled".into(), json!(true)),
                ("ssid".into(), json!("Home"))
            ],
            vec![("password".into(), json!("secret"))],
            vec![("gateway".into(), json!("192.168.1.1"))],
            vec![("actionCode".into(), json!(1))],
        ]
    );
    assert_eq!(
        Json::Object(r.state),
        json!({"wifi_config": {"enabled": true, "ssid": "Home", "gateway": "192.168.1.1"}}),
        "the password is not published"
    );
    // get: actionCode 0, then the three reads on the Shelly endpoint
    let meta = Meta {
        store: reg.store(),
        endpoint_name: None,
        endpoints: &NO_ENDPOINTS,
        model: &def.model,
        device: &dev,
        options: &Payload::new(),
        state: &Payload::new(),
        message: &Payload::new(),
    };
    let reads = reg.convert_get(&def, "wifi_status", &meta).unwrap();
    assert_eq!(reads.len(), 4);
    assert!(
        matches!(shelly_zcl(&reads[0]), ZclAction::Write { attributes, .. } if attributes[0].0 == "actionCode" && attributes[0].2 == json!(0))
    );
    assert!(
        matches!(shelly_zcl(&reads[1]), ZclAction::Read { attributes, .. } if attributes.len() == 5)
    );
}

#[test]
fn shelly_rpc_messages_are_chunked() {
    let actions = vendors::shelly::rpc_send(
        "Input.SetConfig",
        &json!({"id": 0, "config": {"type": "button"}}),
    );
    let message =
        r#"{"id":1,"method":"Input.SetConfig","params":{"id":0,"config":{"type":"button"}}}"#;
    let mut writes = actions.iter().map(|a| match shelly_zcl(a) {
        ZclAction::Write {
            endpoint,
            cluster,
            attributes,
            ..
        } => {
            assert_eq!(
                (*endpoint, cluster.as_str()),
                (Some(239), "shellyRPCCluster")
            );
            (attributes[0].0.clone(), attributes[0].2.clone())
        }
        other => panic!("{other:?}"),
    });
    assert_eq!(
        writes.next().unwrap(),
        ("txCtl".to_string(), json!(message.len()))
    );
    let data: String = writes
        .map(|(name, v)| {
            assert_eq!(name, "data");
            let s = v.as_str().unwrap().to_string();
            assert!(s.len() <= 40);
            s
        })
        .collect();
    assert_eq!(data, message);
    assert_eq!(actions.len(), 1 + message.len().div_ceil(40));
}

fn plain_meta<'a>(reg: &'a Registry, def: &'a Definition, dev: &'a DeviceRecord) -> Meta<'a> {
    static EMPTY: std::sync::LazyLock<Payload> = std::sync::LazyLock::new(Payload::new);
    Meta {
        store: reg.store(),
        endpoint_name: None,
        endpoints: &def.endpoints,
        model: &def.model,
        device: dev,
        options: &EMPTY,
        state: &EMPTY,
        message: &EMPTY,
    }
}
