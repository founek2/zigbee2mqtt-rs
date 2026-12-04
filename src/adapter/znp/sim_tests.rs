//! Tests against a simulated Z-Stack 3.x.0 coordinator (`zigbee-sim`), which speaks real ZNP
//! frames over a byte stream: commissioning, backup, restore, a device joining and being
//! interviewed through the controller, and OTA end to end.

use zigbee_primitives::Ieee as SimIeee;
use zigbee_sim::{Outgoing, SimDevice, SimFirmware, SimNcp, Simulator};
use zigbee_zcl::Value;

use super::*;
use crate::adapter::StackBackup;
use crate::adapter::test_support::{
    connect, controller, interviewed, simulator, temp_dir, wait_for,
};

const PLUG: u64 = 0x0012_4b00_0000_0001;
const COORDINATOR: u64 = 0x0012_4b00_1122_3344;

fn config() -> NetworkSettings {
    NetworkSettings {
        pan_id: 0x1a62,
        ext_pan_id: [1, 2, 3, 4, 5, 6, 7, 8],
        network_key: [7; 16],
        channel: 15,
    }
}

fn znp(devices: Vec<SimDevice>) -> Simulator {
    simulator(SimNcp::Znp { product: 1 }, COORDINATOR, devices)
}

async fn start(
    sim: &Simulator,
    network: NetworkSettings,
    backup: &Path,
) -> (ZnpAdapter, mpsc::Receiver<AdapterEvent>) {
    let client = ClientConfig {
        response_timeout: Duration::from_secs(2),
        skip_bootloader: false,
        bootloader_delay: Duration::ZERO,
        ..Default::default()
    };
    let options = StartOptions {
        client,
        nib_settle_delay: Duration::from_millis(50),
    };
    ZnpAdapter::start_with(connect(sim), "sim", options, network, backup)
        .await
        .unwrap()
}

#[tokio::test]
async fn commissions_a_new_network_and_backs_it_up() {
    let dir = temp_dir("znp-commission");
    let backup_path = dir.join("coordinator_backup.json");
    let sim = znp(vec![]);
    let (adapter, _events) = start(&sim, config(), &backup_path).await;

    assert_eq!(adapter.start_result(), StartResult::Reset);
    let info = adapter.info();
    assert_eq!((info.pan_id, info.channel), (0x1a62, 15));
    assert_eq!(info.extended_pan_id, "0x0102030405060708");
    assert_eq!(info.ieee, "0x00124b0011223344");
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
    let sim = znp(vec![]);
    let (adapter, _events) = start(&sim, config(), &dir.join("coordinator_backup.json")).await;
    adapter.permit_join(60).await.unwrap();
    assert!(sim.snapshot().permit_join);
    adapter.permit_join(0).await.unwrap();
    assert!(!sim.snapshot().permit_join);
}

/// A plug in pairing mode joins after permit join and the controller interviews it over
/// `ZDO_SEND_DATA` / `ZDO_MSG_CB_INCOMING` (descriptors) and `AF_DATA_REQUEST` (genBasic reads).
#[tokio::test]
async fn device_joins_and_is_interviewed() {
    let dir = temp_dir("znp-join");
    let sim = znp(vec![SimDevice::plug(SimIeee(PLUG))]);
    let (adapter, events) = start(&sim, config(), &dir.join("coordinator_backup.json")).await;
    let c = controller(Box::new(adapter), events, &dir);
    c.permit_join(60).await.unwrap();

    let record = interviewed(&c, &Ieee(PLUG).to_string()).await;
    assert_eq!(record.model_id.as_deref(), Some("SIM-PLUG1"));
    assert_eq!(record.device_type, crate::types::DeviceType::Router);
    assert_eq!(record.ep_list, vec![1]);
    assert!(sim.snapshot().joined.iter().any(|(i, _)| i.0 == PLUG));
}

/// A new adapter (fresh simulator) with the same configuration and a matching
/// `coordinator_backup.json` gets the network back instead of forming a new one.
#[tokio::test]
async fn restores_the_network_from_the_backup() {
    let dir = temp_dir("znp-restore");
    let backup_path = dir.join("coordinator_backup.json");
    let old = znp(vec![]);
    let (adapter, _events) = start(&old, config(), &backup_path).await;
    adapter
        .backup()
        .await
        .unwrap()
        .file(&backup_path)
        .unwrap()
        .write()
        .unwrap();
    let old_network = old.snapshot().network.unwrap();

    let new = simulator(SimNcp::Znp { product: 1 }, 0x0012_4b00_9999_0000, vec![]);
    let (adapter, _events) = start(&new, config(), &backup_path).await;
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
    assert_eq!(adapter.info().ieee, "0x00124b0011223344");
}

