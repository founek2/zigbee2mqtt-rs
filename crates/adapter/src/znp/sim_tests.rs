//! Tests against a simulated Z-Stack 3.x.0 coordinator (`crates/sim`), which speaks real ZNP
//! frames over a byte stream: commissioning, permit join, backup and restore. The end-to-end
//! tests through the application are in `app::sim_tests`.

use zigbee_primitives::Ieee as SimIeee;
use zigbee_sim::{Outgoing, SimDevice, SimNcp};

use super::*;
use crate::StackBackup;
use crate::test_support::znp::{network, simulator, start, try_start};
use crate::test_support::{joined, next_message, temp_dir};
use protocol::green_power;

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

    let backup = adapter.backup(vec![]).await.unwrap();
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

/// herdsman `permitJoin(time, 0)`: through the coordinator only the coordinator opens.
#[tokio::test]
async fn permit_join_through_the_coordinator_opens_only_the_coordinator() {
    let sim = simulator(vec![]);
    let (adapter, _events) = start(
        &sim,
        network(),
        &temp_dir("znp-permit-coordinator").join("coordinator_backup.json"),
    )
    .await;
    crate::test_support::permit_join_scopes(
        &adapter,
        &sim,
        0x0012_4b00_0000_0a01,
        0x0012_4b00_0000_0a02,
    )
    .await;
}

/// A new adapter (fresh simulator) with the same configuration and a matching
/// `coordinator_backup.json` gets the network back instead of forming a new one.
#[tokio::test(start_paused = true)]
async fn restores_the_network_from_the_backup() {
    let dir = temp_dir("znp-restore");
    let backup_path = dir.join("coordinator_backup.json");
    let old = simulator(vec![]);
    let (adapter, _events) = start(&old, network(), &backup_path).await;
    adapter
        .backup(vec![])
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
    let network = new.snapshot().network.expect("network restored");
    assert_eq!(network.pan_id, old_network.pan_id);
    assert_eq!(network.extended_pan_id, old_network.extended_pan_id);
    assert_eq!(network.channel, old_network.channel);
    assert_eq!(network.network_key, old_network.network_key);
    assert!(
        network.frame_counter >= old_network.frame_counter + 2500,
        "frame counter bumped"
    );
    // the coordinator takes over the old adapter's IEEE address
    assert_eq!(adapter.info().ieee.to_string(), "0x00124b0011223344");
}

