//! End to end: the real binary on a simulated coordinator (`crates/sim`, over TCP like a
//! network coordinator), driven through the WebSocket API as the web UI does. The devices
//! behind it join, act on commands, report, sleep, lose power and take updates.
//!
//! Everything runs on the real clock. Timing and retries are tested in-process on a paused one.

#![allow(clippy::unwrap_used, reason = "test helpers panic on failure")]

use std::path::{Path, PathBuf};
use std::time::Duration;

use futures::SinkExt;
use serde_json::{Value as Json, json};
use tokio::net::TcpListener;
use tokio_tungstenite::tungstenite::Message;
use zigbee_primitives::{Ieee, Key};
use zigbee_sim::{
    Addressing, Fault, SimConfig, SimDevice, SimFirmware, SimNcp, Simulator, TuyaValue,
};
use zigbee_zcl::{Value, attr, cluster_id};

mod common;
use common::{Server, Ws, connect, free_port, next_within};

const LIGHT: Ieee = Ieee(0x0012_4b00_0000_0001);
const PLUG: Ieee = Ieee(0x0012_4b00_0000_0002);
const REMOTE: Ieee = Ieee(0x0012_4b00_0000_0003);
const SENSOR: Ieee = Ieee(0x0012_4b00_0000_0004);
const VALVE: Ieee = Ieee(0x0012_4b00_0000_0005);

const ON_OFF: (u16, u16) = (cluster_id::ON_OFF, attr::on_off::ON_OFF);
const LEVEL: (u16, u16) = (
    cluster_id::LEVEL_CONTROL,
    attr::level_control::CURRENT_LEVEL,
);

/// How long a test waits for something that should happen.
const PATIENCE: Duration = Duration::from_secs(20);

/// The program on a simulated coordinator, and a client of its WebSocket API.
struct World {
    sim: Simulator,
    dir: PathBuf,
    url: String,
    server: Server,
    ws: Ws,
    /// Every message since the client connected, oldest first.
    log: Vec<(String, Json)>,
    transaction: u32,
}

/// Serves `sim` on a port of its own; a new connection replaces the one before.
async fn serve(sim: &Simulator) -> u16 {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    let sim = sim.clone();
    tokio::spawn(async move {
        while let Ok((stream, _)) = listener.accept().await {
            let _ = stream.set_nodelay(true);
            let sim = sim.clone();
            tokio::spawn(async move { sim.serve(stream).await });
        }
    });
    port
}

impl World {
    async fn new(name: &str, ncp: SimNcp, devices: Vec<SimDevice>) -> World {
        World::with(name, ncp, devices, "").await
    }

