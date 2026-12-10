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
    // m.bindCluster({cluster: "genPollCtrl", clusterType: "input"}): every endpoint with it
    assert!(def.configure.contains(&Action::ForEachEndpoint {
        endpoints: EndpointSelector::InputCluster("genPollCtrl".into()),
        actions: vec![Action::Zcl(ZclAction::Bind {
            endpoint: None,
            cluster: "genPollCtrl".into(),
            to: None,
        })],
    }));
    let configure = flat_configure(&def);
    let reports: Vec<_> = configure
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
    *wb01.endpoint_mut(1) = model::database::EndpointRecord {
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

fn meta_with<'a>(
    reg: &'a Registry,
    def: &'a Definition,
    dev: &'a Arc<DeviceRecord>,
    options: &'a Payload,
) -> Meta<'a> {
    Meta::new(def, dev, reg.store(), options, &EMPTY)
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
    let dev = &Arc::new(dev.test_copy());
    let meta = meta_with(&reg, &def, dev, &options);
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
    let dev = &Arc::new(dev.test_copy());
    assert!(
        reg.respond(&def, &report(0), &meta_with(&reg, &def, dev, &none))
            .is_empty()
    );
    // the illumination attribute of the unnamed 0xfc11 cluster, by ID
    assert_eq!(
        convert(
            &reg,
            &def,
            dev,
            msg("64529", "attributeReport", json!({"8193": 1}))
        ),
        json!({"illumination": "bright"})
    );
    // `m.occupancy({reporting: false})` (SNZB-06P): `if (reporting)` adds no configure step
    let def = reg.find(Some("SNZB-06P"), None).expect("SNZB-06P");
    assert!(!flat_configure(&def).iter().any(|a| matches!(
        a,
        Action::Optional(inner) if **inner == native_read("msOccupancySensing", &["occupancy"])
    )));
}

#[test]
fn sonoff_calculated_values_illuminance_and_faults() {
    let reg = registry();
    let def = reg.find(Some("SNZB-02B"), None).expect("SNZB-02B");
    let dev = sonoff_device("SNZB-02B", "0x00124b0000000a11");
    let state = data(json!({"humidity": 50}));
    let dev = &Arc::new(dev.test_copy());
    let meta = Meta {
        state: &state,
        ..meta_with(&reg, &def, dev, &EMPTY)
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
        convert(&reg, &def, dev, report.clone()),
        json!({"illuminance": 100})
    );
    let options = data(json!({"illuminance_raw": true}));
    let dev = &Arc::new(dev.test_copy());
    let p = reg.convert_from_zigbee(&def, &report, &meta_with(&reg, &def, dev, &options));
    assert_eq!(p.get("illuminance_raw"), Some(&json!(20001)));
    assert!(
        def.exposes_for_with(Some(dev), &options)
            .iter()
            .any(|e| e.name.as_deref() == Some("illuminance_raw"))
    );
    assert!(
        !def.exposes_for(Some(dev))
            .iter()
            .any(|e| e.name.as_deref() == Some("illuminance_raw"))
    );
    // the PIR delay under a raw attribute key
    assert_eq!(
        convert(
            &reg,
            &def,
            dev,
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
            dev,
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
            dev,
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
    let dev = &Arc::new(dev.test_copy());
    let meta = Meta {
        state: &state,
        ..meta_with(&reg, &def, dev, &EMPTY)
    }
    .for_set(&message);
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
        ZclMessage {
            raw: frame.clone(),
            ..msg("customClusterEwelink", "raw", json!({}))
        }
    };
    assert_eq!(
        convert(&reg, &def, dev, raw(0x02, 0)),
        json!({"spatial_learning_state": "Clear"})
    );
    assert_eq!(
        convert(&reg, &def, dev, raw(0x02, 1)),
        json!({"spatial_learning_state": "Failed"})
    );
}
