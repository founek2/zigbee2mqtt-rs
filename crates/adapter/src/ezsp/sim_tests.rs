//! Tests against a simulated EmberZNet 7.4.4 NCP (EZSP v13) from `crates/sim`, which speaks real
//! ASH + EZSP bytes and validates what the host asks for (joins only succeed with the well-known
//! transient key imported and the trust center policy allowing joins, ...). They cover
//! zigbee-herdsman's network decision logic, permit join and backup. The end-to-end tests through
//! the application are in `app::sim_tests`.

use std::path::PathBuf;

use zigbee_primitives::Ieee as SimIeee;
use zigbee_sim::{NcpFault, Outgoing, SimDevice, Simulator};

use super::*;
use crate::HA_PROFILE;
use crate::NetworkConfig;
use crate::StackBackup;
use crate::backup::CoordinatorBackup;
use crate::test_support::ezsp::{network, simulator, simulator_with, start, try_start};
use crate::test_support::{joined, next_message, temp_dir};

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

/// S9 of docs/notes/hardening-plan.md: herdsman ember reads the backup at every start, a
/// matching network included. Another stack's backup, or a file it can't read, stops the start,
/// and the network on the stick is kept.
#[tokio::test]
async fn a_backup_that_cant_be_used_stops_the_start_and_keeps_the_network() {
    let sim = ncp_with_network(network(), vec![]).await;
    let before = sim.snapshot().network.unwrap();
    let path = backup_path(&temp_dir("refused-backup"));
    let zstack = CoordinatorBackup {
        pan_id: 0x1a62,
        extended_pan_id: [0xdd; 8],
        channel: 11,
        channel_mask: vec![11],
        nwk_update_id: 0,
        network_key: [7; 16],
        network_key_sequence: 0,
        network_key_frame_counter: 0,
        security_level: 5,
        coordinator_ieee: NCP_EUI64,
        stack: StackBackup::Zstack {
            version: Some(1),
            tclk_seed: None,
        },
        devices: vec![],
    };
    zstack.file(&path).unwrap().write().unwrap();
    let refused = async || {
        let e = try_start(&sim, network(), &path)
            .await
            .err()
            .expect("refused");
        format!("{e:#}")
    };
    let e = refused().await;
    assert!(
        e.contains("[BACKUP] Current backup file is not for EmberZNet stack."),
        "{e}"
    );
    std::fs::remove_file(&path).unwrap();
    std::fs::create_dir(&path).unwrap();
    let e = refused().await;
    assert!(
        e.contains("[BACKUP] Coordinator backup is corrupted."),
        "{e}"
    );
    let after = sim.snapshot().network.expect("network kept");
    assert_eq!(
        (after.tc_root, after.pan_id),
        (before.tc_root, before.pan_id)
    );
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
    sim.add_device(SimDevice::plug(SimIeee(PLUG)));
    tokio::time::sleep(Duration::from_millis(200)).await;
    assert!(sim.snapshot().joined.is_empty(), "joining closed");
}

