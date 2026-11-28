use std::path::Path;

use serde_json::{Value as Json, json};

use std::sync::Arc;

use super::*;
use crate::database::DeviceRecord;

fn registry() -> Registry {
    Registry::load_dir(&Path::new(env!("CARGO_MANIFEST_DIR")).join("devices"))
        .expect("device scripts load")
}

fn device(model_id: &str) -> DeviceRecord {
    DeviceRecord {
        id: 2,
        device_type: "Router".into(),
        ieee_addr: "0x00158d0001234567".into(),
        nwk_addr: 0x1234,
        model_id: Some(model_id.into()),
        ..Default::default()
    }
}

fn msg(cluster: &str, msg_type: &str, data: Json) -> ZclMessage {
    ZclMessage {
        cluster: cluster.into(),
        msg_type: msg_type.into(),
        endpoint: 1,
        data: data.as_object().cloned().unwrap_or_default(),
        linkquality: 100,
        tsn: 1,
    }
}

fn convert(reg: &Registry, def: &Definition, dev: &DeviceRecord, m: ZclMessage) -> Json {
    let meta = Meta {
        endpoint_name: None,
        endpoints: &def.endpoints,
        model: &def.model,
        device: dev,
        options: &Payload::new(),
        state: &Payload::new(),
        message: &Payload::new(),
    };
    Json::Object(reg.convert_from_zigbee(def, &m, &meta))
}

/// Exposes / options expected from zigbee2mqtt 2.14.3 + herdsman-converters 26.125.0,
/// derived from the converter sources.
#[test]
fn sp_euc01_definition_matches_zigbee2mqtt() {
    let reg = registry();
    let def = reg
        .find(Some("lumi.plug.maeu01"), Some("LUMI"))
        .expect("SP-EUC01 matched");
    let payload = def.payload(None);
    let names: Vec<&str> = payload["exposes"]
        .as_array()
        .unwrap()
        .iter()
        .map(|e| {
            e.get("name")
                .and_then(Json::as_str)
                .unwrap_or_else(|| e["type"].as_str().unwrap())
        })
        .collect();
    assert_eq!(
        names,
        [
            "switch",
            "power",
            "energy",
            "power_outage_memory",
            "voltage",
            "current",
            "device_temperature",
            "consumer_connected",
            "led_disabled_night",
            "overload_protection",
            "auto_off",
            "button_lock",
            "linkquality"
        ]
    );
    assert_eq!(
        payload["exposes"][6],
        json!({"name":"device_temperature","label":"Device temperature","access":1,"type":"numeric","property":"device_temperature",
               "description":"Device temperature (polled every 30 min)","category":"diagnostic","unit":"°C"})
    );
    assert_eq!(
        payload["exposes"][9],
        json!({"name":"overload_protection","label":"Overload protection","access":7,"type":"numeric","property":"overload_protection",
               "description":"Maximum allowed load, turns off if exceeded","category":"config","unit":"W","value_max":2300,"value_min":100})
    );
    let options: Vec<&str> = payload["options"]
        .as_array()
        .unwrap()
        .iter()
        .map(|o| o["name"].as_str().unwrap())
        .collect();
    assert_eq!(
        options,
        [
            "power_calibration",
            "power_precision",
            "energy_calibration",
            "energy_precision",
            "voltage_calibration",
            "voltage_precision",
            "current_calibration",
            "current_precision",
            "device_temperature_calibration",
            "state_action"
        ]
    );
    assert_eq!(def.device_type.as_deref(), Some("Router"));
    assert_eq!(def.poll[0].interval_secs, 1800);
}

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
fn sp_euc01_lumi_struct_is_decoded_by_script() {
    let reg = registry();
    let def = reg.find(Some("lumi.plug.maeu01"), None).unwrap();
    let dev = device("lumi.plug.maeu01");
    // genBasic 0xFF01 struct as parsed by the ZCL layer
    let data = json!({"65281": {"3": 33, "100": 1, "149": 1.2345678, "150": 2301, "151": 120, "152": 27.31, "1": 3000}});
    let out = convert(&reg, &def, &dev, msg("genBasic", "attributeReport", data));
    assert_eq!(out["state"], "ON");
    assert_eq!(out["device_temperature"], 33);
    assert_eq!(out["energy"], 1.23);
    assert_eq!(out["voltage"], 230.1);
    assert_eq!(out["current"], 0.12);
    assert_eq!(out["power"], 27.31);

    // manuSpecificLumi settings + 0xF7 octet string
    let mut f7 = vec![0x64, 0x10, 0x00];
    f7.extend_from_slice(&[0x98, 0x39]);
    f7.extend_from_slice(&5.5f32.to_le_bytes());
    let data = json!({"247": f7, "512": 1, "513": 1, "514": 0, "515": 1, "519": 1, "523": 2300.0});
    let out = convert(
        &reg,
        &def,
        &dev,
        msg("manuSpecificLumi", "attributeReport", data),
    );
    assert_eq!(
        out,
        json!({"state":"OFF","power":5.5,"button_lock":"OFF","power_outage_memory":true,"auto_off":false,
               "led_disabled_night":true,"consumer_connected":true,"overload_protection":2300})
    );
}

#[test]
fn sp_euc01_native_converters_and_precision() {
    let reg = registry();
    let def = reg.find(Some("lumi.plug.maeu01"), None).unwrap();
    let mut dev = device("lumi.plug.maeu01");
    dev.endpoint_mut(1).cache_attributes(
        "haElectricalMeasurement",
        &json!({"acPowerMultiplier": 1, "acPowerDivisor": 10})
            .as_object()
            .unwrap()
            .clone(),
    );
    assert_eq!(
        convert(
            &reg,
            &def,
            &dev,
            msg("genOnOff", "attributeReport", json!({"onOff": 1}))
        ),
        json!({"state": "ON"})
    );
    assert_eq!(
        convert(
            &reg,
            &def,
            &dev,
            msg(
                "haElectricalMeasurement",
                "attributeReport",
                json!({"activePower": 1234})
            )
        ),
        json!({"power": 123.4})
    );
    assert_eq!(
        convert(
            &reg,
            &def,
            &dev,
            msg(
                "genAnalogInput",
                "attributeReport",
                json!({"presentValue": 12.3456})
            )
        ),
        json!({"power": 12.35})
    );
}

