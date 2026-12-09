//! `m.*` extend arguments of herdsman-converters' modernExtend.ts: `iasZoneAlarm` (alarm
//! timeout, manufacturer zone attributes, inverted alarm), `occupancy` (`reporting: false`,
//! `pirConfig`), `illuminance` (endpoints, `scale: (v) => v`), `pollControl`,
//! `quirkAddEndpointCluster`, `thermostat({endpoint})` and `lightingBallast`.

use serde_json::json;

use super::*;
use crate::devices::extends;
use crate::devices::{ClusterSide, DeviceEvent};

fn find(model_id: &str) -> (Registry, Arc<Definition>, DeviceRecord) {
    let reg = registry();
    let def = reg.find(Some(model_id), None).expect(model_id);
    (reg, def, device(model_id))
}

fn zone_status(status: u64) -> ZclMessage {
    msg(
        "ssIasZone",
        "commandStatusChangeNotification",
        json!({"zonestatus": status}),
    )
}

/// W599001: the `manufacturerZoneAttributes` bits (`heat` 1, `hush` 11) next to the zone's.
#[test]
fn ias_manufacturer_zone_attributes() {
    let (reg, def, dev) = find("W599001");
    let out = convert(&reg, &def, &dev, zone_status(1 | 1 << 1 | 1 << 11));
    assert_eq!(
        out,
        json!({"smoke": true, "tamper": false, "battery_low": false, "test": false, "heat": true, "hush": true})
    );
    let hush = def
        .exposes_for(None)
        .into_iter()
        .find(|e| e.name.as_deref() == Some("hush"))
        .expect("hush");
    assert_eq!(hush.category.as_deref(), Some("diagnostic"));
}

/// ZP1-EN `alarmTimeout`: each message restarts a timer clearing the alarm after
/// `occupancy_timeout` seconds (90 by default, none for 0).
#[test]
fn ias_alarm_timeout() {
    let (reg, def, dev) = find("ZP1-EN");
    let respond = |options: Json| {
        let options = data(options);
        let dev = Arc::new(dev.test_copy());
        let m = Meta::new(&def, &dev, reg.store(), &options, &EMPTY);
        reg.respond(&def, &zone_status(1), &m)
    };
    let cancel = Action::CancelTimers {
        key: "ias_alarm_timeout_1".into(),
    };
    let timer = |ms| Action::Timer {
        key: "ias_alarm_timeout_1".into(),
        ms,
        action: Box::new(Action::PublishState(data(json!({"occupancy": false})))),
    };
    assert_eq!(respond(json!({})), [cancel.clone(), timer(90_000)]);
    assert_eq!(
        respond(json!({"occupancy_timeout": 5})),
        [cancel.clone(), timer(5000)]
    );
    // `Number(options.occupancy_timeout)`: a string from the frontend counts, null is the default
    assert_eq!(
        respond(json!({"occupancy_timeout": "30"})),
        [cancel.clone(), timer(30_000)]
    );
    assert_eq!(
        respond(json!({"occupancy_timeout": null})),
        [cancel.clone(), timer(90_000)]
    );
    assert_eq!(respond(json!({"occupancy_timeout": 0})), [cancel]);
}

/// HS-SEDR00ZB-VNM `invertAlarm` on a contact zone: alarm bit set is `contact: true`.
#[test]
fn ias_invert_alarm() {
    let (reg, def, dev) = find("HS-SEDR00ZB-VNM");
    assert_eq!(
        convert(&reg, &def, &dev, zone_status(1))["contact"],
        json!(true)
    );
}

/// `m.occupancy({reporting: false})` configures nothing, `pirConfig: ["otu_delay"]` adds the
/// `occupancy_timeout` setting, read at configure.
#[test]
fn occupancy_reporting_and_pir_config() {
    let off = extends::occupancy(extends::OccupancyReporting::Off, &[], None);
    assert!(off.configure.is_empty());
    let pir = extends::occupancy(
        extends::OccupancyReporting::Off,
        &["otu_delay".to_string()],
        None,
    );
    let timeout = pir
        .exposes
        .iter()
        .find(|e| e.name.as_deref() == Some("occupancy_timeout"))
        .expect("occupancy_timeout");
    assert_eq!(timeout.unit.as_deref(), Some("s"));
    assert_eq!(timeout.value_max, Some(json!(65534)));
    let Action::ForEachEndpoint { actions, .. } = &pir.configure[0] else {
        panic!("configure: {:?}", pir.configure)
    };
    assert_eq!(
        actions,
        &[Action::Zcl(ZclAction::read(
            "msOccupancySensing",
            ["pirOToUDelay"]
        ))]
    );
}

