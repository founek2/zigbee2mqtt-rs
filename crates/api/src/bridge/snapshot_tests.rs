//! `bridge/info`, `bridge/devices`, `bridge/groups` and `bridge/definitions` compared byte for
//! byte with what zigbee2mqtt 2.14.3 publishes for the same `configuration.yaml` and
//! `database.db`: the fixtures in `fixtures/` are the payloads of zigbee2mqtt's own bridge
//! extension, run by the `bridge-snapshots` skill (`.claude/skills/bridge-snapshots/`), parsed;
//! zigbee2mqtt published them with its `stringify` ([`stable_stringify`]).
//!
//! With `Z2M_BRIDGE_DUMP=<dir>` the test writes its input there first: `configuration.yaml`,
//! `database.db` and `info.json` (our `bridge/info`, for the values that are zigbee2mqtt-rs's
//! own: OS, versions, coordinator firmware, network), and our payloads as `ours_<name>.json`.

use std::collections::HashMap;
use std::sync::Arc;

use serde_json::{Value as Json, json};
use sha2::{Digest, Sha256};

use super::test_support::test_bridge_with;
use crate::bus::Published;
use protocol::js::stable_stringify;
use protocol::zcl;

/// Where our payloads differ from zigbee2mqtt's on purpose: `(payload, path, our value, why)`,
/// applied to the fixture before the comparison. `None` is a key zigbee2mqtt-rs leaves out.
const KNOWN_DIFFERENCES: &[(&str, &str, Option<&str>, &str)] = &[
    (
        "info",
        "config.advanced.cache_state_save_interval",
        Some("300"),
        "a zigbee2mqtt-rs setting: seconds between saves of state.json",
    ),
    (
        "info",
        "config.advanced.log_debug_namespace_ignore",
        None,
        "one log level for every namespace",
    ),
    (
        "info",
        "config.advanced.log_output",
        Some(r#"["console"]"#),
        "logs go to the console only by default (fewer writes to an SD card)",
    ),
    (
        "info",
        "config.mqtt.maximum_packet_size",
        Some("268435456"),
        "MQTT's maximum by default (zigbee2mqtt: 1 MiB); lowered where memory is short",
    ),
    (
        "info",
        "config.frontend.package",
        None,
        "the frontend is served from a directory (frontend.dist), not a package",
    ),
    (
        "info",
        "config.groups.3",
        Some(r#"{"friendly_name":"3"}"#),
        "zigbee2mqtt adds a database group missing from configuration.yaml (ensureInSettings) \
         when it first resolves it, after its first bridge/info; zigbee2mqtt-rs at startup",
    ),
    (
        "info",
        "config.ota.disable_automatic_update_check",
        Some("true"),
        "automatic update checks are off by default (OtaSettings)",
    ),
];

const COORDINATOR: &str = "0x00124b0011223344";
const PLUG: &str = "0x00158d0001234567";
const SWITCH: &str = "0x00158d0000000102";
const SENSOR: &str = "0x00124b0029aabbcc";
const UNKNOWN: &str = "0x00124b00aabbccdd";
const JOINING: &str = "0x00158d000fedcba9";
/// Custom clusters with commands: one extending herdsman's seMetering, one replacing genBasic.
const METER: &str = "0xa4c1380000000a11";
const WALL_SWITCH: &str = "0x00124b0000005a11";

const CONFIG: &str = "\
version: 4
homeassistant: false
mqtt:
  base_topic: zigbee2mqtt
  server: mqtt://localhost:1883
  user: z2m
  password: secret
serial:
  port: /dev/ttyACM0
  adapter: zstack
advanced:
  log_level: info
  network_key: [1, 3, 5, 7, 9, 11, 13, 15, 0, 2, 4, 6, 8, 10, 12, 13]
  pan_id: 6754
  ext_pan_id: [221, 221, 221, 221, 221, 221, 221, 221]
  channel: 11
frontend:
  enabled: true
  port: 8080
  auth_token: secret
devices:
  '0x00158d0001234567':
    friendly_name: Kitchen plug
    description: Under the counter
  '0x00158d0000000102':
    friendly_name: Hall switch
    disabled: true
  '0x00124b0029aabbcc':
    friendly_name: Bedroom sensor
    icon: device_icons/$model.png
  '0x00124b00aabbccdd':
    friendly_name: Mystery
groups:
  '1':
    friendly_name: Plugs
    description: Every plug
  '2':
    friendly_name: Empty
";

/// A `database.db` endpoint.
fn endpoint(id: u8, inputs: &[u16], outputs: &[u16]) -> Json {
    json!({"profId": 260, "epId": id, "devId": 81, "inClusterList": inputs,
           "outClusterList": outputs, "clusters": {}, "binds": [], "configuredReportings": [],
           "meta": {}})
}

/// A `database.db` device.
fn device(
    id: u32,
    kind: &str,
    ieee: &str,
    model: &str,
    manufacturer: &str,
    eps: Vec<Json>,
) -> Json {
    let ids: Vec<&Json> = eps.iter().map(|e| &e["epId"]).collect();
    let endpoints: serde_json::Map<String, Json> = eps
        .iter()
        .map(|e| (e["epId"].to_string(), e.clone()))
        .collect();
    json!({"id": id, "type": kind, "ieeeAddr": ieee, "nwkAddr": 4660 + id, "manufId": 4447,
           "manufName": manufacturer, "powerSource": "Mains (single phase)", "modelId": model,
           "epList": ids, "endpoints": endpoints, "swBuildId": "1.0.2", "dateCode": "20240101",
           "interviewCompleted": true, "interviewState": "SUCCESSFUL", "meta": {}})
}

fn records() -> Vec<Json> {
    let mut coordinator = device(
        1,
        "Coordinator",
        COORDINATOR,
        "",
        "",
        vec![endpoint(1, &[], &[])],
    );
    for key in [
        "manufName",
        "modelId",
        "powerSource",
        "swBuildId",
        "dateCode",
    ] {
        coordinator.as_object_mut().unwrap().remove(key);
    }
    coordinator["nwkAddr"] = json!(0);

    // binds to the coordinator, a group and a group not in the database (left out); a
    // reporting of an unknown attribute; device and group scenes
    let mut plug_ep = endpoint(1, &[0, 4, 5, 6], &[10, 25]);
    plug_ep["binds"] = json!([
        {"cluster": 6, "type": "endpoint", "deviceIeeeAddress": COORDINATOR, "endpointID": 1},
        {"cluster": 6, "type": "group", "groupID": 1},
        {"cluster": 8, "type": "group", "groupID": 99},
    ]);
    plug_ep["configuredReportings"] = json!([
        {"cluster": 6, "attrId": 0, "minRepIntval": 0, "maxRepIntval": 3600, "repChange": 0},
        {"cluster": 6, "attrId": 39321, "minRepIntval": 1, "maxRepIntval": 300, "repChange": 5},
    ]);
    plug_ep["meta"] = json!({"scenes": {
        "1_0": {"name": "Bright", "state": {"state": "ON"}},
        "2_0": {"state": {"state": "OFF"}},
        "3_1": {"name": "Movie", "state": {}},
    }});
    let plug = device(2, "Router", PLUG, "lumi.plug.maeu01", "LUMI", vec![plug_ep]);

    let eps = (1..=4).map(|i| endpoint(i, &[0, 6], &[25])).collect();
    let switch = device(3, "Router", SWITCH, "ZGA003", "Aeotec", eps);

    let mut sensor_ep = endpoint(1, &[0, 1, 3, 32, 1026, 1029, 0xfc11], &[25]);
    sensor_ep["configuredReportings"] = json!([
        {"cluster": 1026, "attrId": 0, "minRepIntval": 5, "maxRepIntval": 3600, "repChange": 20},
        {"cluster": 0xfc11, "attrId": 0x2003, "minRepIntval": 0, "maxRepIntval": 3600, "repChange": 0},
    ]);
    let mut sensor = device(
        4,
        "EndDevice",
        SENSOR,
        "SNZB-02P",
        "SONOFF",
        vec![sensor_ep],
    );
    sensor["powerSource"] = json!("Battery");

    let unknown = device(
        5,
        "Router",
        UNKNOWN,
        "thing-9000",
        "Nobody",
        vec![endpoint(1, &[0, 6], &[])],
    );

    let mut joining = device(
        6,
        "Router",
        JOINING,
        "lumi.plug.maeu01",
        "LUMI",
        vec![endpoint(1, &[0, 6], &[])],
    );
    joining["interviewCompleted"] = json!(false);
    joining["interviewState"] = json!("IN_PROGRESS");

    let meter = device(
        10,
        "Router",
        METER,
        "TS011F-SlD",
        "Slacky-DIY",
        vec![endpoint(1, &[0, 6, 0x0702, 0x0b04], &[])],
    );
    let wall_switch = device(
        11,
        "Router",
        WALL_SWITCH,
        "HS-SWL100ZB-VNM",
        "VSmart",
        vec![endpoint(1, &[0, 3, 6], &[])],
    );

    // as herdsman creates a Green Power device and its first frame adds endpoint 242 (a source
    // ID no vendor definition claims)
    let green_power = json!({"id": 12, "type": "GreenPower", "ieeeAddr": "0x000000000c0ffee1",
        "nwkAddr": 65249, "modelId": "GreenPower_2", "epList": [242], "endpoints": {"242":
        {"epId": 242, "inClusterList": [], "outClusterList": [], "clusters": {}, "binds": [],
         "configuredReportings": [], "meta": {}}}, "interviewCompleted": true,
        "interviewState": "SUCCESSFUL", "meta": {}, "gpSecurityKey": [33, 34, 35, 36, 37, 38,
        39, 40, 41, 42, 43, 44, 45, 46, 47, 48]});

    let group = |db: u32, id: u16, members: Json| json!({"id": db, "type": "Group", "groupID": id, "members": members, "meta": {}});
    vec![
        coordinator,
        plug,
        switch,
        sensor,
        unknown,
        joining,
        meter,
        wall_switch,
        green_power,
        group(
            7,
            1,
            json!([{"deviceIeeeAddr": PLUG, "endpointID": 1},
                           {"deviceIeeeAddr": SWITCH, "endpointID": 2}]),
        ),
        group(8, 2, json!([])),
        // in the database, not in configuration.yaml
        group(9, 3, json!([{"deviceIeeeAddr": SWITCH, "endpointID": 3}])),
    ]
}

/// The payload of the last message on each topic.
fn published(rx: &mut tokio::sync::broadcast::Receiver<Arc<Published>>) -> HashMap<String, String> {
    let mut last = HashMap::new();
    while let Ok(p) = rx.try_recv() {
        last.insert(p.topic.clone(), p.payload.as_str().to_string());
    }
    last
}

/// herdsman's cluster table (`Zcl.Clusters`) as the SHA-256 of what is published of it, so the
/// fixture doesn't repeat `herdsman_clusters.json`.
fn digest_clusters(definitions: &str) -> String {
    let clusters: Json = serde_json::from_str(zcl::HERDSMAN.clusters.get()).expect("JSON");
    let clusters = stable_stringify(&clusters);
    let digest = hex::encode(Sha256::digest(clusters.as_bytes()));
    assert!(
        definitions.contains(&clusters),
        "the cluster table as published"
    );
    definitions.replacen(&clusters, &format!("\"sha256:{digest}\""), 1)
}

/// `fixture` with our side of the [`KNOWN_DIFFERENCES`] of payload `name`.
fn with_known_differences(name: &str, fixture: &mut Json) {
    for (_, path, ours, _) in KNOWN_DIFFERENCES.iter().filter(|d| d.0 == name) {
        let (parent, key) = path.rsplit_once('.').expect("a dotted path");
        let parent = parent
            .split('.')
            .try_fold(&mut *fixture, |v, k| v.get_mut(k))
            .and_then(Json::as_object_mut)
            .unwrap_or_else(|| panic!("{name}: no {parent}"));
        let ours: Option<Json> = ours.map(|v| serde_json::from_str(v).expect("JSON"));
        let theirs = match &ours {
            Some(v) => parent.insert(key.into(), v.clone()),
            None => parent.remove(key),
        };
        assert_ne!(
            theirs, ours,
            "{name}: {path} no longer differs, drop it from the list"
        );
    }
}

/// `commit`, `os.node_version`, `os.cpus`, `os.memory_mb` and `os.version` of `bridge/info`
/// are of this build and machine (the fixture holds those it was generated on): the fixture's
/// commit must be `zigbee2mqtt-rs <major>.<minor>.<patch>`, its node version `rustc <version>`,
/// its cpus `<model> (x<count>)`, its memory a number and its OS a string, and the payload
/// must name the version being built, the compiler building it and the machine running the
/// test.
fn with_this_build_and_machine(fixture: &mut Json) {
    let commit = fixture["commit"].as_str().expect("info: commit");
    let version = commit
        .strip_prefix("zigbee2mqtt-rs ")
        .unwrap_or_else(|| panic!("info: commit {commit:?}"));
    let parts: Vec<_> = version.split('.').collect();
    assert!(
        parts.len() == 3 && parts.iter().all(|p| p.parse::<u64>().is_ok()),
        "info: commit {commit:?} is not a semver version"
    );
    fixture["commit"] = Json::from(format!("zigbee2mqtt-rs {}", model::VERSION));
    let node = &mut fixture["os"]["node_version"];
    let rustc = node.as_str().expect("info: os.node_version");
    assert!(
        rustc.starts_with("rustc "),
        "info: os.node_version {rustc:?}"
    );
    *node = Json::from(env!("RUSTC_VERSION"));
    let os = &mut fixture["os"];
    let cpus = os["cpus"].as_str().expect("info: os.cpus");
    assert!(
        cpus.ends_with(')') && cpus.contains(" (x"),
        "info: os.cpus {cpus:?}"
    );
    os["cpus"] = Json::from(crate::sysinfo::cpus());
    assert!(os["memory_mb"].is_u64(), "info: os.memory_mb");
    os["memory_mb"] = Json::from(crate::sysinfo::total_memory_mb());
    assert!(os["version"].is_string(), "info: os.version");
    os["version"] = Json::from(std::env::consts::OS);
}

/// A payload pretty printed in its key order, for a readable failure.
fn pretty(text: &str) -> String {
    let value: Json = serde_json::from_str(text).expect("JSON");
    serde_json::to_string_pretty(&value).expect("serializable")
}

fn dump(dir: &std::path::Path, ours: &[(&str, String)]) {
    let Ok(out) = std::env::var("Z2M_BRIDGE_DUMP") else {
        return;
    };
    let out = std::path::PathBuf::from(out);
    std::fs::create_dir_all(&out).unwrap();
    for file in ["configuration.yaml", "database.db"] {
        std::fs::copy(dir.join(file), out.join(file)).unwrap();
    }
    for (name, payload) in ours {
        std::fs::write(out.join(format!("ours_{name}.json")), pretty(payload)).unwrap();
        if *name == "info" {
            std::fs::write(out.join("info.json"), payload).unwrap();
        }
    }
}

#[tokio::test]
async fn bridge_snapshots_match_zigbee2mqtt() {
    let (bridge, bus, dir) = test_bridge_with("snapshots", CONFIG, &records());
    let mut rx = bus.subscribe();
    bridge.publish_info();
    bridge.publish_devices();
    bridge.publish_groups();
    bridge.publish_definitions();
    // the payloads as published
    let mut last = published(&mut rx);
    let mut take = |topic: &str| last.remove(topic).unwrap_or_else(|| panic!("no {topic}"));
    // the default log directory is in the data directory, `<data>` in the fixture
    let data = format!("\"{}/log/", dir.display());
    let info = take("bridge/info").replace(&data, "\"<data>/log/");
    let ours = [
        ("info", info),
        ("devices", take("bridge/devices")),
        ("groups", take("bridge/groups")),
        ("definitions", digest_clusters(&take("bridge/definitions"))),
    ];
    dump(&dir, &ours);
    let _ = std::fs::remove_dir_all(&dir);
    for (name, payload) in ours {
        let fixture = std::fs::read_to_string(format!(
            "{}/src/bridge/fixtures/{name}.json",
            env!("CARGO_MANIFEST_DIR")
        ))
        .unwrap_or_else(|e| panic!("fixture {name}.json: {e} (see the bridge-snapshots skill)"));
        // byte for byte: zigbee2mqtt published `stringify(fixture)`
        let mut fixture: Json = serde_json::from_str(&fixture).expect("fixture JSON");
        with_known_differences(name, &mut fixture);
        if name == "info" {
            with_this_build_and_machine(&mut fixture);
        }
        let expected = stable_stringify(&fixture);
        if payload != expected {
            assert_eq!(pretty(&payload), pretty(&expected), "bridge/{name}");
            panic!("bridge/{name}: same values, different bytes\n{payload}\n{expected}");
        }
    }
}