/// A SONOFF ZBMINIR2 (manufacturer 0x1286, image type 8199) running file version 0x1000.
fn zbminir2(ieee: u64) -> SimDevice {
    let mut d = SimDevice::plug(SimIeee(ieee));
    d.manufacturer_code = 0x1286;
    let basic = d.endpoints[0].servers.get_mut(&0x0000).unwrap();
    basic.insert(0x0004, Value::string("SONOFF"));
    basic.insert(0x0005, Value::string("ZBMINIR2"));
    d.firmware = Some(SimFirmware {
        image_type: 8199,
        file_version: 0x1000,
        image: Vec::new(),
    });
    d
}

fn installed(sim: &Simulator, ieee: u64) -> SimFirmware {
    let firmware = sim.snapshot().firmware;
    firmware.into_iter().find(|(i, _)| i.0 == ieee).unwrap().1
}

/// OTA check and update against the simulated device, image from an own index
/// (`ota.zigbee_ota_override_index_location`) next to configuration.yaml. The OTA service is
/// adapter independent; it runs on Z-Stack here because zigbee-sim's EZSP front refuses
/// herdsman's joins (see the ignored EZSP join test).
#[tokio::test]
async fn ota_check_and_update_end_to_end() {
    const DEVICE: u64 = 0x0012_4b00_aaaa_0001;
    const IEEE: &str = "0x00124b00aaaa0001";
    let dir = temp_dir("znp-ota");
    std::fs::create_dir_all(dir.join("ota")).unwrap();
    // image 0x1286 / 8199, version 0x2000 with 333 bytes of firmware
    let firmware: Vec<u8> = (0..333u32).map(|i| (i * 7 % 251) as u8).collect();
    let total = 56 + 6 + u32::try_from(firmware.len()).unwrap();
    let mut file = vec![0x1e, 0xf1, 0xee, 0x0b, 0x00, 0x01, 56, 0, 0, 0];
    file.extend_from_slice(&0x1286u16.to_le_bytes());
    file.extend_from_slice(&8199u16.to_le_bytes());
    file.extend_from_slice(&0x2000u32.to_le_bytes());
    file.extend_from_slice(&[2, 0]);
    file.extend_from_slice(&[0u8; 32]);
    file.extend_from_slice(&total.to_le_bytes());
    file.extend_from_slice(&[0, 0]);
    file.extend_from_slice(&u32::try_from(firmware.len()).unwrap().to_le_bytes());
    file.extend_from_slice(&firmware);
    std::fs::write(dir.join("ota/zbminir2.ota"), &file).unwrap();
    // own index: local image, fields come from its header; main index unreachable on purpose
    std::fs::write(
        dir.join("ota/index.json"),
        r#"[{"url": "ota/zbminir2.ota", "releaseNotes": "test image"}]"#,
    )
    .unwrap();
    std::fs::write(
        dir.join("configuration.yaml"),
        "mqtt:\n  enabled: false\nota:\n  zigbee_ota_override_index_location: ota/index.json\n",
    )
    .unwrap();

    let device = zbminir2(DEVICE);
    let sim = znp(vec![device.clone()]);
    let (adapter, events) = start(&sim, config(), &dir.join("coordinator_backup.json")).await;
    let c = controller(Box::new(adapter), events, &dir);
    let ota_settings = crate::config::Config::load(&dir.join("configuration.yaml"))
        .unwrap()
        .settings
        .ota;
    let ota = crate::services::ota::Ota::spawn(c.clone(), ota_settings, &dir, c.subscribe());
    c.permit_join(60).await.unwrap();
    let record = interviewed(&c, IEEE).await;
    assert_eq!(record.model_id.as_deref(), Some("ZBMINIR2"));
    c.permit_join(0).await.unwrap();

    // check: version 0x1000 installed (from the device's query), 0x2000 in the own index
    let check = serde_json::json!({"id": IEEE, "url": "ota/index.json"});
    let r = ota
        .handle_request("device/ota_update/check", IEEE, IEEE, &check)
        .await
        .unwrap();
    assert_eq!(r["update_available"], true, "{r}");
    assert_eq!(r["release_notes"], "test image");
    let update = c.state(IEEE)["update"].clone();
    assert_eq!(update["state"], "available");
    assert_eq!(
        (
            update["installed_version"].as_u64(),
            update["latest_version"].as_u64()
        ),
        (Some(0x1000), Some(0x2000))
    );
    assert_eq!(
        installed(&sim, DEVICE).file_version,
        0x1000,
        "check does not update"
    );

    // a query the device sends on its own gets no image (no automatic update): the simulated
    // device would start downloading an offered one
    let mut query = vec![0x11, 0x77, 0x01, 0x00, 0x86, 0x12];
    query.extend_from_slice(&8199u16.to_le_bytes());
    query.extend_from_slice(&0x1000u32.to_le_bytes());
    sim.send_from(
        SimIeee(DEVICE),
        Outgoing {
            profile: 0x0104,
            cluster: 0x0019,
            source_endpoint: 1,
            destination_endpoint: 1,
            payload: query,
        },
    );
    tokio::time::sleep(Duration::from_millis(300)).await;
    assert_eq!(
        installed(&sim, DEVICE).file_version,
        0x1000,
        "no automatic update"
    );

    // update: the device downloads the whole image, installs it and announces itself with the
    // new firmware (its basic cluster then reports the new build)
    let rebooted = {
        let sim = sim.clone();
        tokio::spawn(async move {
            let nwk = wait_for(30, || {
                (installed(&sim, DEVICE).file_version == 0x2000).then(|| {
                    sim.snapshot()
                        .joined
                        .iter()
                        .find(|(i, _)| i.0 == DEVICE)
                        .unwrap()
                        .1
                })
            })
            .await
            .expect("image installed");
            sim.set_attribute(SimIeee(DEVICE), 1, 0x0000, 0x4000, Value::string("2.0.0"));
            sim.set_attribute(
                SimIeee(DEVICE),
                1,
                0x0000,
                0x0006,
                Value::string("20250101"),
            );
            sim.send_from(SimIeee(DEVICE), device.announce(nwk));
        })
    };
    let payload =
        serde_json::json!({"id": IEEE, "url": "ota/index.json", "image_block_response_delay": 1});
    let r = ota
        .handle_request("device/ota_update/update", IEEE, IEEE, &payload)
        .await
        .unwrap();
    rebooted.await.unwrap();
    assert_eq!(
        (
            r["from"]["file_version"].as_u64(),
            r["to"]["file_version"].as_u64()
        ),
        (Some(0x1000), Some(0x2000)),
        "{r}"
    );
    assert_eq!(
        (
            r["from"]["software_build_id"].as_str(),
            r["to"]["software_build_id"].as_str()
        ),
        (Some("1.0.0"), Some("2.0.0"))
    );
    assert_eq!(r["to"]["date_code"], "20250101");
    let fw = installed(&sim, DEVICE);
    assert_eq!(fw.image, file, "the device got the whole image");
    let update = c.state(IEEE)["update"].clone();
    assert_eq!(update["state"], "idle");
    assert_eq!(update["installed_version"].as_u64(), Some(0x2000));
    assert!(update.get("progress").is_none());
    let _ = std::fs::remove_dir_all(dir);
}

