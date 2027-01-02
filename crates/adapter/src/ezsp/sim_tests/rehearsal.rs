//! Resume an existing network on an in-memory NCP only. A physical ASH handshake
//! would reset the device before its identity could be established.
use super::*;
mod guard;
mod records;
use guard::Guard;

fn fixture(devices: Vec<SimDevice>) -> Simulator {
    let sim = simulator_with(14, devices);
    sim.enable_ember_rehearsal();
    sim
}

// This entry point deliberately takes only a Simulator. There is no serial
// port, user-supplied address, or branch to normal commissioning here.
async fn rehearse(
    sim: &Simulator,
    network: NetworkConfig,
    pin: &Guard,
) -> Result<(EzspAdapter, mpsc::Receiver<AdapterEvent>)> {
    anyhow::ensure!(pin.matches(&network), "unexpected requested network");
    let stream = StreamTransport::new(crate::test_support::connect(sim));
    let mut ncp = Ncp::connect(stream)
        .await
        .map_err(|e| anyhow!("simulator connect: {e}"))?;
    let (before, slots) = records::preflight(&mut ncp, pin).await?;
    let mut pending = vec![];
    let groups = startup::resume_only(&mut ncp, &mut pending).await?;
    let current = cmd(&mut ncp, GetNetworkParameters, "read resumed network").await?;
    anyhow::ensure!(
        current.status.is_ok()
            && current.node_type == rsezsp::types::network::NodeType::COORDINATOR
            && current.parameters.nwk_manager_id == 0
            && current.parameters.radio_channel == network.channel,
        "unexpected resumed Ember network"
    );
    anyhow::ensure!(
        records::check_key_table(&mut ncp).await? == slots,
        "Ember key table capacity changed"
    );
    let live = actor::backup(&mut ncp).await?;
    pin.verify_ember(&live)?;
    anyhow::ensure!(
        live.network_key_frame_counter > before,
        "Ember frame counter did not advance"
    );
    let info = NetworkInfo {
        pan_id: live.pan_id,
        extended_pan_id: wire_to_hex(live.extended_pan_id),
        channel: live.channel,
        ieee: Ieee(pin.ieee),
        firmware: "Simulated EmberZNet 8.0.2 (EZSP 14)".into(),
        coordinator_type: "EmberZNet",
    };
    let (events_tx, events_rx) = mpsc::channel(256);
    let (requests, requests_rx) = mpsc::channel(64);
    for cb in pending {
        actor::forward(cb, &events_tx).await;
    }
    tokio::spawn(actor::actor(ncp, groups, requests_rx, events_tx));
    Ok((
        EzspAdapter {
            requests,
            zdo_seq: AtomicU8::new(1),
            inter_pan: InterPanLock::default(),
            info,
            start_result: StartResult::Resumed,
        },
        events_rx,
    ))
}

#[tokio::test(start_paused = true)]
async fn migration_refuses_missing_bad_identity_and_changed_channel() {
    let sim = fixture(vec![]);
    let path = temp_dir("ezsp-guard").join("coordinator_backup.json");
    let (a, _) = start(&sim, network(), &path).await;
    let pin = a.info().ieee.0;
    let load = |id, config: &NetworkConfig| Guard::load(&path, id, config);
    assert!(load(pin, &network()).is_err());
    std::fs::write(&path, b"{}").unwrap();
    assert!(load(pin, &network()).is_err());
    let mut backup = a.backup().await.unwrap();
    drop(a);
    backup.file(&path).unwrap().write().unwrap();
    assert!(load(pin ^ 1, &network()).is_err());
    let guard = load(pin, &network()).unwrap();
    guard.verify(&backup).unwrap();
    for field in 0..9 {
        let mut b = backup.clone();
        match field {
            0 => b.channel += 1,
            1 => b.network_key[0] ^= 1,
            2 => b.coordinator_ieee[0] ^= 1,
            3 => b.pan_id ^= 1,
            4 => b.extended_pan_id[0] ^= 1,
            5 => b.nwk_update_id ^= 1,
            6 => b.network_key_sequence ^= 1,
            7 => b.security_level = 0,
            _ => b.network_key_frame_counter = u32::MAX,
        }
        assert!(guard.verify(&b).is_err());
    }
    let before = sim.snapshot().network.unwrap();
    let mut requested = network();
    requested.channel += 1;
    assert!(load(pin, &requested).is_err());
    backup.channel = requested.channel;
    backup.channel_mask = vec![requested.channel];
    backup.file(&path).unwrap().write().unwrap();
    let guard = load(pin, &requested).unwrap();
    let result = rehearse(&sim, requested, &guard).await;
    assert!(result.is_err());
    let after = sim.snapshot().network.unwrap();
    assert_eq!(after.channel, before.channel);
    assert_eq!(after.pan_id, before.pan_id);
    assert!(after.network_key == before.network_key && after.tc_root == before.tc_root);
    assert!(!sim.snapshot().permit_join);
}