    /// `settings` are more lines of `configuration.yaml`.
    async fn with(name: &str, ncp: SimNcp, devices: Vec<SimDevice>, settings: &str) -> World {
        let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("simulated-{name}"));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let sim = Simulator::new(SimConfig {
            ncp,
            ieee: Ieee(0x0012_4b00_1122_3344),
            devices,
            join_delay: Duration::from_millis(50),
            reply_delay: Duration::from_millis(5),
            ..SimConfig::default()
        });
        let adapter = match ncp {
            SimNcp::Ezsp { .. } => "ember",
            SimNcp::Znp { .. } => "zstack",
            SimNcp::Deconz => "deconz",
        };
        let (serial, frontend) = (serve(&sim).await, free_port());
        let key = [7; 16].map(|b: u8| b.to_string()).join(", ");
        std::fs::write(
            dir.join("configuration.yaml"),
            format!(
                "mqtt:\n  enabled: false\nserial:\n  port: tcp://127.0.0.1:{serial}\n  adapter: {adapter}\n\
                 frontend:\n  port: {frontend}\n  host: 127.0.0.1\n\
                 advanced:\n  channel: 15\n  pan_id: 6754\n  network_key: [{key}]\n{settings}"
            ),
        )
        .unwrap();
        let server = common::spawn(&dir, &[], &[]);
        let url = format!("ws://127.0.0.1:{frontend}/api");
        let ws = connect(&url).await;
        World {
            sim,
            dir,
            url,
            server,
            ws,
            log: Vec::new(),
            transaction: 0,
        }
    }

    async fn publish(&mut self, topic: &str, payload: Json) {
        let message = json!({"topic": topic, "payload": payload});
        let message = Message::Text(message.to_string().into());
        self.ws.send(message).await.unwrap();
    }

    /// Waits until a message matches `wanted`, those since the client connected included.
    async fn until(&mut self, what: &str, wanted: impl Fn(&str, &Json) -> bool) -> Json {
        self.until_after(0, what, wanted).await
    }

    /// [`World::until`] without the first `seen` messages.
    async fn until_after(
        &mut self,
        seen: usize,
        what: &str,
        wanted: impl Fn(&str, &Json) -> bool,
    ) -> Json {
        let deadline = tokio::time::Instant::now() + PATIENCE;
        let mut at = seen;
        loop {
            while let Some((topic, payload)) = self.log.get(at) {
                if wanted(topic, payload) {
                    return payload.clone();
                }
                at += 1;
            }
            let left = deadline.saturating_duration_since(tokio::time::Instant::now());
            match next_within(&mut self.ws, left).await {
                Some(message) => self.log.push(message),
                None => {
                    let last = &self.log[self.log.len().saturating_sub(25)..];
                    let brief = last.iter().map(|(t, p)| {
                        let p: String = p.to_string().chars().take(200).collect();
                        format!("{t}: {p}\n")
                    });
                    panic!(
                        "{what}: nothing after {PATIENCE:?}\n{}",
                        brief.collect::<String>()
                    );
                }
            }
        }
    }

    /// The answer to a bridge request, whatever it is.
    async fn ask(&mut self, name: &str, mut payload: Json) -> Json {
        self.transaction += 1;
        let transaction = json!(self.transaction);
        payload["transaction"] = transaction.clone();
        self.publish(&format!("bridge/request/{name}"), payload)
            .await;
        let topic = format!("bridge/response/{name}");
        self.until(&topic, |t, p| t == topic && p["transaction"] == transaction)
            .await
    }

    /// A bridge request that succeeds.
    async fn request(&mut self, name: &str, payload: Json) -> Json {
        let response = self.ask(name, payload).await;
        assert_eq!(response["status"], "ok", "{name}: {response}");
        response["data"].clone()
    }

    /// Publishes to `topic` and waits for a state of `name` in which `key` has the value.
    async fn set(&mut self, name: &str, payload: Json, (key, value): (&str, Json)) -> Json {
        let seen = self.log.len();
        self.publish(&format!("{name}/set"), payload).await;
        let what = format!("{name} with {key} {value}");
        self.until_after(seen, &what, |t, p| t == name && p[key] == value)
            .await
    }

    /// Opens the network, waits for the interviews and gives the devices their names.
    async fn pair(&mut self, devices: &[(Ieee, &str)]) {
        self.request("permit_join", json!({"time": 60})).await;
        for (ieee, name) in devices {
            let ieee = address(*ieee);
            let interviewed = |t: &str, p: &Json| {
                t == "bridge/event"
                    && p["type"] == "device_interview"
                    && p["data"]["ieee_address"] == *ieee
                    && p["data"]["status"] == "successful"
            };
            self.until(&format!("interview of {name}"), interviewed)
                .await;
            let configured = |t: &str, p: &Json| {
                t == "bridge/logging"
                    && p["message"]
                        .as_str()
                        .is_some_and(|m| m.contains(&format!("Successfully configured '{ieee}'")))
            };
            self.until(&format!("configure of {name}"), configured)
                .await;
            let rename = json!({"from": ieee, "to": name});
            self.request("device/rename", rename).await;
        }
        self.request("permit_join", json!({"time": 0})).await;
    }

    /// Waits until the attribute of endpoint 1 has the value.
    async fn attribute(&self, ieee: Ieee, (cluster, id): (u16, u16), value: Value) {
        let what = || self.sim.attribute(ieee, 1, cluster, id);
        self.happens(&format!("{cluster:#x}/{id:#x} = {value:?}"), || {
            what() == Some(value.clone())
        })
        .await;
    }

    async fn happens(&self, what: &str, mut it: impl FnMut() -> bool) {
        let deadline = tokio::time::Instant::now() + PATIENCE;
        while !it() {
            let late = tokio::time::Instant::now() > deadline;
            assert!(!late, "{what}: not after {PATIENCE:?}");
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    }

    /// Waits until the program ended by itself; whether it did so without an error.
    async fn exited(&mut self) -> bool {
        let deadline = tokio::time::Instant::now() + PATIENCE;
        loop {
            if let Some(status) = self.server.0.try_wait().unwrap() {
                return status.success();
            }
            assert!(tokio::time::Instant::now() < deadline, "still running");
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    }

    /// Asks the program to stop and waits until it did.
    async fn stop(&mut self) {
        let pid = self.server.0.id().to_string();
        let kill = std::process::Command::new("kill").arg(&pid).status();
        assert!(kill.unwrap().success());
        assert!(self.exited().await, "stopped without an error");
    }

    /// Starts the program again on the same data directory.
    async fn start_again(&mut self) {
        self.server = common::spawn(&self.dir, &[], &[]);
        self.ws = connect(&self.url).await;
        self.log.clear();
    }
}

fn address(ieee: Ieee) -> String {
    format!("0x{:016x}", ieee.0)
}

/// A lamp joins, is interviewed and configured, obeys, reports a change made at the lamp and
/// is removed.
async fn pair_and_control(name: &str, ncp: SimNcp) {
    let mut w = World::new(name, ncp, vec![SimDevice::light(LIGHT)]).await;
    w.pair(&[(LIGHT, "lamp")]).await;
    // a generated definition doesn't make a lamp report
    let bind = json!({"from": "lamp", "to": "Coordinator", "clusters": ["genOnOff"]});
    w.request("device/bind", bind).await;
    let reporting = json!({
        "id": "lamp", "endpoint": 1, "cluster": "genOnOff", "attribute": "onOff",
        "minimum_report_interval": 0, "maximum_report_interval": 3600, "reportable_change": 0,
    });
    w.request("device/reporting/configure", reporting).await;
    let snapshot = w.sim.snapshot();
    assert_eq!(snapshot.bindings, [(LIGHT, 1, ON_OFF.0)]);
    assert_eq!(snapshot.reporting, [(LIGHT, 1, ON_OFF.0, ON_OFF.1)]);
    let read = json!({
        "id": "lamp", "endpoint": 1, "cluster": "genOnOff", "configs": [{"attribute": "onOff"}],
    });
    let read = w.request("device/reporting/read", read).await;
    let config = &read["configs"][0];
    assert_eq!(
        (&config["minRepIntval"], &config["maxRepIntval"]),
        (&json!(0), &json!(3600)),
        "{read}"
    );

    w.set(
        "lamp",
        json!({"state": "ON", "brightness": 100}),
        ("brightness", json!(100)),
    )
    .await;
    w.attribute(LIGHT, LEVEL, Value::u8(100)).await;
    w.attribute(LIGHT, ON_OFF, Value::bool(true)).await;

    // somebody switches the lamp at the lamp
    let seen = w.log.len();
    let off = Value::bool(false);
    assert_eq!(w.sim.set_attribute(LIGHT, 1, ON_OFF.0, ON_OFF.1, off), 1);
    let state = |t: &str, p: &Json| t == "lamp" && p["state"] == "OFF";
    w.until_after(seen, "the lamp's report", state).await;

    w.request("device/remove", json!({"id": "lamp"})).await;
    w.happens("the lamp left", || w.sim.snapshot().joined.is_empty())
        .await;
    let devices = w.until("device list", |t, p| {
        t == "bridge/devices" && p.as_array().is_some_and(|d| d.len() == 1)
    });
    assert_eq!(devices.await[0]["type"], "Coordinator");
}

#[tokio::test]
async fn a_lamp_on_emberznet() {
    pair_and_control("ember", SimNcp::Ezsp { protocol: 13 }).await;
}

/// EZSP 14 (EmberZNet 8) changed the encoding of many commands.
#[tokio::test]
async fn a_lamp_on_emberznet_8() {
    pair_and_control("ember-8", SimNcp::Ezsp { protocol: 14 }).await;
}

#[tokio::test]
async fn a_lamp_on_zstack() {
    pair_and_control("zstack", SimNcp::Znp { product: 1 }).await;
}

#[tokio::test]
async fn a_lamp_on_deconz() {
    pair_and_control("deconz", SimNcp::Deconz).await;
}

/// A group with two members takes one frame; a button's presses reach the program, and once it
/// is bound to the group, the members as well.
#[tokio::test]
async fn groups_and_bindings() {
    const TOGGLE: u8 = 0x02;
    let ncp = SimNcp::Ezsp { protocol: 13 };
    let button = SimDevice::remote(REMOTE).named("eWeLink", "WB01");
    let devices = vec![SimDevice::light(LIGHT), SimDevice::plug(PLUG), button];
    let mut w = World::new("groups", ncp, devices).await;
    w.pair(&[(LIGHT, "lamp"), (PLUG, "plug"), (REMOTE, "button")])
        .await;

    let group = w
        .request("group/add", json!({"friendly_name": "all"}))
        .await;
    let id = u16::try_from(group["id"].as_u64().unwrap()).unwrap();
    for device in ["lamp", "plug"] {
        let member = json!({"group": "all", "device": device});
        w.request("group/members/add", member).await;
    }
    assert_eq!(w.sim.snapshot().groups, [(LIGHT, 1, id), (PLUG, 1, id)]);

    w.set("all", json!({"state": "ON"}), ("state", json!("ON")))
        .await;
    w.attribute(LIGHT, ON_OFF, Value::bool(true)).await;
    w.attribute(PLUG, ON_OFF, Value::bool(true)).await;
    let sent = w.sim.snapshot().multicasts;
    let to_group = sent
        .iter()
        .filter(|(to, out)| *to == Addressing::Group(id) && out.cluster == ON_OFF.0);
    assert_eq!(to_group.count(), 1);

    let single = |t: &str, p: &Json| t == "button" && p["action"] == "single";
    let seen = w.log.len();
    w.sim.send_command(REMOTE, 1, ON_OFF.0, TOGGLE, Vec::new());
    w.until_after(seen, "the press", single).await;
    w.attribute(PLUG, ON_OFF, Value::bool(true)).await;

    let bind = json!({"from": "button", "to": "all", "clusters": ["genOnOff"]});
    w.request("device/bind", bind.clone()).await;
    let seen = w.log.len();
    w.sim.send_command(REMOTE, 1, ON_OFF.0, TOGGLE, Vec::new());
    w.attribute(LIGHT, ON_OFF, Value::bool(false)).await;
    w.attribute(PLUG, ON_OFF, Value::bool(false)).await;
    let off = |t: &str, p: &Json| t == "plug" && p["state"] == "OFF";
    w.until_after(seen, "the plug's report", off).await;

    w.request("device/unbind", bind).await;
    let member = json!({"group": "all", "device": "plug"});
    w.request("group/members/remove", member).await;
    assert_eq!(w.sim.snapshot().groups, [(LIGHT, 1, id)]);
}

/// A sensor's reports, a contact's alarms, and a Tuya valve's datapoints.
#[tokio::test]
async fn sensors_and_tuya_datapoints() {
    const CONTACT: Ieee = Ieee(0x0012_4b00_0000_0006);
    const ALARM_1: u16 = 0x0001;
    const STATE: u8 = 2;
    const TARGET: u8 = 104;
    let valve = [
        (STATE, TuyaValue::Bool(false)),
        (TARGET, TuyaValue::Number(0)),
    ];
    let devices = vec![
        SimDevice::temperature_humidity_sensor(SENSOR).named("eWeLink", "TH01"),
        SimDevice::contact_sensor(CONTACT).named("eWeLink", "DS01"),
        SimDevice::tuya(VALVE, "_TZE204_7ytb3h8u", valve),
    ];
    let mut w = World::new("sensors", SimNcp::Znp { product: 1 }, devices).await;
    w.pair(&[(SENSOR, "air"), (CONTACT, "door"), (VALVE, "valve")])
        .await;

    let measured = attr::temperature_measurement::MEASURED_VALUE;
    let cluster = cluster_id::TEMPERATURE_MEASUREMENT;
    (w.sim).set_attribute(SENSOR, 1, cluster, measured, Value::i16(2137));
    w.until("the temperature", |t, p| {
        t == "air" && p["temperature"] == 21.37
    })
    .await;

    for (status, contact) in [(ALARM_1, false), (0, true)] {
        let seen = w.log.len();
        assert!(w.sim.set_zone_status(CONTACT, status), "enrolled");
        w.until_after(seen, "the door", |t, p| {
            t == "door" && p["contact"] == contact
        })
        .await;
    }

    w.set("valve", json!({"state": "ON"}), ("state", json!("ON")))
        .await;
    assert_eq!(w.sim.datapoint(VALVE, STATE), Some(TuyaValue::Bool(true)));
    let seen = w.log.len();
    w.sim.set_datapoint(VALVE, TARGET, TuyaValue::Number(300));
    w.until_after(seen, "the datapoint", |t, p| {
        t == "valve" && p["irrigation_target"] == 300
    })
    .await;
}

/// A command for a sleeping device waits until it wakes up and checks in (zigbee-herdsman's
/// pending queue); a command that fails is reported like zigbee2mqtt does.
#[tokio::test]
async fn a_sleeping_device_gets_its_command_when_it_wakes() {
    let ncp = SimNcp::Znp { product: 1 };
    let mut w = World::new("sleepy", ncp, vec![SimDevice::thermostat(VALVE)]).await;
    w.pair(&[(VALVE, "trv")]).await;
    let setpoint = (
        cluster_id::THERMOSTAT,
        attr::thermostat::OCCUPIED_HEATING_SETPOINT,
    );
    let write = |v: i16| json!({"write": {"cluster": "hvacThermostat", "payload": {"occupiedHeatingSetpoint": v}}});
    w.publish("trv/set", write(2150)).await;
    w.attribute(VALVE, setpoint, Value::i16(2150)).await;

    const READ_ONLY: u8 = 0x88;
    let seen = w.log.len();
    w.sim.inject(Fault::Status(READ_ONLY).to(VALVE));
    w.publish("trv/set", write(2200)).await;
    let refused = |t: &str, p: &Json| {
        t == "bridge/logging"
            && p["level"] == "error"
            && p["message"].as_str().is_some_and(|m| {
                m.contains("Publish 'set' 'write' to 'trv' failed") && m.contains("READ_ONLY")
            })
    };
    w.until_after(seen, "the failure", refused).await;

    w.sim.sleep(VALVE);
    w.publish("trv/set", write(2300)).await;
    // not enough for the parent to give the frame up, so nothing is sent again meanwhile
    tokio::time::sleep(Duration::from_millis(300)).await;
    let now = w.sim.attribute(VALVE, 1, setpoint.0, setpoint.1);
    assert_eq!(now, Some(Value::i16(2150)));
    w.sim.wake(VALVE);
    w.attribute(VALVE, setpoint, Value::i16(2300)).await;
}

/// A plug without power is pinged and found offline; its announcement brings it back. What each
/// coordinator does about an unanswered request is tested in `crates/zigbee/src/request/link/`.
#[tokio::test]
async fn availability_follows_the_device() {
    // 0.005 minutes, as a device option: the schema refuses less than a minute for the
    // `availability` section, not for a device
    let settings = "availability:\n  enabled: true\ndevices:\n  '0x00124b0000000002':\n    \
                    friendly_name: '0x00124b0000000002'\n    availability:\n      timeout: 0.005\n      \
                    max_jitter: 0\n      backoff: false\n";
    let ncp = SimNcp::Ezsp { protocol: 13 };
    let plug = vec![SimDevice::plug(PLUG)];
    let mut w = World::with("availability", ncp, plug, settings).await;
    w.pair(&[(PLUG, "plug")]).await;
    let is = |state: &'static str| {
        move |t: &str, p: &Json| t == "plug/availability" && p["state"] == state
    };
    w.until("online", is("online")).await;
    let seen = w.log.len();
    w.sim.power_off(PLUG);
    w.until_after(seen, "offline", is("offline")).await;
    let seen = w.log.len();
    w.sim.power_on(PLUG);
    w.until_after(seen, "online again", is("online")).await;
}

