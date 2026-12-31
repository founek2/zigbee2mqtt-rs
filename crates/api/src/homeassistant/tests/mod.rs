use std::path::PathBuf;

use serde_json::{Map, Value as Json, json};

use super::*;
use crate::bus::Published;
use app::App;
use app::config::Config;
use app::test_support::{interviewed, on_adapter, spawn_extension};
use devices::Registry;
use model::database::Database;
use model::tasks::Tasks;
use protocol::types::Ieee;
use zigbee_primitives::Ieee as SimIeee;
use zigbee_sim::SimDevice;

const COORDINATOR: &str = "0x00124b0011223344";
const PLUG: &str = "0x00158d0001234567";

/// A device of these tests by its IEEE address.
fn ieee(addr: &str) -> Ieee {
    addr.parse().unwrap()
}

fn temp_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("z2m-rs-ha-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn network() -> NetworkInfo {
    NetworkInfo {
        pan_id: 0x1a62,
        extended_pan_id: "0xdddddddddddddddd".into(),
        channel: 11,
        ieee: ieee(COORDINATOR),
        firmware: "Z-Stack 3.x.0 20240710".into(),
        coordinator_type: "zStack3x0",
    }
}

/// A database line for an interviewed device.
fn record(ieee: &str, model_id: &str, manufacturer: &str) -> String {
    json!({
        "id": 2, "type": "Router", "ieeeAddr": ieee, "nwkAddr": 4660, "manufName": manufacturer,
        "powerSource": "Mains (single phase)", "modelId": model_id, "epList": [1],
        "endpoints": {"1": {"profId": 260, "epId": 1, "devId": 81, "inClusterList": [0, 6],
            "outClusterList": [25], "clusters": {}, "binds": [], "configuredReportings": [], "meta": {}}},
        "swBuildId": "0.0.1", "interviewCompleted": true, "interviewState": "SUCCESSFUL", "meta": {}
    })
    .to_string()
}

/// Short delays for the tests.
const TIMINGS: Timings = Timings {
    discover_wait: Duration::from_millis(100),
    online_republish_delay: Duration::from_millis(50),
    clear_wait: Duration::from_millis(10),
};

struct Setup {
    app: Arc<App>,
    bus: Arc<Bus>,
    published: broadcast::Receiver<Arc<Published>>,
    dir: PathBuf,
}

fn setup(name: &str, config: &str, records: &[String]) -> Setup {
    setup_with_bus(name, config, records, Bus::new())
}

/// An application on a simulated Z-Stack coordinator with `plugs`, both interviewed.
async fn setup_on_sim(name: &str, config: &str, plugs: &[&str]) -> Setup {
    use adapter::test_support::znp;
    let dir = temp_dir(name);
    std::fs::write(dir.join("configuration.yaml"), config).unwrap();
    let plug = |p: &&str| SimDevice::plug(SimIeee(ieee(p).0));
    let sim = znp::simulator(plugs.iter().map(plug).collect());
    let backup = dir.join("coordinator_backup.json");
    let (adapter, events) = znp::start(&sim, znp::network(), &backup).await;
    let app = on_adapter(Box::new(adapter), events, &dir);
    app.zigbee().permit_join(60, None).await.unwrap();
    for plug in plugs {
        interviewed(&app, ieee(plug)).await;
    }
    let bus = Arc::new(Bus::new());
    let published = bus.subscribe();
    Setup {
        app,
        bus,
        published,
        dir,
    }
}

fn setup_with_bus(name: &str, config: &str, records: &[String], bus: Bus) -> Setup {
    let dir = temp_dir(name);
    std::fs::write(dir.join("configuration.yaml"), config).unwrap();
    std::fs::write(dir.join("database.db"), records.join("\n")).unwrap();
    let registry = Registry::bundled_for_tests();
    let cfg = Config::load(&dir.join("configuration.yaml")).unwrap();
    let db = Database::load(&dir.join("database.db")).unwrap();
    let app = App::new(None, network(), registry, cfg, db, &dir, Tasks::new());
    let bus = Arc::new(bus);
    let published = bus.subscribe();
    Setup {
        app,
        bus,
        published,
        dir,
    }
}

