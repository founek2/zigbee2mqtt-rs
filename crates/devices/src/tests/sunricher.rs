use serde_json::json;

use super::*;
use protocol::zcl::dt;

/// A manufacturer specific uint8 write of Sunricher's to genBasic.
fn sunricher_write(attribute: &str, value: f64) -> Action {
    Action::Zcl(
        ZclAction::write(
            "genBasic",
            vec![(attribute.into(), Some(dt::UINT8), json!(value))],
        )
        .manufacturer(0x1224),
    )
}

/// `sunricher.extend.externalSwitchType()` (lib/sunricher.ts): genBasic 0x8803, by name and
/// number; names herdsman doesn't know are parsed as numbers.
#[test]
fn sunricher_external_switch_type() {
    let reg = registry();
    let def = reg
        .find(Some("HK-SL-DIM-AU-R-A"), None)
        .expect("HK-SL-DIM-AU-R-A");
    let dev = device("HK-SL-DIM-AU-R-A");
    let report = |value: u64| {
        convert(
            &reg,
            &def,
            &dev,
            msg("genBasic", "attributeReport", json!({"34819": value})),
        )
    };
    assert_eq!(
        report(2),
        json!({"external_switch_type": "three_way", "external_switch_type_numeric": 2})
    );
    assert_eq!(report(9)["external_switch_type"], "unknown");

    let set = |value: Json| {
        set_with(
            &reg,
            &def,
            &dev,
            json!({}),
            json!({"external_switch_type": value}),
            "external_switch_type",
        )
    };
    let r = set(json!("normal_on_off")).unwrap();
    assert_eq!(r.actions, [sunricher_write("34819", 1.0)]);
    assert_eq!(
        Json::Object(r.state),
        json!({"external_switch_type": "normal_on_off"})
    );
    assert_eq!(
        set(json!("2")).unwrap().actions,
        [sunricher_write("34819", 2.0)]
    );
    assert_eq!(
        set(json!(1)).unwrap_err().to_string(),
        "Value is not a string, got number (1)"
    );
    // configure reads it on endpoint 1, failures ignored
    assert!(
        def.configure
            .iter()
            .any(|a| matches!(a, Action::Optional(_)))
    );
}

/// `sunricher.extend.minimumPWM()` (lib/sunricher.ts): genBasic 0x7809 = percent * 5.1.
#[test]
fn sunricher_minimum_pwm() {
    let reg = registry();
    let def = reg.find(Some("SR-ZG9040A-S"), None).expect("SR-ZG9040A-S");
    let dev = device("SR-ZG9040A-S");
    let out = convert(
        &reg,
        &def,
        &dev,
        msg("genBasic", "readResponse", json!({"30729": 51})),
    );
    assert_eq!(out, json!({"minimum_pwm": 10}));

    let set = |value: Json| {
        set_with(
            &reg,
            &def,
            &dev,
            json!({}),
            json!({"minimum_pwm": value}),
            "minimum_pwm",
        )
    };
    let r = set(json!(20)).unwrap();
    assert_eq!(r.actions, [sunricher_write("30729", 102.0)]);
    assert_eq!(Json::Object(r.state), json!({"minimum_pwm": 20}));
    assert_eq!(
        set(json!("15")).unwrap().actions,
        [sunricher_write("30729", 77.0)]
    );
    assert_eq!(
        set(json!("x")).unwrap_err().to_string(),
        "Value is not a number, got number (NaN)"
    );
}

/// `sunricher.tz.setModel`: writes `genBasic.modelId` and publishes `model`.
#[test]
fn sunricher_set_model() {
    let reg = registry();
    let def = reg.find(Some("HK-DIM"), None).expect("50208702");
    let dev = device("HK-DIM");
    let r = set_with(
        &reg,
        &def,
        &dev,
        json!({}),
        json!({"model": "HK-DIM"}),
        "model",
    )
    .unwrap();
    let write = ZclAction::write("genBasic", vec![("modelId".into(), None, json!("HK-DIM"))]);
    assert_eq!(r.actions, [Action::Zcl(write)]);
    assert_eq!(Json::Object(r.state), json!({"model": "HK-DIM"}));
}

