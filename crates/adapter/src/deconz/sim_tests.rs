//! Tests against a simulated ConBee II (`crates/sim`), which speaks real deCONZ frames over a
//! byte stream: bringing the network up, a restart, a changed configuration, restoring from a
//! backup, permit join, joins and frames. The end-to-end tests through the application are in
//! `app::sim_tests`.

use zigbee_primitives::Ieee as SimIeee;
use zigbee_sim::SimDevice;

use super::*;
use crate::HA_PROFILE;
use crate::test_support::deconz::{
    COORDINATOR, network, simulator, simulator_with, start, try_start,
};
use crate::test_support::{temp_dir, wait_for};

const PLUG: u64 = 0x0017_8801_0203_0405;

/// herdsman's deCONZ adapter writes the configured network to a stick without one and says it
/// resumed: it never reports a new network.
#[tokio::test]
async fn writes_the_configured_network_and_backs_it_up() {
    let dir = temp_dir("deconz-form");
    let backup_path = dir.join("coordinator_backup.json");
    let sim = simulator(vec![]);
    let (adapter, _events) = start(&sim, network(), &backup_path).await;

    assert_eq!(adapter.start_result(), StartResult::Resumed);
    let info = adapter.info();
    assert_eq!((info.pan_id, info.channel), (0x1a62, 20));
    assert_eq!(info.extended_pan_id, "0xdddddddddddddd01");
    assert_eq!(info.ieee, Ieee(COORDINATOR));
    assert_eq!(info.coordinator_type, "ConBee2/RaspBee2");
    assert_eq!(info.firmware, "0x26780700");

    let running = sim.snapshot().network.expect("network formed");
    assert_eq!((running.pan_id, running.channel), (0x1a62, 20));
    assert_eq!(running.extended_pan_id.0, 0xdddd_dddd_dddd_dd01);
    assert_eq!(running.network_key.0, [7; 16]);

    let backup = adapter.backup(vec![]).await.unwrap();
    assert_eq!((backup.pan_id, backup.channel), (0x1a62, 20));
    assert_eq!(backup.channel_mask, [20]);
    assert_eq!(backup.extended_pan_id, network().ext_pan_id);
    assert_eq!(backup.network_key, [7; 16]);
    assert_eq!(backup.security_level, 5);
    assert_eq!(backup.coordinator_ieee, COORDINATOR.to_be_bytes());
    assert_eq!(backup.stack, StackBackup::Other);
    backup.file(&backup_path).unwrap().write().unwrap();
    let loaded = CoordinatorBackup::load(&backup_path).unwrap().unwrap();
    assert_eq!(loaded, backup);
}

/// A restart with the same configuration runs the same network.
#[tokio::test]
async fn a_restart_resumes_the_network() {
    let dir = temp_dir("deconz-resume");
    let backup_path = dir.join("coordinator_backup.json");
    let sim = simulator(vec![]);
    drop(start(&sim, network(), &backup_path).await);
    let first = sim.snapshot().network.unwrap();

    let (adapter, _events) = start(&sim, network(), &backup_path).await;
    assert_eq!(adapter.start_result(), StartResult::Resumed);
    let again = sim.snapshot().network.unwrap();
    assert_eq!(
        (again.pan_id, again.extended_pan_id, again.network_key),
        (first.pan_id, first.extended_pan_id, first.network_key)
    );
}

/// S9 of docs/notes/hardening-plan.md: herdsman deCONZ reads the backup when it starts; a file
/// it can't read stops the start, and the stick's network is kept.
#[tokio::test]
async fn a_backup_that_cant_be_read_stops_the_start() {
    let backup_path = temp_dir("deconz-unreadable").join("coordinator_backup.json");
    let sim = simulator(vec![]);
    drop(start(&sim, network(), &backup_path).await);
    let first = sim.snapshot().network.unwrap();
    std::fs::create_dir(&backup_path).unwrap();
    let e = try_start(&sim, network(), &backup_path)
        .await
        .err()
        .expect("refused");
    let e = format!("{e:#}");
    assert!(
        e.contains("[BACKUP] Coordinator backup is corrupted."),
        "{e}"
    );
    let after = sim.snapshot().network.unwrap();
    assert_eq!(
        (after.pan_id, after.network_key),
        (first.pan_id, first.network_key)
    );
}

/// A configuration with another PAN ID and network key replaces the stick's network.
#[tokio::test]
async fn a_changed_configuration_is_written() {
    let dir = temp_dir("deconz-changed");
    let backup_path = dir.join("coordinator_backup.json");
    let sim = simulator(vec![]);
    drop(start(&sim, network(), &backup_path).await);

    let changed = NetworkConfig {
        pan_id: 0x2b2b,
        network_key: [9; 16],
        ..network()
    };
    let (adapter, _events) = start(&sim, changed, &backup_path).await;
    assert_eq!(adapter.info().pan_id, 0x2b2b);
    let running = sim.snapshot().network.unwrap();
    assert_eq!((running.pan_id, running.network_key.0), (0x2b2b, [9; 16]));
}