/// A Shelly Power strip 4 Gen4 with sockets on endpoints 1-3 (each with genOnOff).
fn power_strip(ieee: u64) -> SimDevice {
    let mut d = SimDevice::plug(SimIeee(ieee));
    let basic = d.endpoints[0].servers.get_mut(&0x0000).unwrap();
    basic.insert(0x0004, Value::string("Shelly"));
    basic.insert(0x0005, Value::string("Power Strip"));
    for id in [2, 3] {
        let mut ep = d.endpoints[0].clone();
        ep.endpoint = id;
        ep.servers.retain(|cluster, _| *cluster == 0x0006);
        d.endpoints.push(ep);
    }
    d
}

/// Multi endpoint end to end: configure sets up genOnOff reporting on every socket, `state_2`
/// and `<device>/3/set` reach endpoints 2 / 3, and the reports come back with the endpoint name.
#[tokio::test]
async fn multi_endpoint_set_and_reports_end_to_end() {
    const DEVICE: u64 = 0x0012_4b00_bbbb_0001;
    const IEEE: &str = "0x00124b00bbbb0001";
    let dir = temp_dir("znp-multi-endpoint");
    let sim = znp(vec![power_strip(DEVICE)]);
    let (adapter, events) = start(&sim, config(), &dir.join("coordinator_backup.json")).await;
    let c = controller(Box::new(adapter), events, &dir);
    c.permit_join(60).await.unwrap();
    let record = interviewed(&c, IEEE).await;
    assert_eq!(record.ep_list, vec![1, 2, 3]);
    let def = c.definition_for(&record).expect("S4PL-00416EU");
    assert_eq!(def.model, "S4PL-00416EU");

    // m.onOff configure: bind + reporting of onOff on each endpoint with genOnOff
    let reporting = wait_for(5, || {
        let r = sim.snapshot().reporting;
        [1u8, 2, 3]
            .iter()
            .all(|ep| r.contains(&(SimIeee(DEVICE), *ep, 0x0006, 0x0000)))
            .then_some(r)
    })
    .await;
    assert!(reporting.is_some(), "{:?}", sim.snapshot().reporting);
    // configure reads onOff of every socket after setting up reporting: wait for those reads so
    // they cannot race with the checks below
    let before = wait_for(5, || {
        let s = c.state(IEEE);
        ["state_1", "state_2", "state_3"]
            .iter()
            .all(|k| s.contains_key(*k))
            .then_some(s)
    })
    .await
    .expect("configure read every socket");
    assert_eq!(before.get("state_2"), Some(&serde_json::json!("OFF")));

    // toggle has no optimistic state without a known one: `state_2` can only come from the
    // report of endpoint 2
    let toggle = serde_json::Map::from_iter([("state_2".to_string(), serde_json::json!("TOGGLE"))]);
    c.set_on(IEEE, None, toggle).await.unwrap();
    let state = wait_for(5, || {
        let s = c.state(IEEE);
        (s.get("state_2") == Some(&serde_json::json!("ON"))).then_some(s)
    })
    .await
    .expect("state_2 reported");
    assert!(!state.contains_key("state"), "{state:?}");
    assert_eq!(state.get("state_3"), before.get("state_3"), "{state:?}");

    // `<device>/3/set` with a plain `state`
    let toggle = serde_json::Map::from_iter([("state".to_string(), serde_json::json!("TOGGLE"))]);
    c.set_on(IEEE, Some("3"), toggle).await.unwrap();
    let state = wait_for(5, || {
        let s = c.state(IEEE);
        (s.get("state_3") == Some(&serde_json::json!("ON"))).then_some(s)
    })
    .await
    .expect("state_3 reported");
    assert_eq!(state.get("state_2"), Some(&serde_json::json!("ON")));
    assert!(!state.contains_key("state"), "{state:?}");

    // an endpoint the device does not have
    let on = serde_json::Map::from_iter([("state".to_string(), serde_json::json!("ON"))]);
    assert!(c.set_on(IEEE, Some("9"), on).await.is_err());
}

