use serde_json::{Value as Json, json};

use super::super::multi_endpoint::set_routed;
use super::*;

#[test]
fn zbminir2_ewelink_cluster_and_actions() {
    let reg = registry();
    let def = reg
        .find(Some("ZBMINIR2"), Some("SONOFF"))
        .expect("ZBMINIR2");
    let mut dev = device("ZBMINIR2");
    dev.sw_build_id = Some("1.0.9".into());
    let exposes = def.payload(Some(&dev))["exposes"].clone();
    assert_eq!(
        names(&exposes),
        [
            "switch",
            "power_on_behavior",
            "network_indicator",
            "turbo_mode",
            "delayed_power_on_state",
            "delayed_power_on_time",
            "detach_relay_mode",
            "external_trigger_mode",
            "inching_control_set",
            "action",
            "linkquality"
        ]
    );
    assert_eq!(exposes[9]["values"], json!(["toggle"]));
    dev.sw_build_id = Some("1.1.0".into());
    assert_eq!(
        def.payload(Some(&dev))["exposes"][9]["values"],
        json!([
            "toggle",
            "double_click",
            "long_press",
            "switch_on",
            "switch_off"
        ])
    );
    assert_eq!(names(&def.payload(None)["options"]), ["state_action"]);

    // custom cluster names, attribute with manufacturer code
    let c = def.clusters();
    assert_eq!(c.cluster_name(0xfc11), "customClusterEwelink");
    assert_eq!(
        c.resolve_attribute(0xfc11, "radioPower"),
        Some((0x12, Some(crate::protocol::zcl::dt::INT16), None))
    );
    assert_eq!(
        c.attribute_name(0xfc11, 0x12, Some(0x1286)),
        "radioPowerWithManuCode"
    );
    assert_eq!(c.attribute_name(0xfc11, 0x12, None), "radioPower");

    let msg_ew = |data: Json| msg("customClusterEwelink", "attributeReport", data);
    assert_eq!(
        convert(
            &reg,
            &def,
            &dev,
            msg_ew(
                json!({"radioPower": 9, "delayedPowerOnTime": 7, "networkLed": 1, "externalTriggerMode": 130})
            )
        ),
        json!({"turbo_mode": false, "delayed_power_on_time": 3.5, "network_indicator": true, "external_trigger_mode": "following(on)"})
    );
    assert_eq!(
        convert(
            &reg,
            &def,
            &dev,
            msg_ew(json!({"detachRelayActionEvent": 3}))
        ),
        json!({"action": "long_press"})
    );
    dev.sw_build_id = Some("1.0".into());
    assert_eq!(
        convert(
            &reg,
            &def,
            &dev,
            msg_ew(json!({"detachRelayActionEvent": 3}))
        ),
        json!({})
    );
    assert_eq!(
        convert(
            &reg,
            &def,
            &dev,
            msg("genOnOff", "commandToggle", json!({}))
        ),
        json!({"action": "toggle"})
    );

    let write_value = |r: &SetResult| match &r.actions[0] {
        Action::Zcl(ZclAction::Write { attributes, .. }) => {
            (attributes[0].0.clone(), attributes[0].2.clone())
        }
        other => panic!("{other:?}"),
    };
    let set = |key: &str, value: Json| {
        set_with(&reg, &def, &dev, json!({}), json!({key: value}), key).unwrap()
    };
    assert_eq!(
        write_value(&set("turbo_mode", json!(true))),
        ("radioPower".into(), json!(0x14))
    );
    assert_eq!(
        write_value(&set("delayed_power_on_time", json!(1.5))),
        ("delayedPowerOnTime".into(), json!(3))
    );
    assert_eq!(
        write_value(&set("external_trigger_mode", json!("Pulse"))),
        ("externalTriggerMode".into(), json!(1))
    );
    assert_eq!(
        write_value(&set("power_on_behavior", json!("previous"))),
        ("startUpOnOff".into(), json!(255))
    );
    let r = set(
        "inching_control_set",
        json!({"inching_control": "ENABLE", "inching_time": 1.5, "inching_mode": "ON"}),
    );
    let (cluster, id, p) = command_of(&r.actions[0]);
    assert_eq!((cluster, id), ("customClusterEwelink", 0x01));
    let checksum = [0x01u8, 0x17, 0x07, 0x80, 0x81, 0x00, 0x03, 0x00, 0x00, 0x00]
        .iter()
        .fold(0, |a, b| a ^ b);
    assert_eq!(
        p,
        &[
            0x01, 0x17, 0x07, 0x80, 0x81, 0x00, 0x03, 0x00, 0x00, 0x00, checksum
        ]
    );
    assert!(matches!(
        &r.actions[0],
        Action::Zcl(ZclAction::Command {
            manufacturer_code: Some(0x1286),
            ..
        })
    ));
}

