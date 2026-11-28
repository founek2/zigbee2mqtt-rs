//! End-to-end test of the frontend WebSocket API, run against the real binary without a
//! coordinator (`--no-adapter`).

#![allow(clippy::unwrap_used, reason = "test helpers panic on failure")]

use std::collections::HashMap;
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::time::Duration;

use futures::{SinkExt, StreamExt};
use serde_json::{Value as Json, json};
use tokio_tungstenite::tungstenite::Message;

const DB: &str = r#"{"id":1,"type":"Coordinator","ieeeAddr":"0x00124b00aaaaaaaa","nwkAddr":0,"epList":[1],"endpoints":{"1":{"profId":260,"epId":1,"devId":5,"inClusterList":[],"outClusterList":[],"clusters":{},"binds":[],"configuredReportings":[],"meta":{}}},"interviewCompleted":true,"interviewState":"SUCCESSFUL","meta":{}}
{"id":2,"type":"Router","ieeeAddr":"0x54ef441000111111","nwkAddr":4660,"manufId":4447,"manufName":"LUMI","powerSource":"Mains (single phase)","modelId":"lumi.plug.maeu01","epList":[1,21],"endpoints":{"1":{"profId":260,"epId":1,"devId":81,"inClusterList":[0,2,3,4,5,6,9,1794,2820],"outClusterList":[10,25],"clusters":{},"binds":[{"cluster":6,"type":"endpoint","deviceIeeeAddress":"0x00124b00aaaaaaaa","endpointID":1}],"configuredReportings":[{"cluster":6,"attrId":0,"minRepIntval":0,"maxRepIntval":3600,"repChange":0}],"meta":{}},"21":{"profId":260,"epId":21,"devId":9,"inClusterList":[12],"outClusterList":[],"clusters":{},"binds":[],"configuredReportings":[],"meta":{}}},"interviewCompleted":true,"interviewState":"SUCCESSFUL","meta":{"configured":1},"lastSeen":1700000000000}
{"id":3,"type":"EndDevice","ieeeAddr":"0x00124b0022222222","nwkAddr":22136,"manufId":4742,"manufName":"eWeLink","powerSource":"Battery","modelId":"DS01","epList":[1],"endpoints":{"1":{"profId":260,"epId":1,"devId":1026,"inClusterList":[0,3,1280,1],"outClusterList":[3],"clusters":{},"binds":[],"configuredReportings":[],"meta":{}}},"interviewCompleted":true,"interviewState":"SUCCESSFUL","meta":{"configured":1},"lastSeen":1700000000000}"#;

struct Server(Child);

impl Drop for Server {
    fn drop(&mut self) {
        let _ = self.0.kill();
    }
}

fn free_port() -> u16 {
    std::net::TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap()
        .port()
}

fn start(dir: &Path, port: u16, extra_config: &str) -> Server {
    std::fs::create_dir_all(dir).unwrap();
    std::fs::write(
        dir.join("configuration.yaml"),
        format!(
            "mqtt:\n  enabled: false\nfrontend:\n  port: {port}\n  host: 127.0.0.1\n  auth_token: secret\nadvanced:\n  last_seen: epoch\n\
             devices:\n  '0x54ef441000111111':\n    friendly_name: plug\n  '0x00124b0022222222':\n    friendly_name: door\n{extra_config}"
        ),
    )
    .unwrap();
    std::fs::write(dir.join("database.db"), DB).unwrap();
    std::fs::write(
        dir.join("state.json"),
        r#"{"0x00124b0022222222":{"contact":true,"battery":100}}"#,
    )
    .unwrap();
    let child = Command::new(env!("CARGO_BIN_EXE_zigbee2mqtt-rs"))
        .args([
            "--data",
            dir.to_str().unwrap(),
            "--devices",
            concat!(env!("CARGO_MANIFEST_DIR"), "/devices"),
            "--no-adapter",
        ])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    Server(child)
}

type Ws =
    tokio_tungstenite::WebSocketStream<tokio_tungstenite::MaybeTlsStream<tokio::net::TcpStream>>;

async fn connect(url: &str) -> Ws {
    for _ in 0..100 {
        if let Ok((ws, _)) = tokio_tungstenite::connect_async(url).await {
            return ws;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    panic!("could not connect to {url}");
}

async fn next(ws: &mut Ws) -> Option<(String, Json)> {
    loop {
        match tokio::time::timeout(Duration::from_secs(2), ws.next()).await {
            Ok(Some(Ok(Message::Text(t)))) => {
                let v: Json = serde_json::from_str(&t).unwrap();
                return Some((
                    v["topic"].as_str().unwrap().to_string(),
                    v["payload"].clone(),
                ));
            }
            Ok(Some(Ok(_))) => continue,
            _ => return None,
        }
    }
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
        std::fs::read_to_string(dir.join("configuration.yaml"))
            .unwrap()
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
    let message = log["message"].as_str().unwrap();
    assert!(
        message.contains("no coordinator adapter connected"),
        "{message}"
    );
}

#[tokio::test]
async fn availability_like_zigbee2mqtt() {
    let dir = std::env::temp_dir().join(format!("z2m-rs-availability-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let port = free_port();
    // the door (battery, passive) gets a huge timeout, the plug (mains, active) was last seen long ago
    let extra = "    availability:\n      timeout: 999999999\navailability: true\n";
    let _server = start(&dir, port, extra);
    let mut ws = connect(&format!("ws://127.0.0.1:{port}/api?token=secret")).await;
    let got = wait_all(
        &mut ws,
        &["door/availability", "plug/availability", "bridge/info"],
    )
    .await;
    assert_eq!(got["door/availability"], json!({"state": "online"}));
    assert_eq!(got["plug/availability"], json!({"state": "offline"}));
    // `availability: true` is reported with zigbee2mqtt's defaults
    assert_eq!(
        got["bridge/info"]["config"]["availability"],
        json!({"enabled": true, "active": {"timeout": 10.0, "max_jitter": 30000.0, "backoff": true, "pause_on_backoff_gt": 0.0}, "passive": {"timeout": 1500.0}})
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
