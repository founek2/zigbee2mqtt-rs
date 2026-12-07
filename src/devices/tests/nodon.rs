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
