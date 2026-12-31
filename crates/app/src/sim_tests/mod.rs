//! End to end through the application, its core and a simulated coordinator (`crates/sim`,
//! real ZNP / EZSP frames): multi endpoint set / reports, binds, reporting and network tables,
//! groups, IAS enrollment, restored bindings, raw frames, the join policy, install codes and
//! interviews that fail.
//! Joining, the interview and the configure on every coordinator family are tested with the
//! whole program (`a_lamp_on_*` in `tests/simulated_devices.rs`).

use zigbee_primitives::Ieee as SimIeee;
use zigbee_sim::{Addressing, Fault, SimDevice};
use zigbee_zcl::Value;

use super::test_support::{interviewed, on_adapter};
use adapter::test_support::znp::{COORDINATOR, network, simulator, start};
use adapter::test_support::{temp_dir, wait_for};
use protocol::types::Ieee;

mod ezsp;
mod get;
mod groups;
mod interview;
mod join;
mod raw;
mod read_then;

const PLUG: u64 = 0x0012_4b00_0000_0001;

/// Waits (up to 5 s) until the configure that follows the interview is recorded. The interview
/// completes before the configure runs, so the configure's binds and reports may still be on
/// their way when `interviewed` returns.
async fn configured(c: &crate::App, ieee: Ieee) {
    wait_for(5, || {
        c.zigbee()
            .device(ieee)
            .filter(|d| d.meta.contains_key("configured"))
    })
    .await
    .expect("configured recorded");
}

/// The example of the Base Device Behavior specification.
const INSTALL_CODE: &str = "83FED3407A939723A5C639B26916D505C3B5";

/// The simulator lets it join only with the key made from its install code.
fn plug_with_install_code() -> SimDevice {
    let key = protocol::install_code::aes128_mmo_hash(&hex::decode(INSTALL_CODE).unwrap());
    let mut plug = SimDevice::plug(SimIeee(PLUG));
    plug.install_code_key = Some(zigbee_primitives::Key(key));
    plug
}

/// The plug stays out of the open network until its install code is added.
async fn joins_with_its_install_code(c: &crate::App) {
    c.zigbee().permit_join(60, None).await.unwrap();
    tokio::time::sleep(std::time::Duration::from_millis(200)).await;
    assert!(c.zigbee().device(Ieee(PLUG)).is_none(), "joined without it");
    c.zigbee()
        .add_install_code(&format!("Z:{PLUG:016X}$I:{INSTALL_CODE}"))
        .await
        .unwrap();
    c.zigbee().permit_join(60, None).await.unwrap();
    let record = interviewed(c, Ieee(PLUG)).await;
    assert_eq!(record.model_id.as_deref(), Some("SIM-PLUG1"));
}

