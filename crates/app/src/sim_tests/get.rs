//! `<device>/get` end to end, on the simulated light.

use serde_json::json;

use super::*;

const LIGHT: u64 = 0x0012_4b00_0000_0010;

/// zigbee2mqtt `publish.ts` uses a converter once per message only for `set`: a `get` of
/// `state` and `brightness` calls `convertGet` for each, and herdsman's
/// `light_onoff_brightness` reads `onOff` for one and `currentLevel` for the other.
#[tokio::test]
async fn a_get_reads_every_key_of_one_converter() {
    let dir = temp_dir("znp-get-keys");
    let sim = simulator(vec![SimDevice::light(SimIeee(LIGHT))]);
    let (adapter, events) = start(&sim, network(), &dir.join("coordinator_backup.json")).await;
    let c = on_adapter(Box::new(adapter), events, &dir);
    c.zigbee().permit_join(60, None).await.unwrap();
    let ieee = Ieee(LIGHT);
    interviewed(&c, ieee).await;
    configured(&c, ieee).await;
    // changed behind the bridge's back: no report tells it
    let on = sim.set_attribute(SimIeee(LIGHT), 1, 0x0006, 0x0000, Value::bool(true));
    let level = sim.set_attribute(SimIeee(LIGHT), 1, 0x0008, 0x0000, Value::u8(100));
    assert_eq!((on, level), (0, 0), "reported");

    let keys = vec!["state".to_string(), "brightness".to_string()];
    c.get_on(ieee, None, keys).await.unwrap();
    let read = wait_for(5, || {
        let s = c.state(ieee);
        (s.get("state") == Some(&json!("ON")) && s.get("brightness") == Some(&json!(100)))
            .then_some(())
    })
    .await;
    assert!(read.is_some(), "{:?}", c.state(ieee));
    let _ = std::fs::remove_dir_all(dir);
}
