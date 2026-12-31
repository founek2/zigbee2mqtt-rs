//! The extension at start: the cached states and the read-back of the retained configs.

use super::*;

/// A Feibit FB56+CUR18SB2.0: covers on two endpoints, `top` and `bottom`.
const FEIBIT: &str = "0x00158d000000020f";

fn feibit() -> String {
    let mut r: Json = serde_json::from_str(&record(FEIBIT, "FB56+CUR18SB2.0", "Feibit")).unwrap();
    let first = r["endpoints"]["1"].clone();
    r["epList"] = json!([15, 14]);
    r["endpoints"] = [15, 14]
        .iter()
        .map(|id| {
            let mut endpoint = first.clone();
            endpoint["epId"] = json!(id);
            (id.to_string(), endpoint)
        })
        .collect::<Map<_, _>>()
        .into();
    r.to_string()
}

/// zigbee2mqtt sends the cached states through `publishEntityState`, once the extensions run:
/// `onPublishEntityState` republishes an endpoint's cover on `<name>/<endpoint>`.
#[tokio::test]
async fn the_endpoint_topics_follow_the_cached_states_at_start() {
    let mut s = setup(
        "cached-endpoints",
        "homeassistant:\n  enabled: true\nmqtt:\n  enabled: false\n",
        &[feibit()],
    );
    let cached = Map::from_iter([
        ("position_top".to_string(), json!(50)),
        ("state_top".to_string(), json!("OPEN")),
    ]);
    s.app.publish_state(ieee(FEIBIT), cached);
    s.spawn();
    wait().await;
    s.drain();
    s.app.publish_cached_states_at_start();
    tokio::time::sleep(Duration::from_millis(50)).await;
    let published = s.drain();
    let top = (published.iter())
        .find(|p| !p.is_external() && p.topic == format!("{FEIBIT}/top"))
        .expect("the endpoint topic");
    let top: Json = serde_json::from_str(&top.payload).unwrap();
    assert_eq!(top, json!({"position": 50, "state": "OPEN"}));
}

/// zigbee2mqtt connects to MQTT before it starts the extension, which reads the retained configs
/// back for 5 s after subscribing: a broker that comes up late still has its outdated configs
/// cleared, and the triggers it keeps are learned.
#[tokio::test]
async fn the_read_back_starts_when_mqtt_is_subscribed() {
    let mut s = setup(
        "late-mqtt",
        "homeassistant:\n  enabled: true\nmqtt:\n  server: mqtt://localhost\n",
        &[record(PLUG, SP_EUC01, "LUMI")],
    );
    s.spawn();
    for _ in 0..3 {
        wait().await;
    }
    assert!(s.external().is_empty(), "discovered before MQTT is up");

    s.bus.set_mqtt_subscribed();
    let stale = format!("homeassistant/sensor/{PLUG}/old_entity/config");
    let ours = json!({"availability": [{"topic": "zigbee2mqtt/bridge/state"}]});
    s.bus.receive_external(&stale, ours.to_string());
    let trigger = format!("homeassistant/device_automation/{PLUG}/action_single/config");
    let action_topic = json!({"topic": format!("zigbee2mqtt/{PLUG}/action")});
    s.bus.receive_external(&trigger, action_topic.to_string());
    wait().await;
    let discovered = s.external();
    assert!(
        discovered.contains(&(stale, String::new())),
        "outdated config cleared"
    );
    assert!(
        discovered
            .iter()
            .any(|(t, _)| t.ends_with("/switch/config")),
        "discovered"
    );
    // the trigger is known: an action doesn't discover it again
    let action = Map::from_iter([("action".to_string(), json!("single"))]);
    s.app.publish_state(ieee(PLUG), action);
    tokio::time::sleep(Duration::from_millis(50)).await;
    assert!(!s.external().iter().any(|(t, _)| *t == trigger));
}
