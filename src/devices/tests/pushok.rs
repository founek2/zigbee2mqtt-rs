//! PushOk Hardware definitions (pushok.ts) built from generic extends. Expected values follow
//! herdsman-converters 26.125.0.

use serde_json::json;

use super::*;

/// PushOk POK001 (pushok.ts): the valve status is a genMultistateInput lookup, `inverted` a
/// genBinaryOutput presentValue.
#[test]
fn pushok_valve_status_and_inverted() {
    let reg = registry();
    let dev = device("POK001");
    let def = def_of(&reg, &dev, "POK001");
    let status = msg(
        "genMultistateInput",
        "attributeReport",
        json!({"presentValue": 3}),
    );
    assert_eq!(
        convert(&reg, &def, &dev, status),
        json!({"status": "STUCK"})
    );
    let r = set_with(
        &reg,
        &def,
        &dev,
        json!({}),
        json!({"inverted": "ON"}),
        "inverted",
    )
    .expect("set");
    let expected = ZclAction::Write {
        endpoint: None,
        cluster: "genBinaryOutput".into(),
        attributes: vec![("presentValue".into(), None, json!(1))],
        manufacturer_code: None,
        disable_response: false,
    };
    assert_eq!(r.actions, [Action::Zcl(expected)]);
}