/// The map of a scanned network: who hears whom, and the routes. The scan's pacing and failed
/// tables are tested in `crates/zigbee/src/network_scan.rs`, the text formats in
/// `crates/api/src/networkmap/`.
#[tokio::test]
async fn the_network_map_has_the_links_and_routes() {
    let devices = vec![
        SimDevice::plug(PLUG),
        SimDevice::temperature_humidity_sensor(SENSOR),
    ];
    let ncp = SimNcp::Znp { product: 1 };
    let mut w = World::new("map", ncp, devices).await;
    w.pair(&[(PLUG, "plug"), (SENSOR, "air")]).await;
    let map = json!({"type": "raw", "routes": true});
    let map = w.request("networkmap", map).await;
    assert_eq!(
        (&map["type"], &map["routes"]),
        (&json!("raw"), &json!(true))
    );
    let nodes = map["value"]["nodes"].as_array().unwrap();
    let names: Vec<_> = (nodes.iter())
        .map(|n| {
            (
                n["friendlyName"].as_str().unwrap(),
                n["type"].as_str().unwrap(),
            )
        })
        .collect();
    assert_eq!(
        names,
        [
            ("Coordinator", "Coordinator"),
            ("plug", "Router"),
            ("air", "EndDevice")
        ]
    );
    // scanned without a failure; an end device isn't scanned
    assert_eq!(
        (&nodes[0]["failed"], &nodes[1]["failed"]),
        (&json!([]), &json!([]))
    );
    assert!(nodes[2].get("failed").is_none());
    let links = map["value"]["links"].as_array().unwrap();
    let link = |from: &Json, to: &Json| {
        (links.iter())
            .find(|l| l["source"]["ieeeAddr"] == *from && l["target"]["ieeeAddr"] == *to)
            .unwrap_or_else(|| panic!("{from} -> {to} in {map}"))
    };
    let coordinator = &nodes[0]["ieeeAddr"];
    link(&json!(address(SENSOR)), coordinator);
    link(&json!(address(PLUG)), coordinator);
    // the plug's own table: its way to the coordinator
    let from_plug = link(coordinator, &json!(address(PLUG)));
    assert_eq!(from_plug["routes"][0]["status"], "ACTIVE", "{map}");
}