impl Setup {
    fn spawn(&self) {
        let options = self.app.read(|v| Options {
            timings: TIMINGS,
            ..Options::from_settings(v.config.settings(), "2.14.4")
        });
        let ha = HomeAssistant::new(self.bus.clone(), options, &network()).expect("enabled");
        spawn_extension(&self.app, ha);
    }

    /// Everything published so far: (topic, payload, retain, external).
    fn drain(&mut self) -> Vec<Arc<Published>> {
        let mut out = vec![];
        loop {
            match self.published.try_recv() {
                Ok(p) => out.push(p),
                Err(broadcast::error::TryRecvError::Lagged(n)) => {
                    panic!("{n} messages lost: raise the bus capacity")
                }
                Err(_) => return out,
            }
        }
    }

    fn external(&mut self) -> Vec<(String, String)> {
        self.drain()
            .into_iter()
            .filter(|p| p.is_external())
            .map(|p| (p.topic.clone(), p.payload.to_string()))
            .collect()
    }
}

async fn wait() {
    tokio::time::sleep(TIMINGS.discover_wait + Duration::from_millis(100)).await;
}

fn find(published: &[(String, String)], topic: &str) -> Option<Json> {
    published
        .iter()
        .rev()
        .find(|(t, _)| t == topic)
        .map(|(_, p)| serde_json::from_str(p).unwrap_or(Json::Null))
}

const SP_EUC01: &str = "lumi.plug.maeu01";

