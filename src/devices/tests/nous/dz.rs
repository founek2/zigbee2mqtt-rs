use serde_json::{Value as Json, json};

use super::*;

#[test]
fn nous_dz_definition_matches_zigbee2mqtt() {
    let reg = registry();
    let def = reg
        .find(Some("TS011F"), Some("_TZ3000_2iiimqs9"))
        .expect("DZ matched");
    assert_eq!((def.model.as_str(), def.vendor.as_str()), ("DZ", "Nous"));
    // other TS011F plugs are TS011F_plug_1 (by its zigbee model), like in zigbee2mqtt
    assert_eq!(
        reg.find(Some("TS011F"), Some("_TZ3000_other"))
            .expect("TS011F_plug_1")
            .model,
        "TS011F_plug_1"
    );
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
        // herdsman polls `device.getEndpoint(1)`
        vec![
            native_read(
                "haElectricalMeasurement",
                &["rmsVoltage", "rmsCurrent", "activePower"]
            )
            .with_default_endpoint(1)
        ]
    );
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