/// herdsman `reconfigureNetwork` with a matching backup on a new stick: the old stick's IEEE
/// address. Its frame counter isn't taken: herdsman takes it only when the stick ran another
/// network (`configIsNewNetwork`, see the startup tests), not on a stick without one.
#[tokio::test]
async fn a_new_stick_takes_over_the_backed_up_network() {
    let dir = temp_dir("deconz-restore");
    let backup_path = dir.join("coordinator_backup.json");
    let old = simulator(vec![]);
    let (adapter, _events) = start(&old, network(), &backup_path).await;
    let backup = adapter.backup(vec![]).await.unwrap();
    backup.file(&backup_path).unwrap().write().unwrap();

    let new = simulator_with(0x0021_2eff_ff09_0909, vec![]);
    let (adapter, _events) = start(&new, network(), &backup_path).await;
    assert_eq!(adapter.start_result(), StartResult::Restored);
    assert_eq!(adapter.info().ieee, Ieee(COORDINATOR));
    assert_eq!(new.snapshot().ieee.0, COORDINATOR);
    let running = new.snapshot().network.unwrap();
    assert_eq!(running.network_key.0, backup.network_key);
    assert_eq!(
        adapter.backup(vec![]).await.unwrap().coordinator_ieee,
        backup.coordinator_ieee
    );
}

/// herdsman `permitJoin(time, 0)`: through the coordinator only the coordinator opens.
#[tokio::test]
async fn permit_join_through_the_coordinator_opens_only_the_coordinator() {
    let sim = simulator(vec![]);
    let (adapter, _events) = start(
        &sim,
        network(),
        &temp_dir("deconz-permit-coordinator").join("coordinator_backup.json"),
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

/// herdsman `permitJoin`: the coordinator opens and closes; the announce of a device that
/// joined meanwhile is a joined device, and its frames arrive.
#[tokio::test]
async fn a_device_joins_and_answers() {
    let dir = temp_dir("deconz-join");
    let sim = simulator(vec![SimDevice::plug(SimIeee(PLUG))]);
    let (adapter, mut events) = start(&sim, network(), &dir.join("coordinator_backup.json")).await;
    adapter.permit_join(60, JoinScope::Network).await.unwrap();
    assert!(sim.snapshot().permit_join);

    let mut nwk = None;
    let mut announced = false;
    while nwk.is_none() || !announced {
        let event = tokio::time::timeout(Duration::from_secs(5), events.recv())
            .await
            .expect("the plug joins")
            .unwrap();
        match event {
            AdapterEvent::DeviceJoined { nwk: n, ieee } => {
                assert_eq!(ieee, Ieee(PLUG));
                nwk = Some(n);
            }
            AdapterEvent::Message {
                profile: 0,
                cluster: zdo::cluster::DEVICE_ANNOUNCE,
                ..
            } => announced = true,
            _ => {}
        }
    }
    adapter.permit_join(0, JoinScope::Network).await.unwrap();
    assert!(!sim.snapshot().permit_join);

    // read onOff of genOnOff
    let nwk = nwk.unwrap();
    adapter
        .send_unicast(Unicast {
            nwk,
            profile: HA_PROFILE,
            cluster: 6,
            src_endpoint: 1,
            dst_endpoint: 1,
            payload: &[0x10, 0x42, 0x00, 0x00, 0x00],
            expects_response: true,
            disable_recovery: false,
        })
        .await
        .unwrap();
    let answer = wait_for(5, || match events.try_recv() {
        Ok(AdapterEvent::Message {
            sender,
            cluster: 6,
            data,
            ..
        }) if data.get(1) == Some(&0x42) => Some((sender, data)),
        _ => None,
    })
    .await
    .expect("the plug answers");
    assert_eq!(answer.0, nwk);
    // read attributes response
    assert_eq!(answer.1.get(2), Some(&0x01));
}

/// A frame nobody acknowledges fails with herdsman's text once the confirm (sent again with
/// APS acknowledgements) reports it; a group frame is confirmed.
#[tokio::test]
async fn confirms_are_awaited() {
    let dir = temp_dir("deconz-confirm");
    let sim = simulator(vec![]);
    let (adapter, _events) = start(&sim, network(), &dir.join("coordinator_backup.json")).await;
    let e = adapter
        .send_unicast(Unicast {
            nwk: 0x4321,
            profile: HA_PROFILE,
            cluster: 6,
            src_endpoint: 1,
            dst_endpoint: 1,
            payload: &[0x10, 7, 0x02],
            expects_response: true,
            disable_recovery: false,
        })
        .await
        .unwrap_err();
    assert_eq!(
        format!("{e:#}"),
        "failed to send ZCL request (7): Failed APS-DATA.request with confirm status: MacNoAck (0xe9)"
    );
    adapter
        .send_multicast(Multicast {
            destination: Destination::Group(5),
            profile: HA_PROFILE,
            cluster: 6,
            src_endpoint: 1,
            payload: &[0x11, 2, 0x02],
        })
        .await
        .unwrap();
}

/// herdsman deconz `addInstallCode`: the derived link key goes to `STK_LINK_KEY`.
#[tokio::test]
async fn install_codes_become_link_keys() {
    let dir = temp_dir("deconz-install-code");
    let sim = simulator(vec![]);
    let (adapter, _events) = start(&sim, network(), &dir.join("coordinator_backup.json")).await;
    let ieee = Ieee(0x0011_2233_4455_6677);
    adapter
        .add_install_code(ieee, vec![0xab; 16], true)
        .await
        .unwrap();
    let keys = sim.snapshot().key_table;
    assert!(
        keys.iter().any(|(i, k)| i.0 == ieee.0 && k.0 == [0xab; 16]),
        "{keys:?}"
    );
}