#[tokio::test]
async fn devices_and_bridge_are_discovered_after_the_wait() {
    let mut s = setup(
        "discover",
        "homeassistant:\n  enabled: true\nmqtt:\n  enabled: false\navailability:\n  enabled: true\nadvanced:\n  last_seen: ISO_8601\ndevices:\n  '0x00158d0001234567':\n    friendly_name: Living room plug\n",
        &[record(PLUG, SP_EUC01, "LUMI")],
    );
    s.spawn();
    assert!(
        s.external().is_empty(),
        "nothing is published while existing configs are read back"
    );
    assert!(s.bus.is_external_subscribed("homeassistant/status"));
    assert!(
        s.bus
            .is_external_subscribed("homeassistant/switch/x/y/config")
    );
    wait().await;
    assert!(
        !s.bus
            .is_external_subscribed("homeassistant/switch/x/y/config")
    );
    let published = s.external();

    // a switch with the full zigbee2mqtt topic handling
    let switch = find(
        &published,
        &format!("homeassistant/switch/{PLUG}/switch/config"),
    )
    .expect("switch discovered");
    assert_eq!(switch["name"], Json::Null);
    assert_eq!(switch["state_topic"], "zigbee2mqtt/Living room plug");
    assert_eq!(switch["command_topic"], "zigbee2mqtt/Living room plug/set");
    assert_eq!(switch["object_id"], "living_room_plug");
    assert_eq!(switch["default_entity_id"], "switch.living_room_plug");
    assert_eq!(switch["unique_id"], format!("{PLUG}_switch_zigbee2mqtt"));
    assert_eq!(switch["availability_mode"], "all");
    assert_eq!(
        switch["availability"],
        json!([
            {"topic": "zigbee2mqtt/bridge/state", "value_template": "{{ value_json.state }}"},
            {"topic": "zigbee2mqtt/Living room plug/availability", "value_template": "{{ value_json.state }}"},
        ])
    );
    assert_eq!(
        switch["device"],
        json!({
            "identifiers": [format!("zigbee2mqtt_{PLUG}")],
            "name": "Living room plug",
            "sw_version": "0.0.1",
            "model": "Smart plug EU",
            "model_id": "SP-EUC01",
            "manufacturer": "Aqara",
            "via_device": format!("zigbee2mqtt_bridge_{COORDINATOR}"),
        })
    );
    assert_eq!(
        switch["origin"],
        json!({"name": "Zigbee2MQTT", "sw": "2.14.4", "url": "https://www.zigbee2mqtt.io"})
    );
    for (component, object_id) in [
        ("sensor", "power"),
        ("sensor", "energy"),
        ("sensor", "linkquality"),
        ("sensor", "last_seen"),
    ] {
        assert!(
            find(
                &published,
                &format!("homeassistant/{component}/{PLUG}/{object_id}/config")
            )
            .is_some(),
            "{component}/{object_id}: {:?}",
            published.iter().map(|(t, _)| t).collect::<Vec<_>>()
        );
    }
    let last_seen = find(
        &published,
        &format!("homeassistant/sensor/{PLUG}/last_seen/config"),
    )
    .unwrap();
    assert_eq!(last_seen["device_class"], "timestamp");

    // the bridge
    let encoded = "1221051039810110150109113116116"; // char codes of "zigbee2mqtt"
    let permit = find(
        &published,
        &format!("homeassistant/switch/{encoded}_{COORDINATOR}/permit_join/config"),
    )
    .expect("bridge permit join");
    assert_eq!(permit["state_topic"], "zigbee2mqtt/bridge/info");
    assert_eq!(
        permit["command_topic"],
        "zigbee2mqtt/bridge/request/permit_join"
    );
    assert_eq!(
        permit["unique_id"],
        format!("bridge_{COORDINATOR}_permit_join_zigbee2mqtt")
    );
    assert_eq!(permit["object_id"], "zigbee2mqtt_bridge_permit_join");
    assert_eq!(permit["device"]["name"], "Zigbee2MQTT Bridge");
    assert_eq!(
        permit["device"]["hw_version"],
        "zStack3x0 Z-Stack 3.x.0 20240710"
    );
    assert!(permit["device"].get("via_device").is_none());
    let connection = find(
        &published,
        &format!("homeassistant/binary_sensor/{encoded}_{COORDINATOR}/connection_state/config"),
    )
    .unwrap();
    assert!(connection.get("availability").is_none(), "{connection}");
    assert_eq!(connection["state_topic"], "zigbee2mqtt/bridge/state");
}

#[tokio::test]
async fn retained_configs_are_kept_or_cleared_at_startup() {
    let mut s = setup(
        "startup",
        "homeassistant:\n  enabled: true\nmqtt:\n  enabled: false\n",
        &[record(PLUG, SP_EUC01, "LUMI")],
    );
    // a first run publishes everything
    s.spawn();
    wait().await;
    let first = s.external();
    let switch_topic = format!("homeassistant/switch/{PLUG}/switch/config");
    let switch = first
        .iter()
        .find(|(t, _)| *t == switch_topic)
        .unwrap()
        .1
        .clone();

    // second run: the broker hands back the switch config and a config of a removed entity
    let mut s2 = Setup {
        published: s.bus.subscribe(),
        ..s
    };
    s2.spawn();
    let stale = format!("homeassistant/sensor/{PLUG}/old_entity/config");
    let foreign = "homeassistant/sensor/other/thing/config";
    s2.bus.receive_external(&switch_topic, switch.clone());
    s2.bus.receive_external(
        &stale,
        json!({"availability": [{"topic": "zigbee2mqtt/bridge/state"}]}).to_string(),
    );
    s2.bus.receive_external(
        foreign,
        json!({"availability": [{"topic": "other/bridge/state"}]}).to_string(),
    );
    wait().await;
    let second = s2.external();
    assert!(
        second.contains(&(stale.clone(), String::new())),
        "outdated config cleared"
    );
    assert!(
        !second.iter().any(|(t, _)| t == foreign),
        "configs of other bridges are left alone"
    );
    assert!(
        !second.iter().any(|(t, _)| *t == switch_topic),
        "unchanged config not published again"
    );
    assert!(
        second.iter().any(|(t, _)| t.ends_with("/power/config")),
        "configs not read back are published"
    );
}

