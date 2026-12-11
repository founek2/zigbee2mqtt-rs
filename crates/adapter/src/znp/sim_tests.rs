//! Tests against a simulated Z-Stack 3.x.0 coordinator (`zigbee-sim`), which speaks real ZNP
//! frames over a byte stream: commissioning, permit join, backup and restore. The end-to-end
//! tests through the application are in `app::sim_tests`.

use zigbee_sim::SimNcp;

use super::*;
use crate::StackBackup;
use crate::test_support::temp_dir;
use crate::test_support::znp::{network, simulator, start};

#[tokio::test]
async fn commissions_a_new_network_and_backs_it_up() {
    let dir = temp_dir("znp-commission");
    let backup_path = dir.join("coordinator_backup.json");
    let sim = simulator(vec![]);
    let (adapter, _events) = start(&sim, network(), &backup_path).await;

    assert_eq!(adapter.start_result(), StartResult::Reset);
    let info = adapter.info();
    assert_eq!((info.pan_id, info.channel), (0x1a62, 15));
    assert_eq!(info.extended_pan_id, "0x0102030405060708");
    assert_eq!(info.ieee.to_string(), "0x00124b0011223344");
    assert!(
        info.firmware.starts_with("Z-Stack 3.x.0"),
        "{}",
        info.firmware
    );
    assert_eq!(info.coordinator_type, "zStack3x0");

    let network = sim.snapshot().network.expect("network formed");
    assert_eq!((network.pan_id, network.channel), (0x1a62, 15));
    assert_eq!(network.network_key.0, [7; 16]);

    let backup = adapter.backup().await.unwrap();
    assert_eq!((backup.pan_id, backup.channel), (0x1a62, 15));
    assert_eq!(backup.extended_pan_id, [1, 2, 3, 4, 5, 6, 7, 8]);
    assert_eq!(backup.network_key, [7; 16]);
    assert_eq!(
        backup.coordinator_ieee,
        0x0012_4b00_1122_3344_u64.to_be_bytes()
    );
    assert!(
        matches!(backup.stack, StackBackup::Zstack { .. }),
        "{:?}",
        backup.stack
    );

    // the backup written after forming round-trips through the file format
    backup.file(&backup_path).unwrap().write().unwrap();
    let loaded = CoordinatorBackup::load(&backup_path).unwrap().unwrap();
    assert_eq!(loaded.network_key, backup.network_key);
    assert_eq!(loaded.extended_pan_id, backup.extended_pan_id);
}

#[tokio::test]
async fn permit_join_opens_the_network() {
    let dir = temp_dir("znp-permit");
    let sim = simulator(vec![]);
    let (adapter, _events) = start(&sim, network(), &dir.join("coordinator_backup.json")).await;
    adapter.permit_join(60, JoinScope::Network).await.unwrap();
    assert!(sim.snapshot().permit_join);
    adapter.permit_join(0, JoinScope::Network).await.unwrap();
    assert!(!sim.snapshot().permit_join);
}

/// A new adapter (fresh simulator) with the same configuration and a matching
/// `coordinator_backup.json` gets the network back instead of forming a new one.
#[tokio::test]
async fn restores_the_network_from_the_backup() {
    let dir = temp_dir("znp-restore");
    let backup_path = dir.join("coordinator_backup.json");
    let old = simulator(vec![]);
    let (adapter, _events) = start(&old, network(), &backup_path).await;
    adapter
        .backup()
        .await
        .unwrap()
        .file(&backup_path)
        .unwrap()
        .write()
        .unwrap();
    let old_network = old.snapshot().network.unwrap();

    let new =
        crate::test_support::simulator(SimNcp::Znp { product: 1 }, 0x0012_4b00_9999_0000, vec![]);
    let (adapter, _events) = start(&new, network(), &backup_path).await;
    assert_eq!(adapter.start_result(), StartResult::Restored);
    // zigbee-sim keeps no NIB, so PAN id / channel / extended PAN id (restored through the NIB,
    // see the nv tests) stay those of the provisioning network; the key material is restored
    let network = new.snapshot().network.expect("network restored");
    assert_eq!(network.network_key, old_network.network_key);
    assert!(
        network.frame_counter >= old_network.frame_counter + 2500,
        "frame counter bumped"
    );
    // the coordinator takes over the old adapter's IEEE address
    assert_eq!(adapter.info().ieee.to_string(), "0x00124b0011223344");
}

/// A frame to a device that doesn't answer fails with herdsman's `DataConfirmError` once the
/// data confirm reports MAC_NO_ACK (here without recovery, so it doesn't take 7 s); a group
/// frame is confirmed and then holds its place for 200 ms.
#[tokio::test]
async fn data_confirms_are_awaited() {
    let dir = temp_dir("znp-confirm");
    let sim = simulator(vec![]);
    let (adapter, _events) = start(&sim, network(), &dir.join("coordinator_backup.json")).await;
    let frame = Unicast {
        nwk: 0x4321,
        profile: HA_PROFILE,
        cluster: 6,
        src_endpoint: 1,
        dst_endpoint: 1,
        payload: &[0x10, 1, 0x02],
        expects_response: true,
        disable_recovery: true,
    };
    let e = adapter.send_unicast(frame).await.unwrap_err();
    assert_eq!(
        format!("{e:#}"),
        "unicast to 0x4321 failed: Data request failed with error: 'MAC_NO_ACK' (0xe9)"
    );
    let start = tokio::time::Instant::now();
    adapter
        .send_multicast(Multicast {
            destination: crate::Destination::Group(5),
            profile: HA_PROFILE,
            cluster: 6,
            src_endpoint: 1,
            payload: &[0x11, 2, 0x02],
        })
        .await
        .unwrap();
    assert!(start.elapsed() >= Duration::from_millis(200));
}
