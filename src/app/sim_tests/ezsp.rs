//! End to end on a simulated EmberZNet 7.4.4 NCP (EZSP v13).

use std::time::Duration;

use zigbee_primitives::Ieee as SimIeee;
use zigbee_sim::SimDevice;

use crate::adapter::test_support::ezsp::{network, simulator, start};
use crate::adapter::test_support::temp_dir;
use crate::app::test_support::{interviewed, on_adapter};
use crate::types::Ieee;

/// Permit join imports the well-known transient key and allows joins (the simulator refuses
/// the join otherwise); the plug is interviewed. Closing removes the key again.
///
/// zigbee-sim 0.4.0 only accepts the well-known key imported for EUI64 `0000000000000000`,
/// while zigbee-herdsman (and this adapter) import it for `ZSpec.BLANK_EUI64`
/// (`ffffffffffffffff`), which works on real EmberZNet NCPs; the joining path is covered by the
/// Z-Stack tests (controller interview, OTA) until the simulator accepts it.
#[tokio::test]
#[ignore = "zigbee-sim 0.4.0 expects the well-known transient key for EUI64 0, herdsman uses ffffffffffffffff"]
async fn device_joins_and_is_interviewed() {
    const PLUG: u64 = 0x0012_4b00_0000_0001;
    const LATE: u64 = 0x0012_4b00_0000_0002;
    let dir = temp_dir("join");
    let sim = simulator(vec![SimDevice::plug(SimIeee(PLUG))]);
    let (adapter, events) = start(&sim, network(), &dir.join("coordinator_backup.json")).await;
    let c = on_adapter(Box::new(adapter), events, &dir);

    c.zigbee().permit_join(60, None).await.unwrap();
    assert!(sim.snapshot().permit_join);
    let record = interviewed(&c, Ieee(PLUG)).await;
    assert_eq!(record.model_id.as_deref(), Some("SIM-PLUG1"));
    assert_eq!(record.device_type, crate::types::DeviceType::Router);

    c.zigbee().permit_join(0, None).await.unwrap();
    assert!(!sim.snapshot().permit_join);
    sim.add_device(SimDevice::plug(SimIeee(LATE)));
    tokio::time::sleep(Duration::from_millis(200)).await;
    assert!(
        !sim.snapshot().joined.iter().any(|(i, _)| i.0 == LATE),
        "joining closed"
    );
}

/// herdsman `addInstallCode` on EmberZNet: the install code (here the Base Device Behavior
/// specification's example) is hashed into the device's link key and imported as a transient
/// key; the simulator only lets a device with an install code join with exactly that key.
#[tokio::test]
async fn device_with_install_code_joins() {
    const PLUG: u64 = 0x0012_4b00_0000_0003;
    const CODE: &str = "83FED3407A939723A5C639B26916D505C3B5";
    let dir = temp_dir("install-code");
    let key = crate::protocol::install_code::aes128_mmo_hash(&hex::decode(CODE).unwrap());
    let mut plug = SimDevice::plug(SimIeee(PLUG));
    plug.install_code_key = Some(zigbee_primitives::Key(key));
    let sim = simulator(vec![plug]);
    let (adapter, events) = start(&sim, network(), &dir.join("coordinator_backup.json")).await;
    let c = on_adapter(Box::new(adapter), events, &dir);

    c.zigbee()
        .add_install_code(&format!("Z:{PLUG:016X}$I:{CODE}"))
        .await
        .unwrap();
    c.zigbee().permit_join(60, None).await.unwrap();
    let record = interviewed(&c, Ieee(PLUG)).await;
    assert_eq!(record.model_id.as_deref(), Some("SIM-PLUG1"));
    let _ = std::fs::remove_dir_all(dir);
}