#[tokio::test]
async fn actions_become_device_triggers() {
    let mut s = setup(
        "trigger",
        "homeassistant:\n  enabled: true\nmqtt:\n  enabled: false\n",
        &[record(PLUG, SP_EUC01, "LUMI")],
    );
    s.spawn();
    wait().await;
    s.drain();
    let action = || Map::from_iter([("action".to_string(), json!("single"))]);
    s.app.publish_state(ieee(PLUG), action());
    tokio::time::sleep(Duration::from_millis(50)).await;
    let published = s.drain();
    let topic = format!("homeassistant/device_automation/{PLUG}/action_single/config");
    let trigger = published
        .iter()
        .find(|p| p.is_external() && p.topic == topic)
        .expect("trigger discovered");
    let trigger: Json = serde_json::from_str(&trigger.payload).unwrap();
    assert_eq!(trigger["automation_type"], "trigger");
    assert_eq!(
        (trigger["type"].as_str(), trigger["subtype"].as_str()),
        (Some("action"), Some("single"))
    );
    assert_eq!(trigger["topic"], format!("zigbee2mqtt/{PLUG}/action"));
    assert!(
        published.iter().any(|p| !p.is_external()
            && p.topic == format!("{PLUG}/action")
            && p.payload == "single"),
        "raw action republished"
    );
    // the same value again: no new discovery
    s.app.publish_state(ieee(PLUG), action());
    tokio::time::sleep(Duration::from_millis(50)).await;
    assert!(!s.drain().iter().any(|p| p.is_external()));
    assert!(
        !s.app.state(ieee(PLUG)).contains_key("action"),
        "actions are not cached"
    );
}

/// zigbee2mqtt `onPublishEntityState`: `<name>/action` is republished only with
/// `advanced.output: json`; with the other outputs the bridge publishes it as an attribute, and
/// a second message would fire each device trigger twice. The setting is read when the action
/// comes.
#[tokio::test]
async fn the_action_topic_is_republished_only_for_json_output() {
    let mut s = setup(
        "action-output",
        "homeassistant:\n  enabled: true\nmqtt:\n  enabled: false\nadvanced:\n  output: attribute_and_json\n",
        &[record(PLUG, SP_EUC01, "LUMI")],
    );
    s.spawn();
    wait().await;
    s.drain();
    for (output, expected) in [("attribute_and_json", 0), ("json", 1), ("attribute", 0)] {
        let options = Map::from_iter([("advanced".to_string(), json!({ "output": output }))]);
        s.app.apply_options(&options).await.unwrap();
        let action = Map::from_iter([("action".to_string(), json!("single"))]);
        s.app.publish_state(ieee(PLUG), action);
        tokio::time::sleep(Duration::from_millis(50)).await;
        let republished = (s.drain().iter())
            .filter(|p| !p.is_external() && p.topic == format!("{PLUG}/action"))
            .count();
        assert_eq!(republished, expected, "{output}");
    }
}

