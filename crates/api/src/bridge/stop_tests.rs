//! The bridge's part of the shutdown (zigbee2mqtt `Controller.stop`).

use std::time::Duration;

use serde_json::json;
use tokio::sync::mpsc;

use super::coalesce::Snapshots;
use super::test_support::test_bridge;
use crate::bus::Inbound;

/// A request in flight is answered, then the pending snapshots are published, and
/// `bridge/state` offline comes last.
#[tokio::test(start_paused = true)]
async fn stop_answers_requests_then_publishes_snapshots_then_goes_offline() {
    let (bridge, bus, dir) = test_bridge("bridge-stop", "homeassistant:\n  enabled: false\n");
    let (tx, rx) = mpsc::channel(4);
    bridge.start(bridge.app.subscribe("bridge-test"), rx);
    let mut published = bus.subscribe();
    tx.send(Inbound {
        topic: "bridge/request/health_check".into(),
        payload: json!({"transaction": 1}),
    })
    .await
    .expect("send");
    // the request is taken and started, not finished
    tokio::task::yield_now().await;
    tokio::task::yield_now().await;
    bridge.mark(Snapshots::GROUPS);

    bridge.stop_requests(Duration::from_secs(5)).await;
    bridge.stop().await;

    let messages: Vec<_> = std::iter::from_fn(|| published.try_recv().ok()).collect();
    let topics: Vec<&str> = messages.iter().map(|p| p.topic.as_str()).collect();
    assert!(
        topics.contains(&"bridge/response/health_check"),
        "{topics:?}"
    );
    assert!(topics.contains(&"bridge/groups"), "{topics:?}");
    let last = messages.last().expect("published");
    assert_eq!(last.topic, "bridge/state", "{topics:?}");
    assert_eq!(last.payload.as_str(), r#"{"state":"offline"}"#);
    // nothing runs after the stop
    tx.send(Inbound {
        topic: "bridge/request/health_check".into(),
        payload: json!({}),
    })
    .await
    .ok();
    tokio::time::sleep(Duration::from_secs(60)).await;
    assert!(published.try_recv().is_err());
    let _ = std::fs::remove_dir_all(dir);
}
