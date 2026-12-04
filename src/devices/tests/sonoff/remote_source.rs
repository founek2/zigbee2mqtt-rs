//! SNZB-02DR2: firmware gated exposes and the remote sources. The fixtures are herdsman's
//! `definition.exposes(device)` for firmware 1.0.4 and 1.0.5; the expected writes, states and
//! payloads come from herdsman's converters run in node against a mock endpoint.

use serde_json::{Value as Json, json};

use super::*;

fn snzb_02dr2(firmware: &str) -> DeviceRecord {
    DeviceRecord {
        sw_build_id: Some(firmware.into()),
        ..device("SNZB-02DR2")
    }
}

/// A write as herdsman logs it: `{attribute: {value, type}}`.
fn write_of(a: &Action) -> Json {
    let Action::Zcl(ZclAction::Write {
        cluster,
        attributes,
        ..
    }) = a
    else {
        panic!("not a write: {a:?}")
    };
    assert_eq!(cluster, "customSonoffSnzb02dr2");
    let (attribute, data_type, value) = &attributes[0];
    json!({ attribute: {"value": value, "type": data_type} })
}

fn is_read(a: &Action) -> bool {
    matches!(a, Action::Zcl(ZclAction::Read { cluster, attributes, .. })
        if cluster == "customSonoffSnzb02dr2" && attributes == &["24590", "24606"])
}

fn exposes(reg: &Registry, dev: &DeviceRecord) -> Json {
    let def = reg.find_device(dev).expect("SNZB-02DR2");
    Json::Array(
        def.exposes_for(Some(dev))
            .iter()
            .map(|e| serde_json::to_value(e).unwrap())
            .filter(|e| e["name"] != "linkquality")
            .collect(),
    )
}

#[test]
fn snzb_02dr2_exposes_follow_the_firmware() {
    let reg = registry();
    let legacy: Json =
        serde_json::from_str(include_str!("fixtures/snzb_02dr2_exposes_1.0.4.json")).unwrap();
    let remote: Json =
        serde_json::from_str(include_str!("fixtures/snzb_02dr2_exposes_1.0.5.json")).unwrap();
    assert_eq!(exposes(&reg, &snzb_02dr2("1.0.4")), legacy);
    assert_eq!(exposes(&reg, &snzb_02dr2("1.0.5")), remote);
}

#[test]
fn snzb_02dr2_remote_source_writes() {
    let reg = registry();
    let dev = snzb_02dr2("1.0.5");
    let def = reg.find_device(&dev).unwrap();
    // no cached status: the status is enabled first
    let r = set_with(
        &reg,
        &def,
        &dev,
        json!({}),
        json!({"source_1_temperature": 22.36}),
        "source_1_temperature",
    )
    .unwrap();
    let Action::OnStatus { actions, .. } = &r.actions[1] else {
        panic!("{:?}", r.actions)
    };
    assert_eq!(
        write_of(&r.actions[0]),
        json!({"24590": {"value": 1, "type": 32}})
    );
    assert_eq!(
        write_of(&actions[0]),
        json!({"24606": {"value": {"elementType": 32, "elements": [1,1,0,3,7,1,0,0,1,2,188,8]}, "type": 72}})
    );
    assert!(is_read(&r.actions[2]));
    assert_eq!(
        r.state,
        data(
            json!({"source_1_temperature": 22.36, "source_1_temperature_state": "online",
                    "remote_source_status": "using"})
        )
    );

    // a cached "using" status: only the item, and after INVALID_VALUE the status and every item
    let state = json!({"remote_source_status": "using", "source_2_humidity": 55.5,
                       "source_2_humidity_state": "online"});
    let r = set_with(
        &reg,
        &def,
        &dev,
        state,
        json!({"source_1_temperature_state": "offline"}),
        "source_1_temperature_state",
    )
    .unwrap();
    let Action::OnStatus { actions, on_status } = &r.actions[0] else {
        panic!("{:?}", r.actions)
    };
    assert_eq!(
        write_of(&actions[0]),
        json!({"24606": {"value": {"elementType": 32, "elements": [1,1,0,3,5,1,0,0,2,0]}, "type": 72}})
    );
    let (status, retry) = &on_status[0];
    assert_eq!(*status, 0x87, "INVALID_VALUE");
    assert_eq!(
        retry.iter().map(write_of).collect::<Vec<_>>(),
        [
            json!({"24590": {"value": 1, "type": 32}}),
            json!({"24606": {"value": {"elementType": 32,
                   "elements": [1,1,0,3,11,2,0,0,2,0,1,1,1,2,174,21]}, "type": 72}}),
        ]
    );
    assert!(
        matches!(&on_status[1], (0x86, a) if matches!(&a[..], [Action::Fail(m)]
        if m.starts_with("The device rejected remote source attribute 0x601E")))
    );
    assert!(is_read(&r.actions[1]));
    assert_eq!(
        r.state,
        data(json!({"source_1_temperature_state": "offline"}))
    );

    let r = set_with(
        &reg,
        &def,
        &dev,
        json!({}),
        json!({"remote_source_status": "unbound"}),
        "remote_source_status",
    )
    .unwrap();
    assert_eq!(
        write_of(&r.actions[0]),
        json!({"24590": {"value": 0, "type": 32}})
    );
    assert!(is_read(&r.actions[1]));
    assert_eq!(
        r.state,
        data(json!({"remote_source_status": "unbound",
            "source_1_temperature_state": "unbound", "source_1_temperature": null,
            "source_2_temperature_state": "unbound", "source_2_temperature": null,
            "source_1_humidity_state": "unbound", "source_1_humidity": null,
            "source_2_humidity_state": "unbound", "source_2_humidity": null}))
    );
}

#[test]
fn snzb_02dr2_remote_source_reports() {
    let reg = registry();
    let dev = snzb_02dr2("1.0.5");
    let def = reg.find_device(&dev).unwrap();
    let read = |data: Json| msg("customSonoffSnzb02dr2", "readResponse", data);
    assert_eq!(
        convert(
            &reg,
            &def,
            &dev,
            read(json!({"temperatureSensorSelect": 1,
                "remoteSourceItems": [1,1,0,3,11,2,0,0,1,2,0x34,0x08,1,1,2,0]}))
        ),
        json!({"temperature_sensor_select": "external", "remote_source_status": "using",
               "source_1_temperature_state": "online", "source_1_temperature": 21,
               "source_2_humidity_state": "offline"})
    );
    assert_eq!(
        convert(
            &reg,
            &def,
            &dev,
            read(json!({"temperatureSensorSelect": 1, "remoteSourceItems": [1,1,0,3,1,0]}))
        ),
        json!({"temperature_sensor_select": "external", "remote_source_status": "using",
            "source_1_temperature_state": "unbound", "source_1_temperature": null,
            "source_2_temperature_state": "unbound", "source_2_temperature": null,
            "source_1_humidity_state": "unbound", "source_1_humidity": null,
            "source_2_humidity_state": "unbound", "source_2_humidity": null})
    );
}
