//! The retained configs that the broker sends back at the start.

use super::*;

/// They come in one burst, more than the extension gets to read in between. None may be missed
/// (zigbee2mqtt's `onMQTTMessage` gets every message): the outdated ones, here the first and the last,
/// are cleared, and the unchanged ones are not published again.
#[tokio::test(start_paused = true)]
async fn a_burst_of_retained_configs_is_read_back() {
    let mut s = setup(
        "burst",
        "homeassistant: true\nmqtt:\n  enabled: false\n",
        &[record(PLUG, SP_EUC01, "LUMI")],
    );
    s.spawn();
    wait().await;
    let current = s.external();
    assert!(!current.is_empty(), "a first run publishes everything");

    s.spawn();
    let config = |topic: &str| json!({"availability": [{"topic": topic}]}).to_string();
    let outdated = ["old_entity", "older_entity"]
        .map(|entity| format!("homeassistant/sensor/{PLUG}/{entity}/config"));
    s.bus
        .receive_external(&outdated[0], config("zigbee2mqtt/bridge/state"));
    for (topic, payload) in current {
        s.bus.receive_external(&topic, payload);
    }
    for i in 0..1000 {
        let of_another_bridge = format!("homeassistant/sensor/other/entity{i}/config");
        s.bus
            .receive_external(&of_another_bridge, config("other/bridge/state"));
    }
    s.bus
        .receive_external(&outdated[1], config("zigbee2mqtt/bridge/state"));
    wait().await;
    // not the bridge's: one of those has no availability, so it is never recognised
    let mut published = s.external();
    published.retain(|(topic, _)| topic.contains(PLUG));
    assert_eq!(published, outdated.map(|topic| (topic, String::new())));
    let _ = std::fs::remove_dir_all(&s.dir);
}
