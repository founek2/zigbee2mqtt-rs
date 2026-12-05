//! Tuya switches and plugs (`tuya::on_off`). Expected frames and states were produced by running
//! zigbee-herdsman-converters 26.125.0's `tuyaOnOff` converters with a mock endpoint.

use serde_json::{Value as Json, json};

use super::*;

fn find(
    reg: &Registry,
    model_id: &str,
    manufacturer: &str,
    model: &str,
) -> (Arc<Definition>, DeviceRecord) {
    let dev = DeviceRecord {
        ieee_addr: format!("0x00124b00000{:05x}", model.len() * 31 + manufacturer.len()),
        ..tuya_device(model_id, manufacturer)
    };
    let def = reg.find_device(&dev).expect(model);
    assert_eq!(def.model, model);
    (def, dev)
}

fn write_of(a: &Action) -> (&str, &str, Option<u8>, &Json) {
    match a {
        Action::Zcl(ZclAction::Write {
            cluster,
            attributes,
            ..
        }) => (
            cluster.as_str(),
            attributes[0].0.as_str(),
            attributes[0].1,
            &attributes[0].2,
        ),
        other => panic!("not a write: {other:?}"),
    }
}

#[test]
fn nous_a1z_countdown_settings_and_reports() {
    let reg = registry();
    let (def, dev) = find(&reg, "TS011F", "_TZ3000_2putqrmw", "A1Z");
    let r = set_with(
        &reg,
        &def,
        &dev,
        json!({}),
        json!({"state": "ON", "countdown": 10}),
        "state",
    )
    .unwrap();
    assert_eq!(command_of(&r.actions[0]), ("genOnOff", 0x01, &[][..]));
    // onWithTimedOff: ctrlbits 0, ontime 10, offwaittime 10
    assert_eq!(
        command_of(&r.actions[1]),
        ("genOnOff", 0x42, &[0, 10, 0, 10, 0][..])
    );
    assert_eq!(
        Json::Object(r.state),
        json!({"state": "ON", "countdown": 10})
    );
    let r = set_with(
        &reg,
        &def,
        &dev,
        json!({"state": "ON"}),
        json!({"state": "toggle"}),
        "state",
    )
    .unwrap();
    assert_eq!(command_of(&r.actions[0]), ("genOnOff", 0x02, &[][..]));
    assert_eq!(
        Json::Object(r.state),
        json!({"state": "OFF", "countdown": 0})
    );
    assert!(
        set_with(
            &reg,
            &def,
            &dev,
            json!({}),
            json!({"countdown": 50000}),
            "countdown"
        )
        .is_err()
    );

    let set = |key: &str, value: Json| {
        set_with(&reg, &def, &dev, json!({}), json!({key: value}), key).unwrap()
    };
    let r = set("power_outage_memory", json!("restore"));
    assert_eq!(
        write_of(&r.actions[0]),
        ("genOnOff", "moesStartUpOnOff", None, &json!(2))
    );
    assert_eq!(
        Json::Object(r.state),
        json!({"power_outage_memory": "restore"})
    );
    let r = set("indicator_mode", json!("on/off"));
    assert_eq!(
        write_of(&r.actions[0]),
        ("genOnOff", "tuyaBacklightMode", None, &json!(2))
    );
    // child lock: attribute 0x8000 as a boolean, no state
    let r = set("child_lock", json!("LOCK"));
    assert_eq!(
        write_of(&r.actions[0]),
        ("genOnOff", "32768", Some(0x10), &json!(true))
    );
    assert!(r.state.is_empty());
    let r = set("switch_type_button", json!("press"));
    assert_eq!(
        write_of(&r.actions[0]),
        ("manuSpecificTuya3", "switchType", None, &json!(1))
    );

    let report = msg(
        "genOnOff",
        "attributeReport",
        json!({"moesStartUpOnOff": 2, "tuyaBacklightMode": 2, "32768": 1}),
    );
    assert_eq!(
        convert(&reg, &def, &dev, report),
        json!({"power_outage_memory": "restore", "indicator_mode": "on/off", "child_lock": "LOCK"})
    );
    let report = msg(
        "manuSpecificTuya3",
        "attributeReport",
        json!({"switchType": 1}),
    );
    assert_eq!(
        convert(&reg, &def, &dev, report),
        json!({"switch_type_button": "press"})
    );
}