/// The network survives a restart of the program: the device obeys without joining again,
/// also when it came back with another network address meanwhile.
#[tokio::test]
async fn a_restart_keeps_the_network() {
    let ncp = SimNcp::Ezsp { protocol: 13 };
    let mut w = World::new("restart", ncp, vec![SimDevice::plug(PLUG)]).await;
    w.pair(&[(PLUG, "plug")]).await;
    w.set("plug", json!({"state": "ON"}), ("state", json!("ON")))
        .await;
    let before = w.sim.snapshot().network.unwrap();

    w.stop().await;
    w.start_again().await;

    let after = w.sim.snapshot().network.unwrap();
    assert_eq!(after.network_key, before.network_key);
    assert_eq!(after.pan_id, before.pan_id);
    assert!(after.frame_counter >= before.frame_counter);
    let state = w.until("the kept state", |t, _| t == "plug").await;
    assert_eq!(state["state"], "ON");
    w.set("plug", json!({"state": "OFF"}), ("state", json!("OFF")))
        .await;
    w.attribute(PLUG, ON_OFF, Value::bool(false)).await;

    let joined = w.sim.snapshot().joined;
    w.sim.rejoin(PLUG);
    assert_ne!(w.sim.snapshot().joined, joined);
    w.until("the announcement", |t, p| {
        t == "bridge/event" && p["type"] == "device_announce"
    })
    .await;
    w.set("plug", json!({"state": "ON"}), ("state", json!("ON")))
        .await;
    w.attribute(PLUG, ON_OFF, Value::bool(true)).await;

    // the stick is pulled out: the program ends with an error, for its supervisor
    w.sim.disconnect();
    assert!(!w.exited().await, "ended with an error");
}

