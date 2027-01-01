//! The extension as a whole: what it emits for devices and groups.

use std::sync::Arc;
use std::time::Duration;

use serde_json::{Value as Json, json};

use super::{Availability, Tracker};
use crate::test_support::{controller_with, extension};
use crate::{App, AppEvent, Event, Events, Extensions};
use model::database::Change;
use model::tasks::Tasks;
use model::util::now_ms;
use protocol::types::{EntityId, Ieee};
use zigbee::CoreEvent;

const PLUG: Ieee = Ieee(0x0015_8d00_0123_4567);
const PLUG2: Ieee = Ieee(0x0015_8d00_0765_4321);

/// A battery powered (passive) device.
fn sensor(ieee: Ieee, id: u16) -> Json {
    json!({"id": id, "type": "EndDevice", "ieeeAddr": ieee, "nwkAddr": id, "powerSource": "Battery",
        "manufName": "LUMI", "modelId": "lumi.sensor_magnet", "epList": [1], "endpoints": {},
        "interviewCompleted": true, "meta": {}})
}

fn group(id: u16, members: &[Ieee]) -> Json {
    json!({"id": 100 + id, "type": "Group", "groupID": id, "meta": {},
        "members": members.iter().map(|m| json!({"deviceIeeeAddr": m, "endpointID": 1})).collect::<Vec<_>>()})
}

fn seen(app: &App, ieee: Ieee, ms_ago: i64) {
    app.zigbee().update_device(ieee, Change::Volatile, |d| {
        d.last_seen = Some(now_ms() - ms_ago);
    });
}

/// The availability events emitted so far: (entity, online, renamed from).
fn emitted(events: &mut Events) -> Vec<(EntityId, bool, Option<String>)> {
    std::iter::from_fn(|| events.try_recv().ok())
        .filter_map(|e| match e {
            Event::App(AppEvent::Availability {
                entity,
                online,
                renamed_from,
            }) => Some((entity, online, renamed_from)),
            _ => None,
        })
        .collect()
}

/// The extension started on `app`, and what it emits.
async fn started(app: &Arc<App>) -> (Extensions, Events) {
    let events = app.subscribe("test");
    let extensions = Extensions::new(app.clone(), Tasks::new());
    extensions.spawn(Availability);
    extensions.start();
    tokio::time::sleep(Duration::from_millis(10)).await;
    (extensions, events)
}

#[tokio::test(start_paused = true)]
async fn group_availability_follows_members() {
    let yaml = "homeassistant:\n  enabled: false\navailability:\n  enabled: true\ngroups:\n  '1':\n    friendly_name: Plugs\n  '2':\n    friendly_name: Empty\n";
    let records = [
        sensor(PLUG, 2),
        sensor(PLUG2, 3),
        group(1, &[PLUG, PLUG2]),
        group(2, &[]),
    ];
    let app = controller_with("availability-groups", yaml, &records);
    // PLUG was just seen, PLUG2 never
    seen(&app, PLUG, 0);
    let (_extensions, mut events) = started(&app).await;
    let emitted = emitted(&mut events);
    for expected in [
        (EntityId::Device(PLUG), true, None),
        (EntityId::Device(PLUG2), false, None),
        (EntityId::Group(1), true, None),
        // zigbee2mqtt publishes it for empty groups too
        (EntityId::Group(2), false, None),
    ] {
        assert!(emitted.contains(&expected), "{expected:?} in {emitted:?}");
    }

    // renamed: published again, with the old name to clear
    app.rename_group(1, "Sockets", false).unwrap();
    tokio::time::sleep(Duration::from_millis(10)).await;
    assert_eq!(
        self::emitted(&mut events),
        [(EntityId::Group(1), true, Some("Plugs".to_string()))]
    );
}

/// A passive device is offline `passive.timeout` minutes (+ 1 s) after its last message, and
/// its groups follow.
#[tokio::test(start_paused = true)]
async fn a_passive_device_goes_offline_after_its_timeout() {
    let yaml = "homeassistant:\n  enabled: false\navailability:\n  enabled: true\n  passive:\n    timeout: 1\ngroups:\n  '1':\n    friendly_name: Sensors\n";
    let app = controller_with(
        "availability-passive",
        yaml,
        &[sensor(PLUG, 2), group(1, &[PLUG])],
    );
    seen(&app, PLUG, 0);
    let (_extensions, mut events) = started(&app).await;
    assert!(emitted(&mut events).contains(&(EntityId::Device(PLUG), true, None)));

    // the device's last message is now two minutes old (the timer runs on Tokio's clock,
    // `last_seen` on the wall clock)
    seen(&app, PLUG, 120_000);
    tokio::time::sleep(Duration::from_secs(59)).await;
    assert!(emitted(&mut events).is_empty(), "not before the timeout");
    tokio::time::sleep(Duration::from_secs(3)).await;
    assert_eq!(
        emitted(&mut events),
        [
            (EntityId::Device(PLUG), false, None),
            (EntityId::Group(1), false, None)
        ]
    );
}

