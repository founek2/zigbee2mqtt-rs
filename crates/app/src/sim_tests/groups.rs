//! A group's `/set` with multi-gang members: zigbee2mqtt takes a group's keys as they are.

use serde_json::{Map, json};
use zigbee_primitives::Ieee as SimIeee;
use zigbee_sim::{SimDevice, SimEndpoint};
use zigbee_zcl::Value;

use crate::test_support::{interviewed, on_adapter};
use adapter::test_support::temp_dir;
use adapter::test_support::znp::{network, simulator, start};
use protocol::types::Ieee;

const SWITCH: u64 = 0x0012_4b00_0000_0002;

/// A gang of a switch: on / off, and groups.
fn gang(endpoint: u8) -> SimEndpoint {
    SimEndpoint::new(endpoint, 0x0100)
        .server(0x0004, [(0x0000, Value::map8(0))])
        .server(0x0006, [(0x0000, Value::bool(false))])
}

/// The Gewiss GWA1522 (`m.onOff({endpointNames: ["l1", "l2"]})`) with both gangs in a group:
/// the group's `state` switches them, as in zigbee2mqtt, which ignores a converter's endpoints
/// for a group; `state_l1` is no key of a group (`No converter available for 'state_l1'`).
#[tokio::test(start_paused = true)]
async fn a_group_of_gangs_takes_state_not_a_gang_name() {
    let dir = temp_dir("znp-group-gangs");
    let device = SimDevice::router(SimIeee(SWITCH), vec![gang(1), gang(2)])
        .named("Gewiss", "GWA1522_Actuator_2_CH");
    let sim = simulator(vec![device]);
    let (adapter, events) = start(&sim, network(), &dir.join("coordinator_backup.json")).await;
    let c = on_adapter(Box::new(adapter), events, &dir);
    c.zigbee().permit_join(60, None).await.unwrap();
    let ieee = Ieee(SWITCH);
    interviewed(&c, ieee).await;
    let id = c.add_group("gangs", None).unwrap();
    for endpoint in [1, 2] {
        c.zigbee()
            .add_group_member(id, ieee, endpoint)
            .await
            .unwrap();
    }
    let gangs = || [1, 2].map(|ep| sim.attribute(SimIeee(SWITCH), ep, 0x0006, 0x0000));
    let set = |key: &str, value: &str| Map::from_iter([(key.to_string(), json!(value))]);

    c.set_group(id, set("state", "ON")).await.unwrap();
    assert_eq!(gangs(), [Some(Value::bool(true)), Some(Value::bool(true))]);
    assert_eq!(c.group_state(id).get("state"), Some(&json!("ON")));

    let error = c.set_group(id, set("state_l1", "OFF")).await.unwrap_err();
    assert!(format!("{error}").contains("state_l1"), "{error}");
    assert_eq!(gangs(), [Some(Value::bool(true)), Some(Value::bool(true))]);
    assert_eq!(c.group_state(id).get("state"), Some(&json!("ON")));
    let _ = std::fs::remove_dir_all(dir);
}
