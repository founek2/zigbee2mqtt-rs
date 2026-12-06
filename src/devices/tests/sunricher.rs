use serde_json::json;

use super::*;
use crate::protocol::zcl::dt;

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
