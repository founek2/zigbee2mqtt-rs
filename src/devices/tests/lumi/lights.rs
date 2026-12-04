//! `lumiLight`: `lumi_bulb_interval` and the power outage memory flavours.

use serde_json::{Value as Json, json};

use super::*;

/// `lumi_bulb_interval`: state, brightness and color temperature of the `65281` struct.
#[test]
fn bulb_state_from_basic_struct() {
    let reg = registry();
    let (def, dev) = lumi(&reg, "lumi.light.aqcn02");
    let report = |s: Json| msg("genBasic", "attributeReport", json!({"65281": s}));
    let state = convert(
        &reg,
        &def,
        &dev,
        report(json!({"100": 1, "101": 200, "102": 300})),
    );
    assert_eq!(state["state"], "ON");
    assert_eq!(
        (&state["brightness"], &state["color_temp"]),
        (&json!(200), &json!(300))
    );
    // `data["100"] === 1 ? "ON" : "OFF"`; missing values are not published
    let state = convert(&reg, &def, &dev, report(json!({"100": 0})));
    assert_eq!(state["state"], "OFF");
    assert!(state.get("brightness").is_none(), "{state}");
}

/// `powerOutageMemory: "light"` writes genBasic 65305, `"switch"` manuSpecificLumi 0x0201,
/// `"enum"` the power on behavior lookup without `inverted`.
#[test]
fn light_power_outage_memory_flavours() {
    let reg = registry();
    let (def, dev) = lumi(&reg, "lumi.light.aqcn02");
    let set = |def: &Definition, dev: &DeviceRecord, key: &str, value: Json| {
        set_with(&reg, def, dev, json!({}), json!({key: value}), key).unwrap()
    };
    let r = set(&def, &dev, "power_outage_memory", json!(true));
    assert_eq!(
        r.actions,
        vec![Action::Zcl(
            ZclAction::write("genBasic", vec![("65305".into(), Some(0x10), json!(1))])
                .manufacturer(0x115f)
        )]
    );
    assert_eq!(r.state, data(json!({"power_outage_memory": true})));

    let (def, dev) = lumi(&reg, "lumi.light.acn004");
    let r = set(&def, &dev, "power_outage_memory", json!(false));
    assert_eq!(r.actions, vec![lumi_write("513", 0x10, json!(0))]);

    let (def, dev) = lumi(&reg, "lumi.light.acn128");
    let r = set(&def, &dev, "power_on_behavior", json!("previous"));
    assert_eq!(r.actions.len(), 1, "{:?}", r.actions);
    assert!(
        set_with(
            &reg,
            &def,
            &dev,
            json!({}),
            json!({"power_on_behavior": "inverted"}),
            "power_on_behavior"
        )
        .is_err()
    );
}
