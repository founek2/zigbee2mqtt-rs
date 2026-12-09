//! Tests against a simulated EmberZNet 7.4.4 NCP (EZSP v13) from `zigbee-sim`, which speaks real
//! ASH + EZSP bytes and validates what the host asks for (joins only succeed with the well-known
//! transient key imported and the trust center policy allowing joins, ...). They cover
//! zigbee-herdsman's network decision logic, permit join and backup. The end-to-end tests through
//! the application are in `app::sim_tests`.

use std::path::PathBuf;

use zigbee_sim::{SimDevice, Simulator};

use super::*;
use crate::adapter::NetworkConfig;
use crate::adapter::StackBackup;
use crate::adapter::backup::CoordinatorBackup;
use crate::adapter::test_support::ezsp::{network, simulator, start};
use crate::adapter::test_support::temp_dir;

/// The NCP's factory EUI64 in wire (little-endian) order.
const NCP_EUI64: [u8; 8] = [0x08, 0x07, 0x06, 0x05, 0x04, 0x03, 0x02, 0x01];

fn backup_path(dir: &Path) -> PathBuf {
    dir.join("coordinator_backup.json")
}

/// A simulator holding a network formed from `network` by an earlier run.
async fn ncp_with_network(network: NetworkConfig, devices: Vec<SimDevice>) -> Simulator {
    let sim = simulator(devices);
    let dir = temp_dir(&format!(
        "form-{:04x}-{}",
        network.pan_id, network.network_key[0]
    ));
    let (adapter, _) = start(&sim, network, &backup_path(&dir)).await;
    assert_eq!(adapter.start_result, StartResult::Reset);
    drop(adapter);
    sim
}

#[tokio::test]
async fn no_network_forms_from_config() {
    let sim = simulator(vec![]);
    let (a, _) = start(&sim, network(), &backup_path(&temp_dir("empty"))).await;
    assert_eq!(a.start_result, StartResult::Reset);
    let n = sim.snapshot().network.expect("network formed");
    assert_eq!(
        (
            n.pan_id,
            n.extended_pan_id.to_le_bytes(),
            n.channel,
            n.network_key.0
        ),
        (0x1a62, [0xdd; 8], 11, [7; 16])
    );
}

#[tokio::test]
async fn matching_network_is_resumed() {
    let sim = ncp_with_network(network(), vec![]).await;
    let before = sim.snapshot().network.unwrap();
    let (a, _) = start(&sim, network(), &backup_path(&temp_dir("resume"))).await;
    assert_eq!(a.start_result, StartResult::Resumed);
    assert_eq!(
        sim.snapshot().network.unwrap().tc_root,
        before.tc_root,
        "network kept"
    );
    assert_eq!(a.info.pan_id, 0x1a62);
    assert_eq!(a.info.ieee.to_string(), "0x0102030405060708");
    assert_eq!(a.info.extended_pan_id, "0xdddddddddddddddd");
    assert_eq!(a.info.coordinator_type, "EmberZNet");
    assert!(a.info.firmware.contains("7.4.4"), "{}", a.info.firmware);
}

#[tokio::test]
async fn different_network_key_without_backup_resets_like_herdsman() {
    let old = NetworkConfig {
        network_key: [1; 16],
        ..network()
    };
    let sim = ncp_with_network(old, vec![]).await;
    let before = sim.snapshot().network.unwrap();
    let (a, _) = start(&sim, network(), &backup_path(&temp_dir("reset"))).await;
    assert_eq!(a.start_result, StartResult::Reset);
    let formed = sim.snapshot().network.unwrap();
    assert_eq!(
        (
            formed.pan_id,
            formed.extended_pan_id.to_le_bytes(),
            formed.network_key.0,
            formed.channel
        ),
        (0x1a62, [0xdd; 8], [7; 16], 11)
    );
    assert_ne!(
        formed.tc_root, before.tc_root,
        "a new random TC link key is used"
    );
}

#[tokio::test]
async fn different_pan_with_matching_backup_restores() {
    let sim = ncp_with_network(
        NetworkConfig {
            pan_id: 0x4444,
            ..network()
        },
        vec![],
    )
    .await;
    let path = backup_path(&temp_dir("restore"));
    let backup = CoordinatorBackup {
        pan_id: 0x1a62,
        extended_pan_id: [0xdd; 8],
        channel: 11,
        channel_mask: vec![11],
        nwk_update_id: 0,
        network_key: [7; 16],
        network_key_sequence: 0,
        network_key_frame_counter: 123_456,
        security_level: 5,
        coordinator_ieee: NCP_EUI64,
        stack: StackBackup::Ezsp {
            version: 13,
            hashed_tclk: [5; 16],
        },
        devices: vec![],
    };
    backup.file(&path).unwrap().write().unwrap();
    let (a, _) = start(&sim, network(), &path).await;
    assert_eq!(a.start_result, StartResult::Restored);
    let formed = sim.snapshot().network.unwrap();
    assert_eq!(
        formed.tc_root.0, [5; 16],
        "hashed TC link key from the backup"
    );
    assert_eq!(formed.frame_counter, 123_456, "NWK frame counter restored");
    assert_eq!((formed.pan_id, formed.network_key.0), (0x1a62, [7; 16]));
}

#[tokio::test]
async fn backup_reads_network_state() {
    let sim = ncp_with_network(network(), vec![]).await;
    let tc_root = sim.snapshot().network.unwrap().tc_root;
    let (a, _) = start(&sim, network(), &backup_path(&temp_dir("backup"))).await;
    let b = a.backup().await.unwrap();
    assert_eq!(
        (b.pan_id, b.extended_pan_id, b.channel),
        (0x1a62, [0xdd; 8], 11)
    );
    assert_eq!(b.network_key, [7; 16]);
    assert_eq!(
        b.stack,
        StackBackup::Ezsp {
            version: 13,
            hashed_tclk: tc_root.0
        }
    );
    assert_eq!(b.coordinator_ieee, NCP_EUI64);
    assert!(b.matches(&network()));
}

/// Permit join opens the network on the NCP (the simulator checks the EZSP v13 encodings of
/// `importTransientKey`, `setPolicy` and `permitJoining`) and closing closes it.
#[tokio::test]
async fn permit_join_opens_and_closes_the_network() {
    let sim = simulator(vec![]);
    let (a, _) = start(&sim, network(), &backup_path(&temp_dir("permit"))).await;
    a.permit_join(254, JoinScope::Network).await.unwrap();
    assert!(sim.snapshot().permit_join);
    a.permit_join(0, JoinScope::Network).await.unwrap();
    assert!(!sim.snapshot().permit_join);
}