/// Bridge API requests over real ZNP frames: bind / unbind to another device, reporting set up
/// through `device/reporting/configure` and the neighbor / routing tables of the network map.
#[tokio::test]
async fn bindings_reporting_and_network_tables() {
    const TARGET: &str = "0x00124b00000000ff";
    let dir = temp_dir("znp-bindings");
    let sim = znp(vec![SimDevice::plug(SimIeee(PLUG))]);
    let (adapter, events) = start(&sim, config(), &dir.join("coordinator_backup.json")).await;
    let c = controller(Box::new(adapter), events, &dir);
    c.permit_join(60).await.unwrap();
    let ieee = Ieee(PLUG).to_string();
    let record = interviewed(&c, &ieee).await;
    let bound = |c: &crate::herdsman::Controller| {
        c.device(&ieee).unwrap().endpoints["1"]
            .binds
            .iter()
            .any(|b| {
                b.cluster == 0x0006
                    && matches!(&b.target, crate::database::BindTarget::Endpoint { ieee, .. } if ieee == TARGET)
            })
    };

    // the snapshot does not name the target, and configure binds genOnOff to the coordinator
    let on_off_binds = || {
        sim.snapshot()
            .bindings
            .iter()
            .filter(|b| **b == (SimIeee(PLUG), 1, 0x0006))
            .count()
    };
    let before = on_off_binds();
    c.bind_endpoint(&ieee, 1, 0x0006, TARGET, 1, false)
        .await
        .unwrap();
    assert_eq!(on_off_binds(), before + 1);
    assert!(bound(&c));
    c.bind_endpoint(&ieee, 1, 0x0006, TARGET, 1, true)
        .await
        .unwrap();
    assert_eq!(on_off_binds(), before);
    assert!(!bound(&c));
    // unbinding again: the device has no such entry
    assert!(
        c.bind_endpoint(&ieee, 1, 0x0006, TARGET, 1, true)
            .await
            .is_err()
    );

    c.configure_reporting(&ieee, 1, "genOnOff", "onOff", 1, 300, serde_json::json!(0))
        .await
        .unwrap();
    assert!(
        sim.snapshot()
            .reporting
            .contains(&(SimIeee(PLUG), 1, 0x0006, 0x0000))
    );
    let reportings = c.device(&ieee).unwrap().endpoints["1"]
        .configured_reportings
        .clone();
    assert!(
        reportings
            .iter()
            .any(|r| r.cluster == 0x0006 && r.max == 300),
        "{reportings:?}"
    );

    let neighbors = c.lqi_table(record.nwk_addr).await.unwrap();
    assert_eq!(neighbors.len(), 1);
    assert_eq!(
        (neighbors[0].ieee, neighbors[0].nwk),
        (Ieee(COORDINATOR), 0)
    );
    let routes = c.routing_table(record.nwk_addr).await.unwrap();
    assert_eq!(routes.len(), 1);
    assert_eq!(
        (routes[0].destination, routes[0].status_name()),
        (0, "ACTIVE")
    );
    let _ = std::fs::remove_dir_all(dir);
}