#[tokio::test(start_paused = true)]
async fn migration_cold_ember_resumes_only_in_simulation() {
    let sim = fixture(vec![]);
    let path = temp_dir("ezsp-return").join("coordinator_backup.json");
    let (a, _) = start(&sim, network(), &path).await;
    let pin = a.info().ieee.0;
    let backup = a.backup().await.unwrap();
    drop(a);
    backup.file(&path).unwrap().write().unwrap();
    let guard = Guard::load(&path, pin, &network()).unwrap();
    let before = sim.snapshot().network.unwrap();
    let (a, _) = rehearse(&sim, network(), &guard).await.unwrap();
    assert_eq!(a.start_result(), StartResult::Resumed);
    assert!(sim.snapshot().network.unwrap().frame_counter > before.frame_counter);
    assert!(!sim.snapshot().permit_join);
    drop(a);
    let (prior, _) = start(&sim, network(), &path).await;
    assert_eq!(prior.start_result(), StartResult::Resumed);
    let after = sim.snapshot().network.unwrap();
    assert_eq!(after.channel, before.channel);
    assert_eq!(after.pan_id, before.pan_id);
    assert!(after.network_key == before.network_key && after.tc_root == before.tc_root);
    assert!(!sim.snapshot().permit_join);
}

/// External driver fixture. See docs/ember-rehearsal.md for isolation and dependencies.
#[tokio::test]
#[ignore = "needs isolated Linux netns, Node and zigbee-herdsman 10.0.4"]
async fn ember_herdsman_roundtrip() {
    async fn classic(sim: &Simulator, dir: &Path, phase: &'static str) {
        let server = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let port = server.local_addr().unwrap().port();
        let mut child = std::process::Command::new("timeout")
            .args(["25", "node", "../../scripts/ember-rehearsal.cjs"])
            .arg(dir)
            .arg(port.to_string())
            .arg(phase)
            .spawn()
            .unwrap();
        let task = tokio::task::spawn_blocking(move || child.wait().unwrap());
        let sim = sim.clone();
        let host = tokio::spawn(async move {
            let (io, _) = server.accept().await.unwrap();
            io.set_nodelay(true).unwrap();
            let _ = sim.serve(io).await;
        });
        assert!(task.await.unwrap().success(), "classic {phase} failed");
        tokio::time::timeout(Duration::from_secs(3), host)
            .await
            .unwrap()
            .unwrap();
    }
    let sim = fixture(vec![SimDevice::plug(SimIeee(PLUG))]);
    let dir = temp_dir("herdsman");
    let path = backup_path(&dir);
    classic(&sim, &dir, "seed").await;
    let original = std::fs::read(&path).unwrap();
    let before = sim.snapshot();
    assert_eq!(before.joined.len(), 1);
    assert!(!before.permit_join);
    let net = NetworkConfig {
        channel: 15,
        ext_pan_id: [1, 2, 3, 4, 5, 6, 7, 8],
        ..network()
    };
    let pin = Guard::load(&path, 0x0102030405060708, &net).unwrap();
    let (a, mut events) = rehearse(&sim, net, &pin).await.unwrap();
    assert_eq!(a.start_result(), StartResult::Resumed);
    assert_eq!(before.joined, sim.snapshot().joined);
    assert!(!sim.snapshot().permit_join);
    assert_eq!(sim.snapshot().received.len(), before.received.len());
    let nwk = before.joined[0].1;
    let _delivery = a.send_unicast(on_off(nwk, &[0x01, 45, 1])).await.unwrap();
    let _read = a
        .send_unicast(on_off(nwk, &[0, 46, 0, 0, 0]))
        .await
        .unwrap();
    let reply = next_message(&mut events, Duration::from_secs(2), |e| {
        matches!(e, AdapterEvent::Message { sender, cluster: ON_OFF, data, .. }
            if *sender == nwk && data.get(1..) == Some(&[46, 1, 0, 0, 0, 16, 1]))
    })
    .await;
    assert!(reply.is_some(), "expected on/off readback from plug");
    let mid = a.backup().await.unwrap();
    pin.verify_ember(&mid).unwrap();
    assert!(mid.network_key_frame_counter > before.network.as_ref().unwrap().frame_counter);
    drop(a);
    drop(events);
    tokio::task::yield_now().await;
    assert!(original == std::fs::read(&path).unwrap());
    classic(&sim, &dir, "return").await;
    let after = sim.snapshot();
    let net = after.network.unwrap();
    let initial = before.network.unwrap();
    assert!(initial.tc_root == net.tc_root && initial.network_key == net.network_key);
    assert!(net.frame_counter > mid.network_key_frame_counter);
    assert_eq!(after.joined, before.joined);
    assert!(after.key_table == before.key_table);
    assert_eq!(after.bindings, before.bindings);
    assert_eq!(after.reporting, before.reporting);
    assert!(!after.permit_join);
}