#[test]
fn nous_a1z_zero_measurements_are_delayed() {
    let reg = registry();
    let (def, mut dev) = find(&reg, "TS011F", "_TZ3000_2putqrmw", "A1Z");
    dev.endpoint_mut(1).cache_attributes(
        "haElectricalMeasurement",
        &data(json!({"acCurrentDivisor": 1000, "acCurrentMultiplier": 1, "acVoltageDivisor": 1, "acVoltageMultiplier": 1, "acPowerDivisor": 1, "acPowerMultiplier": 1})),
    );
    // a configured minimum interval of 10 s waits 21 s
    dev.endpoint_mut(1).configured_reportings = vec![crate::database::ReportingRecord::new(
        0x0b04,
        0x050b,
        10,
        3600,
        json!(10),
    )];
    let report = msg(
        "haElectricalMeasurement",
        "attributeReport",
        json!({"activePower": 0, "rmsVoltage": 230}),
    );
    assert_eq!(
        convert_with(&reg, &def, &dev, json!({"state": "ON"}), report.clone()),
        json!({"voltage": 230})
    );
    let off = msg(
        "haElectricalMeasurement",
        "attributeReport",
        json!({"rmsVoltage": 230}),
    );
    assert_eq!(
        convert_with(&reg, &def, &dev, json!({"state": "OFF"}), off),
        json!({"voltage": 230, "power": 0})
    );
    let state = Payload::new();
    let meta = Meta {
        store: reg.store(),
        target: ConvertTarget::None,
        endpoint_name: None,
        endpoints: &def.endpoints,
        model: &def.model,
        device: &dev,
        options: &Payload::new(),
        state: &state,
        message: &Payload::new(),
    };
    assert_eq!(
        reg.respond(&def, &report, &meta),
        [
            Action::CancelTimers {
                key: "ts011f_zero_power_1".into()
            },
            Action::Timer {
                key: "ts011f_zero_power_1".into(),
                ms: 21_000,
                action: Box::new(Action::PublishState(data(json!({"power": 0})))),
            },
            Action::CancelTimers {
                key: "ts011f_zero_voltage_1".into()
            },
        ]
    );
}

#[test]
fn nous_switch_features_depend_on_the_manufacturer() {
    let reg = registry();
    let (def, dev) = find(&reg, "TS0001", "_TZ3000_ctftgjwb", "B1Z");
    let names = |device: Option<&DeviceRecord>| -> Vec<String> {
        def.exposes_for(device)
            .into_iter()
            .map(|e| e.name.unwrap_or(e.kind))
            .collect()
    };
    // B1Z has none of TS0001's optional features; herdsman's dummy device doesn't either
    assert_eq!(names(Some(&dev)), ["switch"]);
    assert_eq!(names(None), ["switch"]);
    let other = tuya_device("TS0001", "_TZ3000_p26flek3");
    assert_eq!(
        names(Some(&other)),
        [
            "switch",
            "power_on_behavior",
            "switch_type",
            "backlight_mode",
            "indicator_mode"
        ]
    );
    // the converters are there anyway
    let message = json!({"power_on_behavior": "previous", "switch_type": "momentary", "backlight_mode": "ON"});
    let actions: Vec<Action> = ["power_on_behavior", "switch_type", "backlight_mode"]
        .iter()
        .flat_map(|k| {
            set_with(&reg, &def, &dev, json!({}), json!({*k: message[*k]}), k)
                .unwrap()
                .actions
        })
        .collect();
    assert_eq!(
        write_of(&actions[0]),
        ("manuSpecificTuya3", "powerOnBehavior", None, &json!(2))
    );
    assert_eq!(
        write_of(&actions[1]),
        ("manuSpecificTuya3", "switchType", None, &json!(2))
    );
    assert_eq!(
        write_of(&actions[2]),
        ("genOnOff", "tuyaBacklightSwitch", None, &json!(1))
    );

    let (def, dev) = find(&reg, "TS0011", "_TZ3000_abjodzas", "LZ3");
    let r = set_with(
        &reg,
        &def,
        &dev,
        json!({}),
        json!({"backlight_mode": "inverted"}),
        "backlight_mode",
    )
    .unwrap();
    assert_eq!(
        write_of(&r.actions[0]),
        ("genOnOff", "tuyaBacklightMode", None, &json!(2))
    );
    let r = set_with(
        &reg,
        &def,
        &dev,
        json!({}),
        json!({"power_on_behavior": "on"}),
        "power_on_behavior",
    )
    .unwrap();
    assert_eq!(
        write_of(&r.actions[0]),
        ("genOnOff", "moesStartUpOnOff", None, &json!(1))
    );
}

#[test]
fn nous_a6z_polling_matches_by_application_version() {
    let reg = registry();
    let mut dev = tuya_device("TS011F", "_TZ3000_266azbg3");
    assert_eq!(reg.find_device(&dev).unwrap().model, "A6Z");
    dev.app_version = Some(64);
    assert_eq!(reg.find_device(&dev).unwrap().model, "A6Z_polling");
    dev.app_version = Some(192);
    assert_eq!(reg.find_device(&dev).unwrap().model, "A6Z");
}

#[test]
fn nous_l13z_endpoints() {
    let reg = registry();
    let (def, mut dev) = find(&reg, "TS0002", "_TZ3000_ruxexjfz", "L13Z");
    dev.ep_list = vec![1, 2];
    let report = ZclMessage {
        endpoint: 2,
        ..msg(
            "genOnOff",
            "attributeReport",
            json!({"onOff": 1, "moesStartUpOnOff": 0}),
        )
    };
    assert_eq!(
        convert(&reg, &def, &dev, report),
        json!({"state_l2": "ON", "power_outage_memory_l2": "off"})
    );
}