/// Groups over real ZNP frames: membership requests reach the device (the simulator answers
/// genGroups with UNSUP_COMMAND), `<group>/set` goes out as one multicast and the optimistic
/// state flows group -> members and member -> group.
#[tokio::test]
async fn group_commands_and_state() {
    let dir = temp_dir("znp-groups");
    let sim = znp(vec![SimDevice::plug(SimIeee(PLUG))]);
    let (adapter, events) = start(&sim, config(), &dir.join("coordinator_backup.json")).await;
    let c = controller(Box::new(adapter), events, &dir);
    c.permit_join(60).await.unwrap();
    let ieee = Ieee(PLUG).to_string();
    interviewed(&c, &ieee).await;

    let id = c.add_group("living", None).unwrap();
    assert_eq!(id, 1);
    let e = c.add_group_member(id, &ieee, 1).await.unwrap_err();
    assert!(format!("{e:#}").contains("Status 'UNSUP_COMMAND'"), "{e:#}");
    assert!(
        c.groups()[0].members.is_empty(),
        "not recorded after a failure"
    );

    c.insert_group_member(id, &ieee, 1);
    let on = serde_json::Map::from_iter([("state".to_string(), serde_json::json!("ON"))]);
    c.set_group(id, on).await.unwrap();
    assert_eq!(
        c.group_state(id).get("state"),
        Some(&serde_json::json!("ON"))
    );
    assert_eq!(
        c.state(&ieee).get("state"),
        Some(&serde_json::json!("ON")),
        "member follows"
    );

    // the only member turns off: so does the group
    c.publish_state(
        &ieee,
        serde_json::Map::from_iter([("state".to_string(), serde_json::json!("OFF"))]),
    );
    assert_eq!(
        c.group_state(id).get("state"),
        Some(&serde_json::json!("OFF"))
    );

    // a remote would be bound to the group like this (ZDO bind, group address mode)
    c.bind_group(&ieee, 1, 0x0006, id, false).await.unwrap();
    let binds = c.device(&ieee).unwrap().endpoints["1"].binds.clone();
    assert!(
        binds.contains(&crate::database::BindRecord {
            cluster: 6,
            target: crate::database::BindTarget::Group { id },
        }),
        "{binds:?}"
    );
    c.bind_group(&ieee, 1, 0x0006, id, true).await.unwrap();

    // without members there is no converter
    c.remove_group(id, true).await.unwrap();
    assert!(c.groups().is_empty());
    let id = c.add_group("empty", None).unwrap();
    let on = serde_json::Map::from_iter([("state".to_string(), serde_json::json!("ON"))]);
    assert!(c.set_group(id, on).await.is_err());
    let _ = std::fs::remove_dir_all(dir);
}

