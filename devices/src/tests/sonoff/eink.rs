//! SNZB-02UL: remote readings and the weather. Expected writes and commands come from herdsman's
//! converters run in node against a mock endpoint.

use serde_json::{Value as Json, json};

use super::*;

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
    assert_eq!(cluster, "customClusterEwelink");
    Json::Object(
        attributes
            .iter()
            .map(|(a, t, v)| match t {
                Some(t) => (a.clone(), json!({"value": v, "type": t})),
                None => (a.clone(), v.clone()),
            })
            .collect(),
    )
}

fn elements(e: &[u8]) -> Json {
    json!({"24606": {"value": {"elementType": 32, "elements": e}, "type": 72}})
}

#[test]
fn snzb_02ul_remote_readings() {
    let reg = registry();
    let dev = sonoff_device("SNZB-02UL", "0x00124b00000002e1");
    let def = reg.find_device(&dev).expect("SNZB-02UL");
    let set = |state: Json, key: &str, value: Json| {
        set_with(&reg, &def, &dev, state, json!({ key: value }), key)
    };

    let r = set(json!({}), "remote_temperature", json!(-5.5)).unwrap();
    assert_eq!(
        write_of(&r.actions[0]),
        elements(&[1, 1, 0, 3, 7, 1, 0, 0, 1, 2, 218, 253])
    );
    assert_eq!(r.state, data(json!({"remote_temperature": -5.5})));
    let r = set(json!({}), "remote_humidity", json!(55.5)).unwrap();
    assert_eq!(
        write_of(&r.actions[0]),
        elements(&[1, 1, 0, 3, 7, 1, 1, 0, 1, 2, 174, 21])
    );
    let r = set(json!({}), "remote_pressure", json!(1013.25)).unwrap();
    assert_eq!(
        write_of(&r.actions[0]),
        elements(&[1, 1, 0, 3, 9, 1, 2, 0, 1, 4, 205, 139, 1, 0])
    );
    // disabled: only remembered
    let r = set(
        json!({"remote_sensors_state": "disable"}),
        "remote_temperature",
        json!(21),
    )
    .unwrap();
    assert!(r.actions.is_empty());
    assert_eq!(r.state, data(json!({"remote_temperature": 21})));
    let e = set(json!({}), "remote_temperature", json!(400)).unwrap_err();
    assert_eq!(
        e.to_string(),
        "The value of \"value\" is out of range. It must be >= -32768 and <= 32767. Received 40000"
    );

    let r = set(json!({}), "remote_sensors_state", json!("disable")).unwrap();
    assert_eq!(
        write_of(&r.actions[0]),
        elements(&[1, 1, 0, 3, 13, 3, 0, 0, 0, 0, 1, 0, 0, 0, 2, 0, 0, 0])
    );
    let r = set(json!({}), "remote_sensors_state", json!("enable")).unwrap();
    assert!(r.actions.is_empty());
    assert_eq!(r.state, data(json!({"remote_sensors_state": "enable"})));
}

#[test]
fn snzb_02ul_weather() {
    let reg = registry();
    let dev = sonoff_device("SNZB-02UL", "0x00124b00000002e2");
    let def = reg.find_device(&dev).expect("SNZB-02UL");
    let set =
        |key: &str, value: Json| set_with(&reg, &def, &dev, json!({}), json!({ key: value }), key);

    let r = set("periodic_weather_updates", json!("enable")).unwrap();
    assert_eq!(
        write_of(&r.actions[0]),
        json!({"longitude": 114_057_900, "latitude": 22_543_100})
    );
    assert!(r.state.is_empty());

    // getCurrentWeatherInfoReply [0, 1, rain], client -> server, manufacturer specific
    let r = set("weather", json!("rain")).unwrap();
    let Action::Optional(reply) = &r.actions[0] else {
        panic!("{:?}", r.actions)
    };
    assert_eq!(
        command_of(reply),
        ("customClusterEwelink", 0x14, &[0, 1, 3][..])
    );
    assert!(matches!(
        **reply,
        Action::Zcl(ZclAction::Command(ZclCommand {
            manufacturer_code: Some(0x1286),
            disable_response: true,
            ..
        }))
    ));
    assert_eq!(r.state, data(json!({"weather": "rain"})));
    assert!(set("weather", json!(3)).is_err());

    // the device asks (command 0x14, 9 byte payload): answered with the cached weather
    let request = raw(&[0x1d, 0x86, 0x12, 0x2a, 0x14, 0, 1, 2, 3, 4, 5, 6, 7, 8]);
    let snow = data(json!({"weather": "snow"}));
    let dev = &Arc::new(dev.test_copy());
    let actions = reg.respond(&def, &request, &meta(&reg, &def, dev, &snow));
    assert_eq!(
        command_of(&actions[0]),
        ("customClusterEwelink", 0x14, &[0, 1, 4][..])
    );
    let none = Payload::new();
    let dev = &Arc::new(dev.test_copy());
    let actions = reg.respond(&def, &request, &meta(&reg, &def, dev, &none));
    assert_eq!(
        command_of(&actions[0]),
        ("customClusterEwelink", 0x14, &[0, 1, 0][..])
    );
    // other commands, lengths and device types are not answered
    for frame in [
        &[0x1d, 0x86, 0x12, 0x2a, 0x13, 0, 1, 2, 3, 4, 5, 6, 7, 8][..],
        &[0x1d, 0x86, 0x12, 0x2a, 0x14, 0, 1, 2][..],
        &[0x1d, 0x86, 0x12, 0x2a, 0x14, 1, 1, 2, 3, 4, 5, 6, 7, 8][..],
    ] {
        let dev = &Arc::new(dev.test_copy());
        assert!(
            reg.respond(&def, &raw(frame), &meta(&reg, &def, dev, &snow))
                .is_empty()
        );
    }
}