/// Another network key in `configuration.yaml` makes a new network (zigbee-herdsman's start result
/// `reset`): the old database is kept as `database.db.backup`, nothing of it stays in the new one,
/// and the coordinator backup is the new network's. A device paired again gets its name back,
/// which is in `configuration.yaml`.
#[tokio::test]
async fn another_network_key_starts_an_empty_network() {
    let ncp = SimNcp::Ezsp { protocol: 13 };
    let mut w = World::new("reset", ncp, vec![SimDevice::plug(PLUG)]).await;
    w.pair(&[(PLUG, "plug")]).await;
    w.request("group/add", json!({"friendly_name": "all"}))
        .await;
    let member = json!({"group": "all", "device": "plug"});
    w.request("group/members/add", member).await;
    w.stop().await;

    let file = |name: &str| std::fs::read_to_string(w.dir.join(name)).unwrap();
    let old_database = file("database.db");
    // the device and its group membership
    assert_eq!(old_database.matches(&address(PLUG)).count(), 2);
    let config = file("configuration.yaml").replace("- 7\n", "- 9\n");
    std::fs::write(w.dir.join("configuration.yaml"), config).unwrap();
    w.start_again().await;

    let network = w.sim.snapshot().network.unwrap();
    assert_eq!(network.network_key, Key([9; 16]));
    let devices = w.until("the devices", |t, _| t == "bridge/devices").await;
    let types: Vec<&Json> = (devices.as_array().unwrap().iter())
        .map(|d| &d["type"])
        .collect();
    assert_eq!(types, ["Coordinator"]);
    let file = |name: &str| std::fs::read_to_string(w.dir.join(name)).unwrap();
    assert_eq!(file("database.db.backup"), old_database);
    w.happens("the old devices left the database", || {
        !file("database.db").contains(&address(PLUG))
    })
    .await;
    let backup: Json = serde_json::from_str(&file("coordinator_backup.json")).unwrap();
    assert_eq!(backup["network_key"]["key"], "09".repeat(16));

    w.request("permit_join", json!({"time": 60})).await;
    w.until("the interview", |t, p| {
        t == "bridge/event"
            && p["type"] == "device_interview"
            && p["data"]["friendly_name"] == "plug"
            && p["data"]["status"] == "successful"
    })
    .await;
    w.set("plug", json!({"state": "ON"}), ("state", json!("ON")))
        .await;
    w.attribute(PLUG, ON_OFF, Value::bool(true)).await;
}

