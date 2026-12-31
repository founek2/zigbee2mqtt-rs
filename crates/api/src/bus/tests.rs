//! The bus: retained messages, frames, logging, external topics.

use super::*;

/// zigbee2mqtt's frontend message: `stringify({topic, payload: parseJSON(payload,
/// payload)})`.
pub(crate) fn reference_frame(topic: &str, payload: &str) -> String {
    protocol::js::stable_stringify(&json!({"topic": topic, "payload": parse_payload(payload)}))
}

#[test]
fn frames_embed_the_payload_byte_for_byte() {
    let payloads = [
        r#"{"state":"ON","brightness":254,"color":{"x":0.3127,"y":0.329},"linkquality":96}"#,
        r#"{"temperature":21.37,"humidity":48.1,"battery":100,"voltage":3005}"#,
        r#"{"message":"z2m: \"quoted\" \\ back\nslash","level":"info"}"#,
        r#"{"type":"device_joined","data":{"friendly_name":"Kuchyň ☀","ieee_address":"0x00124b0022334455"}}"#,
        r#"{"data":{},"status":"error","error":"Device 'x' does not exist","transaction":"a1"}"#,
        r#"[{"id":1,"members":[],"scenes":[]}]"#,
        r#"{"state":"online"}"#,
        r#"{"value":-1.5e-7,"big":18446744073709551615,"neg":-9007199254740993}"#,
        "online",
        "",
        "ON",
        "21.5",
        "true",
        "null",
        r#""quoted""#,
        "not {json",
    ];
    for payload in payloads {
        // published sorted or as it is (`JSON.stringify` topics): the frontend sorts both
        for body in [Body::new(payload.into()), Body::verbatim(payload.into())] {
            assert_eq!(
                frame("dev/a\"b", &body),
                reference_frame("dev/a\"b", payload),
                "{payload}"
            );
        }
    }
}

#[test]
fn topic_filters() {
    assert!(topic_matches(
        "homeassistant/#",
        "homeassistant/light/x/light/config"
    ));
    assert!(topic_matches(
        "homeassistant/status",
        "homeassistant/status"
    ));
    assert!(!topic_matches(
        "homeassistant/status",
        "homeassistant/status/x"
    ));
    assert!(topic_matches("a/+/c", "a/b/c"));
    assert!(!topic_matches("a/+/c", "a/b/d"));
    assert!(!topic_matches(
        "homeassistant/#",
        "zigbee2mqtt/bridge/state"
    ));
}

/// zigbee2mqtt `retainedMessages` hold every retained publish: external (Home Assistant
/// discovery) and attribute topics are republished after a reconnect too, but the frontend
/// only gets the topics under `base_topic` it receives live.
#[test]
fn external_and_attribute_messages_are_retained_for_mqtt() {
    let bus = Bus::new();
    let mut rx = bus.subscribe();
    bus.publish_with(
        "homeassistant/sensor/x/config",
        "{}".to_string().into(),
        Delivery::retained(1),
        Scope::External,
    );
    let p = rx.try_recv().unwrap();
    assert!(p.is_external() && p.retain && p.qos == 1);
    let d = Delivery {
        retain: true,
        ..Default::default()
    };
    bus.publish_with("lamp/state", "ON".to_string().into(), d, Scope::Mqtt);
    // an external topic and one under `base_topic` with the same name are kept apart
    bus.publish("homeassistant/sensor/x/config", "base".into(), true);
    assert_eq!(
        topics(bus.retained()),
        vec![(
            "homeassistant/sensor/x/config".to_string(),
            "base".to_string()
        )]
    );
    let mqtt: Vec<_> = (bus.retained_messages().into_iter())
        .map(|p| (p.scope, p.topic.clone(), p.payload.to_string()))
        .collect();
    assert_eq!(
        mqtt,
        [
            (
                Scope::External,
                "homeassistant/sensor/x/config".to_string(),
                "{}".to_string()
            ),
            (Scope::Mqtt, "lamp/state".to_string(), "ON".to_string()),
            (
                Scope::All,
                "homeassistant/sensor/x/config".to_string(),
                "base".to_string()
            ),
        ]
    );
    bus.publish_with(
        "homeassistant/sensor/x/config",
        String::new().into(),
        Delivery::retained(1),
        Scope::External,
    );
    assert_eq!(
        bus.retained_messages().len(),
        2,
        "an empty payload clears it"
    );
}

/// zigbee2mqtt `bridge.ts` skips a `bridge/logging` payload equal to the previous one;
/// log lines give way to other messages when the bus fills up.
#[test]
fn repeated_and_overflowing_log_lines_are_dropped() {
    let bus = Bus::with_capacity(8);
    let mut rx = bus.subscribe();
    bus.log("debug", "z2m: a");
    bus.log("debug", "z2m: a");
    bus.log("info", "z2m: a");
    let logged = |rx: &mut broadcast::Receiver<Arc<Published>>| {
        std::iter::from_fn(|| rx.try_recv().ok())
            .map(|p| p.payload.to_string())
            .collect::<Vec<_>>()
    };
    assert_eq!(
        logged(&mut rx),
        [
            r#"{"level":"debug","message":"z2m: a"}"#,
            r#"{"level":"info","message":"z2m: a"}"#
        ]
    );
    for i in 0..5 {
        bus.publish(&format!("lamp{i}"), "{}".into(), false);
    }
    bus.log("info", "z2m: b");
    assert_eq!(logged(&mut rx).len(), 5, "the log line was dropped");
    bus.log("info", "z2m: b");
    assert_eq!(logged(&mut rx).len(), 1, "room again");
}

