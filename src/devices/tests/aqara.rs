use serde_json::{Value as Json, json};

use super::*;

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
    assert_eq!(def.device_type, Some(DeviceType::Router));
    assert_eq!(def.poll[0].interval_secs, 1800);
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
        store: reg.store(),
        target: ConvertTarget::None,
        endpoint_name: None,
        endpoints: &NO_ENDPOINTS,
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
                store: reg.store(),
                target: ConvertTarget::None,
                endpoint_name: None,
                endpoints: &NO_ENDPOINTS,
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