/// A device finds an update in the user's own index. The update itself is tested in
/// `crates/api/src/requests/ota_sim_tests/`.
#[tokio::test]
async fn a_device_finds_its_update() {
    let mut relay = SimDevice::plug(PLUG).named("SONOFF", "ZBMINIR2");
    relay.manufacturer_code = 0x1286;
    // its definition reads the mode of the external trigger
    let endpoint = relay.endpoints.remove(0);
    let endpoint = endpoint.server(0xfc11, [(0x0016, Value::u8(0))]);
    relay.endpoints.push(endpoint);
    relay.firmware = Some(SimFirmware {
        image_type: 8199,
        file_version: 0x1000,
        image: Vec::new(),
        reject_next: None,
    });
    let settings = "ota:\n  zigbee_ota_override_index_location: index.json\n";
    let ncp = SimNcp::Ezsp { protocol: 13 };
    let mut w = World::with("ota", ncp, vec![relay], settings).await;
    let index = json!([{
        "url": "relay.ota", "fileVersion": 0x2000, "imageType": 8199, "manufacturerCode": 0x1286,
    }]);
    std::fs::write(w.dir.join("index.json"), index.to_string()).unwrap();
    w.pair(&[(PLUG, "relay")]).await;

    let id = json!({"id": "relay"});
    let found = w.request("device/ota_update/check", id).await;
    assert_eq!(found["update_available"], true, "{found}");
}