/// zigbee2mqtt runs `onPublishEntityState` only when the receive extension's throttled
/// `publish` happens: a device with `throttle` gets its derived topics (here `<name>/action`,
/// as `<name>/<endpoint>`) once per window, and at its end the state held back.
#[tokio::test(start_paused = true)]
async fn throttled_states_reach_home_assistant_once_per_window() {
    let mut s = setup(
        "throttle",
        &format!(
            "homeassistant:\n  enabled: true\nmqtt:\n  enabled: false\ndevices:\n  '{PLUG}':\n    throttle: 1\n"
        ),
        &[record(PLUG, SP_EUC01, "LUMI")],
    );
    s.spawn();
    wait().await;
    s.drain();
    let actions = |s: &mut Setup| -> Vec<String> {
        (s.drain().iter())
            .filter(|p| !p.is_external() && p.topic == format!("{PLUG}/action"))
            .map(|p| p.payload.to_string())
            .collect()
    };
    let action = |a: &str| Map::from_iter([("action".to_string(), json!(a))]);
    for a in ["single", "double", "triple"] {
        s.app.publish_received(ieee(PLUG), action(a));
    }
    tokio::time::sleep(Duration::from_millis(50)).await;
    assert_eq!(actions(&mut s), ["single"]);
    tokio::time::sleep(Duration::from_secs(2)).await;
    assert_eq!(
        actions(&mut s),
        ["triple"],
        "the latest at the window's end"
    );
    // not from a received message: never held back
    s.app.publish_state(ieee(PLUG), action("hold"));
    tokio::time::sleep(Duration::from_millis(50)).await;
    assert_eq!(actions(&mut s), ["hold"]);
    let _ = std::fs::remove_dir_all(&s.dir);
}

#[tokio::test]
async fn legacy_action_sensor_resets_the_action() {
    let mut s = setup(
        "legacy",
        "homeassistant:\n  legacy_action_sensor: true\nmqtt:\n  enabled: false\n",
        &[record(PLUG, SP_EUC01, "LUMI")],
    );
    s.spawn();
    wait().await;
    s.drain();
    let mut events = s.app.subscribe("test");
    s.app.publish_state(
        ieee(PLUG),
        Map::from_iter([("action".to_string(), json!("double"))]),
    );
    tokio::time::sleep(Duration::from_millis(50)).await;
    let mut actions = vec![];
    while let Ok(e) = events.try_recv() {
        if let Event::App(AppEvent::StateChanged { state, .. }) = e {
            actions.push(state.get("action").cloned());
        }
    }
    assert_eq!(actions, vec![Some(json!("double")), Some(json!(""))]);
}

#[tokio::test]
async fn removed_devices_are_cleared_and_excluded_devices_skipped() {
    let other = "0x00158d0009999999";
    let mut s = setup(
        "remove",
        &format!(
            "homeassistant:\n  enabled: true\nmqtt:\n  enabled: false\ndevices:\n  '{other}':\n    friendly_name: hidden\n    homeassistant: false\n"
        ),
        &[
            record(PLUG, SP_EUC01, "LUMI"),
            record(other, SP_EUC01, "LUMI"),
        ],
    );
    s.spawn();
    wait().await;
    let published = s.external();
    assert!(published.iter().any(|(t, _)| t.contains(PLUG)));
    assert!(
        !published.iter().any(|(t, _)| t.contains(other)),
        "homeassistant: false excludes the device"
    );
    let force = app::RemoveDevice {
        force: true,
        ..Default::default()
    };
    s.app.remove_device(ieee(PLUG), force).await.unwrap();
    tokio::time::sleep(Duration::from_millis(50)).await;
    let cleared = s.external();
    assert!(!cleared.is_empty());
    assert!(
        cleared
            .iter()
            .all(|(t, p)| t.contains(PLUG) && p.is_empty()),
        "{cleared:?}"
    );
}

#[tokio::test]
async fn home_assistant_coming_online_republishes_states() {
    let mut s = setup(
        "online",
        "homeassistant:\n  enabled: true\nmqtt:\n  enabled: false\n",
        &[record(PLUG, SP_EUC01, "LUMI")],
    );
    s.app.publish_state(
        ieee(PLUG),
        Map::from_iter([("state".to_string(), json!("ON"))]),
    );
    let mut events = s.app.subscribe("test");
    s.spawn();
    wait().await;
    s.drain();
    while events.try_recv().is_ok() {}
    s.bus
        .receive_external("homeassistant/status", "online".into());
    tokio::time::sleep(TIMINGS.online_republish_delay + Duration::from_millis(100)).await;
    let bridge_state = s
        .drain()
        .into_iter()
        .find(|p| p.topic == "bridge/state")
        .expect("bridge state republished");
    assert_eq!((bridge_state.retain, bridge_state.qos), (true, 1));
    let mut republished = false;
    while let Ok(e) = events.try_recv() {
        if let Event::App(AppEvent::StateChanged { ieee, state, .. }) = e {
            republished |= ieee.to_string() == PLUG && state["state"] == "ON";
        }
    }
    assert!(republished, "cached state republished");
}

