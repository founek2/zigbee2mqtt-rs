//! Join policy through the controller: zigbee2mqtt's passlist / blocklist and permit join via
//! one router.

use super::*;

const OTHER: u64 = 0x0012_4b00_0000_0002;

/// zigbee2mqtt `acceptJoiningDeviceHandler` + herdsman `onDeviceJoined`: a device on the
/// blocklist is asked to leave and never added; others are accepted.
#[tokio::test]
async fn blocklisted_device_is_removed_when_it_joins() {
    let dir = temp_dir("znp-blocklist");
    let blocked = Ieee(OTHER).to_string();
    std::fs::write(
        dir.join("configuration.yaml"),
        format!("mqtt:\n  enabled: false\nblocklist:\n  - '{blocked}'\n"),
    )
    .unwrap();
    let sim = znp(vec![
        SimDevice::plug(SimIeee(PLUG)),
        SimDevice::plug(SimIeee(OTHER)),
    ]);
    let (adapter, events) = start(&sim, config(), &dir.join("coordinator_backup.json")).await;
    let c = controller(Box::new(adapter), events, &dir);
    c.permit_join(60, None).await.unwrap();

    interviewed(&c, &Ieee(PLUG).to_string()).await;
    let left = wait_for(5, || {
        let joined = sim.snapshot().joined;
        (!joined.iter().any(|(i, _)| i.0 == OTHER)).then_some(())
    })
    .await;
    assert!(left.is_some(), "the blocklisted plug was asked to leave");
    assert!(c.device(&blocked).is_none());
    let _ = std::fs::remove_dir_all(dir);
}

/// herdsman `permitJoin(time, device)` on Z-Stack: a unicast Mgmt_Permit_Joining_req to the
/// router, without opening the coordinator.
#[tokio::test]
async fn permit_join_via_a_router_leaves_the_coordinator_closed() {
    let dir = temp_dir("znp-permit-router");
    let sim = znp(vec![SimDevice::plug(SimIeee(PLUG))]);
    let (adapter, events) = start(&sim, config(), &dir.join("coordinator_backup.json")).await;
    let c = controller(Box::new(adapter), events, &dir);
    c.permit_join(60, None).await.unwrap();
    let plug = Ieee(PLUG).to_string();
    interviewed(&c, &plug).await;
    c.permit_join(0, None).await.unwrap();

    c.permit_join(60, Some(&plug)).await.unwrap();
    assert!(!sim.snapshot().permit_join);
    c.permit_join(0, None).await.unwrap();
    let _ = std::fs::remove_dir_all(dir);
}