#[test]
fn external_subscriptions() {
    let bus = Bus::new();
    let mut changes = bus.subscription_changes();
    bus.subscribe_external("homeassistant/status");
    bus.subscribe_external("homeassistant/status");
    assert_eq!(
        changes.try_recv().unwrap(),
        SubscriptionChange::Subscribe("homeassistant/status".into())
    );
    assert!(changes.try_recv().is_err(), "subscribed once");
    assert!(bus.is_external_subscribed("homeassistant/status"));
    bus.unsubscribe_external("homeassistant/status");
    assert!(!bus.is_external_subscribed("homeassistant/status"));
}

#[test]
fn qos_is_kept_for_live_and_retained_messages() {
    let bus = Bus::new();
    let mut rx = bus.subscribe();
    let online = r#"{"state":"online"}"#.to_string().into();
    bus.publish_with(
        "door/availability",
        online,
        Delivery::retained(1),
        Scope::All,
    );
    bus.publish("door", "{}".into(), true);
    assert_eq!(rx.try_recv().unwrap().qos, 1);
    assert_eq!(rx.try_recv().unwrap().qos, 0);
    let retained: Vec<_> = (bus.retained_messages().into_iter())
        .map(|p| (p.topic.clone(), p.payload.to_string(), p.qos))
        .collect();
    assert_eq!(
        retained,
        vec![
            (
                "door/availability".to_string(),
                r#"{"state":"online"}"#.to_string(),
                1
            ),
            ("door".to_string(), "{}".to_string(), 0)
        ]
    );
}

/// zigbee2mqtt `retainedMessages` keep the publish options: the expiry (`retention`) is
/// sent again with the retained state after a reconnect.
#[test]
fn retained_state_keeps_its_expiry() {
    let bus = Bus::new();
    let mut rx = bus.subscribe();
    let d = Delivery {
        retain: true,
        qos: 2,
        expiry: Some(37),
    };
    bus.publish_with("door", "{}".to_string().into(), d, Scope::All);
    let p = rx.try_recv().unwrap();
    assert_eq!((p.qos, p.expiry), (2, Some(37)));
    let p = &bus.retained_messages()[0];
    assert_eq!((p.qos, p.expiry), (2, Some(37)));
    bus.publish_with("door", String::new().into(), d, Scope::All);
    assert!(bus.retained_messages().is_empty());
}

#[test]
fn retained_messages_are_cached_and_cleared() {
    let bus = Bus::new();
    bus.publish("bridge/state", "{}".into(), true);
    bus.publish("dev", "{\"a\":1}".into(), true);
    bus.publish("dev", String::new(), true);
    bus.publish("transient", "x".into(), false);
    assert_eq!(
        topics(bus.retained()),
        vec![("bridge/state".to_string(), "{}".to_string())]
    );
}

fn topics(messages: Vec<Arc<Published>>) -> Vec<(String, String)> {
    (messages.iter())
        .map(|p| (p.topic.clone(), p.payload.to_string()))
        .collect()
}

/// zigbee2mqtt's frontend sends a payload that parses as JSON as JSON, anything else (an
/// empty payload clearing a topic, `output: attribute` values) as a string.
#[test]
fn payloads_know_whether_they_are_json() {
    for json in [
        r#"{"state":"ON"}"#,
        "[1,2]",
        "12.5",
        "true",
        "null",
        r#""ON""#,
    ] {
        assert!(Body::new(json.into()).is_json(), "{json}");
    }
    for text in ["", "ON", "online", "{", "1 2"] {
        assert!(!Body::new(text.into()).is_json(), "{text}");
    }
}

/// zigbee2mqtt publishes with `stringify` (keys sorted, numbers as JavaScript writes them),
/// except the topics it writes with `JSON.stringify`; scalars are published as they are.
#[test]
fn json_payloads_are_published_sorted_unless_verbatim() {
    let sorted = Body::new(r#"{"state":"ON","brightness":254.0,"color":{"y":0.3,"x":0.1}}"#.into());
    assert_eq!(
        sorted,
        r#"{"brightness":254,"color":{"x":0.1,"y":0.3},"state":"ON"}"#
    );
    assert_eq!(
        Body::new("[{\"b\":1,\"a\":2}]".into()),
        r#"[{"a":2,"b":1}]"#
    );
    for scalar in ["21.50", "1e3", r#""ON""#, "ON", ""] {
        assert_eq!(Body::new(scalar.into()), scalar);
    }
    let verbatim = Body::verbatim(r#"{"state":"online","since":1}"#.into());
    assert_eq!(verbatim, r#"{"state":"online","since":1}"#);
    assert_eq!(verbatim.sorted(), r#"{"since":1,"state":"online"}"#);
}
