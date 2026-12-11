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