#[tokio::test]
async fn rename_with_homeassistant_rename_clears_first() {
    let mut s = setup(
        "rename",
        "homeassistant:\n  enabled: true\nmqtt:\n  enabled: false\n",
        &[record(PLUG, SP_EUC01, "LUMI")],
    );
    s.spawn();
    wait().await;
    s.drain();
    s.app.rename_device(ieee(PLUG), "kitchen", true).unwrap();
    tokio::time::sleep(TIMINGS.clear_wait + Duration::from_millis(100)).await;
    let published = s.external();
    let topic = format!("homeassistant/switch/{PLUG}/switch/config");
    let cleared = published
        .iter()
        .position(|(t, p)| *t == topic && p.is_empty());
    let republished = published
        .iter()
        .position(|(t, p)| *t == topic && !p.is_empty());
    assert!(
        cleared.is_some() && republished.is_some() && cleared < republished,
        "{published:?}"
    );
    let switch = find(&published, &topic).unwrap();
    assert_eq!(switch["state_topic"], "zigbee2mqtt/kitchen");
    assert_eq!(switch["object_id"], "kitchen");
}

#[tokio::test]
async fn scenes_are_discovered_and_rediscovered_when_changed() {
    let mut plug: Json = serde_json::from_str(&record(PLUG, SP_EUC01, "LUMI")).unwrap();
    plug["endpoints"]["1"]["meta"] =
        json!({"scenes": {"5_0": {"name": "Movie  Night", "state": {}}, "1_3": {"state": {}}}});
    let mut s = setup(
        "scenes",
        "homeassistant:\n  enabled: true\nmqtt:\n  enabled: false\n",
        &[plug.to_string()],
    );
    s.spawn();
    wait().await;
    let published = s.external();
    let topic = format!("homeassistant/scene/{PLUG}/scene_5/config");
    let scene = find(&published, &topic).expect("scene discovered");
    assert_eq!(scene["name"], "Movie  Night");
    assert_eq!(scene["payload_on"], r#"{ "scene_recall": 5 }"#);
    assert_eq!(scene["command_topic"], format!("zigbee2mqtt/{PLUG}/set"));
    // zigbee2mqtt drops the `scene_` of the object ID, then appends the postfix
    assert_eq!(scene["object_id"], format!("{PLUG}_5_movie_night"));
    assert_eq!(scene["unique_id"], format!("{PLUG}_scene_5_zigbee2mqtt"));
    assert!(scene.get("state_topic").is_none(), "{scene}");
    // only the endpoint's own scenes (group 0)
    assert!(!published.iter().any(|(t, _)| t.contains("scene_1")));

    // the scenes change: their configs are cleared, the rest is not republished
    let change = devices::Action::Scene {
        endpoint: Some(1),
        change: devices::SceneChange::Delete(None),
    };
    s.app.zigbee().execute(ieee(PLUG), &change).await.unwrap();
    tokio::time::sleep(TIMINGS.clear_wait + Duration::from_millis(100)).await;
    let published = s.external();
    assert_eq!(published, [(topic, String::new())]);
}

const PLUG2: &str = "0x00158d0007654321";
/// discovery id of group 1: `<encoded "zigbee2mqtt">_1`
const GROUP1: &str = "1221051039810110150109113116116_1";

fn group_record(id: u16, members: &[&str]) -> String {
    json!({"id": 100 + id, "type": "Group", "groupID": id, "meta": {},
        "members": members.iter().map(|m| json!({"deviceIeeeAddr": m, "endpointID": 1})).collect::<Vec<_>>()})
    .to_string()
}

fn group_setup(name: &str, extra: &str, members: &[&str]) -> Setup {
    setup(
        name,
        &format!(
            "homeassistant:\n  enabled: true\nmqtt:\n  enabled: false\n{extra}groups:\n  '1':\n    friendly_name: Plugs\n  '2':\n    friendly_name: Empty\n"
        ),
        &[
            record(PLUG, SP_EUC01, "LUMI"),
            record(PLUG2, SP_EUC01, "LUMI"),
            group_record(1, members),
            group_record(2, &[]),
        ],
    )
}

#[tokio::test]
async fn groups_with_members_are_discovered() {
    let mut s = group_setup("groups", "availability:\n  enabled: true\n", &[PLUG, PLUG2]);
    s.spawn();
    wait().await;
    let published = s.external();
    let switch = find(
        &published,
        &format!("homeassistant/switch/{GROUP1}/switch/config"),
    )
    .expect("group switch");
    assert_eq!(switch["command_topic"], "zigbee2mqtt/Plugs/set");
    assert_eq!(switch["state_topic"], "zigbee2mqtt/Plugs");
    assert_eq!(switch["object_id"], "plugs");
    assert_eq!(switch["unique_id"], "1_switch_zigbee2mqtt");
    // zigbee2mqtt's member lookup keeps the last switch of the endpoint (here the config
    // switch `button_lock`), not the `state` one
    assert_eq!(
        switch["group"],
        json!([
            format!("{PLUG}_switch_button_lock_zigbee2mqtt"),
            format!("{PLUG2}_switch_button_lock_zigbee2mqtt")
        ])
    );
    assert_eq!(
        switch["device"],
        json!({"identifiers": [format!("zigbee2mqtt_{GROUP1}")], "name": "Plugs",
            "sw_version": "Zigbee2MQTT 2.14.4", "model": "Group", "manufacturer": "Zigbee2MQTT",
            "via_device": format!("zigbee2mqtt_bridge_{COORDINATOR}")})
    );
    assert_eq!(
        switch["availability"][1]["topic"],
        "zigbee2mqtt/Plugs/availability"
    );
    assert_eq!(switch["availability_mode"], "all");
    // only light / switch / lock / cover exposes are discovered for groups
    let group_topics: Vec<&String> = published
        .iter()
        .map(|(t, _)| t)
        .filter(|t| t.contains("1221051039810110150109113116116_") && !t.contains(COORDINATOR))
        .collect();
    assert_eq!(group_topics.len(), 1, "{group_topics:?}");
    let _ = std::fs::remove_dir_all(&s.dir);
}

#[tokio::test(start_paused = true)]
async fn group_members_changes_rename_and_removal() {
    let config = "homeassistant:\n  enabled: true\nmqtt:\n  enabled: false\n";
    let mut s = setup_on_sim("groups-change", config, &[PLUG, PLUG2]).await;
    s.app.add_group("Plugs", Some(1)).unwrap();
    let zigbee = s.app.zigbee();
    zigbee.add_group_member(1, ieee(PLUG), 1).await.unwrap();
    s.spawn();
    wait().await;
    let topic = format!("homeassistant/switch/{GROUP1}/switch/config");
    let switch = find(&s.external(), &topic).unwrap();
    assert_eq!(switch["group"].as_array().unwrap().len(), 1);
    assert!(
        switch.get("availability_mode").is_none(),
        "availability disabled"
    );

    // a new member: rediscovered with both member entities
    let zigbee = s.app.zigbee();
    zigbee.add_group_member(1, ieee(PLUG2), 1).await.unwrap();
    tokio::time::sleep(Duration::from_millis(50)).await;
    let switch = find(&s.external(), &topic).expect("rediscovered");
    assert_eq!(switch["group"].as_array().unwrap().len(), 2);
    // nothing changed: nothing republished
    s.app.zigbee().notify_devices_changed();
    tokio::time::sleep(Duration::from_millis(50)).await;
    assert!(find(&s.external(), &topic).is_none());

    // renamed with homeassistant_rename: cleared, then rediscovered under the new name
    s.app.rename_group(1, "Sockets", true).unwrap();
    tokio::time::sleep(TIMINGS.clear_wait + Duration::from_millis(100)).await;
    let published = s.external();
    let cleared = published
        .iter()
        .position(|(t, p)| *t == topic && p.is_empty());
    let republished = published
        .iter()
        .position(|(t, p)| *t == topic && !p.is_empty());
    assert!(cleared.is_some() && cleared < republished, "{published:?}");
    let switch = find(&published, &topic).unwrap();
    assert_eq!(switch["state_topic"], "zigbee2mqtt/Sockets");
    assert_eq!(switch["object_id"], "sockets");

    // removed: cleared
    s.app.remove_group(1, true).await.unwrap();
    tokio::time::sleep(Duration::from_millis(50)).await;
    let published = s.external();
    assert!(published.iter().any(|(t, p)| *t == topic && p.is_empty()));

    // forgotten: the same group again is discovered again
    s.app.add_group("Sockets", Some(1)).unwrap();
    let zigbee = s.app.zigbee();
    zigbee.add_group_member(1, ieee(PLUG), 1).await.unwrap();
    zigbee.add_group_member(1, ieee(PLUG2), 1).await.unwrap();
    tokio::time::sleep(Duration::from_millis(50)).await;
    let switch = find(&s.external(), &topic).expect("discovered again");
    assert_eq!(switch["state_topic"], "zigbee2mqtt/Sockets");
    let _ = std::fs::remove_dir_all(&s.dir);
}

#[tokio::test]
async fn retained_group_configs_are_kept_or_cleared_at_startup() {
    let mut s = group_setup("groups-retained", "", &[PLUG]);
    s.spawn();
    let current = format!("homeassistant/switch/{GROUP1}/switch/config");
    let stale = format!("homeassistant/light/{GROUP1}/light/config");
    let foreign_avail =
        json!({"availability": [{"topic": "zigbee2mqtt/bridge/state"}]}).to_string();
    s.bus.receive_external(&current, foreign_avail.clone());
    s.bus.receive_external(&stale, foreign_avail);
    wait().await;
    let published = s.external();
    assert!(
        published.iter().any(|(t, p)| *t == stale && p.is_empty()),
        "stale group config cleared"
    );
    assert!(
        published
            .iter()
            .any(|(t, p)| *t == current && !p.is_empty()),
        "changed config republished"
    );
    let _ = std::fs::remove_dir_all(&s.dir);
}

#[test]
fn adjust_message_like_zigbee2mqtt() {
    let mut m = Map::new();
    m.insert(
        "color".into(),
        json!({"hue": 10, "saturation": 20, "x": 0.1}),
    );
    adjust_message(&mut m, true);
    assert_eq!(
        m["color"],
        json!({"hue": 10, "saturation": 20, "x": 0.1, "h": 10, "s": 20})
    );
    assert_eq!(
        m["update"],
        json!({"installed_version": -1, "latest_version": -1})
    );
    let mut m = Map::new();
    m.insert(
        "update".into(),
        json!({"state": "idle", "installed_version": 1, "latest_version": 2}),
    );
    adjust_message(&mut m, true);
    assert_eq!(m["update"]["latest_version"], 2);
    let mut m = Map::new();
    adjust_message(&mut m, false);
    assert!(m.is_empty());
}

mod hooks;
mod many;
mod start;
mod zigbee2mqtt;
