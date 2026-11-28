use serde_json::{Value as Json, json};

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
