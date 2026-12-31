//! The options on an application: what it publishes and caches, with values from
//! zigbee2mqtt's test/extensions/receive.test.ts.

use std::sync::Arc;
use std::time::Duration;

use serde_json::{Value as Json, json};

use crate::test_support::controller_with;
use crate::{App, AppEvent, Event, Events};
use devices::Payload;
use protocol::types::Ieee;

const D: Ieee = Ieee(0x0017_8801_0000_0001);
const THROTTLE: &str = "  throttle: 1\n";
const DEBOUNCE: &str = "  debounce: 0.1\n";

fn app(name: &str, options: &str) -> Arc<App> {
    let record = json!({
        "id": 2, "type": "Router", "ieeeAddr": D, "nwkAddr": 4660,
        "manufName": "Philips", "modelId": "unknown", "epList": [1],
        "endpoints": {}, "interviewCompleted": true, "meta": {}
    });
    let yaml = format!("homeassistant:\n  enabled: false\ndevice_options:\n{options}");
    controller_with(name, &yaml, &[record])
}

fn msg(v: Json) -> Payload {
    v.as_object().unwrap().clone()
}

/// The `key` of every state published since the last call.
fn published(events: &mut Events, key: &str) -> Vec<Json> {
    std::iter::from_fn(|| events.try_recv().ok())
        .filter_map(|e| match e {
            Event::App(AppEvent::StateChanged { ieee, state }) if ieee == D => {
                Some(state.get(key).cloned().unwrap_or_default())
            }
            _ => None,
        })
        .collect()
}

/// zigbee2mqtt test/extensions/receive.test.ts "Should throttle multiple messages from
/// spamming devices": `throttle: 1`, three reports at once give one message; at the
/// window's end the latest; a report after the window goes out at once.
#[tokio::test(start_paused = true)]
async fn throttles_received_messages_like_zigbee2mqtt() {
    let app = app("throttle", THROTTLE);
    let mut events = app.subscribe("test");
    for t in [0.01, 0.02, 0.03] {
        app.publish_received(D, msg(json!({"temperature": t})));
    }
    assert_eq!(published(&mut events, "temperature"), [json!(0.01)]);
    // the cache is updated right away (`state.set` in `publishThrottle`)
    assert_eq!(app.state(D)["temperature"], 0.03);

    tokio::time::sleep(Duration::from_secs(2)).await;
    assert_eq!(published(&mut events, "temperature"), [json!(0.03)]);

    app.publish_received(D, msg(json!({"temperature": 0.04})));
    assert_eq!(published(&mut events, "temperature"), [json!(0.04)]);

    // a state that isn't from a received message (a `/set` result, OTA progress) is never
    // held back, also within the window
    app.publish_state(D, msg(json!({"temperature": 0.05})));
    assert_eq!(published(&mut events, "temperature"), [json!(0.05)]);
}

/// zigbee2mqtt's trailing `publishEntityState` merges the held update over the state cached
/// then (`state.set`): its keys win over a `/set` result published meanwhile, in the cache
/// too.
#[tokio::test(start_paused = true)]
async fn the_held_update_is_merged_over_the_cache() {
    let app = app("throttle-merge", THROTTLE);
    let mut events = app.subscribe("test");
    app.publish_received(D, msg(json!({"state": "ON"})));
    app.publish_received(D, msg(json!({"state": "ON", "power": 5})));
    app.publish_state(D, msg(json!({"state": "OFF", "energy": 1})));
    assert_eq!(published(&mut events, "state"), [json!("ON"), json!("OFF")]);
    tokio::time::sleep(Duration::from_secs(2)).await;
    let flushed: Vec<_> = std::iter::from_fn(|| events.try_recv().ok())
        .filter_map(|e| match e {
            Event::App(AppEvent::StateChanged { state, .. }) => Some(state),
            _ => None,
        })
        .collect();
    assert_eq!(
        flushed,
        [msg(json!({"state": "ON", "power": 5, "energy": 1}))]
    );
    assert_eq!(app.state(D)["state"], "ON");
}

/// A device removed while an update is held: nothing is published after its removal.
#[tokio::test(start_paused = true)]
async fn a_forgotten_device_publishes_nothing_held() {
    let app = app("throttle-forgotten", THROTTLE);
    let mut events = app.subscribe("test");
    app.publish_received(D, msg(json!({"co2": 1})));
    app.publish_received(D, msg(json!({"co2": 2})));
    assert_eq!(published(&mut events, "co2"), [json!(1)]);
    app.forget(D);
    tokio::time::sleep(Duration::from_secs(2)).await;
    assert!(published(&mut events, "co2").is_empty());
}