#[test]
fn zbmini_on_with_timed_off() {
    let reg = registry();
    let def = reg.find(Some("01MINIZB"), Some("SONOFF")).expect("ZBMINI");
    assert_eq!(
        names(&def.payload(None)["exposes"]),
        ["switch", "linkquality"]
    );
    let dev = device("01MINIZB");
    let r = set_with(
        &reg,
        &def,
        &dev,
        json!({}),
        json!({"state": "ON", "on_time": 300, "off_wait_time": 120}),
        "state",
    )
    .unwrap();
    assert_eq!(
        command_of(&r.actions[0]),
        ("genOnOff", 0x42, &[0u8, 0xb8, 0x0b, 0xb0, 0x04][..])
    );
    assert!(r.state.is_empty());
    let r = set_with(
        &reg,
        &def,
        &dev,
        json!({"state": "ON"}),
        json!({"state": "TOGGLE"}),
        "state",
    )
    .unwrap();
    assert_eq!(command_of(&r.actions[0]), ("genOnOff", 0x02, &[][..]));
    assert_eq!(Json::Object(r.state), json!({"state": "OFF"}));
    // m.onOff configure: reporting + read, power source
    assert!(
        flat_configure(&def).contains(&Action::Zcl(ZclAction::ConfigureReporting {
            endpoint: None,
            cluster: "genOnOff".into(),
            attribute: "onOff".into(),
            min: 0,
            max: 65000,
            change: json!(1)
        }))
    );
}

#[test]
fn sonoff_buttons_and_routers() {
    let reg = registry();
    // SNZB-01: toggle / on / off = single / double / long
    let def = reg.find(Some("WB01"), None).expect("SNZB-01");
    let dev = sonoff_device("WB01", "0x00124b0000000a01");
    for (cmd_type, action) in [
        ("commandToggle", "single"),
        ("commandOn", "double"),
        ("commandOff", "long"),
    ] {
        assert_eq!(
            convert(&reg, &def, &dev, msg("genOnOff", cmd_type, json!({}))),
            json!({"action": action})
        );
    }
    // SNZB-01-KF: the IAS zone status is the action
    let def = reg.find(Some("KF01"), None).expect("SNZB-01-KF");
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
        json!({"action": "single"})
    );
    // SNZB-01M: the button is the endpoint
    let def = reg.find(Some("SNZB-01M"), None).expect("SNZB-01M");
    assert_eq!(
        convert(
            &reg,
            &def,
            &dev,
            cmd(
                "customSonoffSnzb01m",
                "attributeReport",
                3,
                1,
                json!({"keyActionEvent": 4})
            )
        ),
        json!({"action": "triple_button_3"})
    );
    // routers publish the link quality of basic reports
    let def = reg.find(Some("Dongle-M_ZBRouter"), None).expect("Dongle-M");
    assert_eq!(
        convert(
            &reg,
            &def,
            &dev,
            msg("genBasic", "attributeReport", json!({"zclVersion": 3}))
        ),
        json!({"linkquality": 100})
    );
}

#[test]
fn sonoff_skip_duplicate_transaction() {
    let reg = registry();
    let def = reg.find(Some("S40LITE"), None).expect("S40ZBTPB");
    let dev = sonoff_device("S40LITE", "0x00124b0000000a02");
    let report = |tsn, on| cmd("genOnOff", "attributeReport", 1, tsn, json!({"onOff": on}));
    assert_eq!(
        convert(&reg, &def, &dev, report(7, 1)),
        json!({"state": "ON"})
    );
    // the same transaction again is ignored, a new one is not
    assert_eq!(convert(&reg, &def, &dev, report(7, 0)), json!({}));
    assert_eq!(
        convert(&reg, &def, &dev, report(8, 0)),
        json!({"state": "OFF"})
    );
}

#[test]
fn sonoff_firmware_gated_trigger_mode() {
    let reg = registry();
    let def = reg.find(Some("ZBMINIL2"), None).expect("ZBMINIL2");
    let props = |dev: Option<&DeviceRecord>| -> Vec<String> {
        def.exposes_for(dev)
            .iter()
            .filter_map(|e| e.property.clone())
            .collect()
    };
    let mut dev = device("ZBMINIL2");
    dev.sw_build_id = Some("1.0.18".into());
    assert!(!props(Some(&dev)).contains(&"external_trigger_mode".to_string()));
    dev.sw_build_id = Some("1.0.19".into());
    assert!(props(Some(&dev)).contains(&"external_trigger_mode".to_string()));
    assert!(
        props(None).contains(&"external_trigger_mode".to_string()),
        "dummy device"
    );
    // the configure read is behind the same gate
    assert!(matches!(
        &def.configure[0],
        Action::IfFirmware { version, higher: true, model_id: Some(m), actions, .. }
            if version == "1.0.19" && m == "ZBMINIL2" && actions.len() == 2
    ));
    assert!(dev.firmware_supports("1.0.19", true, None));
    assert!(!dev.firmware_supports("1.0.19", false, None));
    assert!(dev.firmware_supports("1.0.20", false, None));
}