#[test]
fn sp_euc01_to_zigbee() {
    let reg = registry();
    let def = reg.find(Some("lumi.plug.maeu01"), None).unwrap();
    let dev = device("lumi.plug.maeu01");
    let state = Payload::new();
    let meta = Meta {
        endpoint_name: None,
        endpoints: &crate::devices::NO_ENDPOINTS,
        model: &def.model,
        device: &dev,
        options: &Payload::new(),
        state: &state,
        message: &Payload::new(),
    };

    let r = reg.convert_set(&def, "state", &json!("ON"), &meta).unwrap();
    assert!(
        matches!(&r.actions[0], Action::Zcl(ZclAction::Command { cluster, command: 1, .. }) if cluster == "genOnOff")
    );
    assert_eq!(Json::Object(r.state), json!({"state": "ON"}));

    let r = reg
        .convert_set(&def, "power_outage_memory", &json!(true), &meta)
        .unwrap();
    assert_eq!(
        r.actions,
        vec![Action::Zcl(ZclAction::Write {
            endpoint: None,
            cluster: "manuSpecificLumi".into(),
            attributes: vec![("513".into(), Some(crate::protocol::zcl::dt::BOOL), json!(1))],
            manufacturer_code: Some(0x115f),
            disable_response: false,
        })]
    );
    assert_eq!(Json::Object(r.state), json!({"power_outage_memory": true}));

    let r = reg
        .convert_set(&def, "button_lock", &json!("ON"), &meta)
        .unwrap();
    assert!(
        matches!(&r.actions[0], Action::Zcl(ZclAction::Write { attributes, .. }) if attributes[0].2 == json!(0))
    );

    let r = reg
        .convert_set(&def, "overload_protection", &json!(1500), &meta)
        .unwrap();
    assert!(
        matches!(&r.actions[0], Action::Zcl(ZclAction::Write { attributes, .. }) if attributes[0].1 == Some(crate::protocol::zcl::dt::SINGLE))
    );

    assert_eq!(
        reg.convert_get(&def, "led_disabled_night", &meta)
            .unwrap()
            .len(),
        1
    );
    assert!(reg.convert_set(&def, "unknown", &json!(1), &meta).is_err());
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

fn tuya_device(model_id: &str, manufacturer: &str) -> DeviceRecord {
    DeviceRecord {
        manuf_name: Some(manufacturer.into()),
        ..device(model_id)
    }
}

fn names(list: &Json) -> Vec<&str> {
    list.as_array()
        .unwrap()
        .iter()
        .map(|e| {
            e.get("name")
                .and_then(Json::as_str)
                .unwrap_or_else(|| e["type"].as_str().unwrap())
        })
        .collect()
}

#[test]
fn nous_dz_definition_matches_zigbee2mqtt() {
    let reg = registry();
    let def = reg
        .find(Some("TS011F"), Some("_TZ3000_2iiimqs9"))
        .expect("DZ matched");
    assert_eq!((def.model.as_str(), def.vendor.as_str()), ("DZ", "Nous"));
    // other TS011F plugs are not this definition
    assert!(reg.find(Some("TS011F"), Some("_TZ3000_other")).is_none());
    let payload = def.payload(None);
    assert_eq!(
        names(&payload["exposes"]),
        [
            "switch",
            "power",
            "current",
            "voltage",
            "energy",
            "power_outage_memory",
            "indicator_mode",
            "linkquality"
        ]
    );
    assert_eq!(
        payload["exposes"][5],
        json!({"name":"power_outage_memory","label":"Power outage memory","access":7,"type":"enum","property":"power_outage_memory",
               "description":"Recover state after power outage","values":["on","off","restore"]})
    );
    assert_eq!(
        payload["exposes"][6],
        json!({"name":"indicator_mode","label":"Indicator mode","access":3,"type":"enum","property":"indicator_mode",
               "description":"Relay LED indicator mode","values":["off","on_off","off_on"]})
    );
    assert_eq!(
        names(&payload["options"]),
        [
            "time_start",
            "measurement_poll_interval",
            "power_calibration",
            "power_precision",
            "current_calibration",
            "current_precision",
            "voltage_calibration",
            "voltage_precision",
            "energy_calibration",
            "energy_precision",
            "state_action"
        ]
    );
    assert_eq!(
        payload["options"][1],
        json!({"name":"measurement_poll_interval","label":"Measurement poll interval","access":2,"type":"numeric",
               "property":"measurement_poll_interval","value_min":-1,
               "description":"This device does not support reporting electric measurements so it is polled instead. The default poll interval is 60 seconds, set to -1 to disable."})
    );
    assert_eq!(
        payload["options"][0]["values"],
        json!(["1970", "2000", "off"])
    );
    assert!(
        payload["options"][0]["description"]
            .as_str()
            .unwrap()
            .ends_with("Default for this device: \"off\"")
    );
}

#[test]
fn nous_dz_polling_follows_option() {
    let reg = registry();
    let def = reg.find(Some("TS011F"), Some("_TZ3000_2iiimqs9")).unwrap();
    assert_eq!(def.poll.len(), 1);
    let poll = &def.poll[0];
    assert_eq!(poll.interval(&Payload::new()), Some(60));
    assert_eq!(
        poll.interval(
            json!({"measurement_poll_interval": 10})
                .as_object()
                .unwrap()
        ),
        Some(10)
    );
    assert_eq!(
        poll.interval(
            json!({"measurement_poll_interval": -1})
                .as_object()
                .unwrap()
        ),
        None
    );
    assert_eq!(
        poll.actions,
        vec![native_read(
            "haElectricalMeasurement",
            &["rmsVoltage", "rmsCurrent", "activePower"]
        )]
    );
}

fn native_read(cluster: &str, attrs: &[&str]) -> Action {
    Action::Zcl(ZclAction::Read {
        endpoint: None,
        cluster: cluster.into(),
        attributes: attrs.iter().map(|a| a.to_string()).collect(),
        manufacturer_code: None,
    })
}

#[test]
fn nous_dz_converters() {
    let reg = registry();
    let def = reg.find(Some("TS011F"), Some("_TZ3000_2iiimqs9")).unwrap();
    let mut dev = tuya_device("TS011F", "_TZ3000_2iiimqs9");
    // divisors stored by the configure step (saveClusterAttributeKeyValue)
    for a in &def.configure {
        if let Action::Zcl(ZclAction::SaveAttributes { cluster, data, .. }) = a {
            dev.endpoint_mut(1).cache_attributes(cluster, data);
        }
    }
    assert_eq!(
        convert(
            &reg,
            &def,
            &dev,
            msg(
                "haElectricalMeasurement",
                "readResponse",
                json!({"rmsVoltage": 231, "rmsCurrent": 1234, "activePower": 250})
            )
        ),
        json!({"voltage": 231, "current": 1.23, "power": 250})
    );
    assert_eq!(
        convert(
            &reg,
            &def,
            &dev,
            msg(
                "seMetering",
                "attributeReport",
                json!({"currentSummDelivered": 12345})
            )
        ),
        json!({"energy": 123.45})
    );
    assert_eq!(
        convert(
            &reg,
            &def,
            &dev,
            msg(
                "genOnOff",
                "readResponse",
                json!({"onOff": 0, "moesStartUpOnOff": 2, "tuyaBacklightMode": 1})
            )
        ),
        json!({"state": "OFF", "power_outage_memory": "restore", "indicator_mode": "on_off"})
    );

    let state = Payload::new();
    let meta = Meta {
        endpoint_name: None,
        endpoints: &crate::devices::NO_ENDPOINTS,
        model: &def.model,
        device: &dev,
        options: &Payload::new(),
        state: &state,
        message: &Payload::new(),
    };
    let r = reg
        .convert_set(&def, "power_outage_memory", &json!("restore"), &meta)
        .unwrap();
    assert_eq!(
        r.actions,
        vec![Action::Zcl(ZclAction::Write {
            endpoint: None,
            cluster: "genOnOff".into(),
            attributes: vec![(
                "moesStartUpOnOff".into(),
                Some(crate::protocol::zcl::dt::ENUM8),
                json!(2)
            )],
            manufacturer_code: None,
            disable_response: false,
        })]
    );
    assert_eq!(
        Json::Object(r.state),
        json!({"power_outage_memory": "restore"})
    );
    let r = reg
        .convert_set(&def, "indicator_mode", &json!("OFF_ON"), &meta)
        .unwrap();
    assert!(
        matches!(&r.actions[0], Action::Zcl(ZclAction::Write { attributes, .. }) if attributes[0] == ("32769".into(), Some(crate::protocol::zcl::dt::ENUM8), json!(2)))
    );
    assert_eq!(Json::Object(r.state), json!({"indicator_mode": "off_on"}));
    assert!(
        reg.convert_set(&def, "power_outage_memory", &json!("previous"), &meta)
            .is_err()
    );
    assert!(reg.convert_get(&def, "indicator_mode", &meta).is_err());
    assert_eq!(
        reg.convert_get(&def, "power_outage_memory", &meta).unwrap(),
        vec![native_read("genOnOff", &["moesStartUpOnOff"])]
    );
}

#[test]
fn tuya_base_answers_time_sync_and_gateway_status() {
    let reg = registry();
    let def = reg.find(Some("TS011F"), Some("_TZ3000_2iiimqs9")).unwrap();
    let dev = tuya_device("TS011F", "_TZ3000_2iiimqs9");
    let state = Payload::new();
    let respond = |options: Json, msg_type: &str| {
        let options = options.as_object().cloned().unwrap();
        let meta = Meta {
            endpoint_name: None,
            endpoints: &crate::devices::NO_ENDPOINTS,
            model: &def.model,
            device: &dev,
            options: &options,
            state: &state,
            message: &Payload::new(),
        };
        reg.respond(&def, &msg("manuSpecificTuya", msg_type, json!({})), &meta)
    };
    // default time_start "off": no reply
    assert!(respond(json!({}), "commandMcuSyncTime").is_empty());
    let r = respond(json!({"time_start": "1970"}), "commandMcuSyncTime");
    assert!(
        matches!(&r[..], [Action::Zcl(ZclAction::Command { command: 0x24, cluster_specific: true, payload, .. })] if payload.len() == 10 && payload[..2] == [8, 0])
    );
    let r = respond(json!({}), "commandMcuGatewayConnectionStatus");
    assert!(
        matches!(&r[..], [Action::Zcl(ZclAction::Command { command: 0x25, payload, disable_response: true, .. })] if payload == &[1, 0, 1])
    );

    // 2024-01-01T00:00:00Z, UTC+1
    let p = native::tuya::sync_time_payload("2000", 1_704_067_200, 3600);
    let utc = 1_704_067_200u32 - 946_684_800;
    assert_eq!(p[2..6], utc.to_be_bytes());
    assert_eq!(p[6..10], (utc + 3600).to_be_bytes());
}

#[test]
fn ts0205_smoke_2_definition_matches_zigbee2mqtt() {
    let reg = registry();
    let def = reg
        .find(Some("TS0205"), Some("_TZ3210_up3pngle"))
        .expect("TS0205_smoke_2 matched");
    assert_eq!(
        (def.model.as_str(), def.vendor.as_str()),
        ("TS0205_smoke_2", "Tuya")
    );
    assert_eq!(
        def.payload(None)["exposes"],
        json!([
            {"name":"battery","label":"Battery","access":5,"type":"numeric","property":"battery","description":"Remaining battery in %",
             "category":"diagnostic","unit":"%","value_max":100,"value_min":0},
            {"name":"smoke","label":"Smoke","access":1,"type":"binary","property":"smoke",
             "description":"Indicates whether the device detected smoke","value_on":true,"value_off":false},
            {"name":"tamper","label":"Tamper","access":1,"type":"binary","property":"tamper",
             "description":"Indicates whether the device is tampered","category":"diagnostic","value_on":true,"value_off":false},
            {"name":"linkquality","label":"Linkquality","access":1,"type":"numeric","property":"linkquality","description":"Link quality (signal strength)",
             "category":"diagnostic","unit":"lqi","value_max":255,"value_min":0}
        ])
    );
    assert_eq!(def.payload(None)["options"], json!([]));
    assert_eq!(
        def.configure,
        vec![
            Action::Zcl(ZclAction::Bind {
                endpoint: None,
                cluster: "genPowerCfg".into()
            }),
            Action::Zcl(ZclAction::ConfigureReporting {
                endpoint: None,
                cluster: "genPowerCfg".into(),
                attribute: "batteryPercentageRemaining".into(),
                min: 3600,
                max: 65000,
                change: json!(0)
            }),
            native_read("genPowerCfg", &["batteryPercentageRemaining"]),
        ]
    );

    let dev = tuya_device("TS0205", "_TZ3210_up3pngle");
    // bit0 = alarm_1 (smoke), bit2 = tamper
    let out = convert(
        &reg,
        &def,
        &dev,
        msg(
            "ssIasZone",
            "commandStatusChangeNotification",
            json!({"zonestatus": 0b101}),
        ),
    );
    assert_eq!(out, json!({"smoke": true, "tamper": true}));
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
    assert_eq!(out, json!({"smoke": false, "tamper": false}));
    let out = convert(
        &reg,
        &def,
        &dev,
        msg(
            "genPowerCfg",
            "attributeReport",
            json!({"batteryPercentageRemaining": 200}),
        ),
    );
    assert_eq!(out, json!({"battery": 100}));
}

/// A temporary definitions directory with the given scripts.
fn scripts_dir(name: &str, files: &[(&str, &str)]) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("z2m-rs-test-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    for (file, content) in files {
        let path = dir.join(file);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, content).unwrap();
    }
    dir
}

