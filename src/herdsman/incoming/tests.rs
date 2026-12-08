//! Incoming messages: linkquality of unconverted messages, global writes of the device,
//! `advanced.elapsed` and `advanced.cache_state`.

use std::sync::Arc;

use serde_json::json;

use crate::adapter::NetworkInfo;
use crate::config::Config;
use crate::database::Database;
use crate::devices::{MessageType, Payload, Registry, ZclMessage};
use crate::herdsman::{Controller, ControllerEvent};
use crate::types::Ieee;

/// A Nous E8 smoke sensor (Tuya TS0601)
const IEEE: Ieee = Ieee(0xc4d8_c8ff_fe12_1215);

/// A Paulmann 500.67 remote
const REMOTE: Ieee = Ieee(0x0017_8801_00c0_ffee);
const REMOTE_NWK: u16 = 0x2b2b;

fn controller() -> Arc<Controller> {
    controller_with("incoming", "homeassistant: false\n")
}

fn controller_with(name: &str, yaml: &str) -> Arc<Controller> {
    let dir = std::env::temp_dir().join(format!("z2m-rs-{name}-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("configuration.yaml"), yaml).unwrap();
    let record = json!({
        "id": 2, "type": "EndDevice", "ieeeAddr": IEEE, "nwkAddr": 59453,
        "manufName": "_TZE284_0zaf1cr8", "modelId": "TS0601", "epList": [1],
        "endpoints": {}, "interviewCompleted": true, "meta": {}
    });
    let remote = json!({
        "id": 3, "type": "EndDevice", "ieeeAddr": REMOTE, "nwkAddr": REMOTE_NWK,
        "modelId": "RemoteControl", "epList": [1],
        "endpoints": {}, "interviewCompleted": true, "meta": {}
    });
    std::fs::write(dir.join("database.db"), format!("{record}\n{remote}")).unwrap();
    let network = NetworkInfo {
        pan_id: 0x1a62,
        extended_pan_id: "0xdddddddddddddddd".into(),
        channel: 11,
        ieee: Ieee(0x0012_4b00_1122_3344),
        firmware: "test".into(),
        coordinator_type: "zStack3x0",
    };
    let registry = Registry::bundled_for_tests();
    let config = Config::load(&dir.join("configuration.yaml")).unwrap();
    let db = Database::load(&dir.join("database.db")).unwrap();
    Arc::new(Controller::new(None, network, registry, config, db, &dir))
}

/// The genBasic heartbeat the E8 sends every ~4 hours: no converter handles it.
fn heartbeat(linkquality: u8) -> ZclMessage {
    ZclMessage {
        cluster: "genBasic".into(),
        msg_type: MessageType::AttributeReport,
        endpoint: 1,
        data: Payload::from_iter([
            ("appVersion".to_string(), json!(67)),
            ("65506".to_string(), json!(31)),
            ("65508".to_string(), json!(0)),
        ]),
        linkquality,
        tsn: 1,
        raw: vec![],
        group_id: 0,
    }
}

#[tokio::test]
async fn message_without_converted_payload_still_records_linkquality() {
    let c = controller();
    let mut events = c.subscribe();
    c.process_message(IEEE, heartbeat(216));
    assert_eq!(c.state(IEEE)["linkquality"], 216);
    let published = std::iter::from_fn(|| events.try_recv().ok()).find_map(|e| match e {
        ControllerEvent::StateChanged { ieee, state } if ieee == IEEE => Some(state),
        _ => None,
    });
    assert_eq!(published.unwrap()["linkquality"], 216);
    // a later message updates it
    c.process_message(IEEE, heartbeat(120));
    assert_eq!(c.state(IEEE)["linkquality"], 120);
}

/// A global write command of the device (the scene buttons of Paulmann remotes write genBasic
/// attribute 0x4005) is zigbee-herdsman's `write` message, its records decoded like a report.
#[tokio::test]
async fn write_command_is_a_write_message() {
    let c = controller();
    let mut events = c.subscribe();
    let from = super::Source {
        nwk: REMOTE_NWK,
        endpoint: 1,
        lqi: 90,
        group: 0,
        broadcast: false,
    };
    // global, client to server, no default response; write: attribute 0x4005, uint8, 3
    c.handle_zcl(from, 0x0000, &[0x10, 0x01, 0x02, 0x05, 0x40, 0x20, 0x03]);
    let published = std::iter::from_fn(|| events.try_recv().ok()).find_map(|e| match e {
        ControllerEvent::StateChanged { ieee, state } if ieee == REMOTE => Some(state),
        _ => None,
    });
    assert_eq!(published.unwrap()["action"], "scene_3");
}

/// zigbee-herdsman sends no default response to a broadcast (`!dataPayload.wasBroadcast`), a
/// group-addressed unicast still gets one (ember's `wasBroadcast` is only BROADCAST(_LOOPBACK)).
#[test]
fn no_default_response_to_a_broadcast() {
    use crate::protocol::zcl::Header;
    // genOnOff toggle of a remote, default response enabled
    let toggle = Header {
        cluster_specific: true,
        manufacturer_code: None,
        server_to_client: false,
        disable_default_response: false,
        seq: 7,
        command: 0x02,
    };
    assert!(super::wants_default_response(&toggle, 0x0006, false, false));
    assert!(!super::wants_default_response(&toggle, 0x0006, true, false));
    let disabled = Header {
        disable_default_response: true,
        ..toggle.clone()
    };
    assert!(!super::wants_default_response(
        &disabled, 0x0006, false, false
    ));
}

fn published(events: &mut tokio::sync::mpsc::UnboundedReceiver<ControllerEvent>) -> Vec<Payload> {
    std::iter::from_fn(|| events.try_recv().ok())
        .filter_map(|e| match e {
            ControllerEvent::StateChanged { ieee, state } if ieee == IEEE => Some(state),
            _ => None,
        })
        .collect()
}

/// zigbee2mqtt receive.ts: `elapsed` is the time since the device's previous message that it
/// published. The genBasic heartbeat converts to nothing, so it counts only with `last_seen`
/// (zigbee2mqtt `publish({})`).
#[tokio::test]
async fn elapsed_since_the_previous_message() {
    let c = controller_with(
        "elapsed",
        "homeassistant: false\nadvanced:\n  elapsed: true\n  last_seen: epoch\n",
    );
    let mut events = c.subscribe();
    c.process_message(IEEE, heartbeat(216));
    c.process_message(IEEE, heartbeat(216));
    let states = published(&mut events);
    assert!(!states[0].contains_key("elapsed"), "{:?}", states[0]);
    assert!(states[1]["elapsed"].as_i64().is_some_and(|ms| ms >= 0));
    // never cached (zigbee2mqtt `CACHE_IGNORE_PROPERTIES`)
    assert!(!c.state(IEEE).contains_key("elapsed"));
}

/// Without `last_seen` zigbee2mqtt publishes nothing for a message that converts to nothing, so
/// it gets no `elapsed` and isn't the "previous message" of the next one.
#[tokio::test]
async fn no_elapsed_for_unpublished_messages() {
    let c = controller_with(
        "elapsed-unpublished",
        "homeassistant: false\nadvanced:\n  elapsed: true\n",
    );
    let mut events = c.subscribe();
    c.process_message(IEEE, heartbeat(216));
    c.process_message(IEEE, heartbeat(216));
    let states = published(&mut events);
    assert!(
        states.iter().all(|s| !s.contains_key("elapsed")),
        "{states:?}"
    );
}

/// zigbee2mqtt `publishEntityState`: without `cache_state` the message is the update alone, the
/// state is still cached.
#[tokio::test]
async fn without_cache_state_only_the_update_is_published() {
    let yaml = "homeassistant: false\nadvanced:\n  cache_state: false\n";
    let c = controller_with("nocache", yaml);
    let mut events = c.subscribe();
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
    assert_eq!(json!(c.state(IEEE)), json!({"smoke": false, "battery": 90}));
}
