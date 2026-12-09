//! Tests against a simulated EmberZNet 7.4.4 NCP (EZSP v13) from `zigbee-sim`, which speaks real
//! ASH + EZSP bytes and validates what the host asks for (joins only succeed with the well-known
//! transient key imported and the trust center policy allowing joins, ...). They cover
//! zigbee-herdsman's network decision logic, permit join and backup.

use std::path::PathBuf;

use zigbee_primitives::Ieee as SimIeee;
use zigbee_sim::{SimDevice, SimNcp, Simulator};

use super::*;
use crate::adapter::StackBackup;
use crate::adapter::backup::CoordinatorBackup;
use crate::adapter::test_support::{app, connect, interviewed, simulator, temp_dir};
use crate::config::NetworkSettings;

/// The NCP's factory EUI64 and its wire (little-endian) order.
const NCP_IEEE: u64 = 0x0102_0304_0506_0708;
const NCP_EUI64: [u8; 8] = [0x08, 0x07, 0x06, 0x05, 0x04, 0x03, 0x02, 0x01];

fn config() -> NetworkSettings {
    NetworkSettings {
        pan_id: 0x1a62,
        ext_pan_id: [0xdd; 8],
        network_key: [7; 16],
        channel: 11,
    }
}

fn ncp(devices: Vec<SimDevice>) -> Simulator {
    simulator(SimNcp::Ezsp { protocol: 13 }, NCP_IEEE, devices)
}

fn backup_path(dir: &Path) -> PathBuf {
    dir.join("coordinator_backup.json")
}

async fn start(
    sim: &Simulator,
    network: NetworkSettings,
    backup: &Path,
) -> (EzspAdapter, mpsc::Receiver<AdapterEvent>) {
    EzspAdapter::start_with(StreamTransport::new(connect(sim)), "sim", network, backup)
        .await
        .expect("adapter starts")
}

/// A simulator holding a network formed from `network` by an earlier run.
async fn ncp_with_network(network: NetworkSettings, devices: Vec<SimDevice>) -> Simulator {
    let sim = ncp(devices);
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
    let sim = ncp(vec![]);
    let (a, _) = start(&sim, config(), &backup_path(&temp_dir("empty"))).await;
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
    let sim = ncp_with_network(config(), vec![]).await;
    let before = sim.snapshot().network.unwrap();
    let (a, _) = start(&sim, config(), &backup_path(&temp_dir("resume"))).await;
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
    let old = NetworkSettings {
        network_key: [1; 16],
        ..config()
    };
    let sim = ncp_with_network(old, vec![]).await;
    let before = sim.snapshot().network.unwrap();
    let (a, _) = start(&sim, config(), &backup_path(&temp_dir("reset"))).await;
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
        NetworkSettings {
            pan_id: 0x4444,
            ..config()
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
    let (a, _) = start(&sim, config(), &path).await;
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
    let sim = ncp_with_network(config(), vec![]).await;
    let tc_root = sim.snapshot().network.unwrap().tc_root;
    let (a, _) = start(&sim, config(), &backup_path(&temp_dir("backup"))).await;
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
    assert!(b.matches(&config()));
}

/// Permit join opens the network on the NCP (the simulator checks the EZSP v13 encodings of
/// `importTransientKey`, `setPolicy` and `permitJoining`) and closing closes it.
#[tokio::test]
async fn permit_join_opens_and_closes_the_network() {
    let sim = ncp(vec![]);
    let (a, _) = start(&sim, config(), &backup_path(&temp_dir("permit"))).await;
    a.permit_join(254, JoinScope::Network).await.unwrap();
    assert!(sim.snapshot().permit_join);
    a.permit_join(0, JoinScope::Network).await.unwrap();
    assert!(!sim.snapshot().permit_join);
}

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
    let sim = ncp(vec![SimDevice::plug(SimIeee(PLUG))]);
    let (adapter, events) = start(&sim, config(), &backup_path(&dir)).await;
    let c = app(Box::new(adapter), events, &dir);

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
    let sim = ncp(vec![plug]);
    let (adapter, events) = start(&sim, config(), &backup_path(&dir)).await;
    let c = app(Box::new(adapter), events, &dir);

    c.zigbee()
        .add_install_code(&format!("Z:{PLUG:016X}$I:{CODE}"))
        .await
        .unwrap();
    c.zigbee().permit_join(60, None).await.unwrap();
    let record = interviewed(&c, Ieee(PLUG)).await;
    assert_eq!(record.model_id.as_deref(), Some("SIM-PLUG1"));
    let _ = std::fs::remove_dir_all(dir);
}
