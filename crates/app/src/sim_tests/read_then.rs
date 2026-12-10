//! A converter that awaits a read (`zcl::read_then`) end to end: `set_on` sends the read, the
//! simulated plug answers, the continuation's command follows and its state is published.

use serde_json::{Map, json};

use super::*;
use crate::test_support::on_adapter_with;
use devices::{Location, Registry, Source};

/// The plug with a definition whose `state` converter reads `onOff` and toggles from it: the
/// state it publishes can only come from the value read.
const DEFINITION: &str = r#"
    device(#{ zigbee_model: ["SIM-PLUG1"], model: "SIM-READ", vendor: "Test", description: "Test",
        to_zigbee: [#{ key: ["state"], convert_set: |key, value, meta|
            zcl::read_then(zcl::read("genOnOff", ["onOff"]), |values, meta| #{
                actions: [zcl::command("genOnOff", "toggle", #{})],
                state: #{ state: if values.onOff == 1 { "OFF" } else { "ON" } },
            }) }],
    });
"#;

#[tokio::test]
async fn a_set_continues_after_its_read() {
    let dir = temp_dir("znp-read-then");
    let scripts = dir.join("definitions");
    std::fs::create_dir_all(scripts.join("test")).unwrap();
    std::fs::write(scripts.join("test/sim_read.rhai"), DEFINITION).unwrap();
    let registry = Registry::load_dirs(&[(Location::Dir(&scripts), Source::Native)], None).unwrap();
    let sim = simulator(vec![SimDevice::plug(SimIeee(PLUG))]);
    let (adapter, events) = start(&sim, network(), &dir.join("coordinator_backup.json")).await;
    let c = on_adapter_with(Box::new(adapter), events, &dir, registry);
    c.zigbee().permit_join(60, None).await.unwrap();
    let record = interviewed(&c, Ieee(PLUG)).await;
    assert_eq!(
        c.zigbee().definition_for(&record).unwrap().model,
        "SIM-READ"
    );

    let toggle = || Map::from_iter([("state".to_string(), json!("TOGGLE"))]);
    // off: read 0, toggled on
    c.set_on(Ieee(PLUG), None, toggle()).await.unwrap();
    assert_eq!(c.state(Ieee(PLUG)).get("state"), Some(&json!("ON")));
    // on: read 1, toggled off
    c.set_on(Ieee(PLUG), None, toggle()).await.unwrap();
    assert_eq!(c.state(Ieee(PLUG)).get("state"), Some(&json!("OFF")));
    let _ = std::fs::remove_dir_all(dir);
}