/// SR-ZG9032A-PIR `illuminance({endpointNames: ["3"]})`: lux postfixed with the endpoint, other
/// endpoints ignored; W564100 `scale: (v) => v` publishes the value as it is.
#[test]
fn illuminance_endpoints_and_raw_scale() {
    let (reg, def, dev) = find("HK-DIM-PIR");
    let report = |endpoint| {
        let mut m = msg(
            "msIlluminanceMeasurement",
            "attributeReport",
            json!({"measuredValue": 10001}),
        );
        m.endpoint = endpoint;
        convert(&reg, &def, &dev, m)
    };
    assert_eq!(report(3), json!({"illuminance_3": 10}));
    assert_eq!(report(1), json!({}));
    let (reg, def, dev) = find("W564100");
    let raw = msg(
        "msIlluminanceMeasurement",
        "attributeReport",
        json!({"measuredValue": 120}),
    );
    assert_eq!(convert(&reg, &def, &dev, raw), json!({"illuminance": 120}));
}

/// MCT-350 SMA `pollControl({longPollInterval: 1200})`: at configure and on announce, on
/// endpoint 1, failures ignored.
#[test]
fn poll_control() {
    let (_, def, _) = find("MCT-350 SMA");
    let apply = Action::Optional(Box::new(Action::ForEachEndpoint {
        endpoints: EndpointSelector::Ids(vec![1]),
        actions: vec![Action::Zcl(ZclAction::cluster_command(
            &crate::protocol::zcl::specific::gen_poll_ctrl::SetLongPollInterval {
                new_long_poll_interval: 1200,
            },
        ))],
    }));
    assert!(def.configure.contains(&apply));
    assert!(
        def.on_event
            .iter()
            .any(|h| h.events.contains(&DeviceEvent::Announce) && h.actions == [apply.clone()])
    );
}

/// `quirkAddEndpointCluster`: the clusters are recorded on the endpoint.
#[test]
fn quirk_add_endpoint_cluster() {
    let ext = extends::quirk_add_endpoint_cluster(
        1,
        &["genPowerCfg".into()],
        &["hvacUserInterfaceCfg".into()],
    );
    assert_eq!(
        ext.configure,
        [
            Action::AttachCluster {
                endpoint: 1,
                cluster: "genPowerCfg".into(),
                side: ClusterSide::Input,
            },
            Action::AttachCluster {
                endpoint: 1,
                cluster: "hvacUserInterfaceCfg".into(),
                side: ClusterSide::Output,
            },
        ]
    );
}

/// L101Ze-DLM: two `m.thermostat({endpoint})`, each climate expose and configure on its endpoint.
#[test]
fn thermostat_endpoint() {
    let (_, def, _) = find("L101Ze-DLM");
    let climates: Vec<_> = def
        .exposes_for(None)
        .into_iter()
        .filter(|e| e.kind == "climate")
        .map(|e| e.endpoint)
        .collect();
    assert_eq!(climates, [Some("3".to_string()), Some("4".to_string())]);
    let selectors: Vec<_> = def
        .configure
        .iter()
        .filter_map(|a| match a {
            Action::ForEachEndpoint { endpoints, .. } => Some(endpoints.clone()),
            _ => None,
        })
        .collect();
    assert!(selectors.contains(&EndpointSelector::Names(vec!["3".into()])));
    assert!(selectors.contains(&EndpointSelector::Names(vec!["4".into()])));
    assert!(!selectors.contains(&EndpointSelector::InputCluster("hvacThermostat".into())));
}

/// `m.lightingBallast()`: the two levels, read at configure.
#[test]
fn lighting_ballast() {
    let ext = extends::lighting_ballast();
    let names: Vec<_> = ext.exposes.iter().filter_map(|e| e.name.clone()).collect();
    assert_eq!(names, ["ballast_minimum_level", "ballast_maximum_level"]);
    assert_eq!(
        ext.configure,
        [Action::ForEachEndpoint {
            endpoints: EndpointSelector::InputCluster("lightingBallastCfg".into()),
            actions: vec![Action::Zcl(ZclAction::read(
                "lightingBallastCfg",
                ["minLevel", "maxLevel"]
            ))],
        }]
    );
}
