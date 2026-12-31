//! End-to-end test of the frontend WebSocket API, run against the real binary without a
//! coordinator (`--no-adapter`).

#![allow(clippy::unwrap_used, reason = "test helpers panic on failure")]

use std::collections::HashMap;
use std::path::Path;
use std::time::Duration;

use futures::{SinkExt, StreamExt};
use serde_json::{Value as Json, json};
use tokio_tungstenite::tungstenite::Message;

mod common;
use common::{Server, Ws, connect, free_port, next_within};

const DB: &str = r#"{"id":1,"type":"Coordinator","ieeeAddr":"0x00124b00aaaaaaaa","nwkAddr":0,"epList":[1],"endpoints":{"1":{"profId":260,"epId":1,"devId":5,"inClusterList":[],"outClusterList":[],"clusters":{},"binds":[],"configuredReportings":[],"meta":{}}},"interviewCompleted":true,"interviewState":"SUCCESSFUL","meta":{}}
{"id":2,"type":"Router","ieeeAddr":"0x54ef441000111111","nwkAddr":4660,"manufId":4447,"manufName":"LUMI","powerSource":"Mains (single phase)","modelId":"lumi.plug.maeu01","epList":[1,21],"endpoints":{"1":{"profId":260,"epId":1,"devId":81,"inClusterList":[0,2,3,4,5,6,9,1794,2820],"outClusterList":[10,25],"clusters":{},"binds":[{"cluster":6,"type":"endpoint","deviceIeeeAddress":"0x00124b00aaaaaaaa","endpointID":1}],"configuredReportings":[{"cluster":6,"attrId":0,"minRepIntval":0,"maxRepIntval":3600,"repChange":0}],"meta":{}},"21":{"profId":260,"epId":21,"devId":9,"inClusterList":[12],"outClusterList":[],"clusters":{},"binds":[],"configuredReportings":[],"meta":{}}},"interviewCompleted":true,"interviewState":"SUCCESSFUL","meta":{"configured":1},"lastSeen":1700000000000}
{"id":3,"type":"EndDevice","ieeeAddr":"0x00124b0022222222","nwkAddr":22136,"manufId":4742,"manufName":"eWeLink","powerSource":"Battery","modelId":"DS01","epList":[1],"endpoints":{"1":{"profId":260,"epId":1,"devId":1026,"inClusterList":[0,3,1280,1],"outClusterList":[3],"clusters":{},"binds":[],"configuredReportings":[],"meta":{}}},"interviewCompleted":true,"interviewState":"SUCCESSFUL","meta":{"configured":1},"lastSeen":1700000000000}"#;

/// `configuration.yaml` once `written` holds for it (or as it is after 5 s). The server
/// writes it right after a change, not before the response, so a test reading it at once can
/// be a moment early.
async fn yaml_once(dir: &Path, written: impl Fn(&str) -> bool) -> String {
    file_once(&dir.join("configuration.yaml"), written).await
}