/// "Should debounce messages": three reports within 0.1 s give one message, 0.1 s after the
/// last; the cache has them at once.
#[tokio::test(start_paused = true)]
async fn debounces_received_messages_like_zigbee2mqtt() {
    let app = app("debounce", DEBOUNCE);
    let mut events = app.subscribe("test");
    app.publish_received(D, msg(json!({"temperature": 0.08})));
    app.publish_received(D, msg(json!({"humidity": 0.01})));
    app.publish_received(D, msg(json!({"pressure": 2})));
    assert_eq!(app.state(D)["pressure"], 2);
    tokio::time::sleep(Duration::from_millis(50)).await;
    assert!(published(&mut events, "temperature").is_empty());
    app.publish_received(D, msg(json!({"temperature": 0.09})));
    tokio::time::sleep(Duration::from_millis(90)).await;
    assert!(
        published(&mut events, "temperature").is_empty(),
        "the wait starts again"
    );
    tokio::time::sleep(Duration::from_millis(20)).await;
    let state = std::iter::from_fn(|| events.try_recv().ok())
        .filter_map(|e| match e {
            Event::App(AppEvent::StateChanged { state, .. }) => Some(state),
            _ => None,
        })
        .collect::<Vec<_>>();
    assert_eq!(
        state,
        [msg(
            json!({"temperature": 0.09, "humidity": 0.01, "pressure": 2})
        )]
    );
}

/// "Should debounce messages only with the same payload values for provided debounce_ignore
/// keys": a changed `temperature` publishes what was pending first.
#[tokio::test(start_paused = true)]
async fn a_changed_debounce_ignore_key_publishes_what_is_pending() {
    let app = app(
        "debounce-ignore",
        &format!("{DEBOUNCE}  debounce_ignore: [temperature]\n"),
    );
    let mut events = app.subscribe("test");
    app.publish_received(D, msg(json!({"temperature": 0.08})));
    app.publish_received(D, msg(json!({"pressure": 2})));
    app.publish_received(D, msg(json!({"temperature": 0.07})));
    app.publish_received(D, msg(json!({"humidity": 0.03})));
    tokio::time::sleep(Duration::from_millis(50)).await;
    assert_eq!(published(&mut events, "temperature"), [json!(0.08)]);
    tokio::time::sleep(Duration::from_millis(100)).await;
    let state = std::iter::from_fn(|| events.try_recv().ok())
        .filter_map(|e| match e {
            Event::App(AppEvent::StateChanged { state, .. }) => Some(state),
            _ => None,
        })
        .collect::<Vec<_>>();
    assert_eq!(
        state,
        [msg(
            json!({"temperature": 0.07, "pressure": 2, "humidity": 0.03})
        )]
    );
}

/// "Shouldnt republish old state": a `/set` result published while a report is pending takes
/// its keys out of it, so the debounced message has the newer value.
#[tokio::test(start_paused = true)]
async fn a_pending_report_never_republishes_an_older_value() {
    let app = app("debounce-old", DEBOUNCE);
    let mut events = app.subscribe("test");
    app.publish_received(D, msg(json!({"state": "OFF"})));
    app.publish_state(D, msg(json!({"state": "ON"})));
    tokio::time::sleep(Duration::from_millis(150)).await;
    assert_eq!(published(&mut events, "state"), [json!("ON"), json!("ON")]);
    assert_eq!(app.state(D)["state"], "ON");
}

/// A device removed while an update is pending: nothing is published after its removal.
#[tokio::test(start_paused = true)]
async fn a_forgotten_device_publishes_nothing_debounced() {
    let app = app("debounce-forgotten", DEBOUNCE);
    let mut events = app.subscribe("test");
    app.publish_received(D, msg(json!({"co2": 1})));
    app.forget(D);
    tokio::time::sleep(Duration::from_millis(150)).await;
    assert!(published(&mut events, "co2").is_empty());
}

/// zigbee2mqtt checks `debounce` first: with both options set, the device is debounced.
#[tokio::test(start_paused = true)]
async fn debounce_takes_precedence_over_throttle() {
    let app = app("debounce-throttle", &format!("{DEBOUNCE}{THROTTLE}"));
    let mut events = app.subscribe("test");
    app.publish_received(D, msg(json!({"co2": 1})));
    assert!(published(&mut events, "co2").is_empty());
    tokio::time::sleep(Duration::from_millis(150)).await;
    assert_eq!(published(&mut events, "co2"), [json!(1)]);
}

/// `debounce` / `throttle` are a timer's delay: a value beyond `setTimeout`'s bound used to
/// panic in `Duration::from_secs_f64` (S2 of docs/notes/hardening-plan.md).
#[test]
fn debounce_and_throttle_are_timer_delays() {
    let options = |v: Json| json!({"debounce": v}).as_object().cloned().unwrap();
    let seconds = |v: Json| super::seconds(&options(v), "debounce");
    assert_eq!(seconds(json!(1.5)), Some(Duration::from_millis(1500)));
    assert_eq!(
        seconds(json!(1e300)),
        Some(Duration::from_millis(2_147_483_647))
    );
    assert_eq!(seconds(json!(0)), None);
    assert_eq!(seconds(json!(-1)), None);
}
