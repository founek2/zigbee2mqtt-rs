use serde_json::{Value as Json, json};

use super::multi_endpoint::set_routed;
use super::*;

#[test]
fn snzb04_definition_matches_zigbee2mqtt() {
    let reg = registry();
    let def = reg
        .find(Some("SNZB-04"), Some("eWeLink"))
        .expect("SNZB-04 matched");
    assert_eq!(
        def.payload(None)["exposes"],
        json!([
            {"name":"battery","label":"Battery","access":5,"type":"numeric","property":"battery","description":"Remaining battery in %",
             "category":"diagnostic","unit":"%","value_max":100,"value_min":0},
            {"name":"voltage","label":"Voltage","access":5,"type":"numeric","property":"voltage","description":"Reported battery voltage in millivolts",
             "category":"diagnostic","unit":"mV"},
            {"name":"contact","label":"Contact","access":1,"type":"binary","property":"contact",
             "description":"Indicates whether the device is opened or closed","value_on":false,"value_off":true},
            {"name":"battery_low","label":"Battery low","access":1,"type":"binary","property":"battery_low",
             "description":"Indicates whether the battery of the device is almost empty","category":"diagnostic","value_on":true,"value_off":false},
            {"name":"linkquality","label":"Linkquality","access":1,"type":"numeric","property":"linkquality","description":"Link quality (signal strength)",
             "category":"diagnostic","unit":"lqi","value_max":255,"value_min":0}
        ])
    );
    assert_eq!(def.payload(None)["options"], json!([]));
    // other zigbee models of the same definition
    assert!(reg.find(Some("DS01"), Some("zbeacon")).is_some());
}

#[test]
fn snzb04_contact_and_battery() {
    let reg = registry();
    let def = reg.find(Some("SNZB-04"), None).unwrap();
    let dev = device("SNZB-04");
    // zone status bit0 = alarm (open), bit3 = battery low
    let out = convert(
        &reg,
        &def,
        &dev,
        msg(
            "ssIasZone",
            "commandStatusChangeNotification",
            json!({"zonestatus": 0b1001, "extendedstatus": 0}),
        ),
    );
    assert_eq!(out, json!({"contact": false, "battery_low": true}));
    let out = convert(
        &reg,
        &def,
        &dev,
        msg(
            "ssIasZone",
            "commandStatusChangeNotification",
            json!({"zonestatus": 0}),
        ),
    );
    assert_eq!(out, json!({"contact": true, "battery_low": false}));
    let out = convert(
        &reg,
        &def,
        &dev,
        msg(
            "genPowerCfg",
            "attributeReport",
            json!({"batteryPercentageRemaining": 155, "batteryVoltage": 29}),
        ),
    );
    assert_eq!(out, json!({"battery": 77.5, "voltage": 2900}));
}