/// herdsman `permitJoin(time, 0)`: through the coordinator only the coordinator opens.
#[tokio::test]
async fn permit_join_through_the_coordinator_opens_only_the_coordinator() {
    let sim = simulator(vec![]);
    let (adapter, _events) = start(
        &sim,
        network(),
        &backup_path(&temp_dir("permit-coordinator")),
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

/// herdsman `onTrustCenterJoin`: a device the trust center denies (it reached the network
/// through a router still open, after joining closed on the coordinator and the policy went back
/// to rejoins only) is no joined device.
#[tokio::test]
async fn a_join_the_trust_center_denied_is_not_reported() {
    const NEWCOMER: u64 = 0x0012_4b00_0000_0a02;
    let sim = simulator(vec![SimDevice::plug(SimIeee(PLUG))]);
    let (a, mut events) = start(&sim, network(), &backup_path(&temp_dir("denied"))).await;
    joined(&a, &sim, PLUG).await;
    // the broadcast reaches the routers already in the network
    a.permit_join(60, JoinScope::Network).await.unwrap();
    assert_eq!(sim.snapshot().open_routers, [SimIeee(PLUG)]);
    a.permit_join(0, JoinScope::Coordinator).await.unwrap();
    assert!(!sim.snapshot().permit_join);
    while events.try_recv().is_ok() {}

    sim.add_device(SimDevice::plug(SimIeee(NEWCOMER)));
    let newcomer = |e: &AdapterEvent| matches!(e, AdapterEvent::DeviceJoined { ieee, .. } if ieee.0 == NEWCOMER);
    let reported = next_message(&mut events, Duration::from_millis(500), newcomer).await;
    assert!(reported.is_none(), "{reported:?}");
    let joined = sim.snapshot().joined;
    assert!(!joined.iter().any(|(i, _)| i.0 == NEWCOMER), "{joined:?}");
}

const PLUG: u64 = 0x0012_4b00_0000_0001;
const ON_OFF: u16 = 0x0006;

fn on_off(nwk: u16, command: &[u8]) -> Unicast<'_> {
    Unicast {
        nwk,
        profile: HA_PROFILE,
        cluster: ON_OFF,
        src_endpoint: 1,
        dst_endpoint: 1,
        payload: command,
        expects_response: true,
        disable_recovery: false,
    }
}

/// herdsman `onMessageSent`: a frame nobody acknowledges is reported as soon as the NCP says
/// so (`messageSentHandler`, whose layout changed with EZSP 14), one that arrived never is.
#[tokio::test(start_paused = true)]
async fn a_failed_delivery_is_reported() {
    for protocol in [13, 14] {
        let sim = simulator_with(protocol, vec![SimDevice::plug(SimIeee(PLUG))]);
        let dir = temp_dir(&format!("undelivered-{protocol}"));
        let (a, _events) = start(&sim, network(), &backup_path(&dir)).await;
        let nwk = joined(&a, &sim, PLUG).await;

        let soon = Duration::from_millis(300);
        let arrived = a.send_unicast(on_off(nwk, &[0x01, 1, 0x02])).await.unwrap();
        let failed = tokio::time::timeout(soon, arrived.failed()).await;
        assert!(failed.is_err(), "EZSP {protocol}: {failed:?}");

        sim.power_off(SimIeee(PLUG));
        let lost = a.send_unicast(on_off(nwk, &[0x01, 2, 0x02])).await.unwrap();
        let failed = tokio::time::timeout(soon, lost.failed()).await;
        let failed = failed.unwrap_or_else(|_| panic!("EZSP {protocol}: not reported"));
        assert_eq!(failed.to_string(), format!("Delivery failed for '{nwk}'."));
    }
}

/// zigbee-herdsman's limit is a whole EZSP frame, 220 bytes: a ZCL write of a 150-character string
/// goes out in one ASH frame and is answered, one that can't fit fails alone, and the requests
/// after it are sent as before.
#[tokio::test(start_paused = true)]
async fn a_long_frame_is_sent_and_one_too_long_fails_alone() {
    const GEN_BASIC: u16 = 0x0000;
    const MODEL_ID: u16 = 0x0005;
    let sim = simulator(vec![SimDevice::plug(SimIeee(PLUG))]);
    let dir = temp_dir("long-frame");
    let (a, mut events) = start(&sim, network(), &backup_path(&dir)).await;
    let nwk = joined(&a, &sim, PLUG).await;
    // writeAttributes of genBasic modelId, a character string
    let write = |seq: u8, text: &str| {
        let mut frame = vec![0x00, seq, 0x02, 0x05, 0x00, 0x42];
        frame.push(u8::try_from(text.len()).expect("a short string"));
        frame.extend_from_slice(text.as_bytes());
        frame
    };
    let to_basic = |payload| Unicast {
        cluster: GEN_BASIC,
        ..on_off(nwk, payload)
    };
    let answered = |seq: u8| {
        move |e: &AdapterEvent| {
            matches!(e, AdapterEvent::Message { cluster: GEN_BASIC, data, .. }
                if data.get(1..4) == Some(&[seq, 0x04, 0x00][..]))
        }
    };
    let soon = Duration::from_millis(500);

    let long = "x".repeat(150);
    let first = write(1, &long);
    a.send_unicast(to_basic(&first)).await.unwrap();
    assert!(next_message(&mut events, soon, answered(1)).await.is_some());
    let written = sim.attribute(SimIeee(PLUG), 1, GEN_BASIC, MODEL_ID);
    assert!(format!("{written:?}").contains(&long), "{written:?}");

    let too_long = write(2, &"y".repeat(220));
    let Err(refused) = a.send_unicast(to_basic(&too_long)).await else {
        panic!("a frame too long to send is refused");
    };
    // herdsman's `ezsp.send` throws ERROR_COMMAND_TOO_LONG, which `sendZclFrameToEndpoint`
    // reports as SLStatus FAIL, without a retry
    assert!(
        refused
            .to_string()
            .ends_with("Failed to send request with status=FAIL (0x0001)."),
        "{refused}"
    );

    let after = write(3, "short");
    a.send_unicast(to_basic(&after)).await.unwrap();
    assert!(next_message(&mut events, soon, answered(3)).await.is_some());
}

/// herdsman's "workaround for devices using multicast for state update (coordinator
/// passthrough)": once the coordinator sent a frame to a group, it hears the group's other
/// senders too.
#[tokio::test(start_paused = true)]
async fn a_group_is_heard_after_the_first_frame_to_it() {
    const GROUP: u16 = 5;
    let sim = simulator(vec![SimDevice::remote(SimIeee(PLUG))]);
    let dir = temp_dir("group-passthrough");
    let (a, mut events) = start(&sim, network(), &backup_path(&dir)).await;
    joined(&a, &sim, PLUG).await;
    let press = |group| {
        let toggle = Outgoing {
            profile: HA_PROFILE,
            cluster: ON_OFF,
            source_endpoint: 1,
            destination_endpoint: 0xff,
            payload: vec![0x01, 1, 0x02],
        };
        sim.send_to_group(SimIeee(PLUG), group, toggle);
    };
    let in_group = |wanted: u16| move |e: &AdapterEvent| matches!(e, AdapterEvent::Message { group, .. } if *group == wanted);
    let soon = Duration::from_millis(300);
    press(GROUP);
    assert!(
        next_message(&mut events, soon, in_group(GROUP))
            .await
            .is_none()
    );

    let to_group = Multicast {
        destination: Destination::Group(GROUP),
        profile: HA_PROFILE,
        cluster: ON_OFF,
        src_endpoint: 1,
        payload: &[0x11, 2, 0x02],
    };
    a.send_multicast(to_group).await.unwrap();
    press(GROUP);
    assert!(
        next_message(&mut events, soon, in_group(GROUP))
            .await
            .is_some()
    );
    // the groups startup registered stay, and others aren't heard
    press(901);
    assert!(
        next_message(&mut events, soon, in_group(901))
            .await
            .is_some()
    );
    press(GROUP + 1);
    assert!(
        next_message(&mut events, soon, in_group(GROUP + 1))
            .await
            .is_none()
    );
}

/// The reason of the adapter's `Disconnected`, which must come within `within`; the adapter
/// sends nothing after it.
async fn disconnected(events: &mut mpsc::Receiver<AdapterEvent>, within: Duration) -> String {
    let event = next_message(events, within, |e| {
        matches!(e, AdapterEvent::Disconnected { .. })
    });
    let Some(AdapterEvent::Disconnected { reason }) = event.await else {
        panic!("not disconnected");
    };
    let after = tokio::time::timeout(Duration::from_secs(1), events.recv()).await;
    assert!(matches!(after, Ok(None)), "the adapter stopped: {after:?}");
    reason
}

/// S3 of docs/notes/hardening-plan.md, zigbee-herdsman `ash.ts`: an NCP that reboots (an
/// RSTACK nobody asked for) or reports an ERROR disconnects the adapter (`ncpNeedsResetAndInit`
/// → `disconnected`), so zigbee2mqtt stops and its supervisor starts it again.
#[tokio::test(start_paused = true)]
async fn a_reset_or_an_error_of_the_ncp_disconnects_the_adapter() {
    for (fault, reason) in [
        (
            NcpFault::Reset(0x03),
            "ASH: Received unexpected reset from adapter, with reason=RESET_WATCHDOG.",
        ),
        (
            NcpFault::Error(0x51),
            "ASH: Received ERROR from adapter, with code=ERROR_EXCEEDED_MAXIMUM_ACK_TIMEOUT_COUNT.",
        ),
    ] {
        let sim = simulator(vec![]);
        let dir = temp_dir("ncp-fault");
        let (a, mut events) = start(&sim, network(), &backup_path(&dir)).await;
        sim.fail(fault);
        assert_eq!(
            disconnected(&mut events, Duration::from_secs(1)).await,
            reason
        );
        let later = a.permit_join(0, JoinScope::Network).await;
        assert!(later.is_err(), "{fault:?}: nothing goes to the NCP anymore");
    }
}

/// herdsman `ash.ts`: the frames of an NCP that hangs (its port open) go unacknowledged, and the
/// sixth expiry of the ACK timer resets it (`ASH_ERROR_TIMEOUTS`). The startup's quick
/// acknowledgements brought the period down to its minimum: 400 + 800 + 1600 + 3 x 2400 ms.
#[tokio::test(start_paused = true)]
async fn an_ncp_that_stops_answering_disconnects_the_adapter() {
    let sim = simulator(vec![]);
    let (a, mut events) = start(&sim, network(), &backup_path(&temp_dir("ncp-hang"))).await;
    sim.fail(NcpFault::Hang);
    tokio::time::sleep(Duration::from_millis(10)).await;
    let start = tokio::time::Instant::now();
    let failed = a.permit_join(0, JoinScope::Network).await;
    assert!(failed.is_err());
    assert_eq!(start.elapsed(), Duration::from_millis(10_000));
    let reason = disconnected(&mut events, Duration::from_secs(1)).await;
    assert_eq!(
        reason,
        "ASH: ASH disconnected: ASH_ERROR_TIMEOUTS | Adapter status: NO_ERROR"
    );
}

mod rehearsal;
