//! Tests of the application over its core: what `App` decides when the core reports
//! something (forgetting a device, option changes, `advanced.elapsed`, `advanced.cache_state`).

use serde_json::{Value as Json, json};

use super::test_support::controller_with;
use super::{App, AppEvent, Event, Events};
use devices::{Action, Payload};
use protocol::types::{EntityId, Ieee};
use zigbee::Host;

/// A Nous E8 smoke sensor (Tuya TS0601)
const IEEE: Ieee = Ieee(0xc4d8_c8ff_fe12_1215);

fn smoke_sensor(name: &str, yaml: &str) -> std::sync::Arc<App> {
    let record = json!({
        "id": 2, "type": "EndDevice", "ieeeAddr": IEEE, "nwkAddr": 59453,
        "manufName": "_TZE284_0zaf1cr8", "modelId": "TS0601", "epList": [1],
        "endpoints": {}, "interviewCompleted": true, "meta": {}
    });
    controller_with(name, yaml, &[record])
}

/// A device that leaves or is removed is forgotten in one place ([`App::forget`]):
/// nothing about it stays in the core or the application, except its settings. The core's
/// part is checked in `zigbee::tests::forget_leaves_nothing_behind`.
#[tokio::test(start_paused = true)]
async fn forget_leaves_nothing_behind() {
    let ieee = Ieee(0x0015_8d00_0123_4567);
    let record = json!({
        "id": 2, "type": "EndDevice", "ieeeAddr": ieee, "nwkAddr": 4660,
        "manufName": "Shelly", "modelId": "BLU Remote Control ZB", "epList": [1],
        "endpoints": {}, "interviewCompleted": true, "meta": {}
    });
    let yaml = format!(
        "homeassistant:\n  enabled: false\ndevices:\n  '{ieee}':\n    friendly_name: remote\n    throttle: 60\n"
    );
    let group = json!({
        "id": 3, "type": "Group", "groupID": 5, "meta": {},
        "members": [{"deviceIeeeAddr": ieee, "endpointID": 1}]
    });
    let app = controller_with("forget", &yaml, &[record, group]);
    let zigbee = app.zigbee();
    app.publish_state(
        ieee,
        Payload::from_iter([("battery".to_string(), json!(90))]),
    );
    let store = zigbee.registry().shared_store();
    store.with(ieee, "test", |v: &mut u32| *v = 7);
    let timer = Action::Timer {
        key: "t".into(),
        ms: 60_000,
        action: Box::new(Action::PublishState(Payload::new())),
    };
    zigbee.execute(ieee, &timer).await.unwrap();
    assert_eq!(zigbee.pending_timers(EntityId::Device(ieee)), 1);
    // a message held back by `throttle`
    for battery in [80, 70] {
        app.publish_received(
            ieee,
            Payload::from_iter([("battery".to_string(), json!(battery))]),
        );
    }
    assert!(app.lock().held.holds(ieee));

    app.forget(ieee);
    assert!(zigbee.device(ieee).is_none());
    assert!(zigbee.group_members(5).is_empty());
    assert_eq!(zigbee.pending_timers(EntityId::Device(ieee)), 0);
    assert!(app.read(|v| v.states.get(ieee).is_none()));
    assert!(!app.lock().held.holds(ieee));
    assert_eq!(store.get(ieee, "test", |v: &u32| *v), None);
    assert_eq!(app.friendly_name(ieee), "remote", "the settings stay");
}

/// herdsman-converters `poll`: `deviceOptionsChanged` restarts the poll with the new
/// `measurement_poll_interval`, `-1` stops it; a second start replaces the running poll. The
/// core's part is `zigbee::interview::tests::poll_follows_the_poll_interval_option`.
#[tokio::test]
async fn changed_poll_interval_restarts_the_poll() {
    // a Nous DZ plug (TS011F `_TZ3000_2iiimqs9`), polled every 60 s by default
    let ieee = Ieee(0xa4c1_3800_0000_0001);
    let record = json!({
        "id": 2, "type": "Router", "ieeeAddr": ieee, "nwkAddr": 0x1234,
        "manufName": "_TZ3000_2iiimqs9", "modelId": "TS011F", "epList": [1],
        "endpoints": {}, "interviewCompleted": true, "meta": {}
    });
    let c = controller_with("polls", "homeassistant:\n  enabled: false\n", &[record]);
    let polls = || c.zigbee().pending_timers(EntityId::Device(ieee));
    c.zigbee().start_devices();
    assert_eq!(polls(), 1);
    c.zigbee().start_devices();
    assert_eq!(polls(), 1, "the running poll was replaced");
    let options = |v: Json| {
        json!({"measurement_poll_interval": v})
            .as_object()
            .unwrap()
            .clone()
    };
    c.set_device_options(ieee, &options(json!(-1)))
        .await
        .unwrap();
    assert_eq!(polls(), 0, "-1 disables the poll");
    let change = c
        .set_device_options(ieee, &options(json!(10)))
        .await
        .unwrap();
    assert_eq!(polls(), 1);
    assert!(!change.restart, "measurement_poll_interval is live");
}

fn published(events: &mut Events) -> Vec<Payload> {
    std::iter::from_fn(|| events.try_recv().ok())
        .filter_map(|e| match e {
            Event::App(AppEvent::StateChanged { ieee, state }) if ieee == IEEE => Some(state),
            _ => None,
        })
        .collect()
}

