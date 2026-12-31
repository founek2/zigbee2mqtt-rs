//! Discovery of many devices at once: as fast as MQTT takes it, and nothing lost.

use std::collections::BTreeSet;

use super::*;

/// The configs MQTT got, and how many messages it lost.
type Received = (BTreeSet<String>, u64);

/// An MQTT publisher that takes one message each time it runs (the real one waits for the
/// broker), until `last`.
fn slow_publisher(bus: &Arc<Bus>) -> tokio::task::JoinHandle<Received> {
    let mut feed = bus.subscribe_mqtt();
    tokio::spawn(async move {
        let (mut configs, mut lost) = (BTreeSet::new(), 0);
        loop {
            match feed.recv().await {
                Ok(p) if p.topic == "last" => return (configs, lost),
                Ok(p) if p.is_external() && !p.payload.is_empty() => {
                    configs.insert(p.topic.clone());
                }
                Ok(_) => {}
                Err(broadcast::error::RecvError::Lagged(n)) => lost += n,
                Err(broadcast::error::RecvError::Closed) => return (configs, lost),
            }
            tokio::task::yield_now().await;
        }
    })
}

/// How many discovery configs the bus keeps.
fn retained_configs(bus: &Bus) -> usize {
    let configs = bus.retained_messages().into_iter();
    configs.filter(|p| p.is_external()).count()
}

/// zigbee2mqtt awaits each publish of its discovery; here each device waits for room on the
/// bus, so MQTT gets every config of 300 plugs (thousands of messages, the bus keeps 1024).
#[tokio::test]
async fn every_config_of_300_plugs_reaches_mqtt() {
    let plugs: Vec<_> = (0..300).map(|i| format!("0x00158d0001{i:06x}")).collect();
    let records: Vec<_> = (plugs.iter())
        .map(|p| record(p, SP_EUC01, "LUMI"))
        .collect();
    let s = setup(
        "many",
        "homeassistant:\n  enabled: true\nmqtt:\n  enabled: false\n",
        &records,
    );
    let publisher = slow_publisher(&s.bus);
    s.spawn();
    wait().await;
    // until the discovery is done: the count stays the same
    let mut configs = 0;
    for _ in 0..100 {
        tokio::time::sleep(Duration::from_millis(100)).await;
        let now = retained_configs(&s.bus);
        if now > 0 && now == configs {
            break;
        }
        configs = now;
    }
    assert!(configs > 1024 * 2, "{configs} configs");

    s.bus.publish("last", "{}".into(), false);
    let (received, lost) = publisher.await.expect("runs");
    assert_eq!(lost, 0);
    assert_eq!(received.len(), configs);
}