/// herdsman `restoreBackup` / `createBackup`: the devices of the backup, with their link keys,
/// are written to the new adapter's tables and read back from them, on Z-Stack 3.x.0 (extended
/// tables, aligned) and 3.0.x (items, packed). A key the TCLK seed derives is kept as its seed
/// shift, any other in the APS link key data table; the transmit counters are 2500 higher.
#[tokio::test(start_paused = true)]
async fn restores_the_devices_and_their_link_keys() {
    use crate::backup::{BackupDevice, LinkKey};
    for product in [product::ZSTACK_3X0, product::ZSTACK_30X] {
        let dir = temp_dir(&format!("znp-restore-keys-{product}"));
        let backup_path = dir.join("coordinator_backup.json");
        let ncp = SimNcp::Znp { product };
        let old = crate::test_support::simulator(ncp, 0x0012_4b00_1122_3344, vec![]);
        let (adapter, _events) = start(&old, network(), &backup_path).await;
        let mut backup = adapter.backup(vec![]).await.unwrap();
        let StackBackup::Zstack {
            tclk_seed: Some(seed),
            ..
        } = backup.stack
        else {
            panic!("a Z-Stack backup with a seed: {:?}", backup.stack);
        };
        let ieee = |last| [0x00, 0x12, 0x4b, 0x00, 0x33, 0x33, 0x33, last];
        let key = |key, tx_counter| LinkKey {
            key,
            rx_counter: 3,
            tx_counter,
        };
        let seeded = nv::tables::derived_key(&seed, 5, ieee(1));
        backup.devices = vec![
            BackupDevice {
                ieee: ieee(1),
                nwk: Some(0x1111),
                is_child: false,
                link_key: Some(key(seeded, 10)),
            },
            BackupDevice {
                ieee: ieee(2),
                nwk: Some(0x2222),
                is_child: true,
                link_key: Some(key([0x42; 16], 20)),
            },
            BackupDevice {
                ieee: ieee(3),
                nwk: None,
                is_child: true,
                link_key: None,
            },
        ];
        backup.file(&backup_path).unwrap().write().unwrap();

        let new = crate::test_support::simulator(ncp, 0x0012_4b00_9999_0000, vec![]);
        let (adapter, _events) = start(&new, network(), &backup_path).await;
        assert_eq!(adapter.start_result(), StartResult::Restored);
        let restored = adapter.backup(vec![]).await.unwrap();
        let mut expected = backup.devices.clone();
        for d in &mut expected {
            if let Some(k) = &mut d.link_key {
                k.tx_counter += 2500;
            }
        }
        assert_eq!(restored.devices, expected, "product {product}");
    }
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

/// herdsman `addToGroup(242, greenPowerGroup)`: the coordinator's Green Power endpoint is in the
/// group the proxies send their notifications to, so the host gets them. A second start finds
/// the group and doesn't add it again (the simulator would refuse that).
#[tokio::test(start_paused = true)]
async fn green_power_frames_to_the_group_arrive() {
    const PROXY: u64 = 0x0012_4b00_0000_0001;
    let backup = temp_dir("znp-green-power").join("coordinator_backup.json");
    let sim = simulator(vec![SimDevice::plug(SimIeee(PROXY))]);
    for result in [StartResult::Reset, StartResult::Resumed] {
        let (adapter, mut events) = start(&sim, network(), &backup).await;
        assert_eq!(adapter.start_result(), result);
        let nwk = joined(&adapter, &sim, PROXY).await;

        let notify = |group| {
            let notification = Outgoing {
                profile: green_power::PROFILE,
                cluster: green_power::CLUSTER,
                source_endpoint: green_power::ENDPOINT,
                destination_endpoint: green_power::ENDPOINT,
                payload: vec![0x11, 1, green_power::NOTIFICATION, 0, 0],
            };
            sim.send_to_group(SimIeee(PROXY), group, notification);
        };
        let green_power = |e: &AdapterEvent| matches!(e, AdapterEvent::Message { cluster, .. } if *cluster == green_power::CLUSTER);
        let soon = Duration::from_millis(300);
        notify(green_power::GROUP);
        let event = next_message(&mut events, soon, green_power).await;
        assert!(
            matches!(&event, Some(AdapterEvent::Message { sender, group, .. })
                if (*sender, *group) == (nwk, green_power::GROUP)),
            "{event:?}"
        );
        notify(5);
        assert!(next_message(&mut events, soon, green_power).await.is_none());
    }
}

/// S9 of docs/notes/hardening-plan.md: herdsman `readBackup` throws for a file it can't read,
/// so no network is formed in place of the backed up one.
#[tokio::test]
async fn a_backup_that_cant_be_read_stops_the_start() {
    let path = temp_dir("znp-unreadable").join("coordinator_backup.json");
    std::fs::create_dir(&path).unwrap();
    let sim = simulator(vec![]);
    let e = try_start(&sim, network(), &path)
        .await
        .err()
        .expect("refused");
    let e = format!("{e:#}");
    assert!(
        e.contains("[BACKUP] Coordinator backup is corrupted."),
        "{e}"
    );
    assert!(sim.snapshot().network.is_none(), "no network formed");
}

/// A backup of zigbee-herdsman before 0.14 (herdsman `fromLegacyBackup`) restores the network.
#[tokio::test]
async fn a_legacy_backup_restores_the_network() {
    let path = temp_dir("znp-legacy").join("coordinator_backup.json");
    std::fs::write(&path, include_str!("startup/stored/legacy_backup.json")).unwrap();
    let sim = simulator(vec![]);
    let (adapter, _events) = start(&sim, network(), &path).await;
    assert_eq!(adapter.start_result(), StartResult::Restored);
    let restored = sim.snapshot().network.expect("network restored");
    assert_eq!((restored.pan_id, restored.channel), (0x1a62, 15));
    assert_eq!(restored.network_key.0, [7; 16]);
}

/// zigbee-herdsman waits 40 s for `startupFromApp` and `bdbStartCommissioning`, which Z-Stack
/// answers once its stack has started; any other request times out after the client's timeout
/// (2 s in these tests).
#[tokio::test(start_paused = true)]
async fn the_start_commands_may_answer_late() {
    use zigbee_sim::NcpFault;
    use zigbee_znp::ids::{app_cnf, subsystem, zdo};

    let slow = |sim: &zigbee_sim::Simulator, delay| {
        for (subsystem, id) in [
            (subsystem::ZDO, zdo::STARTUP_FROM_APP),
            (subsystem::APP_CNF, app_cnf::BDB_START_COMMISSIONING),
        ] {
            sim.fail(NcpFault::SlowAnswer {
                subsystem,
                id,
                delay,
            });
        }
    };
    let dir = temp_dir("znp-slow-start");
    let sim = simulator(vec![]);
    slow(&sim, Duration::from_secs(30));
    let backup = dir.join("coordinator_backup.json");
    // forming the network: bdbStartCommissioning
    let started = tokio::time::Instant::now();
    let (adapter, _events) = start(&sim, network(), &backup).await;
    assert_eq!(adapter.start_result(), StartResult::Reset);
    assert!(started.elapsed() >= Duration::from_secs(30));
    assert!(sim.snapshot().network.is_some());
    // restoring it on a new adapter: startupFromApp
    (adapter.backup(vec![]).await.unwrap().file(&backup).unwrap())
        .write()
        .unwrap();
    let new =
        crate::test_support::simulator(SimNcp::Znp { product: 1 }, 0x0012_4b00_9999_0000, vec![]);
    new.fail(NcpFault::SlowAnswer {
        subsystem: subsystem::ZDO,
        id: zdo::STARTUP_FROM_APP,
        delay: Duration::from_secs(30),
    });
    let started = tokio::time::Instant::now();
    let (adapter, _events) = start(&new, network(), &backup).await;
    assert_eq!(adapter.start_result(), StartResult::Restored);
    assert!(started.elapsed() >= Duration::from_secs(30));

    // beyond 40 s: the request times out
    let dir = temp_dir("znp-slow-start-timeout");
    let sim = simulator(vec![]);
    slow(&sim, Duration::from_secs(41));
    let started = tokio::time::Instant::now();
    let err = try_start(&sim, network(), &dir.join("coordinator_backup.json"))
        .await
        .err()
        .expect("the start times out");
    assert_eq!(
        format!("{err:#}"),
        "starting commissioning: no response to 0x0f 0x05"
    );
    assert!(started.elapsed() >= Duration::from_secs(40));
}