/// zigbee2mqtt's timer of a passive device is `publishAvailability.bind(this, device, true)`:
/// the "last seen" line is logged, the publish isn't forced, so a device already offline emits
/// nothing when it fires.
#[tokio::test(start_paused = true)]
async fn a_passive_device_already_offline_isnt_published_again() {
    let yaml = "homeassistant:\n  enabled: false\navailability:\n  enabled: true\n  passive:\n    timeout: 1\ngroups:\n  '1':\n    friendly_name: Sensors\n";
    let app = controller_with(
        "availability-passive-offline",
        yaml,
        &[sensor(PLUG, 2), group(1, &[PLUG])],
    );
    let (_extensions, mut events) = started(&app).await;
    assert!(emitted(&mut events).contains(&(EntityId::Device(PLUG), false, None)));
    tokio::time::sleep(Duration::from_secs(62)).await;
    assert_eq!(emitted(&mut events), []);
}

/// Nothing is tracked before the extensions start.
#[tokio::test(start_paused = true)]
async fn nothing_is_emitted_before_the_start() {
    let app = controller_with(
        "availability-start",
        "homeassistant:\n  enabled: false\navailability:\n  enabled: true\n",
        &[sensor(PLUG, 2)],
    );
    let mut events = app.subscribe("test");
    let extensions = Extensions::new(app.clone(), Tasks::new());
    extensions.spawn(Availability);
    tokio::time::sleep(Duration::from_secs(10)).await;
    assert!(emitted(&mut events).is_empty());
    extensions.start();
    tokio::time::sleep(Duration::from_millis(10)).await;
    assert_eq!(
        emitted(&mut events),
        [(EntityId::Device(PLUG), false, None)]
    );
}

/// An active device that stayed silent past `active.timeout` is pinged; the failed ping (no
/// coordinator here) marks it offline.
#[tokio::test(start_paused = true)]
async fn a_failed_ping_marks_an_active_device_offline() {
    let yaml = "homeassistant:\n  enabled: false\navailability:\n  enabled: true\n  active:\n    timeout: 1\n    max_jitter: 0\n";
    let mut plug = sensor(PLUG, 2);
    plug["type"] = json!("Router");
    plug["powerSource"] = json!("Mains (single phase)");
    let app = controller_with("availability-ping", yaml, &[plug]);
    seen(&app, PLUG, 0);
    let (_extensions, mut events) = started(&app).await;
    assert_eq!(emitted(&mut events), [(EntityId::Device(PLUG), true, None)]);

    seen(&app, PLUG, 120_000);
    // the ping timer (61 s), then two attempts 3 s apart
    tokio::time::sleep(Duration::from_secs(66)).await;
    assert_eq!(
        emitted(&mut events),
        [(EntityId::Device(PLUG), false, None)]
    );
}

/// A device removed while online and paired again (it gets a new name) is published as online
/// on its first message, so the frontend doesn't show it offline. zigbee2mqtt's cache keeps
/// the old `online` and publishes nothing: a deliberate difference.
#[tokio::test(start_paused = true)]
async fn a_removed_device_is_published_again_when_paired_again() {
    let yaml = "homeassistant:\n  enabled: false\navailability:\n  enabled: true\n";
    let app = controller_with("availability-removed", yaml, &[sensor(PLUG, 2)]);
    seen(&app, PLUG, 0);
    let mut events = app.subscribe("test");
    let (cx, _) = extension(&app, "availability");
    let (mut tracker, _timeouts) = Tracker::new(cx);
    tracker.start();
    assert_eq!(emitted(&mut events), [(EntityId::Device(PLUG), true, None)]);

    // still online: nothing to publish
    tracker.on_event(Event::Core(CoreEvent::DeviceSeen { ieee: PLUG }));
    assert!(emitted(&mut events).is_empty());

    let friendly_name = PLUG.to_string();
    tracker.on_event(Event::App(AppEvent::DeviceRemoved {
        ieee: PLUG,
        friendly_name,
    }));
    tracker.on_event(Event::Core(CoreEvent::DeviceSeen { ieee: PLUG }));
    assert_eq!(emitted(&mut events), [(EntityId::Device(PLUG), true, None)]);
}

/// zigbee2mqtt 2.14.4 `clearDevice`: a device that leaves loses its pending state read after
/// a reconnect, so a device paired again starts afresh.
#[tokio::test(start_paused = true)]
async fn a_device_that_leaves_loses_its_pending_state_read() {
    let yaml = "homeassistant:\n  enabled: false\navailability:\n  enabled: true\n";
    let app = controller_with("availability-left", yaml, &[sensor(PLUG, 2)]);
    let (cx, _) = extension(&app, "availability");
    let (mut tracker, _timeouts) = Tracker::new(cx);
    tracker.start();
    tracker.on_event(Event::Core(CoreEvent::DeviceAnnounced { ieee: PLUG }));
    assert!(tracker.retrieve.contains_key(&PLUG));
    tracker.on_event(Event::Core(CoreEvent::DeviceLeft {
        ieee: PLUG,
        friendly_name: PLUG.to_string(),
    }));
    assert!(tracker.retrieve.is_empty());
}
