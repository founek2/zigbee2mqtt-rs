//! AduroSmart remotes (`adurosmart.dimmerRemote()` / `sceneRemote()`, lib/adurosmart.ts): the
//! remoteKey cluster's `reportKey`, published by its `key2Value`.

use serde_json::json;

use super::*;

#[test]
fn adurosmart_remotes_publish_key2_value() {
    let reg = registry();
    let action = |model_id: &str, key: u8| {
        let def = reg
            .find(Some(model_id), Some("AduroSmart ERIA"))
            .expect(model_id);
        let dev = DeviceRecord {
            manuf_name: Some("AduroSmart ERIA".into()),
            ..device(model_id)
        };
        let data = json!({"key1Value": 0, "key2Value": key, "keyMode": 0});
        convert(&reg, &def, &dev, msg("remoteKey", "commandReportKey", data))
    };
    assert_eq!(action("Adurolight_NCC", 1), json!({"action": "up"}));
    assert_eq!(action("Adurolight_NCC", 3), json!({"action": "off"}));
    assert_eq!(action("ADUROLIGHT_CSC", 0), json!({"action": "toggle"}));
    // keys outside the lookup publish nothing
    assert_eq!(action("ADUROLIGHT_CSC", 4), json!({}));

    let def = reg
        .find(Some("ADUROLIGHT_CSC"), Some("ERIA"))
        .expect("15090054");
    let configure = format!("{:?}", flat_configure(&def));
    assert!(
        configure.contains("Bind") && configure.contains("\"remoteKey\""),
        "{configure}"
    );
    assert!(configure.contains("endpoint: Some(1)"), "{configure}");
}