#[test]
fn snzb04_configure_matches_ewelink_battery() {
    let reg = registry();
    let def = reg.find(Some("SNZB-04"), None).unwrap();
    let reports: Vec<_> = def
        .configure
        .iter()
        .filter_map(|a| match a {
            Action::Zcl(ZclAction::ConfigureReporting {
                attribute,
                min,
                max,
                change,
                ..
            }) => Some((attribute.as_str(), *min, *max, change.clone())),
            _ => None,
        })
        .collect();
    assert_eq!(
        reports,
        vec![
            ("batteryPercentageRemaining", 3600, 7200, json!(2)),
            ("batteryVoltage", 3600, 7200, json!(100))
        ]
    );
}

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
fn snzb02ld_custom_cluster_numeric_and_enum() {
    let reg = registry();
    let def = reg
        .find(Some("SNZB-02LD"), Some("SONOFF"))
        .expect("SNZB-02LD");
    let payload = def.payload(None);
    assert_eq!(
        names(&payload["exposes"]),
        [
            "battery",
            "temperature",
            "temperature_units",
            "temperature_calibration",
            "linkquality"
        ]
    );
    assert_eq!(
        names(&payload["options"]),
        ["temperature_calibration", "temperature_precision"]
    );
    assert_eq!(def.clusters().cluster_name(0xfc11), "customSonoffSnzb02ld");
    let dev = device("SNZB-02LD");
    assert_eq!(
        convert(
            &reg,
            &def,
            &dev,
            msg(
                "customSonoffSnzb02ld",
                "readResponse",
                json!({"temperatureUnits": 1, "temperatureCalibration": -150})
            )
        ),
        json!({"temperature_units": "fahrenheit", "temperature_calibration": -1.5})
    );
    assert_eq!(
        convert(
            &reg,
            &def,
            &dev,
            msg(
                "msTemperatureMeasurement",
                "attributeReport",
                json!({"measuredValue": 2345})
            )
        ),
        json!({"temperature": 23.45})
    );
    let r = set_with(
        &reg,
        &def,
        &dev,
        json!({}),
        json!({"temperature_calibration": -1.5}),
        "temperature_calibration",
    )
    .unwrap();
    assert!(
        matches!(&r.actions[0], Action::Zcl(ZclAction::Write { attributes, .. }) if attributes[0].2 == json!(-150))
    );
    let r = set_with(
        &reg,
        &def,
        &dev,
        json!({}),
        json!({"temperature_units": "fahrenheit"}),
        "temperature_units",
    )
    .unwrap();
    assert!(
        matches!(&r.actions[0], Action::Zcl(ZclAction::Write { attributes, .. }) if attributes[0].2 == json!(1))
    );
    assert!(
        set_with(
            &reg,
            &def,
            &dev,
            json!({}),
            json!({"temperature_units": "kelvin"}),
            "temperature_units"
        )
        .is_err()
    );
    assert!(def.configure.contains(&Action::Zcl(ZclAction::Bind {
        endpoint: None,
        cluster: "genPollCtrl".into()
    })));
    let reports: Vec<_> = def
        .configure
        .iter()
        .filter_map(|a| match a {
            Action::Zcl(ZclAction::ConfigureReporting {
                cluster,
                min,
                max,
                change,
                ..
            }) => Some((cluster.as_str(), *min, *max, change.clone())),
            _ => None,
        })
        .collect();
    assert_eq!(
        reports,
        vec![
            ("genPowerCfg", 3600, 65000, json!(10)),
            ("msTemperatureMeasurement", 5, 3600, json!(20))
        ]
    );
}

#[test]
fn snzb02_converters_and_white_labels() {
    let reg = registry();
    let def = reg.find(Some("SNZB-02"), Some("SONOFF")).expect("SNZB-02");
    assert_eq!(
        (def.model.as_str(), def.vendor.as_str()),
        ("SNZB-02", "SONOFF")
    );
    assert_eq!(
        names(&def.payload(None)["options"]),
        [
            "temperature_calibration",
            "temperature_precision",
            "humidity_calibration",
            "humidity_precision"
        ]
    );
    let wl = reg.find(Some("SNZB-02"), Some("eWeLink")).unwrap();
    assert_eq!(
        (
            wl.model.as_str(),
            wl.vendor.as_str(),
            wl.description.as_str()
        ),
        (
            "SNZB-02_eWeLink",
            "eWeLink",
            "Temperature and humidity sensor"
        )
    );
    // wrong modelID in firmware, recognised by the fingerprint with endpoints
    let mut wb01 = DeviceRecord {
        manuf_name: Some("eWeLink".into()),
        device_type: DeviceType::EndDevice,
        ep_list: vec![1],
        ..device("WB01")
    };
    *wb01.endpoint_mut(1) = crate::database::EndpointRecord {
        ep_id: 1,
        prof_id: Some(260),
        dev_id: Some(770),
        in_cluster_list: vec![0, 3, 1026, 1029, 1],
        out_cluster_list: vec![3],
        ..Default::default()
    };
    assert_eq!(reg.find_device(&wb01).unwrap().model, "SNZB-02");

    let dev = device("SNZB-02");
    let m = |cluster: &str, data: Json| {
        convert(&reg, &def, &dev, msg(cluster, "attributeReport", data))
    };
    assert_eq!(
        m("msTemperatureMeasurement", json!({"measuredValue": 2345})),
        json!({"temperature": 23.45})
    );
    assert_eq!(
        m("msTemperatureMeasurement", json!({"measuredValue": 10000})),
        json!({})
    );
    assert_eq!(
        m("msRelativeHumidity", json!({"measuredValue": 5012})),
        json!({"humidity": 50.12})
    );
    assert_eq!(
        m("msRelativeHumidity", json!({"measuredValue": 10100})),
        json!({})
    );
    assert_eq!(
        m(
            "genPowerCfg",
            json!({"batteryPercentageRemaining": 200, "batteryVoltage": 30})
        ),
        json!({"battery": 100, "voltage": 3000})
    );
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

/// A device with its own IEEE address (the duplicate-message store is per device endpoint).
fn sonoff_device(model_id: &str, ieee: &str) -> DeviceRecord {
    DeviceRecord {
        ieee_addr: ieee.into(),
        ..device(model_id)
    }
}

fn meta_with<'a>(
    reg: &'a Registry,
    def: &'a Definition,
    dev: &'a DeviceRecord,
    options: &'a Payload,
) -> Meta<'a> {
    Meta {
        store: reg.store(),
        endpoint_name: None,
        endpoints: &def.endpoints,
        model: &def.model,
        device: dev,
        options,
        state: &EMPTY,
        message: &EMPTY,
    }
}