/// The config and backup agree with each other, but disagree with the actual NCP.
/// Each case must return before NetworkInit advances the counter.
#[tokio::test(start_paused = true)]
async fn migration_ember_saved_state_mismatches_fail_before_init() {
    let sim = fixture(vec![SimDevice::plug(SimIeee(PLUG))]);
    let path = backup_path(&temp_dir("preflight-negative"));
    let (adapter, _) = start(&sim, network(), &path).await;
    joined(&adapter, &sim, PLUG).await;
    adapter.permit_join(0, JoinScope::Network).await.unwrap();
    let original = adapter.backup().await.unwrap();
    drop(adapter);
    let initial = sim.snapshot();
    for case in 0..11 {
        let mut b = original.clone();
        let mut cfg = network();
        match case {
            0 => {
                b.pan_id ^= 1;
                cfg.pan_id = b.pan_id;
            }
            1 => {
                b.extended_pan_id[0] ^= 1;
                cfg.ext_pan_id = b.extended_pan_id;
            }
            2 => {
                b.network_key[0] ^= 1;
                cfg.network_key = b.network_key;
            }
            3 => b.network_key_sequence ^= 1,
            4 => b.nwk_update_id ^= 1,
            5 => b.network_key_frame_counter += 10,
            6 => b.coordinator_ieee[0] ^= 1,
            7 => {
                if let StackBackup::Ezsp { hashed_tclk, .. } = &mut b.stack {
                    hashed_tclk[0] ^= 1;
                }
            }
            8 => b.channel_mask.push(12),
            9 => b.devices.push(crate::backup::BackupDevice {
                ieee: PLUG.to_be_bytes(),
                nwk: Some(initial.joined[0].1),
                is_child: true,
                link_key: Some(crate::backup::LinkKey {
                    key: [0x55; 16],
                    tx_counter: 100,
                    rx_counter: 200,
                }),
            }),
            _ => {
                b.channel = 21;
                b.channel_mask = vec![21];
                cfg.channel = 21;
            }
        }
        b.file(&path).unwrap().write().unwrap();
        let pin = Guard::load(&path, u64::from_le_bytes(b.coordinator_ieee), &cfg).unwrap();
        let attempt = rehearse(&sim, cfg, &pin).await;
        assert!(attempt.is_err(), "case {case} admitted");
        let after = sim.snapshot();
        assert_eq!(after.joined, initial.joined);
        assert_eq!(
            after.network.as_ref().unwrap().frame_counter,
            initial.network.as_ref().unwrap().frame_counter
        );
        assert!(after.network == initial.network);
        assert!(after.endpoints.is_empty());
        assert!(!after.permit_join);
    }
}

#[tokio::test(start_paused = true)]
async fn migration_ember_rejects_unrecorded_last_key_before_init() {
    let sim = fixture(vec![]);
    let path = backup_path(&temp_dir("unrecorded-key"));
    let (a, _) = start(&sim, network(), &path).await;
    let backup = a.backup().await.unwrap();
    assert!(backup.devices.is_empty());
    backup.file(&path).unwrap().write().unwrap();
    let guard = Guard::load(&path, a.info().ieee.0, &network()).unwrap();
    drop(a);
    sim.seed_ember_key_slot(11, SimIeee(PLUG));
    let before = sim.snapshot();
    let result = rehearse(&sim, network(), &guard).await;
    let err = result.err().expect("unrecorded slot was accepted");
    assert!(err.to_string().contains("application key present"));
    let after = sim.snapshot();
    assert!(before.network == after.network && before.key_table == after.key_table);
    assert!(after.endpoints.is_empty() && !after.permit_join);
}

#[tokio::test(start_paused = true)]
async fn migration_ember_never_provisions_a_blank_ncp() {
    let sim = fixture(vec![]);
    let path = backup_path(&temp_dir("no-provision"));
    let (a, _) = start(&sim, network(), &path).await;
    let backup = a.backup().await.unwrap();
    backup.file(&path).unwrap().write().unwrap();
    let pin = Guard::load(&path, a.info().ieee.0, &network()).unwrap();
    for version in [13, 14, 15] {
        let blank = if version == 14 {
            fixture(vec![])
        } else {
            simulator_with(version, vec![])
        };
        let attempt = rehearse(&blank, network(), &pin).await;
        assert!(attempt.is_err());
        let state = blank.snapshot();
        assert!(state.network.is_none() && state.endpoints.is_empty() && !state.permit_join);
    }
}