#[test]
fn sonoff_wall_switches_detach_relay_and_inching() {
    let reg = registry();
    let dev = with_endpoints(
        sonoff_device("MINI-ZB2GS", "0x00124b0000000a10"),
        &[
            (1, &[0, 3, 4, 5, 6, 0xfc11], &[6]),
            (2, &[4, 5, 6, 0xfc11], &[6]),
        ],
    );
    let def = reg.find_device(&dev).expect("MINI-ZB2GS");
    // detach relay bitmap: always all three outlets
    assert_eq!(
        convert(
            &reg,
            &def,
            &dev,
            msg(
                "customClusterEwelink",
                "attributeReport",
                json!({"detachRelayMode2": 2})
            )
        ),
        json!({"detach_relay_mode": {"detach_relay_outlet1": "DISABLE", "detach_relay_outlet2": "ENABLE", "detach_relay_outlet3": "DISABLE"}})
    );
    let (actions, _) = set_routed(
        &reg,
        &def,
        &dev,
        None,
        "detach_relay_mode",
        json!({"detach_relay_outlet1": "ENABLE", "detach_relay_outlet2": "ENABLE"}),
    )
    .unwrap();
    assert!(matches!(
        &actions[0],
        Action::Zcl(ZclAction::Write { attributes, .. }) if attributes[0].0 == "detachRelayMode2" && attributes[0].2 == json!(3)
    ));
    // inching on channel 2: the features carry the endpoint name, channel byte 1
    let (actions, state) = set_routed(
        &reg,
        &def,
        &dev,
        None,
        "inching_control_set_l2",
        json!({"inching_control_l2": "ENABLE", "inching_time_l2": 2, "inching_mode_l2": "ON"}),
    )
    .unwrap();
    let (_, command, payload) = command_of(&actions[0]);
    assert_eq!(command, 0x01);
    assert_eq!(&payload[..8], &[0x01, 0x17, 0x07, 0x80, 0x81, 0x01, 4, 0]);
    assert!(state.contains_key("inching_control_set_l2"));
    // per endpoint attribute extends: delayed power on of channel 2 only from endpoint 2
    assert_eq!(
        convert(
            &reg,
            &def,
            &dev,
            cmd(
                "customClusterEwelink",
                "attributeReport",
                2,
                1,
                json!({"delayedPowerOnTime": 10})
            )
        ),
        json!({"delayed_power_on_time_l2": 5})
    );
    assert_eq!(
        convert(
            &reg,
            &def,
            &dev,
            cmd(
                "customClusterEwelink",
                "attributeReport",
                1,
                2,
                json!({"delayedPowerOnState": 1})
            )
        ),
        json!({"delayed_power_on_state_channel_1_l1": true})
    );
    // stepper sequence: ZCL array of 11 bytes
    let (actions, _) = set_routed(
        &reg,
        &def,
        &dev,
        None,
        "programmable_stepper_seq2",
        json!({"enable_stepper": true, "switch_outlet": 2, "enable_double_press": true, "double_press_interval": 300,
               "step_1": {"enable_step": true, "relay_outlet_1": true}}),
    )
    .unwrap();
    let Action::Zcl(ZclAction::Write { attributes, .. }) = &actions[0] else {
        panic!("{actions:?}")
    };
    assert_eq!(
        attributes[0].2,
        json!({"elementType": 0x20, "elements": [1, 9, 1, 0x81, 1, 0x81, 0x2c, 0x81, 0, 0, 0]})
    );
    assert_eq!(
        convert(
            &reg,
            &def,
            &dev,
            msg(
                "customClusterEwelink",
                "attributeReport",
                json!({"programmableStepperSequence": [1, 9, 1, 0x81, 1, 0x81, 0x2c, 0x81, 0, 0, 0]})
            )
        )["programmable_stepper_seq2"],
        json!({"enable_stepper": true, "switch_outlet": 2, "enable_double_press": true, "double_press_interval": 300,
               "step_1": {"enable_step": true, "relay_outlet_1": true, "relay_outlet_2": false},
               "step_2": {"enable_step": false, "relay_outlet_1": false, "relay_outlet_2": false},
               "step_3": {"enable_step": false, "relay_outlet_1": false, "relay_outlet_2": false},
               "step_4": {"enable_step": false, "relay_outlet_1": false, "relay_outlet_2": false}})
    );
}