/// `sunricher.extend.motorControl()`: `calibrate` reads `windowCoveringMode` and writes bit 1;
/// herdsman looks the value read up by ID while the values are keyed by name, so it writes
/// 0x02 alone. Other values do nothing.
#[test]
fn sunricher_motor_control() {
    let reg = registry();
    let def = reg.find(Some("ZG9098A-WinOnly"), None).expect("SR-ZG9081A");
    let dev = device("ZG9098A-WinOnly");
    let set = |value: &str| {
        set_with(
            &reg,
            &def,
            &dev,
            json!({}),
            json!({"calibrate": value}),
            "calibrate",
        )
        .unwrap()
    };
    assert_eq!(set("other").actions, []);
    let r = set("calibrate");
    assert!(r.state.is_empty());
    let [then @ Action::ReadThen(read)] = r.actions.as_slice() else {
        panic!("{:?}", r.actions);
    };
    assert_eq!(
        read.read,
        Some(ZclAction::read(
            "closuresWindowCovering",
            ["23".to_string()]
        ))
    );
    let written = |values: Json| {
        continue_with(&reg, &def, &dev, json!({}), then, values)
            .unwrap()
            .actions
    };
    let write = |value: u8| {
        [Action::Zcl(ZclAction::write(
            "closuresWindowCovering",
            vec![("23".into(), Some(dt::BITMAP8), json!(value))],
        ))]
    };
    assert_eq!(written(json!({"windowCoveringMode": 5})), write(2));
    assert_eq!(written(json!({"23": 5})), write(7));
}

/// smarli. S-ZB-COV1-R251 sets `meta.coverPositionTiltDisableReport`: a position set publishes
/// no state, unlike Sunricher's SR-ZG9081A.
#[test]
fn cover_position_tilt_disable_report_from_the_definition() {
    let reg = registry();
    let position = |model_id: &str| {
        let def = reg.find(Some(model_id), None).expect(model_id);
        let dev = device(model_id);
        let r = set_with(
            &reg,
            &def,
            &dev,
            json!({}),
            json!({"position": 40}),
            "position",
        );
        Json::Object(r.unwrap().state)
    };
    assert_eq!(position("S-ZB-COV1-R251"), json!({}));
    assert_eq!(position("ZG9098A-WinOnly"), json!({"position": 40}));
}

/// `sunricher.extend.configureReadModelID()` (lib/sunricher.ts): the configure reads genBasic's
/// modelId from the first endpoint and interviews the device again when the module was switched
/// to another device type (`device.interview()`), else does nothing.
#[test]
fn sr_zg9098a_interviews_again_when_the_mode_changed() {
    let reg = registry();
    let dev = with_endpoints(device("ZG9098A-Light"), &[(1, &[0, 6, 8], &[])]);
    let def = def_of(&reg, &dev, "SR-ZG9098A-Light");
    let read_model = device_actions(&reg, &def, &dev, &Payload::new(), &def.configure[0]);
    let [Action::ReadThen(r)] = &read_model[..] else {
        panic!("not a read of the model: {read_model:?}");
    };
    let Some(ZclAction::Read {
        cluster,
        attributes,
        endpoint,
        ..
    }) = &r.read
    else {
        panic!("not a read: {r:?}");
    };
    assert_eq!(
        (cluster.as_str(), &attributes[..], *endpoint),
        ("genBasic", &["modelId".to_string()][..], Some(1))
    );
    let after = |model: &str| {
        let values = data(json!({ "modelId": model }));
        resume(&reg, &def, &dev, &Payload::new(), &read_model[0], &values)
            .unwrap()
            .actions
    };
    assert_eq!(
        after("ZG9098A-Win"),
        [Action::Interview {
            ignore_cache: false
        }]
    );
    assert_eq!(after("ZG9098A-Light"), []);
}

/// `sunricherDaliEndpoint` / `sunricherDaliExposes` (sunricher.ts): a light per endpoint 1 to 8
/// whose device ID is a dimmable light (0x0101, brightness) or a color temperature light
/// (0x010c), named `l<id>`.
#[test]
fn sr_2421_z2d8c_has_a_light_per_dali_channel() {
    let reg = registry();
    let mut dev = DeviceRecord {
        manuf_name: Some("Sunricher".into()),
        manuf_id: Some(4644),
        ..device("Light")
    };
    dev = with_endpoints(
        dev,
        &[
            (1, &[6, 8], &[]),
            (2, &[6, 8, 768], &[]),
            (3, &[6], &[]),
            (9, &[6, 8], &[]),
        ],
    );
    for (id, dev_id) in [(1, 0x0101), (2, 0x010c), (3, 0x0100), (9, 0x010c)] {
        dev.endpoint_mut(id).dev_id = Some(dev_id);
    }
    let def = def_of(&reg, &dev, "SR-2421-Z2D8C");
    assert_eq!(
        def.endpoints.resolve(Some(&dev)),
        [("l1".to_string(), 1), ("l2".to_string(), 2)]
    );
    let exposes = serde_json::to_value(def.exposes_for(Some(&dev))).unwrap();
    let lights: Vec<(&str, Vec<&str>)> = (exposes.as_array().unwrap().iter())
        .filter(|e| e["type"] == "light")
        .map(|e| (e["endpoint"].as_str().unwrap(), names(&e["features"])))
        .collect();
    assert_eq!(
        lights,
        [
            ("l1", vec!["state", "brightness"]),
            ("l2", vec!["state", "brightness", "color_temp"]),
        ]
    );
}