static EMPTY: std::sync::LazyLock<Payload> = std::sync::LazyLock::new(Payload::new);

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
fn sonoff_occupancy_and_no_occupancy_since() {
    let reg = registry();
    let def = reg.find(Some("SNZB-03P"), None).expect("SNZB-03P");
    let dev = sonoff_device("SNZB-03P", "0x00124b0000000a03");
    let report = |occ| {
        msg(
            "msOccupancySensing",
            "attributeReport",
            json!({"occupancy": occ}),
        )
    };
    assert_eq!(
        convert(&reg, &def, &dev, report(1)),
        json!({"occupancy": true})
    );
    // no_occupancy_since: timers after occupancy cleared, cancelled when occupied again
    let options = data(json!({"no_occupancy_since": [10, 60]}));
    let meta = meta_with(&reg, &def, &dev, &options);
    let actions = reg.respond(&def, &report(0), &meta);
    assert_eq!(
        actions[0],
        Action::CancelTimers {
            key: "no_occupancy_since_1".into()
        }
    );
    assert_eq!(
        actions[2],
        Action::Timer {
            key: "no_occupancy_since_1".into(),
            ms: 60_000,
            action: Box::new(Action::PublishState(data(
                json!({"no_occupancy_since": 60})
            ))),
        }
    );
    assert_eq!(reg.respond(&def, &report(1), &meta).len(), 1);
    // without the option nothing is scheduled
    let none = Payload::new();
    assert!(
        reg.respond(&def, &report(0), &meta_with(&reg, &def, &dev, &none))
            .is_empty()
    );
    // the illumination attribute of the unnamed 0xfc11 cluster, by ID
    assert_eq!(
        convert(
            &reg,
            &def,
            &dev,
            msg("64529", "attributeReport", json!({"8193": 1}))
        ),
        json!({"illumination": "bright"})
    );
    // reporting: false (SNZB-06P) still reads the occupancy at configure
    let def = reg.find(Some("SNZB-06P"), None).expect("SNZB-06P");
    assert!(
        flat_configure(&def).contains(&Action::Optional(Box::new(native_read(
            "msOccupancySensing",
            &["occupancy"]
        ))))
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
    assert!(firmware_supports(&dev, "1.0.19", true, None));
    assert!(!firmware_supports(&dev, "1.0.19", false, None));
    assert!(firmware_supports(&dev, "1.0.20", false, None));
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

#[test]
fn sonoff_calculated_values_illuminance_and_faults() {
    let reg = registry();
    let def = reg.find(Some("SNZB-02B"), None).expect("SNZB-02B");
    let dev = sonoff_device("SNZB-02B", "0x00124b0000000a11");
    let state = data(json!({"humidity": 50}));
    let meta = Meta {
        state: &state,
        ..meta_with(&reg, &def, &dev, &EMPTY)
    };
    let p = reg.convert_from_zigbee(
        &def,
        &msg(
            "msTemperatureMeasurement",
            "attributeReport",
            json!({"measuredValue": 2000}),
        ),
        &meta,
    );
    assert_eq!(p.get("temperature"), Some(&json!(20)));
    assert_eq!(p.get("dew_point"), Some(&json!(9.3)));
    assert_eq!(p.get("vpd"), Some(&json!(1.17)));
    // logarithmic lux, raw value with the option
    let def = reg.find(Some("SNZT-03P"), None).expect("SNZT-03P");
    let report = msg(
        "msIlluminanceMeasurement",
        "attributeReport",
        json!({"measuredValue": 20001}),
    );
    assert_eq!(
        convert(&reg, &def, &dev, report.clone()),
        json!({"illuminance": 100})
    );
    let options = data(json!({"illuminance_raw": true}));
    let p = reg.convert_from_zigbee(&def, &report, &meta_with(&reg, &def, &dev, &options));
    assert_eq!(p.get("illuminance_raw"), Some(&json!(20001)));
    assert!(
        def.exposes_for_with(Some(&dev), &options)
            .iter()
            .any(|e| e.name.as_deref() == Some("illuminance_raw"))
    );
    assert!(
        !def.exposes_for(Some(&dev))
            .iter()
            .any(|e| e.name.as_deref() == Some("illuminance_raw"))
    );
    // the PIR delay under a raw attribute key
    assert_eq!(
        convert(
            &reg,
            &def,
            &dev,
            msg(
                "msOccupancySensing",
                "attributeReport",
                json!({"15360": 30})
            )
        ),
        json!({"pir_occupied_to_unoccupied_delay": 30})
    );
    // MINI-ZB1GS fault TLV
    let def = reg.find(Some("MINI-ZB1GS"), None).expect("MINI-ZB1GS");
    assert_eq!(
        convert(
            &reg,
            &def,
            &dev,
            msg(
                "customClusterEwelink",
                "attributeReport",
                json!({"faultCode": 0x0702_0001_u32})
            )
        ),
        json!({"device_overheated": "Alarm Active"})
    );
    assert_eq!(
        convert(
            &reg,
            &def,
            &dev,
            msg(
                "customClusterEwelink",
                "attributeReport",
                json!({"detachRelayActionEvent": 3})
            )
        ),
        json!({"action": "long_press"})
    );
}

#[test]
fn sonoff_radar_zones_and_spatial_learning() {
    let reg = registry();
    let def = reg.find(Some("SNZB-06P24"), None).expect("SNZB-06P24");
    let dev = sonoff_device("SNZB-06P24", "0x00124b0000000a12");
    // the first two device zones are one exposed zone
    assert_eq!(
        convert(
            &reg,
            &def,
            &dev,
            msg(
                "customClusterEwelink",
                "attributeReport",
                json!({"occupancyZoneEnable": 0b1000_0001})
            )
        ),
        json!({"enable_occupancy_zone_1": true, "enable_occupancy_zone_2": false, "enable_occupancy_zone_3": false,
               "enable_occupancy_zone_4": false, "enable_occupancy_zone_5": false, "enable_occupancy_zone_6": false,
               "enable_occupancy_zone_7": true, "enable_occupancy_zone_8": false})
    );
    let labels: Vec<String> = def
        .exposes
        .iter()
        .filter_map(|e| e.label.clone())
        .filter(|l| l.starts_with("Zone"))
        .collect();
    assert_eq!(labels[0], "Zone 1 (0m-1m)");
    assert_eq!(labels[1], "Zone 2 (1m-1.5m)");
    let state = data(json!({"enable_occupancy_zone_1": true}));
    let message = data(json!({"enable_occupancy_zone_3": true}));
    let meta = Meta {
        state: &state,
        message: &message,
        ..meta_with(&reg, &def, &dev, &EMPTY)
    };
    let r = reg
        .convert_set(&def, "enable_occupancy_zone_3", &json!(true), &meta)
        .unwrap();
    assert!(matches!(
        &r.actions[0],
        Action::Zcl(ZclAction::Write { attributes, .. }) if attributes[0].2 == json!(0b1011)
    ));
    // learning results arrive as raw frames (command 0x04)
    let raw = |sub: u8, state: u8| {
        let mut frame = vec![0x19, 0x01, 0x04, sub];
        frame.extend_from_slice(&[0; 8]);
        frame.extend_from_slice(&[state, 0]);
        msg("customClusterEwelink", "raw", json!({"raw": frame}))
    };
    assert_eq!(
        convert(&reg, &def, &dev, raw(0x02, 0)),
        json!({"spatial_learning_state": "Clear"})
    );
    assert_eq!(
        convert(&reg, &def, &dev, raw(0x02, 1)),
        json!({"spatial_learning_state": "Failed"})
    );
}