fn devices_file(name: &str) -> String {
    std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("devices")
            .join(name),
    )
    .unwrap()
}

#[test]
fn scripts_in_brand_folders_are_found() {
    let dir = scripts_dir(
        "nested",
        &[
            ("sonoff/zbmini.rhai", &devices_file("sonoff/zbmini.rhai")),
            ("nous/dz.rhai", &devices_file("nous/dz.rhai")),
            ("notes.txt", "not a script"),
        ],
    );
    let reg = Registry::load_dir(&dir).unwrap();
    assert_eq!(reg.index.len(), 2);
    assert_eq!(reg.find(Some("01MINIZB"), None).unwrap().model, "ZBMINI");
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn fingerprint_match_wins_over_zigbee_model() {
    // a generic definition matching only by zigbee model, indexed first
    let generic = r#"device(#{ zigbee_model: ["TS0205"], model: "TS0205", vendor: "Tuya", description: "Smoke sensor" });"#;
    let dir = scripts_dir(
        "fingerprint",
        &[
            ("a_generic.rhai", generic),
            ("b_smoke.rhai", &devices_file("tuya/ts0205_smoke_2.rhai")),
        ],
    );
    let reg = Registry::load_dir(&dir).unwrap();
    assert_eq!(
        reg.find(Some("TS0205"), Some("_TZ3210_up3pngle"))
            .unwrap()
            .model,
        "TS0205_smoke_2"
    );
    assert_eq!(
        reg.find(Some("TS0205"), Some("_TYZB01_x")).unwrap().model,
        "TS0205"
    );
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn definitions_are_compiled_lazily_and_indexed_from_cache() {
    let dir = scripts_dir(
        "lazy",
        &[
            ("zbmini.rhai", &devices_file("sonoff/zbmini.rhai")),
            ("snzb04.rhai", &devices_file("sonoff/snzb_04.rhai")),
            ("dz.rhai", &devices_file("nous/dz.rhai")),
        ],
    );
    let cache = dir.join("index.json");
    let reg = Registry::load_dirs(&[(Location::Dir(&dir), Source::Native)], Some(&cache)).unwrap();
    assert_eq!(reg.index.len(), 3);
    assert_eq!(
        reg.loaded_files(),
        0,
        "nothing compiled before a device needs it"
    );
    assert!(cache.exists());

    let snzb04 = reg.find(Some("SNZB-04"), Some("SONOFF")).unwrap();
    assert_eq!(reg.loaded_files(), 1);
    // white label: own name, shared body, created once
    let wl = reg.find(Some("SNZB-04"), Some("eWeLink")).unwrap();
    assert_eq!(
        (wl.model.as_str(), wl.vendor.as_str()),
        ("SNZB-04_eWeLink", "eWeLink")
    );
    assert!(Arc::ptr_eq(&wl.body, &snzb04.body));
    assert!(Arc::ptr_eq(
        &wl,
        &reg.find(Some("SNZB-04"), Some("eWeLink")).unwrap()
    ));
    assert!(reg.find(Some("unknown"), None).is_none());
    assert_eq!(reg.loaded_files(), 1);

    // second start: the index comes from the cache, a changed script is re-indexed
    let reg2 = Registry::load_dirs(&[(Location::Dir(&dir), Source::Native)], Some(&cache)).unwrap();
    assert_eq!(reg2.index, reg.index);
    std::fs::write(
        dir.join("zbmini.rhai"),
        devices_file("sonoff/zbmini.rhai").replace("\"01MINIZB\"", "\"01MINIZB\", \"ZBMINI-X\""),
    )
    .unwrap();
    let reg3 = Registry::load_dirs(&[(Location::Dir(&dir), Source::Native)], Some(&cache)).unwrap();
    assert_eq!(reg3.find(Some("ZBMINI-X"), None).unwrap().model, "ZBMINI");
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn external_definitions_take_precedence_and_are_marked_external() {
    let external = r#"device(#{ zigbee_model: ["01MINIZB"], model: "ZBMINI-custom", vendor: "Me", description: "My switch",
                                extend: [on_off(#{ power_on_behavior: false })] });"#;
    let ext_dir = scripts_dir("external-ext", &[("zbmini.rhai", external)]);
    let native_dir = scripts_dir(
        "external-native",
        &[
            ("zbmini.rhai", &devices_file("sonoff/zbmini.rhai")),
            ("dz.rhai", &devices_file("nous/dz.rhai")),
        ],
    );
    let reg = Registry::load_dirs(
        &[
            (Location::Dir(&ext_dir), Source::External),
            (Location::Dir(&native_dir), Source::Native),
        ],
        None,
    )
    .unwrap();
    let def = reg.find(Some("01MINIZB"), Some("SONOFF")).unwrap();
    assert_eq!(
        (def.model.as_str(), def.source),
        ("ZBMINI-custom", Source::External)
    );
    assert_eq!(def.payload(None)["source"], "external");
    let dz = reg.find(Some("TS011F"), Some("_TZ3000_2iiimqs9")).unwrap();
    assert_eq!(dz.payload(None)["source"], "native");
    // without the external directory the native definition is used
    let reg = Registry::load_dirs(&[(Location::Dir(&native_dir), Source::Native)], None).unwrap();
    assert_eq!(
        reg.find(Some("01MINIZB"), Some("SONOFF")).unwrap().model,
        "ZBMINI"
    );
    // a missing external directory is fine, a missing native one is not
    let missing = native_dir.join("does-not-exist");
    let reg = Registry::load_dirs(
        &[
            (Location::Dir(&missing), Source::External),
            (Location::Dir(&native_dir), Source::Native),
        ],
        None,
    )
    .unwrap();
    assert_eq!(
        reg.find(Some("01MINIZB"), Some("SONOFF")).unwrap().model,
        "ZBMINI"
    );
    assert!(Registry::load_dirs(&[(Location::Dir(&missing), Source::Native)], None).is_err());
    let _ = std::fs::remove_dir_all(ext_dir);
    let _ = std::fs::remove_dir_all(native_dir);
}

#[test]
fn bundled_definitions_match_the_devices_directory() {
    let names: Vec<&str> = bundled::BUNDLED.iter().map(|(n, _)| *n).collect();
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("devices");
    let files: Vec<String> = rhai_files(&dir)
        .unwrap()
        .iter()
        .map(|p| {
            let rel = p.strip_prefix(&dir).unwrap();
            rel.components()
                .map(|c| c.as_os_str().to_string_lossy())
                .collect::<Vec<_>>()
                .join("/")
        })
        .collect();
    assert_eq!(names, files);
    assert!(
        names.iter().all(|n| n.matches('/').count() == 1),
        "one folder per brand: {names:?}"
    );
    let bundled = Registry::load_dirs(&[(Location::Bundled, Source::Native)], None).unwrap();
    let from_dir = registry();
    assert_eq!(bundled.index.len(), from_dir.index.len());
    assert_eq!(bundled.loaded_files(), 0);
    let def = bundled
        .find(Some("TS011F"), Some("_TZ3000_2iiimqs9"))
        .unwrap();
    assert_eq!((def.model.as_str(), def.source), ("DZ", Source::Native));
    assert_eq!(
        def.payload(None),
        from_dir
            .find(Some("TS011F"), Some("_TZ3000_2iiimqs9"))
            .unwrap()
            .payload(None)
    );
    // an external directory still takes precedence over the bundled definitions
    let external = r#"device(#{ zigbee_model: ["01MINIZB"], model: "Mine", vendor: "Me", description: "x" });"#;
    let ext_dir = scripts_dir("bundled-ext", &[("mine.rhai", external)]);
    let reg = Registry::load_dirs(
        &[
            (Location::Dir(&ext_dir), Source::External),
            (Location::Bundled, Source::Native),
        ],
        None,
    )
    .unwrap();
    assert_eq!(reg.find(Some("01MINIZB"), None).unwrap().model, "Mine");
    let _ = std::fs::remove_dir_all(ext_dir);
}

#[test]
fn script_converters_survive_dropping_top_level_code() {
    // SP-EUC01 converters are Rhai closures calling script functions; only the functions are kept
    let reg = registry();
    let def = reg.find(Some("lumi.plug.maeu01"), None).unwrap();
    let dev = device("lumi.plug.maeu01");
    let out = convert(
        &reg,
        &def,
        &dev,
        msg("manuSpecificLumi", "attributeReport", json!({"513": 1})),
    );
    assert_eq!(out, json!({"power_outage_memory": true}));
}

fn data(j: Json) -> Payload {
    j.as_object().cloned().unwrap()
}

fn set_with(
    reg: &Registry,
    def: &Definition,
    dev: &DeviceRecord,
    state: Json,
    message: Json,
    key: &str,
) -> anyhow::Result<SetResult> {
    let (state, message) = (data(state), data(message));
    let meta = Meta {
        endpoint_name: None,
        endpoints: &def.endpoints,
        model: &def.model,
        device: dev,
        options: &Payload::new(),
        state: &state,
        message: &message,
    };
    let value = message[key].clone();
    let index = reg.find_converter(def, key).expect("converter");
    reg.run_set(def, index, key, &value, &meta)
}

/// Configure steps with the per endpoint loops (`ForEachEndpoint`) unrolled.
fn flat_configure(def: &Definition) -> Vec<Action> {
    fn flat(a: &Action, out: &mut Vec<Action>) {
        match a {
            Action::ForEachEndpoint { actions, .. } => {
                for a in actions {
                    flat(a, out);
                }
            }
            other => out.push(other.clone()),
        }
    }
    let mut out = vec![];
    for a in &def.configure {
        flat(a, &mut out);
    }
    out
}

fn command_of(a: &Action) -> (&str, u8, &[u8]) {
    match a {
        Action::Zcl(ZclAction::Command {
            cluster,
            command,
            payload,
            ..
        }) => (cluster.as_str(), *command, payload.as_slice()),
        other => panic!("not a command: {other:?}"),
    }
}

#[test]
fn mccgq11lm_definition_and_lumi_struct() {
    let reg = registry();
    let def = reg
        .find(Some("lumi.sensor_magnet.aq2"), Some("LUMI"))
        .expect("MCCGQ11LM");
    let payload = def.payload(None);
    assert_eq!(
        names(&payload["exposes"]),
        [
            "battery",
            "contact",
            "device_temperature",
            "voltage",
            "power_outage_count",
            "trigger_count",
            "identify",
            "linkquality"
        ]
    );
    assert_eq!(
        names(&payload["options"]),
        ["device_temperature_calibration", "identify_timeout"]
    );
    let dev = device("lumi.sensor_magnet.aq2");
    let report = json!({"65281": {"1": 2950, "3": 23, "4": 5032, "5": 3, "6": 65540, "100": 0}});
    assert_eq!(
        convert(&reg, &def, &dev, msg("genBasic", "attributeReport", report)),
        json!({"voltage": 2950, "battery": 67, "device_temperature": 23, "power_outage_count": 2, "trigger_count": 3, "contact": true})
    );
    assert_eq!(
        convert(
            &reg,
            &def,
            &dev,
            msg("genOnOff", "attributeReport", json!({"onOff": 1}))
        ),
        json!({"contact": false})
    );
    // configure: checkin interval, power source
    assert!(def.configure.contains(&Action::SetDeviceField {
        field: "powerSource".into(),
        value: json!("Battery"),
        only_if: None
    }));
    assert!(def.configure.contains(&Action::SetDeviceField {
        field: "checkinInterval".into(),
        value: json!(3600),
        only_if: None
    }));
    let r = reg
        .convert_set(
            &def,
            "identify",
            &json!("identify"),
            &Meta {
                endpoint_name: None,
                endpoints: &crate::devices::NO_ENDPOINTS,
                model: "",
                device: &dev,
                options: &data(json!({"identify_timeout": 10})),
                state: &Payload::new(),
                message: &Payload::new(),
            },
        )
        .unwrap();
    assert_eq!(
        command_of(&r.actions[0]),
        ("genIdentify", 0x00, &[10u8, 0][..])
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
        device_type: "EndDevice".into(),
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

#[test]
fn qt06_2_tuya_datapoints() {
    let reg = registry();
    let def = reg
        .find(Some("TS0601"), Some("_TZE200_a7sghmms"))
        .expect("QT06_2");
    assert_eq!(
        (def.model.as_str(), def.vendor.as_str()),
        ("QT06_2", "GIEX")
    );
    assert_eq!(
        reg.find(Some("TS0601"), Some("_TZE204_7ytb3h8u"))
            .unwrap()
            .model,
        "GX02"
    );
    assert!(
        def.payload(None)["options"][0]["description"]
            .as_str()
            .unwrap()
            .ends_with("Default for this device: \"1970\"")
    );
    let dev = tuya_device("TS0601", "_TZE200_a7sghmms");
    let report = |dps: Json| {
        msg(
            "manuSpecificTuya",
            "commandDataReport",
            json!({"seq": 1, "dpValues": dps}),
        )
    };
    let dp =
        |dp: u8, datatype: u8, data: Json| json!({"dp": dp, "datatype": datatype, "data": data});
    assert_eq!(
        convert(&reg, &def, &dev, report(json!([dp(2, 1, json!([1]))]))),
        json!({"state": "ON"})
    );
    assert_eq!(
        convert(&reg, &def, &dev, report(json!([dp(1, 1, json!([0]))]))),
        json!({"mode": "duration"})
    );
    assert_eq!(
        convert(
            &reg,
            &def,
            &dev,
            report(json!([dp(108, 2, json!([0, 0, 0, 87]))]))
        ),
        json!({"battery": 87})
    );
    let duration: Vec<u8> = b"00:10:00,0".to_vec();
    assert_eq!(
        convert(
            &reg,
            &def,
            &dev,
            report(json!([dp(114, 3, json!(duration))]))
        ),
        json!({"last_irrigation_duration": "00:10:00"})
    );
    // first known datapoint wins, unknown ones are skipped
    assert_eq!(
        convert(
            &reg,
            &def,
            &dev,
            report(json!([
                dp(77, 2, json!([0, 0, 0, 1])),
                dp(111, 2, json!([0, 0, 0, 25])),
                dp(2, 1, json!([0]))
            ]))
        ),
        json!({"water_consumed": 25})
    );
    assert_eq!(
        convert(
            &reg,
            &def,
            &dev,
            report(json!([
                dp(106, 2, json!([0, 0, 0, 1])),
                dp(2, 1, json!([0]))
            ]))
        ),
        json!({})
    );

    let r = set_with(
        &reg,
        &def,
        &dev,
        json!({"mode": "duration"}),
        json!({"irrigation_target": 5}),
        "irrigation_target",
    )
    .unwrap();
    let (cluster, id, p) = command_of(&r.actions[0]);
    assert_eq!(
        (cluster, id, &p[2..]),
        ("manuSpecificTuya", 0x00, &[104u8, 2, 0, 4, 0, 0, 0, 10][..])
    );
    assert_eq!(Json::Object(r.state), json!({"irrigation_target": 10}));
    let r = set_with(&reg, &def, &dev, json!({}), json!({"state": "ON"}), "state").unwrap();
    assert_eq!(&command_of(&r.actions[0]).2[2..], &[2u8, 1, 0, 1, 1]);
    assert!(r.state.is_empty());
    let r = set_with(
        &reg,
        &def,
        &dev,
        json!({}),
        json!({"mode": "capacity"}),
        "mode",
    )
    .unwrap();
    assert_eq!(&command_of(&r.actions[0]).2[2..], &[1u8, 1, 0, 1, 1]);

    // tuyaBase({forceTimeUpdates, timeStart: "1970"}): the time is pushed on the first message, then hourly
    let meta = Meta {
        endpoint_name: None,
        endpoints: &crate::devices::NO_ENDPOINTS,
        model: &def.model,
        device: &dev,
        options: &Payload::new(),
        state: &Payload::new(),
        message: &Payload::new(),
    };
    let r = reg.respond(&def, &report(json!([])), &meta);
    assert!(matches!(
        &r[..],
        [Action::Zcl(ZclAction::Command { command: 0x24, .. })]
    ));
    assert!(reg.respond(&def, &report(json!([])), &meta).is_empty());
    assert!(matches!(
        &reg.respond(
            &def,
            &msg("manuSpecificTuya", "commandMcuSyncTime", json!({})),
            &meta
        )[..],
        [Action::Zcl(ZclAction::Command { command: 0x24, .. })]
    ));
}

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
    let r = set(
        json!({"state": "OFF", "brightness": 0}),
        json!({"state": "ON"}),
        "state",
    );
    assert_eq!(
        command_of(&r.actions[0]),
        ("genLevelCtrl", 0x04, &[80u8, 1, 0, 0, 0][..])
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

/// Prints the `bridge/devices` definition payload of the device with `$Z2M_DEF_MODEL_ID` /
/// `$Z2M_DEF_MANUFACTURER` (used by the migrate-converter skill to compare with
/// herdsman-converters). Scripts come from `$Z2M_DEF_DIR` (default: devices/).
#[test]
#[ignore = "prints a definition, run with Z2M_DEF_MODEL_ID=<modelID>"]
fn print_definition_payload() {
    let Ok(model_id) = std::env::var("Z2M_DEF_MODEL_ID") else {
        return;
    };
    let manufacturer = std::env::var("Z2M_DEF_MANUFACTURER").ok();
    let dir = std::env::var("Z2M_DEF_DIR")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|_| Path::new(env!("CARGO_MANIFEST_DIR")).join("devices"));
    let reg = Registry::load_dir(&dir).expect("device scripts load");
    let mut dev = device(&model_id);
    dev.manuf_name = manufacturer;
    // a definition matching only by fingerprint endpoints is found by its model
    let by_model = || {
        let model = std::env::var("Z2M_DEF_MODEL").ok()?;
        let i = reg.index.iter().position(|e| e.model == model)?;
        reg.definition(i)
    };
    let def = reg
        .find_device(&dev)
        .or_else(by_model)
        .expect("no definition matches the device");
    let mut payload = def.payload(Some(&dev));
    payload["zigbee_model"] = json!(def.zigbee_model);
    println!("DEFINITION-JSON {payload}");
}

// --- Shelly -------------------------------------------------------------------------------------

/// A Shelly device with its own IEEE address (the duplicate-message store is process wide).
fn shelly_device(model_id: &str, ieee: &str) -> DeviceRecord {
    DeviceRecord {
        ieee_addr: ieee.into(),
        manuf_name: Some("Shelly".into()),
        ..device(model_id)
    }
}

fn cmd(cluster: &str, msg_type: &str, endpoint: u8, tsn: u8, data: Json) -> ZclMessage {
    ZclMessage {
        endpoint,
        tsn,
        ..msg(cluster, msg_type, data)
    }
}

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

/// The inner ZCL action of a Shelly action (endpoint 239, profile 0xC001).
fn shelly_zcl(a: &Action) -> &ZclAction {
    let a = match a {
        Action::Optional(inner) => inner,
        other => other,
    };
    match a {
        Action::WithProfile { profile, action } => {
            assert_eq!(*profile, 0xc001);
            action
        }
        other => panic!("not a Shelly profile action: {other:?}"),
    }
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
        endpoint_name: None,
        endpoints: &crate::devices::NO_ENDPOINTS,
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
        endpoint_name: None,
        endpoints: &crate::devices::NO_ENDPOINTS,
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
    let actions = native::shelly::rpc_send(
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

#[test]
fn electricity_meter_like_herdsman() {
    let reg = registry();
    let def = reg.find(Some("EM Mini"), None).expect("S4EM-001PXCEU16");
    let dev = shelly_device("EM Mini", "0x8c65a3fffe000011");
    let mut with_divisors = dev.clone();
    with_divisors.endpoint_mut(1).cache_attributes(
        "haElectricalMeasurement",
        &data(json!({"acPowerMultiplier": 1, "acPowerDivisor": 10, "acFrequencyMultiplier": 1, "acFrequencyDivisor": 100})),
    );
    assert_eq!(
        convert(
            &reg,
            &def,
            &with_divisors,
            msg(
                "haElectricalMeasurement",
                "attributeReport",
                json!({"activePower": 1234, "acFrequency": 4998})
            )
        ),
        json!({"power": 123.4, "ac_frequency": 49.98})
    );
    // configure: divisor / multiplier reads, bind, scaled reporting per attribute, then reads
    let reporting: Vec<(String, String, String)> = flat_configure(&def)
        .iter()
        .filter_map(|a| match a {
            Action::ScaledReporting {
                divisor, action, ..
            } => match &**action {
                ZclAction::ConfigureReporting {
                    cluster, attribute, ..
                } => Some((cluster.clone(), attribute.clone(), divisor.clone())),
                _ => None,
            },
            _ => None,
        })
        .collect();
    let r = |c: &str, a: &str, d: &str| (c.to_string(), a.to_string(), d.to_string());
    assert_eq!(
        reporting,
        vec![
            r("haElectricalMeasurement", "activePower", "acPowerDivisor"),
            r("haElectricalMeasurement", "rmsCurrent", "acCurrentDivisor"),
            r(
                "haElectricalMeasurement",
                "acFrequency",
                "acFrequencyDivisor"
            ),
            r("haElectricalMeasurement", "rmsVoltage", "acVoltageDivisor"),
            r("seMetering", "currentSummDelivered", "divisor"),
            r("seMetering", "currentSummReceived", "divisor"),
        ]
    );
    // the Wi-Fi refresh is part of configure too
    assert!(flat_configure(&def).iter().any(
        |a| matches!(a, Action::Optional(inner) if matches!(&**inner, Action::WithProfile { .. }))
    ));
}

// --- multi endpoint -------------------------------------------------------------------------------

/// A device with these endpoints (`(id, input clusters, output clusters)`).
fn with_endpoints(mut dev: DeviceRecord, endpoints: &[(u8, &[u16], &[u16])]) -> DeviceRecord {
    dev.ep_list = endpoints.iter().map(|e| e.0).collect();
    for (id, input, output) in endpoints {
        let ep = dev.endpoint_mut(*id);
        ep.in_cluster_list = input.to_vec();
        ep.out_cluster_list = output.to_vec();
    }
    dev
}

/// The Shelly 2PM Gen4 in switch mode (second fingerprint: inputs wired).
fn shelly_2pm(ieee: &str) -> DeviceRecord {
    let mut dev = with_endpoints(
        shelly_device("2PM", ieee),
        &[
            (1, &[0, 3, 4, 5, 6, 2820, 1794], &[25]),
            (2, &[4, 5, 6, 2820, 1794], &[]),
            (3, &[7], &[3, 4, 5, 6]),
            (4, &[7], &[3, 4, 5, 6]),
            (5, &[], &[3, 4, 6, 8, 258]),
            (239, &[64513, 64514], &[]),
            (242, &[], &[33]),
        ],
    );
    let profiles = [
        (1, 260, 266),
        (2, 260, 266),
        (239, 49153, 8193),
        (242, 41440, 97),
    ];
    for (id, profile, device_id) in profiles {
        let ep = dev.endpoint_mut(id);
        ep.prof_id = Some(profile);
        ep.dev_id = Some(device_id);
    }
    dev
}

/// The RPC message written by `actions` (`txCtl` then `data` chunks).
fn rpc_message(actions: &[Action]) -> Json {
    let data: String = actions
        .iter()
        .filter_map(|a| match shelly_zcl(a) {
            ZclAction::Write { attributes, .. } if attributes[0].0 == "data" => {
                attributes[0].2.as_str().map(String::from)
            }
            _ => None,
        })
        .collect();
    serde_json::from_str(&data).unwrap()
}

/// zigbee2mqtt's publish.ts for one key: route, `convertSet` with `meta.endpoint_name`, actions
/// sent to the addressed endpoint and the optimistic state with the endpoint name.
fn set_routed(
    reg: &Registry,
    def: &Definition,
    dev: &DeviceRecord,
    topic_endpoint: Option<&str>,
    key: &str,
    value: Json,
) -> anyhow::Result<(Vec<Action>, Payload)> {
    let routed = reg.route(def, dev, topic_endpoint, key)?;
    let index = routed
        .converter
        .ok_or_else(|| anyhow::anyhow!("No converter available for '{}'", routed.key))?;
    let message = Registry::strip_endpoint(
        &data(json!({ key: value.clone() })),
        routed.endpoint_name.as_deref(),
    );
    let meta = Meta {
        endpoint_name: routed.endpoint_name.as_deref(),
        endpoints: &def.endpoints,
        model: &def.model,
        device: dev,
        options: &Payload::new(),
        state: &Payload::new(),
        message: &message,
    };
    let r = reg.run_set(def, index, &routed.key, &value, &meta)?;
    let actions = r
        .actions
        .into_iter()
        .map(|a| match routed.endpoint {
            Some(ep) => a.with_default_endpoint(ep),
            None => a,
        })
        .collect();
    let state = match &routed.endpoint_name {
        Some(n) => r
            .state
            .into_iter()
            .map(|(k, v)| (format!("{k}_{n}"), v))
            .collect(),
        None => r.state,
    };
    Ok((actions, state))
}

fn zcl_endpoint(a: &Action) -> Option<u8> {
    match a {
        Action::Zcl(z) => z.target().1,
        Action::ExpectRead { action, .. } | Action::WithProfile { action, .. } => action.target().1,
        Action::Optional(a) => zcl_endpoint(a),
        other => panic!("{other:?}"),
    }
}

#[test]
fn shelly_2pm_endpoint_names_route_set_and_postfix_reports() {
    let reg = registry();
    let dev = shelly_2pm("0x8c65a3fffe000101");
    let def = reg.find_device(&dev).expect("2PM switch mode");
    assert_eq!(def.model, "S4SW-002P16EU-SWITCH");
    // reports are published with the endpoint name of the relay
    assert_eq!(
        convert(
            &reg,
            &def,
            &dev,
            cmd("genOnOff", "attributeReport", 2, 1, json!({"onOff": 1}))
        ),
        json!({"state_l2": "ON"})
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
                2,
                json!({"activePower": 12})
            )
        ),
        json!({"power_l1": 12})
    );
    // `state_l2`: the endpoint comes from the key, the state gets it back
    let (actions, state) = set_routed(&reg, &def, &dev, None, "state_l2", json!("OFF")).unwrap();
    assert_eq!(command_of(&actions[0]), ("genOnOff", 0x00, &[][..]));
    assert_eq!(zcl_endpoint(&actions[0]), Some(2));
    assert_eq!(Json::Object(state), json!({"state_l2": "OFF"}));
    // toggle uses the cached state of the addressed endpoint
    let routed = reg.route(&def, &dev, None, "state_l1").unwrap();
    let cached = data(json!({"state": "OFF", "state_l1": "ON"}));
    let message = data(json!({"state": "TOGGLE"}));
    let meta = Meta {
        endpoint_name: routed.endpoint_name.as_deref(),
        endpoints: &def.endpoints,
        model: &def.model,
        device: &dev,
        options: &Payload::new(),
        state: &cached,
        message: &message,
    };
    let r = reg
        .run_set(
            &def,
            routed.converter.unwrap(),
            "state",
            &json!("TOGGLE"),
            &meta,
        )
        .unwrap();
    assert_eq!(
        Json::Object(r.state),
        json!({"state": "OFF"}),
        "becomes state_l1"
    );
    // `<device>/l1/set` with `state`
    let (actions, state) = set_routed(&reg, &def, &dev, Some("l1"), "state", json!("ON")).unwrap();
    assert_eq!(zcl_endpoint(&actions[0]), Some(1));
    assert_eq!(Json::Object(state), json!({"state_l1": "ON"}));
    // a numeric endpoint is published with its name
    let routed = reg.route(&def, &dev, Some("2"), "state").unwrap();
    assert_eq!(
        (routed.endpoint_name.as_deref(), routed.endpoint),
        (Some("l2"), Some(2))
    );
    // on_off only handles its endpoints: a plain `state` has no converter (as in zigbee2mqtt)
    assert_eq!(
        reg.route(&def, &dev, None, "state").unwrap().converter,
        None
    );
    assert!(reg.route(&def, &dev, Some("x"), "state").is_err());
    // meta.message loses the endpoint name
    assert_eq!(
        Json::Object(Registry::strip_endpoint(
            &data(json!({"state_l1": "ON", "brightness": 3})),
            Some("l1")
        )),
        json!({"brightness": 3, "state": "ON"})
    );
}

#[test]
fn shelly_switch_inputs_by_endpoint_name() {
    let reg = registry();
    let dev = shelly_2pm("0x8c65a3fffe000102");
    let def = reg.find_device(&dev).unwrap();
    // inputs sw1 / sw2 are endpoints 3 / 4 of the switch mode 2PM
    assert_eq!(
        convert(
            &reg,
            &def,
            &dev,
            cmd("genOnOff", "commandToggle", 3, 10, json!({}))
        ),
        json!({"action": "input_1_toggle"})
    );
    assert_eq!(
        convert(
            &reg,
            &def,
            &dev,
            cmd(
                "genScenes",
                "commandRecall",
                4,
                11,
                json!({"groupid": 0, "sceneid": 2})
            )
        ),
        json!({"action": "input_2_double"})
    );
    // a command from a relay endpoint is not an input event
    assert_eq!(
        convert(
            &reg,
            &def,
            &dev,
            cmd("genOnOff", "commandOn", 1, 12, json!({}))
        ),
        json!({})
    );
    assert_eq!(
        convert(
            &reg,
            &def,
            &dev,
            cmd(
                "genOnOffSwitchCfg",
                "readResponse",
                3,
                13,
                json!({"switchType": 1})
            )
        ),
        json!({"switch_type_sw1": "momentary"})
    );
    // the input type is set over RPC: sw2 is input id 1
    let (actions, state) = set_routed(
        &reg,
        &def,
        &dev,
        None,
        "switch_type_sw2",
        json!("momentary"),
    )
    .unwrap();
    assert_eq!(
        rpc_message(&actions),
        json!({"id": 1, "method": "Input.SetConfig", "params": {"id": 1, "config": {"type": "button"}}})
    );
    assert_eq!(Json::Object(state), json!({"switch_type_sw2": "momentary"}));
    // the input mode too, sw1 is switch id 0
    let (actions, state) =
        set_routed(&reg, &def, &dev, None, "switch_mode_sw1", json!("detached")).unwrap();
    assert_eq!(
        rpc_message(&actions)["params"],
        json!({"id": 0, "config": {"in_mode": "detached"}})
    );
    assert_eq!(Json::Object(state), json!({"switch_mode_sw1": "detached"}));
    // reading the input type reads the addressed endpoint
    let routed = reg.route(&def, &dev, None, "switch_type_sw2").unwrap();
    let meta = Meta {
        endpoint_name: routed.endpoint_name.as_deref(),
        endpoints: &def.endpoints,
        model: &def.model,
        device: &dev,
        options: &Payload::new(),
        state: &Payload::new(),
        message: &Payload::new(),
    };
    let reads = reg.convert_get(&def, "switch_type", &meta).unwrap();
    // no endpoint of its own: the controller sends it to the routed endpoint
    assert_eq!(routed.endpoint, Some(4));
    assert!(matches!(
        &reads[0],
        Action::Zcl(ZclAction::Read { endpoint: None, cluster, attributes, .. })
            if cluster == "genOnOffSwitchCfg" && attributes == &["switchType"]
    ));
}

#[test]
fn shelly_device_dependent_exposes_follow_the_endpoints() {
    let reg = registry();
    let props = |def: &Definition, dev: Option<&DeviceRecord>| -> Vec<String> {
        def.exposes_for(dev)
            .iter()
            .filter_map(|e| e.property.clone())
            .collect()
    };
    // 1L with both inputs wired
    let dev = with_endpoints(
        shelly_device("1L", "0x8c65a3fffe000103"),
        &[
            (1, &[0, 3, 4, 5, 6], &[]),
            (2, &[7], &[6]),
            (3, &[7], &[6]),
            (239, &[64513, 64514], &[]),
        ],
    );
    let def = reg.find_device(&dev).unwrap();
    let p = props(&def, Some(&dev));
    for key in [
        "switch_type_sw1",
        "switch_type_sw2",
        "momentary_toggle_binding_sw1",
        "switch_mode_sw1",
    ] {
        assert!(p.contains(&key.to_string()), "{key} in {p:?}");
    }
    // the action of the device dependent exposes stays first (it is not merged)
    assert_eq!(p[0], "action");
    // without the RPC endpoint there is no input mode; the dummy device has all input types
    let no_rpc = with_endpoints(
        shelly_device("1L", "0x8c65a3fffe000104"),
        &[(1, &[0, 3, 4, 5, 6], &[]), (2, &[7], &[6])],
    );
    let p = props(&def, Some(&no_rpc));
    assert!(
        p.contains(&"switch_type_sw1".to_string()) && !p.contains(&"switch_type_sw2".to_string())
    );
    assert!(!p.contains(&"switch_mode_sw1".to_string()));
    let p = props(&def, None);
    assert!(
        p.contains(&"switch_type_sw2".to_string()) && !p.contains(&"switch_mode_sw1".to_string())
    );
    // 1 Mini without a wired input: no endpoint names at all, so nothing is postfixed
    let mini = with_endpoints(
        shelly_device("Mini1", "0x8c65a3fffe000105"),
        &[(1, &[0, 3, 4, 5, 6], &[]), (239, &[64513, 64514], &[])],
    );
    let def = reg.find_device(&mini).unwrap();
    assert!(def.endpoints.names(Some(&mini)).is_empty());
    assert!(!props(&def, Some(&mini)).iter().any(|p| p.ends_with("_sw1")));
    assert_eq!(
        convert(
            &reg,
            &def,
            &mini,
            cmd("genOnOff", "attributeReport", 1, 1, json!({"onOff": 0}))
        ),
        json!({"state": "OFF"})
    );
}

#[test]
fn shelly_momentary_toggle_binding_checks_the_switch_type() {
    let reg = registry();
    let dev = with_endpoints(
        shelly_device("I4", "0x8c65a3fffe000106"),
        &[
            (1, &[7], &[6]),
            (2, &[7], &[6]),
            (3, &[7], &[6]),
            (4, &[7], &[6]),
            (239, &[64513, 64514], &[]),
        ],
    );
    let def = reg.find_device(&dev).unwrap();
    let (actions, state) = set_routed(
        &reg,
        &def,
        &dev,
        None,
        "momentary_toggle_binding_sw3",
        json!("ON"),
    )
    .unwrap();
    assert!(matches!(
        &actions[0],
        Action::ExpectRead { action, attribute, value, .. }
            if attribute == "switchType" && *value == json!(1) && action.target() == ("genOnOffSwitchCfg", Some(3))
    ));
    assert!(matches!(
        &actions[1],
        Action::Zcl(ZclAction::Write { endpoint: Some(3), attributes, .. })
            if attributes[0].0 == "switchActions" && attributes[0].2 == json!(2)
    ));
    assert_eq!(
        Json::Object(state),
        json!({"momentary_toggle_binding_sw3": "ON"})
    );
    assert!(
        set_routed(
            &reg,
            &def,
            &dev,
            None,
            "momentary_toggle_binding_sw3",
            json!("on")
        )
        .is_err()
    );
    assert_eq!(
        convert(
            &reg,
            &def,
            &dev,
            cmd(
                "genOnOffSwitchCfg",
                "attributeReport",
                2,
                1,
                json!({"switchActions": 2})
            )
        ),
        json!({"momentary_toggle_binding_sw2": "ON"})
    );
    // configure: each input endpoint the device has
    assert!(matches!(
        &def.configure[0],
        Action::ForEachEndpoint { endpoints: EndpointSelector::Ids(ids), actions } if ids == &[1, 2, 3, 4] && actions.len() == 3
    ));
}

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