/// herdsman `addInstallCode` on Z-Stack: `BDB_ADD_INSTALLCODE`.
#[tokio::test(start_paused = true)]
async fn device_with_install_code_joins() {
    let dir = temp_dir("znp-install-code");
    let sim = simulator(vec![plug_with_install_code()]);
    let (adapter, events) = start(&sim, network(), &dir.join("coordinator_backup.json")).await;
    joins_with_its_install_code(&on_adapter(Box::new(adapter), events, &dir)).await;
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
    const IEEE: Ieee = Ieee(0x0012_4b00_bbbb_0001);
    let dir = temp_dir("znp-multi-endpoint");
    let sim = simulator(vec![power_strip(DEVICE)]);
    let (adapter, events) = start(&sim, network(), &dir.join("coordinator_backup.json")).await;
    let c = on_adapter(Box::new(adapter), events, &dir);
    c.zigbee().permit_join(60, None).await.unwrap();
    let record = interviewed(&c, IEEE).await;
    assert_eq!(record.ep_list, vec![1, 2, 3]);
    assert_eq!(record.device_type, protocol::types::DeviceType::Router);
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
    let sim = simulator(vec![SimDevice::plug(SimIeee(PLUG))]);
    let (adapter, events) = start(&sim, network(), &dir.join("coordinator_backup.json")).await;
    let c = on_adapter(Box::new(adapter), events, &dir);
    c.zigbee().permit_join(60, None).await.unwrap();
    let ieee = Ieee(PLUG);
    let record = interviewed(&c, ieee).await;
    // the configure binds genOnOff to the coordinator: count the binds only once it is done
    // (and successful, so it is not retried in the background)
    configured(&c, ieee).await;
    let bound = |c: &crate::App| {
        c.zigbee().device(ieee).unwrap().endpoints[&1]
            .binds
            .iter()
            .any(|b| {
                b.cluster == 0x0006
                    && matches!(&b.target, model::database::BindTarget::Endpoint { ieee, .. } if *ieee == TARGET)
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
    // unbinding again: the device answers NO_ENTRY, which herdsman takes as unbound
    c.zigbee()
        .bind_endpoint(ieee, 1, 0x0006, TARGET, 1, true)
        .await
        .unwrap();
    assert_eq!(on_off_binds(), before);

    c.zigbee()
        .configure_reporting(
            ieee,
            1,
            "genOnOff",
            devices::ReportingItem::new("onOff", 1, 300, serde_json::json!(0)),
            None,
        )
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

/// Groups over real ZNP frames: the device is asked to join the group (and not recorded as a
/// member when it refuses), `<group>/set` goes out as one multicast that switches the member,
/// and the state flows group -> members and member -> group.
#[tokio::test(start_paused = true)]
async fn group_commands_and_state() {
    let dir = temp_dir("znp-groups");
    let sim = simulator(vec![SimDevice::plug(SimIeee(PLUG))]);
    let (adapter, events) = start(&sim, network(), &dir.join("coordinator_backup.json")).await;
    let c = on_adapter(Box::new(adapter), events, &dir);
    c.zigbee().permit_join(60, None).await.unwrap();
    let ieee = Ieee(PLUG);
    interviewed(&c, ieee).await;

    let id = c.add_group("living", None).unwrap();
    assert_eq!(id, 1);
    const INSUFFICIENT_SPACE: u8 = 0x89;
    sim.inject(
        Fault::Status(INSUFFICIENT_SPACE)
            .to(SimIeee(PLUG))
            .cluster(0x0004),
    );
    let e = c.zigbee().add_group_member(id, ieee, 1).await.unwrap_err();
    assert!(
        format!("{e:#}").contains("Status 'INSUFFICIENT_SPACE'"),
        "{e:#}"
    );
    assert!(
        c.groups()[0].members.is_empty(),
        "not recorded after a failure"
    );

    c.zigbee().add_group_member(id, ieee, 1).await.unwrap();
    assert_eq!(sim.snapshot().groups, [(SimIeee(PLUG), 1, id)]);
    let on = serde_json::Map::from_iter([("state".to_string(), serde_json::json!("ON"))]);
    c.set_group(id, on).await.unwrap();
    assert_eq!(
        sim.attribute(SimIeee(PLUG), 1, 0x0006, 0x0000),
        Some(Value::bool(true)),
        "the member switched on"
    );
    let multicasts = sim.snapshot().multicasts;
    let to_group = |(to, _): &&(Addressing, _)| *to == Addressing::Group(id);
    assert_eq!(multicasts.iter().filter(to_group).count(), 1);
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
        binds.contains(&model::database::BindRecord {
            cluster: 6,
            target: model::database::BindTarget::Group { id },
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
#[tokio::test(start_paused = true)]
async fn ias_enrollment_is_checked_and_repaired() {
    const SENSOR: u64 = 0x0012_4b00_0000_00d0;
    let dir = temp_dir("znp-ias");
    let sim = simulator(vec![SimDevice::contact_sensor(SimIeee(SENSOR))]);
    let (adapter, events) = start(&sim, network(), &dir.join("coordinator_backup.json")).await;
    let c = on_adapter(Box::new(adapter), events, &dir);
    c.zigbee().permit_join(60, None).await.unwrap();
    let ieee = Ieee(SENSOR);
    interviewed(&c, ieee).await;
    let c = std::sync::Arc::new(c);
    let ensure = devices::Action::EnsureIasEnrollment { endpoint: 1 };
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
    use model::database::{BindRecord, BindTarget, ReportingRecord};
    const ELECTRICAL: u16 = 0x0b04;
    const AC_FREQUENCY: u16 = 0x0300;
    // not configured by the interview (that binds / reports genOnOff and the measurements)
    const IDENTIFY: u16 = 0x0003;
    const SCENES: u16 = 0x0005;
    let dir = temp_dir("znp-restore-binds");
    let sim = simulator(vec![SimDevice::plug(SimIeee(PLUG))]);
    sim.set_attribute(SimIeee(PLUG), 1, ELECTRICAL, AC_FREQUENCY, Value::u16(50));
    let (adapter, events) = start(&sim, network(), &dir.join("coordinator_backup.json")).await;
    let c = on_adapter(Box::new(adapter), events, &dir);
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
    // to the coordinator, and to a group
    let bound = |s: &zigbee_sim::SimSnapshot| {
        s.bindings.contains(&(plug, 1, IDENTIFY)) && s.bindings.contains(&(plug, 1, SCENES))
    };
    let reports =
        |s: &zigbee_sim::SimSnapshot| s.reporting.contains(&(plug, 1, ELECTRICAL, AC_FREQUENCY));
    // the plug forgot them (power loss), the database still has them
    let s = sim.snapshot();
    assert!(
        !bound(&s) && !reports(&s),
        "{:?} {:?}",
        s.bindings,
        s.reporting
    );
    c.zigbee()
        .update_device(ieee, model::database::Change::Structural, |d| {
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
            let group = BindTarget::Group { id: 7 };
            let scenes = BindRecord {
                cluster: SCENES,
                target: group,
            };
            ep.record_bind(scenes, false);
            ep.record_reporting(ReportingRecord::new(
                ELECTRICAL,
                AC_FREQUENCY,
                5,
                300,
                serde_json::json!(10),
            ));
        });

    let c = std::sync::Arc::new(c);
    c.zigbee()
        .execute(
            ieee,
            &devices::Action::Restore(devices::Restore::BindingsAndReporting),
        )
        .await
        .unwrap();
    let snapshot = sim.snapshot();
    assert!(bound(&snapshot), "{:?}", snapshot.bindings);
    assert!(reports(&snapshot), "{:?}", snapshot.reporting);
    let _ = std::fs::remove_dir_all(dir);
}
