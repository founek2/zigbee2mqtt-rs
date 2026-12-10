//! NodOn's switch type settings (lib/nodon.ts `switchTypeOnOff` / `switchTypeWindowCovering`):
//! exposed only for firmware newer than 3.4.0 by strict semver, never on the dummy device.

use serde_json::Value as Json;

use super::*;

fn exposed(reg: &Registry, model_id: &str, sw_build_id: Option<&str>) -> Vec<String> {
    let mut dev = device(model_id);
    dev.sw_build_id = sw_build_id.map(Into::into);
    let def = reg.find_device(&dev).expect("definition");
    let exposes = serde_json::to_value(def.exposes_for(Some(&dev))).expect("exposes");
    exposes
        .as_array()
        .expect("a list")
        .iter()
        .filter_map(|e| e.get("property").and_then(Json::as_str).map(String::from))
        .collect()
}

#[test]
fn nodon_switch_type_needs_newer_firmware() {
    let reg = registry();
    let has = |sw: Option<&str>| {
        exposed(&reg, "SIN-4-RS-20", sw).contains(&"switch_type_window_covering".to_string())
    };
    assert!(has(Some("3.5.0")));
    assert!(has(Some("3.4.1-beta.2")));
    assert!(!has(Some("3.4.0")));
    // valid in loose mode only
    assert!(!has(Some("3.04.1")));
    assert!(!has(None));
    let def = reg.find(Some("SIN-4-RS-20"), None).expect("SIN-4-RS-20");
    let dummy = serde_json::to_value(def.exposes_for(None)).expect("exposes");
    assert!(!names(&dummy).contains(&"switch_type_window_covering"));
    // one per endpoint on the two channel relay
    let both = exposed(&reg, "SIN-4-2-20_PRO", Some("3.5.0"));
    assert!(both.contains(&"switch_type_on_off_l1".to_string()));
    assert!(both.contains(&"switch_type_on_off_l2".to_string()));
}

/// SIN-4-1-20_PRO's `impulseMode`: genOnOff attribute 0x0001 (uint16, manufacturer NodOn) as
/// `impulse_mode_configuration`, exposed from firmware 3.4.1 on like the switch type.
#[test]
fn nodon_impulse_mode() {
    let reg = registry();
    let exposes = exposed(&reg, "SIN-4-1-20_PRO", Some("3.5.0"));
    assert!(exposes.contains(&"impulse_mode_configuration".to_string()));
    assert!(exposes.contains(&"switch_type_on_off".to_string()));
    let old = exposed(&reg, "SIN-4-1-20_PRO", Some("3.4.0"));
    assert!(!old.contains(&"impulse_mode_configuration".to_string()));

    let dev = device("SIN-4-1-20_PRO");
    let def = reg.find_device(&dev).expect("SIN-4-1-20_PRO");
    let message = serde_json::json!({"impulse_mode_configuration": 500});
    let r = set_with(
        &reg,
        &def,
        &dev,
        serde_json::json!({}),
        message,
        "impulse_mode_configuration",
    )
    .unwrap();
    assert_eq!(
        r.actions,
        [Action::Zcl(ZclAction::Write {
            endpoint: None,
            cluster: "genOnOff".into(),
            attributes: vec![("1".into(), Some(0x21), serde_json::json!(500))],
            manufacturer_code: Some(4747),
            disable_response: false,
        })]
    );
    assert_eq!(
        r.state,
        data(serde_json::json!({"impulse_mode_configuration": 500}))
    );
}