/// `zcl::ensure_ias_enrollment` (herdsman-converters `ensureLumiIasEnrollment`): an enrolled
/// zone is left alone; one that lost its enrollment is enrolled again and checked.
#[tokio::test]
async fn ias_enrollment_is_checked_and_repaired() {
    const SENSOR: u64 = 0x0012_4b00_0000_00d0;
    let dir = temp_dir("znp-ias");
    let sim = znp(vec![SimDevice::contact_sensor(SimIeee(SENSOR))]);
    let (adapter, events) = start(&sim, config(), &dir.join("coordinator_backup.json")).await;
    let c = controller(Box::new(adapter), events, &dir);
    c.permit_join(60).await.unwrap();
    let ieee = Ieee(SENSOR).to_string();
    interviewed(&c, &ieee).await;
    let c = std::sync::Arc::new(c);
    let ensure = crate::devices::Action::EnsureIasEnrollment { endpoint: 1 };
    // the interview enrolled it
    c.execute(&ieee, &ensure).await.unwrap();

    // zoneState / iasCieAddr lost (e.g. after a factory reset of the zone)
    sim.set_attribute(SimIeee(SENSOR), 1, 0x0500, 0x0000, Value::enum8(0));
    sim.set_attribute(
        SimIeee(SENSOR),
        1,
        0x0500,
        0x0010,
        Value::Ieee(SimIeee::ZERO),
    );
    // succeeds only when the read after the repair shows zoneState 1 and the coordinator
    c.execute(&ieee, &ensure).await.unwrap();
    assert!(sim.snapshot().ias_enrolled.contains(&SimIeee(SENSOR)));
    let _ = std::fs::remove_dir_all(dir);
}

/// `Action::Restore` (herdsman-converters `lumiOutageCountRestoreBindReporting`): the binds
/// and reportings recorded in the database are set up on the device again.
#[tokio::test]
async fn recorded_bindings_and_reportings_are_restored() {
    use crate::database::{BindRecord, BindTarget, ReportingRecord};
    const ELECTRICAL: u16 = 0x0b04;
    const RMS_VOLTAGE: u16 = 0x0505;
    // not configured by the interview (that binds / reports genOnOff)
    const IDENTIFY: u16 = 0x0003;
    let dir = temp_dir("znp-restore-binds");
    let sim = znp(vec![SimDevice::plug(SimIeee(PLUG))]);
    let (adapter, events) = start(&sim, config(), &dir.join("coordinator_backup.json")).await;
    let c = controller(Box::new(adapter), events, &dir);
    c.permit_join(60).await.unwrap();
    let ieee = Ieee(PLUG).to_string();
    interviewed(&c, &ieee).await;
    let coordinator = c
        .devices()
        .into_iter()
        .find(crate::database::DeviceRecord::is_coordinator)
        .unwrap()
        .ieee_addr;
    let plug = SimIeee(PLUG);
    let bound = |s: &zigbee_sim::SimSnapshot| s.bindings.contains(&(plug, 1, IDENTIFY));
    let reports =
        |s: &zigbee_sim::SimSnapshot| s.reporting.contains(&(plug, 1, ELECTRICAL, RMS_VOLTAGE));
    // the plug forgot them (power loss), the database still has them
    let s = sim.snapshot();
    assert!(
        !bound(&s) && !reports(&s),
        "{:?} {:?}",
        s.bindings,
        s.reporting
    );
    c.update_device(&ieee, |d| {
        let ep = d.endpoint_mut(1);
        let target = BindTarget::Endpoint {
            ieee: coordinator,
            endpoint: 1,
        };
        ep.record_bind(
            BindRecord {
                cluster: IDENTIFY,
                target,
            },
            false,
        );
        ep.record_reporting(ReportingRecord::new(
            ELECTRICAL,
            RMS_VOLTAGE,
            5,
            300,
            serde_json::json!(10),
        ));
    });

    let c = std::sync::Arc::new(c);
    c.execute(
        &ieee,
        &crate::devices::Action::Restore(crate::devices::Restore::BindingsAndReporting),
    )
    .await
    .unwrap();
    let snapshot = sim.snapshot();
    assert!(bound(&snapshot), "{:?}", snapshot.bindings);
    assert!(reports(&snapshot), "{:?}", snapshot.reporting);
    let _ = std::fs::remove_dir_all(dir);
}
