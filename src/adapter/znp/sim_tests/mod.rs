//! Tests against a simulated Z-Stack 3.x.0 coordinator (`zigbee-sim`), which speaks real ZNP
//! frames over a byte stream: commissioning, backup, restore, a device joining and being
//! interviewed through the controller, and OTA end to end.

use zigbee_primitives::Ieee as SimIeee;
use zigbee_sim::{SimDevice, SimNcp, Simulator};
use zigbee_zcl::Value;

use super::*;
use crate::adapter::StackBackup;
use crate::adapter::test_support::{app, connect, interviewed, simulator, temp_dir, wait_for};

mod join;
mod ota;
mod raw;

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

/// A simulator with the plug, which the generated definition's configure can complete: it
/// reads the AC current and voltage divisors and reports rmsCurrent, which the simulated plug
/// lacks (a read of an unsupported attribute fails, as in herdsman).
fn configurable_plug() -> Simulator {
    let sim = znp(vec![SimDevice::plug(SimIeee(PLUG))]);
    for attribute in [0x0508, 0x0600, 0x0601, 0x0602, 0x0603] {
        sim.set_attribute(SimIeee(PLUG), 1, 0x0b04, attribute, Value::u16(1));
    }
    sim
}

/// Waits (up to 5 s) until the configure that follows the interview is recorded. The interview
/// completes before the configure runs, so the configure's binds and reports may still be on
/// their way when `interviewed` returns.
async fn configured(c: &crate::app::App, ieee: Ieee) {
    wait_for(5, || {
        c.zigbee()
            .device(ieee)
            .filter(|d| d.meta.contains_key("configured"))
    })
    .await
    .expect("configured recorded");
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
    let sim = znp(vec![]);
    let (adapter, _events) = start(&sim, config(), &dir.join("coordinator_backup.json")).await;
    adapter.permit_join(60, JoinScope::Network).await.unwrap();
    assert!(sim.snapshot().permit_join);
    adapter.permit_join(0, JoinScope::Network).await.unwrap();
    assert!(!sim.snapshot().permit_join);
}