/// zigbee2mqtt receive.ts: `elapsed` is the time since the device's previous message that it
/// published. A message that converts to nothing (the genBasic heartbeat) but is handled counts
/// only with `last_seen` (zigbee2mqtt `publish({})`). The core asks
/// (`zigbee::incoming::tests::the_host_is_asked_for_elapsed_with_what_was_converted`).
#[tokio::test]
async fn elapsed_since_the_previous_message() {
    let c = smoke_sensor(
        "elapsed",
        "homeassistant:\n  enabled: false\nadvanced:\n  elapsed: true\n  last_seen: epoch\n",
    );
    assert_eq!(Host::elapsed(&*c, IEEE, false, true), None, "no previous");
    assert!(Host::elapsed(&*c, IEEE, false, true).is_some_and(|ms| ms >= 0));
    // published, never cached (zigbee2mqtt `CACHE_IGNORE_PROPERTIES`)
    let mut events = c.subscribe("test");
    c.publish_state(
        IEEE,
        Payload::from_iter([("elapsed".to_string(), json!(5))]),
    );
    assert_eq!(published(&mut events)[0]["elapsed"], 5);
    assert!(!c.state(IEEE).contains_key("elapsed"));
}

/// Without `last_seen` zigbee2mqtt publishes nothing for a message that converts to nothing, so
/// it gets no `elapsed` and isn't the "previous message" of the next one.
#[tokio::test]
async fn no_elapsed_for_unpublished_messages() {
    let c = smoke_sensor(
        "elapsed-unpublished",
        "homeassistant:\n  enabled: false\nadvanced:\n  elapsed: true\n",
    );
    assert_eq!(Host::elapsed(&*c, IEEE, false, true), None);
    assert_eq!(Host::elapsed(&*c, IEEE, false, true), None);
    assert_eq!(
        Host::elapsed(&*c, IEEE, true, true),
        None,
        "the unpublished messages weren't the previous one"
    );
    assert!(Host::elapsed(&*c, IEEE, true, true).is_some());
}

/// zigbee2mqtt `publishEntityState`: without `cache_state` the message is the update alone, the
/// state is still cached.
#[tokio::test]
async fn without_cache_state_only_the_update_is_published() {
    let yaml = "homeassistant:\n  enabled: false\nadvanced:\n  cache_state: false\n";
    let c = smoke_sensor("nocache", yaml);
    let mut events = c.subscribe("test");
    c.publish_state(
        IEEE,
        Payload::from_iter([("smoke".to_string(), json!(false))]),
    );
    c.publish_state(
        IEEE,
        Payload::from_iter([("battery".to_string(), json!(90))]),
    );
    let states = published(&mut events);
    assert_eq!(json!(states[1]), json!({"battery": 90}));
    assert_eq!(
        json!(*c.state(IEEE)),
        json!({"smoke": false, "battery": 90})
    );
}

/// zigbee2mqtt's start: with `cache_state_send_on_startup` and `cache_state` every cached state
/// is published (`publishEntityState(.., "publishCached")`), devices then groups, as a change
/// the bridge and the extensions see; with either off nothing is.
#[tokio::test]
async fn cached_states_are_published_at_start() {
    for (advanced, sent) in [
        ("{}", true),
        ("{cache_state_send_on_startup: false}", false),
        ("{cache_state: false}", false),
    ] {
        let yaml = format!(
            "homeassistant:\n  enabled: false\nadvanced: {advanced}\ngroups:\n  '5':\n    friendly_name: hall\n"
        );
        let c = smoke_sensor(&format!("cached-{sent}-{}", advanced.len()), &yaml);
        let smoke = Payload::from_iter([("smoke".to_string(), json!(false))]);
        c.publish_state(IEEE, smoke.clone());
        let on = Payload::from_iter([("state".to_string(), json!("ON"))]);
        c.publish_group_state(5, on.clone());
        let mut events = c.subscribe("test");
        c.publish_cached_states_at_start();
        let states: Vec<(EntityId, Payload)> = std::iter::from_fn(|| events.try_recv().ok())
            .filter_map(|e| match e {
                Event::App(AppEvent::StateChanged { ieee, state }) => Some((ieee.into(), state)),
                Event::App(AppEvent::GroupStateChanged { id, state }) => {
                    Some((EntityId::Group(id), state))
                }
                _ => None,
            })
            .collect();
        let expected = if sent {
            vec![(EntityId::Device(IEEE), smoke), (EntityId::Group(5), on)]
        } else {
            vec![]
        };
        assert_eq!(states, expected, "{advanced}");
    }
}

/// zigbee2mqtt's availability reads `["color", "color_temp"]` with the first converter handling
/// either key, called with `color` (`availability.ts` `retrieveState`): a light with only a
/// color temperature reads its `colorTemperature` (`tz.light_colortemp`).
#[tokio::test]
async fn get_actions_take_the_converter_of_any_key() {
    let ieee = Ieee(0x0017_8801_0000_0002);
    let record = json!({
        "id": 2, "type": "Router", "ieeeAddr": ieee, "nwkAddr": 4660,
        "manufName": "IKEA of Sweden", "modelId": "TRADFRI bulb E27 WS opal 980lm", "epList": [1],
        "endpoints": {"1": {"epId": 1, "inClusterList": [0, 6, 8, 768], "outClusterList": []}},
        "interviewCompleted": true, "meta": {}
    });
    let c = controller_with(
        "get-any-key",
        "homeassistant:\n  enabled: false\n",
        &[record],
    );
    let actions = c.get_actions(ieee, &["color", "color_temp"]).unwrap();
    let text = format!("{actions:?}");
    assert!(text.contains("colorTemperature"), "{text}");
    assert!(c.get_actions(ieee, &["no_such_key"]).unwrap().is_none());
}