/// The file `path` once `written` holds for it (or as it is after 5 s), as [`yaml_once`].
async fn file_once(path: &Path, written: impl Fn(&str) -> bool) -> String {
    let deadline = tokio::time::Instant::now() + Duration::from_secs(5);
    loop {
        let yaml = std::fs::read_to_string(path).unwrap_or_default();
        if written(&yaml) || tokio::time::Instant::now() >= deadline {
            return yaml;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
}

fn start(dir: &Path, port: u16, extra_config: &str) -> Server {
    start_with_db(dir, port, extra_config, DB)
}

fn start_with_db(dir: &Path, port: u16, extra_config: &str, db: &str) -> Server {
    write_data(dir, port, extra_config, db);
    spawn(dir, &[])
}

/// Runs the binary without a coordinator.
fn spawn(dir: &Path, env: &[(&str, &str)]) -> Server {
    common::spawn(dir, &["--no-adapter"], env)
}

/// The data directory of [`start_with_db`].
fn write_data(dir: &Path, port: u16, extra_config: &str, db: &str) {
    std::fs::create_dir_all(dir).unwrap();
    std::fs::write(
        dir.join("configuration.yaml"),
        format!(
            "mqtt:\n  enabled: false\nfrontend:\n  port: {port}\n  host: 127.0.0.1\n  auth_token: secret\nadvanced:\n  last_seen: epoch\n\
             devices:\n  '0x54ef441000111111':\n    friendly_name: plug\n  '0x00124b0022222222':\n    friendly_name: door\n{extra_config}"
        ),
    )
    .unwrap();
    std::fs::write(dir.join("database.db"), db).unwrap();
    std::fs::write(
        dir.join("state.json"),
        r#"{"0x00124b0022222222":{"contact":true,"battery":100}}"#,
    )
    .unwrap();
}

async fn next(ws: &mut Ws) -> Option<(String, Json)> {
    next_within(ws, Duration::from_secs(2)).await
}

async fn wait_for(ws: &mut Ws, topic: &str) -> Json {
    wait_all(ws, &[topic]).await.remove(topic).unwrap()
}

/// Collects messages until every topic in `topics` was seen (keeps the last payload of each).
async fn wait_all(ws: &mut Ws, topics: &[&str]) -> HashMap<String, Json> {
    let mut seen = HashMap::new();
    while let Some((t, p)) = next(ws).await {
        seen.insert(t, p);
        if topics.iter().all(|t| seen.contains_key(*t)) {
            return seen;
        }
    }
    panic!("missing some of {topics:?}, got {:?}", seen.keys());
}

#[tokio::test]
async fn websocket_api_is_zigbee2mqtt_compatible() {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("ws-api");
    let port = free_port();
    let _server = start(&dir, port, "");

    // wrong token is rejected with 4401 like zigbee2mqtt
    let mut bad = connect(&format!("ws://127.0.0.1:{port}/api?token=wrong")).await;
    match tokio::time::timeout(Duration::from_secs(2), bad.next()).await {
        Ok(Some(Ok(Message::Close(Some(f))))) => assert_eq!(u16::from(f.code), 4401),
        other => panic!("expected close 4401, got {other:?}"),
    }

    let mut ws = connect(&format!("ws://127.0.0.1:{port}/api?token=secret")).await;
    let mut initial = HashMap::new();
    while let Some((topic, payload)) = next(&mut ws).await {
        initial.insert(topic, payload);
        if initial.contains_key("door") && initial.contains_key("plug") {
            break;
        }
    }
    for topic in [
        "bridge/state",
        "bridge/info",
        "bridge/devices",
        "bridge/groups",
        "bridge/definitions",
        "bridge/extensions",
    ] {
        assert!(initial.contains_key(topic), "missing {topic}");
    }
    assert_eq!(initial["bridge/state"], json!({"state": "online"}));
    let info = &initial["bridge/info"];
    assert_eq!(info["permit_join"], false);
    let node_version = info["os"]["node_version"].as_str().unwrap();
    assert!(node_version.starts_with("rustc 1."), "{node_version}");
    assert!(info["config"]["advanced"].get("network_key").is_none());
    assert!(info["config"]["frontend"].get("auth_token").is_none());

    let devices = initial["bridge/devices"].as_array().unwrap();
    assert_eq!(devices.len(), 3);
    assert_eq!(devices[0]["type"], "Coordinator");
    assert_eq!(devices[0]["friendly_name"], "Coordinator");
    let plug = devices
        .iter()
        .find(|d| d["friendly_name"] == "plug")
        .unwrap();
    assert_eq!(plug["definition"]["model"], "SP-EUC01");
    assert_eq!(plug["definition"]["vendor"], "Aqara");
    assert_eq!(plug["supported"], true);
    assert_eq!(plug["interview_state"], "SUCCESSFUL");
    assert_eq!(
        plug["endpoints"]["1"]["bindings"][0],
        json!({"cluster": "genOnOff", "target": {"type": "endpoint", "ieee_address": "0x00124b00aaaaaaaa", "endpoint": 1}})
    );
    assert_eq!(
        plug["endpoints"]["1"]["configured_reportings"][0]["attribute"],
        "onOff"
    );
    assert_eq!(
        plug["endpoints"]["21"]["clusters"]["input"],
        json!(["genAnalogInput"])
    );
    let door = devices
        .iter()
        .find(|d| d["friendly_name"] == "door")
        .unwrap();
    assert_eq!(door["definition"]["model"], "SNZB-04");
    assert_eq!(door["definition"]["exposes"].as_array().unwrap().len(), 5);

    // cached device state with last_seen (epoch)
    assert_eq!(
        initial["door"],
        json!({"contact": true, "battery": 100, "last_seen": 1700000000000i64})
    );

    // request / response with transaction id
    let send = |topic: &str, payload: Json| {
        Message::Text(
            json!({"topic": topic, "payload": payload})
                .to_string()
                .into(),
        )
    };
    ws.send(send(
        "bridge/request/health_check",
        json!({"transaction": "t1"}),
    ))
    .await
    .unwrap();
    assert_eq!(
        wait_for(&mut ws, "bridge/response/health_check").await,
        json!({"data": {"healthy": true}, "status": "ok", "transaction": "t1"})
    );

    ws.send(send(
        "bridge/request/device/rename",
        json!({"from": "door", "to": "front_door", "transaction": "t2"}),
    ))
    .await
    .unwrap();
    let mut got = wait_all(
        &mut ws,
        &[
            "bridge/response/device/rename",
            "bridge/devices",
            "front_door",
        ],
    )
    .await;
    assert_eq!(
        got["bridge/response/device/rename"],
        json!({"data": {"from": "door", "to": "front_door", "homeassistant_rename": false}, "status": "ok", "transaction": "t2"})
    );
    // state is republished under the new name
    assert_eq!(got["front_door"]["contact"], true);
    let devices = got.remove("bridge/devices").unwrap();
    assert!(
        devices
            .as_array()
            .unwrap()
            .iter()
            .any(|d| d["friendly_name"] == "front_door")
    );
    assert!(
        yaml_once(&dir, |y| y.contains("front_door"))
            .await
            .contains("front_door")
    );

    ws.send(send(
        "bridge/request/device/rename",
        json!({"from": "nope", "to": "x", "transaction": 3}),
    ))
    .await
    .unwrap();
    assert_eq!(
        wait_for(&mut ws, "bridge/response/device/rename").await,
        json!({"data": {}, "status": "error", "error": "Device 'nope' does not exist", "transaction": 3})
    );

    // permit join without an adapter fails with a proper error response
    ws.send(send(
        "bridge/request/permit_join",
        json!({"time": 60, "transaction": "t4"}),
    ))
    .await
    .unwrap();
    let r = wait_for(&mut ws, "bridge/response/permit_join").await;
    assert_eq!(r["status"], "error");
    assert_eq!(r["transaction"], "t4");

    // device set goes through the definition's toZigbee converters to the (missing) adapter
    ws.send(send("plug/set", json!({"power_outage_memory": true})))
        .await
        .unwrap();
    let log = loop {
        let log = wait_for(&mut ws, "bridge/logging").await;
        if log["message"].as_str().unwrap().contains("'plug'") {
            break log;
        }
    };
    assert_eq!(log["level"], "error");
    assert!(
        log.get("namespace").is_none(),
        "the namespace is in the message: {log}"
    );
    let message = log["message"].as_str().unwrap();
    assert!(
        message.starts_with(
            "z2m::api::requests: Publish 'set' 'power_outage_memory' to 'plug' failed: 'Error: "
        ),
        "{message}"
    );
    assert!(
        message.contains("no coordinator adapter connected"),
        "{message}"
    );

    // the generic converters of every definition (the web UI's Dev console): a command is
    // encoded from herdsman's cluster table before it is sent
    ws.send(send(
        "plug/1/set",
        json!({"command": {"cluster": "genOnOff", "command": "dance"}}),
    ))
    .await
    .unwrap();
    let log = loop {
        let log = wait_for(&mut ws, "bridge/logging").await;
        if log["message"].as_str().unwrap().contains("'command'") {
            break log;
        }
    };
    assert_eq!(
        log["message"],
        "z2m::api::requests: Publish 'set' 'command' to 'plug' failed: 'Error: Status 'UNSUP_COMMAND' genOnOff:dance'"
    );

    // zigbee2mqtt `publish.ts` logs, one line per problem
    for (topic, payload, expected) in [
        (
            "nope/set",
            json!({"state": "ON"}),
            "z2m::api::requests: Entity 'nope' is unknown",
        ),
        (
            "plug/9/set",
            json!({"state": "ON"}),
            "z2m::api::requests: Device 'plug' has no endpoint '9'",
        ),
        (
            "plug/set",
            json!({"no_such_key": {"b": 1, "a": 2}}),
            r#"z2m::api::requests: No converter available for 'no_such_key' on 'plug': ({"a":2,"b":1})"#,
        ),
    ] {
        ws.send(send(topic, payload)).await.unwrap();
        let log = wait_for(&mut ws, "bridge/logging").await;
        assert_eq!(log["level"], "error");
        assert_eq!(log["message"], expected);
    }
}

#[tokio::test]
async fn availability_like_zigbee2mqtt() {
    let dir = std::env::temp_dir().join(format!("z2m-rs-availability-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let port = free_port();
    // the door (battery, passive) gets a huge timeout, the plug (mains, active) was last seen long ago
    let extra = "    availability:\n      timeout: 999999999\navailability:\n  enabled: true\n";
    let _server = start(&dir, port, extra);
    let mut ws = connect(&format!("ws://127.0.0.1:{port}/api?token=secret")).await;
    let got = wait_all(
        &mut ws,
        &["door/availability", "plug/availability", "bridge/info"],
    )
    .await;
    assert_eq!(got["door/availability"], json!({"state": "online"}));
    assert_eq!(got["plug/availability"], json!({"state": "offline"}));
    // `availability: true` is reported with zigbee2mqtt's defaults (numbers formatted as
    // JavaScript does)
    assert_eq!(
        got["bridge/info"]["config"]["availability"],
        json!({"enabled": true, "active": {"timeout": 10, "max_jitter": 30000, "backoff": true, "pause_on_backoff_gt": 0}, "passive": {"timeout": 1500}})
    );

    // rename: the retained availability moves to the new name
    ws.send(Message::Text(json!({"topic": "bridge/request/device/rename", "payload": {"from": "door", "to": "front_door"}}).to_string().into()))
        .await
        .unwrap();
    let got = wait_all(&mut ws, &["door/availability", "front_door/availability"]).await;
    assert_eq!(got["door/availability"], json!(""));
    assert_eq!(got["front_door/availability"], json!({"state": "online"}));
    let _ = std::fs::remove_dir_all(dir);
}

/// zigbee2mqtt 2.14.4 `frontend.websocket_ping_interval`: the server pings each client, and drops
/// one that didn't answer the previous ping.
#[tokio::test]
async fn websocket_clients_are_pinged_and_dropped_when_silent() {
    let dir = std::env::temp_dir().join(format!("z2m-rs-ping-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let port = free_port();
    write_data(&dir, port, "", DB);
    let _server = spawn(
        &dir,
        &[("ZIGBEE2MQTT_CONFIG_FRONTEND_WEBSOCKET_PING_INTERVAL", "0.1")],
    );
    let url = format!("ws://127.0.0.1:{port}/api?token=secret");

    // a client that reads answers each ping (tungstenite sends the pong) and stays connected
    let mut ws = connect(&url).await;
    let info = wait_for(&mut ws, "bridge/info").await;
    assert_eq!(
        info["config"]["frontend"]["websocket_ping_interval"],
        json!(0.1)
    );
    let mut pings = 0;
    while pings < 4 {
        let frame = tokio::time::timeout(Duration::from_secs(5), ws.next()).await;
        match frame.expect("a ping").expect("the connection").unwrap() {
            Message::Ping(_) => pings += 1,
            Message::Close(_) => panic!("a client answering pings was closed"),
            _ => {}
        }
    }

    // a client that doesn't read never answers: the second ping without a pong closes it
    let mut silent = connect(&url).await;
    tokio::time::sleep(Duration::from_millis(500)).await;
    let closed = async {
        loop {
            match silent.next().await {
                Some(Ok(Message::Close(_)) | Err(_)) | None => return,
                Some(Ok(_)) => {}
            }
        }
    };
    tokio::time::timeout(Duration::from_secs(2), closed)
        .await
        .expect("the silent client was closed");
    let _ = std::fs::remove_dir_all(dir);
}

/// A light no definition knows (its color capabilities and temperature range cached).
const UNKNOWN_LIGHT: &str = r#"{"id":4,"type":"Router","ieeeAddr":"0x00124b0033333333","nwkAddr":13107,"manufId":4660,"manufName":"Acme","powerSource":"Mains (single phase)","modelId":"ACME-LIGHT","epList":[1],"endpoints":{"1":{"profId":260,"epId":1,"devId":258,"inClusterList":[0,3,6,8,768],"outClusterList":[],"clusters":{"lightingColorCtrl":{"attributes":{"colorCapabilities":16,"colorTempPhysicalMin":153,"colorTempPhysicalMax":454}}},"binds":[],"configuredReportings":[],"meta":{}}},"interviewCompleted":true,"interviewState":"SUCCESSFUL","meta":{"configured":1},"lastSeen":1700000000000}"#;

/// The whole answer of the frontend's HTTP server to `GET path`.
async fn http_get(port: u16, path: &str) -> String {
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    let mut stream = tokio::net::TcpStream::connect(("127.0.0.1", port))
        .await
        .unwrap();
    let head = format!("GET {path} HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n");
    stream.write_all(head.as_bytes()).await.unwrap();
    let mut answer = String::new();
    stream.read_to_string(&mut answer).await.unwrap();
    answer
}

async fn request(ws: &mut Ws, name: &str, payload: Json) -> Json {
    request_and(ws, name, payload, &[]).await.0
}

/// Sends a request and collects the messages up to its response. Like zigbee2mqtt, the
/// snapshots the request changed (`snapshots`, e.g. `bridge/devices`) are published before the
/// response; the last payload of each topic seen is returned with the response.
async fn request_and(
    ws: &mut Ws,
    name: &str,
    payload: Json,
    snapshots: &[&str],
) -> (Json, HashMap<String, Json>) {
    let (response, seen, _) = request_logged(ws, name, payload, snapshots, None).await;
    (response, seen)
}

/// [`request_and`], also waiting for the first `bridge/logging` message containing `log`
/// (log lines are forwarded by their own task: they may come before or after the response).
async fn request_logged(
    ws: &mut Ws,
    name: &str,
    payload: Json,
    snapshots: &[&str],
    log: Option<&str>,
) -> (Json, HashMap<String, Json>, Option<String>) {
    let msg = json!({"topic": format!("bridge/request/{name}"), "payload": payload});
    ws.send(Message::Text(msg.to_string().into()))
        .await
        .unwrap();
    let response_topic = format!("bridge/response/{name}");
    let mut seen = HashMap::new();
    let (mut response, mut line) = (None, None);
    while response.is_none() || (log.is_some() && line.is_none()) {
        let Some((topic, payload)) = next(ws).await else {
            panic!("no {response_topic} / {log:?}, got {:?}", seen.keys());
        };
        if topic == "bridge/logging"
            && line.is_none()
            && let (Some(text), Some(message)) = (log, payload["message"].as_str())
            && message.contains(text)
        {
            line = Some(message.to_string());
        }
        if response.is_some() {
            continue;
        }
        if topic == response_topic {
            for s in snapshots {
                assert!(
                    seen.contains_key(*s),
                    "{s} not published before {response_topic}"
                );
            }
            response = Some(payload);
        } else {
            seen.insert(topic, payload);
        }
    }
    (response.expect("loop ends with it"), seen, line)
}

#[tokio::test]
async fn generated_definition_backup_and_restart() {
    let dir = std::env::temp_dir().join(format!("z2m-rs-generated-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let port = free_port();
    let db = format!("{DB}\n{UNKNOWN_LIGHT}");
    let _server = start_with_db(&dir, port, "", &db);
    let url = format!("ws://127.0.0.1:{port}/api?token=secret");
    let mut ws = connect(&url).await;

    // a device without definition gets a generated one (not supported, source "generated")
    let devices = wait_for(&mut ws, "bridge/devices").await;
    let light = devices
        .as_array()
        .unwrap()
        .iter()
        .find(|d| d["ieee_address"] == "0x00124b0033333333")
        .unwrap()
        .clone();
    assert_eq!(light["supported"], false);
    let def = &light["definition"];
    assert_eq!(
        (
            &def["source"],
            &def["model"],
            &def["vendor"],
            &def["description"]
        ),
        (
            &json!("generated"),
            &json!("ACME-LIGHT"),
            &json!("Acme"),
            &json!("Automatically generated definition")
        )
    );
    // identify (genIdentify comes first, as in herdsman), then the light
    assert_eq!(def["exposes"][0]["name"], "identify");
    let features: Vec<&str> = def["exposes"][1]["features"]
        .as_array()
        .unwrap()
        .iter()
        .map(|f| f["name"].as_str().unwrap())
        .collect();
    assert_eq!(
        features,
        ["state", "brightness", "color_temp", "color_temp_startup"]
    );

    let r = request(
        &mut ws,
        "device/generate_external_definition",
        json!({"id": "0x00124b0033333333"}),
    )
    .await;
    assert_eq!(r["status"], "ok");
    let source = r["data"]["source"].as_str().unwrap();
    assert!(
        source.contains("light(#{ color_temp: #{ range: [153, 454] } })"),
        "{source}"
    );

    // backup: the data directory zipped
    let r = request(&mut ws, "backup", json!("")).await;
    assert_eq!(r["status"], "ok");
    let zip = r["data"]["zip"].as_str().unwrap();
    // "PK\x03\x04" of the first local file header
    assert!(zip.starts_with("UEsDB"), "{}", &zip[..16]);

    // coordinator_check needs a coordinator
    let r = request(&mut ws, "coordinator_check", json!("")).await;
    assert_eq!(r["status"], "error");

    // restart: the response, then the program comes back
    let r = request(&mut ws, "restart", json!("")).await;
    assert_eq!(r, json!({"data": {}, "status": "ok"}));
    while next_within(&mut ws, Duration::from_secs(5)).await.is_some() {}
    let mut ws = connect(&url).await;
    assert_eq!(
        wait_for(&mut ws, "bridge/state").await,
        json!({"state": "online"})
    );
    let _ = std::fs::remove_dir_all(dir);
}

/// zigbee2mqtt `settings.ts` `write()`: a changed value of a setting given as a `!secret`
/// reference goes to `secret.yaml`, and `configuration.yaml` keeps the reference; `bridge/info`
/// shows the value.
#[tokio::test]
async fn options_keep_secret_references() {
    let dir = std::env::temp_dir().join(format!("z2m-rs-secret-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let port = free_port();
    write_data(&dir, port, "", DB);
    let config = dir.join("configuration.yaml");
    let text = std::fs::read_to_string(&config).unwrap();
    let text = text.replace(
        "mqtt:\n  enabled: false\n",
        "mqtt:\n  enabled: false\n  user: '!secret user'\n",
    );
    std::fs::write(&config, text).unwrap();
    std::fs::write(dir.join("secret.yaml"), "user: alice\n").unwrap();
    let _server = spawn(&dir, &[]);
    let mut ws = connect(&format!("ws://127.0.0.1:{port}/api?token=secret")).await;
    let info = wait_for(&mut ws, "bridge/info").await;
    assert_eq!(info["config"]["mqtt"]["user"], "alice");

    let (r, got) = request_and(
        &mut ws,
        "options",
        json!({"options": {"mqtt": {"user": "bob"}, "advanced": {"log_level": "debug"}},
               "transaction": "t1"}),
        &["bridge/info"],
    )
    .await;
    assert_eq!(r["status"], "ok", "{r}");
    assert_eq!(got["bridge/info"]["config"]["mqtt"]["user"], "bob");
    let secret = file_once(&dir.join("secret.yaml"), |y| y.contains("bob")).await;
    assert_eq!(secret, "user: bob\n");
    let text = yaml_once(&dir, |y| y.contains("log_level: debug")).await;
    assert!(text.contains("log_level: debug"), "written: {text}");
    assert!(
        text.contains("user: '!secret user'") && !text.contains("bob"),
        "{text}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[tokio::test]
async fn options_and_bindings() {
    let dir = std::env::temp_dir().join(format!("z2m-rs-options-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let port = free_port();
    let _server = start(&dir, port, "");
    let mut ws = connect(&format!("ws://127.0.0.1:{port}/api?token=secret")).await;

    let info = wait_for(&mut ws, "bridge/info").await;
    assert_eq!(info["restart_required"], false);

    // options: settings without zigbee2mqtt's `requiresRestart` apply immediately, others need a
    // restart (a flag on an object covers its fields)
    let (r, got, log) = request_logged(
        &mut ws,
        "options",
        json!({"options": {"advanced": {"log_level": "debug"}}, "transaction": "t1"}),
        &["bridge/info"],
        Some("changed options"),
    )
    .await;
    assert_eq!(
        r,
        json!({"data": {"restart_required": false}, "status": "ok", "transaction": "t1"})
    );
    let info = &got["bridge/info"];
    assert_eq!(info["config"]["advanced"]["log_level"], "debug");
    assert_eq!(info["restart_required"], false);
    assert_eq!(
        log.unwrap(),
        "z2m::api::requests::bridge: Successfully changed options"
    );
    // an invalid value is answered like zigbee2mqtt (ajv's first error) and changes nothing
    let r = request(
        &mut ws,
        "options",
        json!({"options": {"advanced": {"last_seen": "nope"}}}),
    )
    .await;
    assert_eq!(
        r,
        json!({"data": {}, "status": "error",
               "error": "advanced/last_seen must be equal to one of the allowed values"})
    );
    // values out of the schema's ranges and patterns: the first error in the schema's order
    let r = request(
        &mut ws,
        "options",
        json!({"options": {"advanced": {"channel": 99, "pan_id": 70000},
                           "mqtt": {"keepalive": 2, "version": 5},
                           "frontend": {"base_url": "x"}}}),
    )
    .await;
    assert_eq!(
        r,
        json!({"data": {}, "status": "error",
               "error": "frontend/base_url must match pattern \"^\\/.*\""})
    );
    let file = std::fs::read_to_string(dir.join("configuration.yaml")).unwrap();
    assert!(
        !file.contains("base_url") && !file.contains("channel: 99"),
        "{file}"
    );
    // the frontend serves the files of `package_dir` without the token: only the file sets it
    let r = request(
        &mut ws,
        "options",
        json!({"options": {"frontend": {"package_dir": "/"}}}),
    )
    .await;
    assert_eq!(
        r,
        json!({"data": {}, "status": "error",
               "error": "Setting 'frontend.package_dir' can only be set in configuration.yaml"})
    );
    // settings zigbee2mqtt applies without a restart (no `requiresRestart` in its schema)
    let (r, _) = request_and(
        &mut ws,
        "options",
        json!({"options": {"advanced": {"output": "attribute_and_json", "elapsed": true},
                           "mqtt": {"include_device_information": true},
                           "device_options": {"qos": 1},
                           "ota": {"update_check_interval": 10},
                           "health": {"reset_on_check": true}}}),
        &["bridge/info"],
    )
    .await;
    assert_eq!(r["data"], json!({"restart_required": false}));
    // `availability.active` is flagged, so its `backoff` needs a restart
    let (r, _, log) = request_logged(
        &mut ws,
        "options",
        json!({"options": {"availability": {"active": {"backoff": false}}}}),
        &["bridge/info"],
        Some("restart"),
    )
    .await;
    assert_eq!(r["data"], json!({"restart_required": true}));
    assert_eq!(
        log.unwrap(),
        "z2m::api::requests::bridge: Changes require restart to take effect"
    );
    let (r, got) = request_and(
        &mut ws,
        "options",
        json!({"options": {"health": {"interval": 5}}}),
        &["bridge/info"],
    )
    .await;
    assert_eq!(r["data"], json!({"restart_required": true}));
    let info = &got["bridge/info"];
    assert_eq!(
        (
            &info["restart_required"],
            &info["config"]["health"]["interval"]
        ),
        (&json!(true), &json!(5))
    );
    // the flag stays until a restart, also after a change that needs none
    let (r, _, log) = request_logged(
        &mut ws,
        "options",
        json!({"options": {"advanced": {"log_level": "info"}}}),
        &[],
        Some("changed options"),
    )
    .await;
    assert_eq!(r["data"], json!({"restart_required": true}));
    assert_eq!(
        log.unwrap(),
        "z2m::api::requests::bridge: Successfully changed options"
    );
    let written = |y: &str| y.contains("log_level: info") && y.contains("interval: 5");
    let yaml = yaml_once(&dir, written).await;
    assert!(written(&yaml), "{yaml}");
    assert!(!yaml.contains("package_dir"), "{yaml}");
    // like zigbee2mqtt, the changed device list is published before the response
    let (r, got, log) = request_logged(
        &mut ws,
        "device/options",
        json!({"id": "plug", "options": {"description": "Kitchen plug"}}),
        &["bridge/devices"],
        Some("config for device"),
    )
    .await;
    assert_eq!(r["status"], "ok", "{r}");
    assert_eq!(r["data"]["restart_required"], true, "sticky: {r}");
    assert_eq!(
        log.unwrap(),
        "z2m::api::requests: Successfully changed config for device plug"
    );
    // `debounce` is flagged in the schema's `definitions.device`
    let (r, _, log) = request_logged(
        &mut ws,
        "device/options",
        json!({"id": "plug", "options": {"debounce": 1}}),
        &[],
        Some("config for device"),
    )
    .await;
    assert_eq!(r["data"]["to"]["debounce"], 1, "{r}");
    assert_eq!(
        log.unwrap(),
        "z2m::api::requests: New config for device plug requires restart to take effect"
    );
    // an icon sent as a base64 image is saved as a file, served by the frontend
    let r = request(
        &mut ws,
        "device/options",
        json!({"id": "plug", "options": {"icon": "data:image/png;base64,aGVsbG8="}}),
    )
    .await;
    // md5 of "aGVsbG8=", as zigbee2mqtt names the file
    let icon = "device_icons/0733351879b2fa9bd05c7ca3061529c0.png";
    assert_eq!(r["data"]["to"]["icon"], icon, "{r}");
    assert_eq!(std::fs::read(dir.join(icon)).unwrap(), b"hello");
    let served = http_get(port, &format!("/{icon}")).await;
    assert!(
        served.starts_with("HTTP/1.1 200") && served.ends_with("\r\n\r\nhello"),
        "{served}"
    );
    let plug = got["bridge/devices"]
        .as_array()
        .unwrap()
        .iter()
        .find(|d| d["friendly_name"] == "plug")
        .unwrap();
    assert_eq!(plug["description"], "Kitchen plug");
    let r = request(
        &mut ws,
        "options",
        json!({"options": {"advanced": {"channel": "x"}}}),
    )
    .await;
    assert_eq!(r["status"], "error");
    assert_eq!(
        request(&mut ws, "options", json!({})).await["status"],
        "error"
    );

    // bindings / reporting: requests are validated, sending needs a coordinator
    let r = request(
        &mut ws,
        "device/bind",
        json!({"from": "nope", "to": "plug"}),
    )
    .await;
    assert_eq!(r["error"], "Source device 'nope' does not exist");
    let r = request(&mut ws, "device/bind", json!({"from": "door", "to": 1})).await;
    assert_eq!(r["status"], "error");
    let r = request(
        &mut ws,
        "device/bind",
        json!({"from": "door", "to": "plug", "from_endpoint": 9}),
    )
    .await;
    assert_eq!(r["error"], "Device 'door' does not have endpoint '9'");
    // the door has no cluster the plug could take
    let r = request(
        &mut ws,
        "device/bind",
        json!({"from": "door", "to": "plug"}),
    )
    .await;
    assert_eq!(r["error"], "Nothing to bind");
    let r = request(
        &mut ws,
        "device/unbind",
        json!({"from": "plug", "to": "Coordinator", "clusters": ["genOnOff"]}),
    )
    .await;
    assert_eq!(r["error"], "Failed to unbind");
    let r = request(
        &mut ws,
        "device/binds/clear",
        json!({"target": "plug", "ieee_list": ["0xffffffffffffffff"]}),
    )
    .await;
    assert_eq!(r["status"], "error");
    let r = request(
        &mut ws,
        "device/reporting/configure",
        json!({"id": "plug", "endpoint": 1, "cluster": "genOnOff", "attribute": "onOff", "minimum_report_interval": 0, "maximum_report_interval": 3600}),
    )
    .await;
    assert_eq!(r["status"], "error");
    let r = request(&mut ws, "device/reporting/read", json!({"id": "plug", "endpoint": 1, "cluster": "genOnOff", "configs": [{"attribute": "onOff"}]})).await;
    assert_eq!(r["status"], "error");
    let _ = std::fs::remove_dir_all(dir);
}

#[tokio::test]
async fn groups_like_zigbee2mqtt() {
    const GROUP: &str = r#"{"id":4,"type":"Group","groupID":3,"members":[{"deviceIeeeAddr":"0x54ef441000111111","endpointID":1}],"meta":{}}"#;
    let dir = std::env::temp_dir().join(format!("z2m-rs-groups-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let port = free_port();
    // scenes stored with the plug's endpoint 1: one of group 3, one of the endpoint itself
    let plug_ep = r#""configuredReportings":[{"cluster":6,"attrId":0,"minRepIntval":0,"maxRepIntval":3600,"repChange":0}],"meta":{}"#;
    let with_scenes = plug_ep.replace(
        r#""meta":{}"#,
        r#""meta":{"scenes":{"5_0":{"state":{"state":"ON"}},"2_3":{"name":"Evening","state":{}}}}"#,
    );
    let db = format!("{}\n{GROUP}", DB.replacen(plug_ep, &with_scenes, 1));
    let _server = start_with_db(
        &dir,
        port,
        "groups:\n  '3':\n    friendly_name: living\n",
        &db,
    );
    let mut ws = connect(&format!("ws://127.0.0.1:{port}/api?token=secret")).await;

    let mut first = wait_all(&mut ws, &["bridge/groups", "bridge/devices"]).await;
    let groups = first.remove("bridge/groups").unwrap();
    assert_eq!(
        groups,
        json!([{"id": 3, "friendly_name": "living", "scenes": [{"id": 2, "name": "Evening"}], "members": [{"ieee_address": "0x54ef441000111111", "endpoint": 1}]}])
    );
    let devices = first.remove("bridge/devices").unwrap();
    let plug = devices
        .as_array()
        .unwrap()
        .iter()
        .find(|d| d["friendly_name"] == "plug")
        .unwrap();
    assert_eq!(
        plug["endpoints"]["1"]["scenes"],
        json!([{"id": 5, "name": "Scene 5"}])
    );
    assert_eq!(plug["endpoints"]["21"]["scenes"], json!([]));

    let (r, got) = request_and(
        &mut ws,
        "group/add",
        json!({"friendly_name": "kitchen", "transaction": 1}),
        &["bridge/groups"],
    )
    .await;
    assert_eq!(
        r,
        json!({"data": {"friendly_name": "kitchen", "id": 1}, "status": "ok", "transaction": 1})
    );
    assert_eq!(got["bridge/groups"].as_array().unwrap().len(), 2);
    let r = request(&mut ws, "group/add", json!("kitchen")).await;
    assert_eq!(r["error"], "friendly_name 'kitchen' is already in use");
    let r = request(&mut ws, "group/add", json!({"friendly_name": "plug"})).await;
    assert_eq!(r["error"], "friendly_name 'plug' is already in use");
    let r = request(&mut ws, "group/add", json!({"friendly_name": "x", "id": 3})).await;
    assert_eq!(r["error"], "Group ID '3' is already in use");

    let r = request(
        &mut ws,
        "group/rename",
        json!({"from": "kitchen", "to": "cooking"}),
    )
    .await;
    assert_eq!(
        r["data"],
        json!({"from": "kitchen", "to": "cooking", "homeassistant_rename": false})
    );
    let r = request(
        &mut ws,
        "group/options",
        json!({"id": "cooking", "options": {"retain": true}}),
    )
    .await;
    assert_eq!(
        r["data"],
        json!({"from": {"friendly_name": "cooking"}, "to": {"friendly_name": "cooking", "retain": true}, "restart_required": false, "id": "cooking"})
    );

    // membership needs the device: without a coordinator it fails, the inputs are validated
    let r = request(
        &mut ws,
        "group/members/add",
        json!({"group": "nope", "device": "plug"}),
    )
    .await;
    assert_eq!(r["error"], "Group 'nope' does not exist");
    let r = request(
        &mut ws,
        "group/members/add",
        json!({"group": "cooking", "device": "nope"}),
    )
    .await;
    assert_eq!(r["error"], "Device 'nope' does not exist");
    let r = request(
        &mut ws,
        "group/members/add",
        json!({"group": "cooking", "device": "plug", "endpoint": 7}),
    )
    .await;
    assert_eq!(r["error"], "Device 'plug' does not have endpoint '7'");
    let r = request(
        &mut ws,
        "group/members/add",
        json!({"group": "cooking", "device": "plug"}),
    )
    .await;
    assert_eq!(r["status"], "error");

    // binding to a group: resolved by name or ID, sending needs a coordinator
    let r = request(
        &mut ws,
        "device/bind",
        json!({"from": "plug", "to": "living", "clusters": ["genOnOff"]}),
    )
    .await;
    assert_eq!(r["error"], "Failed to bind");
    let r = request(
        &mut ws,
        "device/bind",
        json!({"from": "plug", "to": "nowhere"}),
    )
    .await;
    assert_eq!(
        r["error"],
        "Target device or group 'nowhere' does not exist"
    );

    // removing a group with members asks them to leave first, `force` skips that
    let r = request(&mut ws, "group/remove", json!({"id": "living"})).await;
    assert_eq!(r["status"], "error");
    let (r, got) = request_and(
        &mut ws,
        "group/remove",
        json!({"id": "living", "force": true}),
        &["bridge/groups"],
    )
    .await;
    assert_eq!(r["data"], json!({"id": "living", "force": true}));
    assert_eq!(
        got["bridge/groups"],
        json!([{"id": 1, "friendly_name": "cooking", "scenes": [], "members": []}])
    );

    let written = |y: &str| y.contains("friendly_name: cooking") && !y.contains("living");
    let yaml = yaml_once(&dir, written).await;
    assert!(written(&yaml), "{yaml}");
    let _ = std::fs::remove_dir_all(dir);
}

/// `install_code/add`, `permit_join` via a device and `device/remove` with `block`, worded and
/// shaped like zigbee2mqtt's `bridge.ts`.
#[tokio::test]
async fn install_code_permit_join_and_blocklist() {
    let dir = std::env::temp_dir().join(format!("z2m-rs-blocklist-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let port = free_port();
    let _server = start(&dir, port, "");
    let mut ws = connect(&format!("ws://127.0.0.1:{port}/api?token=secret")).await;
    wait_for(&mut ws, "bridge/devices").await;

    let r = request(&mut ws, "install_code/add", json!({"value": "1234"})).await;
    assert_eq!(
        r["error"],
        "Unsupported install code, got 4 chars, expected 95 or 91 chars, or known format"
    );
    let r = request(&mut ws, "install_code/add", json!({"code": "x"})).await;
    assert_eq!(r["error"], "Invalid payload");

    // touchlink: zigbee2mqtt's payload checks; without a coordinator the operation fails
    let hue = |params: Json| json!({"action": "philips_hue_factory_reset", "params": params});
    let r = request(&mut ws, "action", hue(json!({"serial_numbers": ["12345"]}))).await;
    assert_eq!(
        r["error"],
        "serial_numbers must be an array of 6-character hex strings"
    );
    let r = request(
        &mut ws,
        "action",
        hue(json!({"serial_numbers": ["12345a"]})),
    )
    .await;
    assert_eq!(r["error"], "no coordinator adapter connected");
    let r = request(
        &mut ws,
        "touchlink/identify",
        json!({"ieee_address": "0x001788010000000a", "transaction": 2}),
    )
    .await;
    assert_eq!(
        r,
        json!({"data": {}, "status": "error", "error": "Invalid payload", "transaction": 2})
    );
    let target = json!({"ieee_address": "0x001788010000000a", "channel": 15});
    for (name, payload) in [
        ("touchlink/scan", json!("")),
        ("touchlink/identify", target.clone()),
        ("touchlink/factory_reset", target),
        ("touchlink/factory_reset", json!({})),
    ] {
        let r = request(&mut ws, name, payload).await;
        assert_eq!(
            (&r["status"], &r["error"]),
            (&json!("error"), &json!("no coordinator adapter connected")),
            "{name}"
        );
    }

    let r = request(
        &mut ws,
        "permit_join",
        json!({"time": 60, "device": "nope", "transaction": 1}),
    )
    .await;
    assert_eq!(
        r,
        json!({"data": {}, "status": "error", "error": "Device 'nope' does not exist", "transaction": 1})
    );

    // zigbee2mqtt compares names as strings: an IEEE address in other letters names no device
    let r = request(
        &mut ws,
        "device/remove",
        json!({"id": "0X00124B0022222222", "force": true}),
    )
    .await;
    assert_eq!(r["error"], "Device '0X00124B0022222222' does not exist");

    let (r, got) = request_and(
        &mut ws,
        "device/remove",
        json!({"id": "door", "block": true, "force": true}),
        &["bridge/info", "bridge/devices"],
    )
    .await;
    assert_eq!(
        r,
        json!({"data": {"id": "door", "block": true, "force": true, "keep_config": false, "clear_cache": false}, "status": "ok"})
    );
    assert_eq!(
        got["bridge/info"]["config"]["blocklist"],
        json!(["0x00124b0022222222"])
    );
    assert!(
        !got["bridge/devices"]
            .as_array()
            .unwrap()
            .iter()
            .any(|d| d["friendly_name"] == "door")
    );
    let yaml = yaml_once(&dir, |y| {
        y.contains("blocklist:") && !y.contains("friendly_name: door")
    })
    .await;
    assert!(yaml.contains("blocklist:"), "{yaml}");
    assert!(!yaml.contains("friendly_name: door"), "{yaml}");
    let _ = std::fs::remove_dir_all(&dir);
}

/// `action` (herdsman-converters `ACTIONS`) and the older `device/configure_reporting` name.
#[tokio::test]
async fn actions_and_configure_reporting_alias() {
    let dir = std::env::temp_dir().join(format!("z2m-rs-actions-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let port = free_port();
    let _server = start(&dir, port, "");
    let mut ws = connect(&format!("ws://127.0.0.1:{port}/api?token=secret")).await;
    wait_for(&mut ws, "bridge/devices").await;

    let r = request(&mut ws, "action", json!({"params": {}, "transaction": 1})).await;
    assert_eq!(
        r,
        json!({"data": {}, "status": "error", "error": "Invalid payload", "transaction": 1})
    );
    let r = request(&mut ws, "action", json!({"action": "dance"})).await;
    assert_eq!(r["error"], "Invalid action");
    let r = request(
        &mut ws,
        "action",
        json!({"action": "raw", "params": {"profile_id": 0, "cluster_key": 2, "zdo_params": [0]}}),
    )
    .await;
    assert_eq!(r["error"], "Raw ZDO requests are not supported");

    let r = request(
        &mut ws,
        "device/configure_reporting",
        json!({"id": "nope", "cluster": "genOnOff", "attribute": "onOff",
            "minimum_report_interval": 0, "maximum_report_interval": 3600}),
    )
    .await;
    assert_eq!(r["error"], "Device 'nope' does not exist");
    let _ = std::fs::remove_dir_all(&dir);
}