/// A plug in pairing mode joins after permit join and the controller interviews it over
/// `ZDO_SEND_DATA` / `ZDO_MSG_CB_INCOMING` (descriptors) and `AF_DATA_REQUEST` (genBasic reads).
#[tokio::test]
async fn device_joins_and_is_interviewed() {
    let dir = temp_dir("znp-join");
    let sim = configurable_plug();
    let (adapter, events) = start(&sim, config(), &dir.join("coordinator_backup.json")).await;
    let c = app(Box::new(adapter), events, &dir);
    c.zigbee().permit_join(60, None).await.unwrap();

    let record = interviewed(&c, Ieee(PLUG)).await;
    assert_eq!(record.model_id.as_deref(), Some("SIM-PLUG1"));
    assert_eq!(record.device_type, crate::types::DeviceType::Router);
    assert_eq!(record.ep_list, vec![1]);
    assert!(sim.snapshot().joined.iter().any(|(i, _)| i.0 == PLUG));
    // the interview is followed by the configure (bind + reporting of genOnOff); with every
    // step successful it is recorded, so the plug's next messages do not configure it again
    configured(&c, Ieee(PLUG)).await;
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
    assert_eq!(adapter.info().ieee.to_string(), "0x00124b0011223344");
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
    const IEEE: Ieee = Ieee(0x0012_4b00_bbbb_0001);
    let dir = temp_dir("znp-multi-endpoint");
    let sim = znp(vec![power_strip(DEVICE)]);
    let (adapter, events) = start(&sim, config(), &dir.join("coordinator_backup.json")).await;
    let c = app(Box::new(adapter), events, &dir);
    c.zigbee().permit_join(60, None).await.unwrap();
    let record = interviewed(&c, IEEE).await;
    assert_eq!(record.ep_list, vec![1, 2, 3]);
    let def = c.zigbee().definition_for(&record).expect("S4PL-00416EU");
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
    const TARGET: Ieee = Ieee(0x0012_4b00_0000_00ff);
    let dir = temp_dir("znp-bindings");
    let sim = configurable_plug();
    let (adapter, events) = start(&sim, config(), &dir.join("coordinator_backup.json")).await;
    let c = app(Box::new(adapter), events, &dir);
    c.zigbee().permit_join(60, None).await.unwrap();
    let ieee = Ieee(PLUG);
    let record = interviewed(&c, ieee).await;
    // the configure binds genOnOff to the coordinator: count the binds only once it is done
    // (and successful, so it is not retried in the background)
    configured(&c, ieee).await;
    let bound = |c: &crate::app::App| {
        c.zigbee().device(ieee).unwrap().endpoints[&1]
            .binds
            .iter()
            .any(|b| {
                b.cluster == 0x0006
                    && matches!(&b.target, crate::database::BindTarget::Endpoint { ieee, .. } if *ieee == TARGET)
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
    c.zigbee()
        .bind_endpoint(ieee, 1, 0x0006, TARGET, 1, false)
        .await
        .unwrap();
    assert_eq!(on_off_binds(), before + 1);
    assert!(bound(&c));
    c.zigbee()
        .bind_endpoint(ieee, 1, 0x0006, TARGET, 1, true)
        .await
        .unwrap();
    assert_eq!(on_off_binds(), before);
    assert!(!bound(&c));
    // unbinding again: the device has no such entry
    assert!(
        c.zigbee()
            .bind_endpoint(ieee, 1, 0x0006, TARGET, 1, true)
            .await
            .is_err()
    );

    c.zigbee()
        .configure_reporting(ieee, 1, "genOnOff", "onOff", 1, 300, serde_json::json!(0))
        .await
        .unwrap();
    assert!(
        sim.snapshot()
            .reporting
            .contains(&(SimIeee(PLUG), 1, 0x0006, 0x0000))
    );
    let reportings = c.zigbee().device(ieee).unwrap().endpoints[&1]
        .configured_reportings
        .clone();
    assert!(
        reportings
            .iter()
            .any(|r| r.cluster == 0x0006 && r.max == 300),
        "{reportings:?}"
    );

    let neighbors = c.zigbee().lqi_table(record.nwk_addr).await.unwrap();
    assert_eq!(neighbors.len(), 1);
    assert_eq!(
        (neighbors[0].ieee, neighbors[0].nwk),
        (Ieee(COORDINATOR), 0)
    );
    let routes = c.zigbee().routing_table(record.nwk_addr).await.unwrap();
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
    let c = app(Box::new(adapter), events, &dir);
    c.zigbee().permit_join(60, None).await.unwrap();
    let ieee = Ieee(PLUG);
    interviewed(&c, ieee).await;

    let id = c.add_group("living", None).unwrap();
    assert_eq!(id, 1);
    let e = c.zigbee().add_group_member(id, ieee, 1).await.unwrap_err();
    assert!(format!("{e:#}").contains("Status 'UNSUP_COMMAND'"), "{e:#}");
    assert!(
        c.groups()[0].members.is_empty(),
        "not recorded after a failure"
    );

    c.zigbee().insert_group_member(id, ieee, 1);
    let on = serde_json::Map::from_iter([("state".to_string(), serde_json::json!("ON"))]);
    c.set_group(id, on).await.unwrap();
    assert_eq!(
        c.group_state(id).get("state"),
        Some(&serde_json::json!("ON"))
    );
    assert_eq!(
        c.state(ieee).get("state"),
        Some(&serde_json::json!("ON")),
        "member follows"
    );

    // the only member turns off: so does the group
    c.publish_state(
        ieee,
        serde_json::Map::from_iter([("state".to_string(), serde_json::json!("OFF"))]),
    );
    assert_eq!(
        c.group_state(id).get("state"),
        Some(&serde_json::json!("OFF"))
    );

    // a remote would be bound to the group like this (ZDO bind, group address mode)
    c.zigbee()
        .bind_group(ieee, 1, 0x0006, id, false)
        .await
        .unwrap();
    let binds = c.zigbee().device(ieee).unwrap().endpoints[&1].binds.clone();
    assert!(
        binds.contains(&crate::database::BindRecord {
            cluster: 6,
            target: crate::database::BindTarget::Group { id },
        }),
        "{binds:?}"
    );
    c.zigbee()
        .bind_group(ieee, 1, 0x0006, id, true)
        .await
        .unwrap();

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
    let c = app(Box::new(adapter), events, &dir);
    c.zigbee().permit_join(60, None).await.unwrap();
    let ieee = Ieee(SENSOR);
    interviewed(&c, ieee).await;
    let c = std::sync::Arc::new(c);
    let ensure = crate::devices::Action::EnsureIasEnrollment { endpoint: 1 };
    // the interview enrolled it
    c.zigbee().execute(ieee, &ensure).await.unwrap();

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
    c.zigbee().execute(ieee, &ensure).await.unwrap();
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
    let c = app(Box::new(adapter), events, &dir);
    c.zigbee().permit_join(60, None).await.unwrap();
    let ieee = Ieee(PLUG);
    interviewed(&c, ieee).await;
    let coordinator = c
        .zigbee()
        .devices()
        .into_iter()
        .find(|d| d.is_coordinator())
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
    c.zigbee()
        .update_device(ieee, crate::database::Change::Structural, |d| {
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
    c.zigbee()
        .execute(
            ieee,
            &crate::devices::Action::Restore(crate::devices::Restore::BindingsAndReporting),
        )
        .await
        .unwrap();
    let snapshot = sim.snapshot();
    assert!(bound(&snapshot), "{:?}", snapshot.bindings);
    assert!(reports(&snapshot), "{:?}", snapshot.reporting);
    let _ = std::fs::remove_dir_all(dir);
}