/// `sunricher_srzg9002kr12z4_power_or_group_onoff` (sunricher.ts): the group copies of on / off
/// are collected until 300 ms after the last; three endpoints or more are the power button.
#[test]
fn sr_zg9002kr12_z4_power_button_is_a_burst_of_endpoints() {
    let reg = registry();
    let dev = device("HK-ZRC-K12&RS-TL");
    let def = def_of(&reg, &dev, "SR-ZG9002KR12-Z4");
    let on = |endpoint: u8, group_id: u16| {
        let m = ZclMessage {
            endpoint,
            group_id,
            ..msg("genOnOff", "commandOn", json!({}))
        };
        let dev = Arc::new(dev.test_copy());
        reg.respond(
            &def,
            &m,
            &Meta::new(&def, &dev, reg.store(), &EMPTY, &EMPTY),
        )
    };
    let published = |actions: &[Action]| match actions {
        [
            Action::CancelTimers { key },
            Action::Timer {
                key: timer,
                ms,
                action,
            },
        ] => {
            assert_eq!(
                (key.as_str(), timer.as_str(), *ms),
                ("burst_on", "burst_on", 300)
            );
            match &**action {
                Action::PublishState(p) => Json::Object(p.clone()),
                other => panic!("not a publish: {other:?}"),
            }
        }
        other => panic!("not a debounced publish: {other:?}"),
    };
    // the unicast copy to the coordinator is ignored
    assert_eq!(on(1, 0), []);
    assert_eq!(
        published(&on(1, 353)),
        json!({"action": "on_1", "action_group": 353})
    );
    assert_eq!(
        published(&on(2, 353)),
        json!({"action": "on_1", "action_group": 353})
    );
    assert_eq!(published(&on(3, 353)), json!({"action": "power_on"}));
}

/// SR-ZG9093TRV's configure (sunricher.ts): up to 3 attempts with 2 s, then 4 s between them, a
/// warning per failure and an error after the last; the binds are left out once they succeeded.
#[test]
fn sr_zg9093trv_configure_retries_without_binding_again() {
    let reg = registry();
    let dev = with_endpoints(device("ZG9340"), &[(1, &[0, 1, 513, 516, 10], &[])]);
    let def = def_of(&reg, &dev, "SR-ZG9093TRV");
    let state = Payload::new();
    assert_eq!(
        device_actions(&reg, &def, &dev, &state, &def.configure[0]),
        []
    );
    let Action::Retry {
        attempts: 3,
        pause_ms: 2000,
        actions,
        options: Some(options),
    } = &def.configure[1]
    else {
        panic!("not the configure's retry: {:?}", def.configure[1]);
    };
    assert_eq!(
        **options,
        RetryOptions {
            growing_pause: true,
            warn: Some("Configure attempt {attempt} failed: {error}".into()),
            exhausted: Some("Failed to configure device after {attempts} attempts".into()),
        }
    );
    let binds = device_actions(&reg, &def, &dev, &state, &actions[0]);
    let clusters: Vec<&str> = (binds.iter())
        .filter_map(|a| match a {
            Action::Zcl(ZclAction::Bind { cluster, .. }) => Some(cluster.as_str()),
            _ => None,
        })
        .collect();
    assert_eq!(
        clusters,
        [
            "genBasic",
            "genPowerCfg",
            "hvacThermostat",
            "hvacUserInterfaceCfg",
            "genTime"
        ]
    );
    // the binds succeeded: the next attempt starts with the reportings
    assert_eq!(device_actions(&reg, &def, &dev, &state, &binds[5]), []);
    assert_eq!(device_actions(&reg, &def, &dev, &state, &actions[0]), []);
    // a new configure binds again
    device_actions(&reg, &def, &dev, &state, &def.configure[0]);
    assert_eq!(
        device_actions(&reg, &def, &dev, &state, &actions[0]).len(),
        6
    );
}

/// thermostatPreset's `/set` of a preset that isn't a system mode (sunricher.ts): herdsman writes
/// `{systemMode: undefined}`, which Node's `writeUInt8` writes as 0 (not in the fixture, whose
/// JSON drops `undefined`).
#[test]
fn sr_zg9093trv_unknown_preset_writes_system_mode_0() {
    let reg = registry();
    let dev = device("ZG9340");
    let def = def_of(&reg, &dev, "SR-ZG9093TRV");
    let r = set_with(
        &reg,
        &def,
        &dev,
        json!({}),
        json!({"preset": "normal"}),
        "preset",
    )
    .unwrap();
    assert_eq!(r.actions.len(), 1);
    let (cluster, (attribute, _, value), _) = write_of(&r.actions[0]);
    assert_eq!(
        (cluster, attribute.as_str(), value),
        ("hvacThermostat", "systemMode", &json!(0))
    );
    assert!(r.state.is_empty());
}
