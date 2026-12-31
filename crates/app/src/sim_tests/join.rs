//! Join policy through the controller: zigbee2mqtt's passlist / blocklist and permit join via
//! one router.

use super::*;

const OTHER: u64 = 0x0012_4b00_0000_0002;

/// zigbee2mqtt `acceptJoiningDeviceHandler` + herdsman `onDeviceJoined`: a device on the
/// blocklist is asked to leave and never added; others are accepted.
#[tokio::test]
async fn blocklisted_device_is_removed_when_it_joins() {
    let dir = temp_dir("znp-blocklist");
    let blocked = Ieee(OTHER);
    std::fs::write(
        dir.join("configuration.yaml"),
        format!("mqtt:\n  enabled: false\nblocklist:\n  - '{blocked}'\n"),
    )
    .unwrap();
    let sim = simulator(vec![
        SimDevice::plug(SimIeee(PLUG)),
        SimDevice::plug(SimIeee(OTHER)),
    ]);
    let (adapter, events) = start(&sim, network(), &dir.join("coordinator_backup.json")).await;
    let c = on_adapter(Box::new(adapter), events, &dir);
    c.zigbee().permit_join(60, None).await.unwrap();

    interviewed(&c, Ieee(PLUG)).await;
    let left = wait_for(5, || {
        let joined = sim.snapshot().joined;
        (!joined.iter().any(|(i, _)| i.0 == OTHER)).then_some(())
    })
    .await;
    assert!(left.is_some(), "the blocklisted plug was asked to leave");
    assert!(c.zigbee().device(blocked).is_none());
    let _ = std::fs::remove_dir_all(dir);
}

/// herdsman `permitJoin(time, device)` on Z-Stack: a unicast Mgmt_Permit_Joining_req to the
/// router, without opening the coordinator.
#[tokio::test(start_paused = true)]
async fn permit_join_via_a_router_leaves_the_coordinator_closed() {
    let dir = temp_dir("znp-permit-router");
    let sim = simulator(vec![SimDevice::plug(SimIeee(PLUG))]);
    let (adapter, events) = start(&sim, network(), &dir.join("coordinator_backup.json")).await;
    let c = on_adapter(Box::new(adapter), events, &dir);
    c.zigbee().permit_join(60, None).await.unwrap();
    let plug = Ieee(PLUG);
    interviewed(&c, plug).await;
    c.zigbee().permit_join(0, None).await.unwrap();

    c.zigbee().permit_join(60, Some(plug)).await.unwrap();
    assert!(!sim.snapshot().permit_join);
    c.zigbee().permit_join(0, None).await.unwrap();
    let _ = std::fs::remove_dir_all(dir);
}

/// zigbee2mqtt `permitJoin(time, device)` with the coordinator as the device: herdsman's
/// `permitJoin(time, 0)` opens the coordinator alone, the routers stay closed.
#[tokio::test(start_paused = true)]
async fn permit_join_via_the_coordinator_leaves_the_routers_closed() {
    let dir = temp_dir("znp-permit-coordinator");
    let sim = simulator(vec![SimDevice::plug(SimIeee(PLUG))]);
    let (adapter, events) = start(&sim, network(), &dir.join("coordinator_backup.json")).await;
    let c = on_adapter(Box::new(adapter), events, &dir);
    c.zigbee().permit_join(60, None).await.unwrap();
    interviewed(&c, Ieee(PLUG)).await;
    c.zigbee().permit_join(0, None).await.unwrap();

    let coordinator = Ieee(sim.snapshot().ieee.0);
    c.zigbee().permit_join(60, Some(coordinator)).await.unwrap();
    let s = sim.snapshot();
    assert!(s.permit_join, "the coordinator is open");
    assert_eq!(s.open_routers, [], "the routers stay closed");
    c.zigbee().permit_join(0, None).await.unwrap();
    assert!(!sim.snapshot().permit_join);
    let _ = std::fs::remove_dir_all(dir);
}
