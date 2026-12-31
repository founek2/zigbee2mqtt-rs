//! Device and group state messages (zigbee2mqtt `controller.publishEntityState`): `last_seen`,
//! `device` (`mqtt.include_device_information`), and `advanced.output` (`<name>` with the JSON
//! state and / or `<name>/<attribute>` per attribute).

use serde::Serialize;
use serde_json::{Map, Value as Json};

use super::Bridge;
use crate::bus::{Body, Scope};
use app::config::{Delivery, LastSeen, Output};
use devices::{Payload, PayloadExt};
use model::database::DeviceRecord;
use protocol::types::{DeviceType, EntityId, Ieee};

/// `advanced.last_seen` formatting of a device's last seen time.
fn format_last_seen(ts: i64, mode: LastSeen) -> Option<Json> {
    let dt = chrono::DateTime::from_timestamp_millis(ts)?;
    match mode {
        LastSeen::Iso8601 => Some(Json::from(
            dt.to_rfc3339_opts(chrono::SecondsFormat::Millis, true),
        )),
        LastSeen::Iso8601Local => Some(Json::from(
            dt.with_timezone(&chrono::Local)
                .to_rfc3339_opts(chrono::SecondsFormat::Millis, false),
        )),
        LastSeen::Epoch => Some(Json::from(ts)),
        LastSeen::Disable => None,
    }
}

/// zigbee2mqtt `mqtt.include_device_information`: the `device` object of a state message
/// (values herdsman leaves `undefined` are left out).
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct DeviceInformation<'a> {
    friendly_name: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    model: Option<&'a str>,
    ieee_addr: Ieee,
    network_address: u16,
    #[serde(rename = "type")]
    device_type: DeviceType,
    #[serde(rename = "manufacturerID", skip_serializing_if = "Option::is_none")]
    manufacturer_id: Option<u16>,
    #[serde(skip_serializing_if = "Option::is_none")]
    power_source: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    application_version: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    stack_version: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    zcl_version: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    hardware_version: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    date_code: Option<&'a str>,
    #[serde(rename = "softwareBuildID", skip_serializing_if = "Option::is_none")]
    software_build_id: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    manufacturer_name: Option<&'a str>,
}

fn device_information(friendly_name: &str, model: Option<&str>, d: &DeviceRecord) -> Json {
    let info = DeviceInformation {
        friendly_name,
        model,
        ieee_addr: d.ieee_addr,
        network_address: d.nwk_addr,
        device_type: d.device_type,
        manufacturer_id: d.manuf_id,
        power_source: d.power_source.as_deref(),
        application_version: d.app_version,
        stack_version: d.stack_version,
        zcl_version: d.zcl_version,
        hardware_version: d.hw_version,
        date_code: d.date_code.as_deref(),
        software_build_id: d.sw_build_id.as_deref(),
        // the manufacturer name can contain \u0000 (home-assistant/core#85691)
        manufacturer_name: (d.manuf_name.as_deref()).map(|n| n.split('\0').next().unwrap_or(n)),
    };
    serde_json::to_value(info).expect("device information serializes")
}

/// zigbee2mqtt `iteratePayloadAttributeOutput`: the `<topic>/<attribute>` messages of a state.
/// `color` `{r, g, b}` is `r,g,b`, arrays are joined by `,`, objects are flattened into
/// `<key>-<sub key>`, `null` is empty, other values are their JSON (strings as they are).
fn attribute_messages(root: &str, payload: &Map<String, Json>, out: &mut Vec<(String, String)>) {
    for (key, value) in payload {
        let rgb = (key == "color")
            .then(|| value.as_object())
            .flatten()
            .filter(|c| ["r", "g", "b"].iter().all(|k| c.contains_key(*k)))
            .map(|c| Json::Array(vec![c["r"].clone(), c["g"].clone(), c["b"].clone()]));
        let value = rgb.as_ref().unwrap_or(value);
        let message = match value {
            Json::Null => String::new(),
            Json::Array(items) => items
                .iter()
                .map(protocol::js::string)
                .collect::<Vec<_>>()
                .join(","),
            Json::Object(sub) => {
                attribute_messages(&format!("{root}{key}-"), sub, out);
                continue;
            }
            Json::String(s) => s.clone(),
            other => other.to_string(),
        };
        out.push((format!("{root}{key}"), message));
    }
}

impl Bridge {
    /// `<friendly_name>`: the device state with `last_seen`, retained if configured.
    pub(super) fn publish_device_state(&self, ieee: Ieee, mut message: Map<String, Json>) {
        let dev = self.app.zigbee().device(ieee);
        let definition = dev
            .as_ref()
            .and_then(|d| self.app.zigbee().definition_for(d));
        let (topic, delivery, homeassistant, output) = self.app.read(|v| {
            let settings = &v.config.settings();
            let name = v.config.friendly_name(ieee);
            if settings.mqtt.include_device_information
                && let Some(d) = &dev
            {
                let model = definition.as_ref().map(|def| def.model.as_str());
                message.set("device", device_information(&name, model, d));
            }
            let last_seen = settings.advanced.last_seen;
            if let Some(ts) = dev.as_ref().and_then(|d| d.last_seen)
                && let Some(value) = format_last_seen(ts, last_seen)
            {
                message.set("last_seen", value);
            }
            let device = v.config.device(ieee);
            (
                name,
                device.delivery(),
                settings.homeassistant.enabled,
                settings.advanced.output,
            )
        });
        if homeassistant {
            let supports_ota = definition.as_ref().is_some_and(|def| def.ota.is_some());
            crate::homeassistant::adjust_message(&mut message, supports_ota);
        }
        self.publish_entity_state(&topic, message, delivery, output);
    }

    /// `<friendly_name>/availability` (zigbee2mqtt availability `publishAvailability`):
    /// retained, QoS 1; the topic of a renamed entity's old name is cleared first.
    pub(super) fn publish_availability(
        &self,
        entity: EntityId,
        online: bool,
        renamed_from: Option<&str>,
    ) {
        if let Some(from) = renamed_from {
            let cleared = Body::verbatim(String::new());
            let topic = format!("{from}/availability");
            (self.bus).publish_with(&topic, cleared, Delivery::retained(1), Scope::All);
        }
        let name = match entity {
            EntityId::Device(ieee) => self.app.friendly_name(ieee),
            EntityId::Group(id) => self.app.group_name(id),
        };
        // written with `JSON.stringify` by zigbee2mqtt
        let payload = super::payloads::online_payload(online);
        let topic = format!("{name}/availability");
        (self.bus).publish_with(
            &topic,
            Body::verbatim(payload),
            Delivery::retained(1),
            Scope::All,
        );
    }

    /// `<group friendly_name>`: the group state, retained if configured.
    pub(super) fn publish_group_state(&self, id: u16, mut message: Map<String, Json>) {
        let settings = self.app.group_settings(id);
        let (homeassistant, output) = self.app.read(|v| {
            let s = &v.config.settings();
            (s.homeassistant.enabled, s.advanced.output)
        });
        if homeassistant {
            crate::homeassistant::adjust_message(&mut message, false);
        }
        let topic = settings
            .friendly_name
            .clone()
            .unwrap_or_else(|| id.to_string());
        self.publish_entity_state(&topic, message, settings.delivery(), output);
    }

    /// The JSON state (to MQTT and the frontend) and / or the attribute messages (MQTT only,
    /// zigbee2mqtt's frontend gets the JSON state only).
    fn publish_entity_state(
        &self,
        topic: &str,
        message: Map<String, Json>,
        delivery: Delivery,
        output: Output,
    ) {
        if message.is_empty() {
            return;
        }
        if output.attributes() {
            let mut messages = vec![];
            attribute_messages(&format!("{topic}/"), &message, &mut messages);
            for (attribute_topic, payload) in messages {
                (self.bus).publish_with(&attribute_topic, payload.into(), delivery, Scope::Mqtt);
            }
        }
        if output.json() {
            let payload = Json::Object(message).to_string();
            (self.bus).publish_with(topic, payload.into(), delivery, Scope::All);
        } else {
            // the frontend still gets the state (zigbee2mqtt frontend `onPublishEntityState`)
            let payload = Json::Object(message).to_string();
            let delivery = Delivery::default();
            (self.bus).publish_with(topic, payload.into(), delivery, Scope::Frontend);
        }
    }

    /// zigbee2mqtt `advanced.cache_state_send_on_startup`: the cached state of every device and
    /// group, published at start, as fast as MQTT takes them.
    pub(super) async fn publish_cached_states(&self) {
        let records = self.app.zigbee().devices();
        let (send, devices, groups) = self.app.read(|v| {
            let a = &v.config.settings().advanced;
            let devices: Vec<_> = (records.iter())
                .filter(|d| !d.is_coordinator())
                .filter_map(|d| Some((d.ieee_addr, Payload::clone(v.states.get(d.ieee_addr)?))))
                .collect();
            let groups: Vec<_> = (v.config.settings().groups.keys())
                .filter_map(|id| {
                    let id = id.parse::<u16>().ok()?;
                    Some((id, Payload::clone(v.states.get(EntityId::Group(id))?)))
                })
                .collect();
            (
                a.cache_state && a.cache_state_send_on_startup,
                devices,
                groups,
            )
        });
        if !send {
            return;
        }
        for (ieee, state) in devices {
            self.bus.room().await;
            self.publish_device_state(ieee, state);
        }
        for (id, state) in groups {
            self.bus.room().await;
            self.publish_group_state(id, state);
        }
    }

    /// Device states sent to a newly connected WebSocket client.
    pub fn all_states(&self) -> Vec<(String, Json)> {
        let records = self.app.zigbee().devices();
        self.app.read(|v| {
            let last_seen = v.config.settings().advanced.last_seen;
            (records.iter())
                .filter(|d| !d.is_coordinator())
                .map(|d| {
                    let mut s = v
                        .states
                        .get(d.ieee_addr)
                        .map(|s| Payload::clone(s))
                        .unwrap_or_default();
                    if let Some(value) = d.last_seen.and_then(|ts| format_last_seen(ts, last_seen))
                    {
                        s.set("last_seen", value);
                    }
                    (v.config.friendly_name(d.ieee_addr), Json::Object(s))
                })
                .chain(v.config.settings().groups.iter().filter_map(|(id, g)| {
                    let state = v.states.get(EntityId::Group(id.parse().ok()?))?;
                    let name = g.friendly_name.clone().unwrap_or_else(|| id.clone());
                    Some((name, Json::Object(Payload::clone(state))))
                }))
                .collect()
        })
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    /// `<name>/availability` like zigbee2mqtt's availability extension: retained, QoS 1, and
    /// a renamed group's old topic cleared first.
    #[tokio::test]
    async fn availability_topics_like_zigbee2mqtt() {
        let yaml = "homeassistant:\n  enabled: false\ngroups:\n  '5':\n    friendly_name: room\n";
        let (bridge, bus, dir) = super::super::test_support::test_bridge("availability", yaml);
        let mut rx = bus.subscribe();
        let lamp = Ieee(0x0012_4b00_0000_0001);
        bridge.publish_availability(EntityId::Device(lamp), true, None);
        bridge.publish_availability(EntityId::Group(5), false, Some("old room"));
        let published: Vec<_> = std::iter::from_fn(|| rx.try_recv().ok())
            .map(|p| (p.topic.clone(), p.payload.to_string(), p.retain, p.qos))
            .collect();
        let message =
            |topic: &str, payload: &str| (topic.to_string(), payload.to_string(), true, 1);
        assert_eq!(
            published,
            [
                message("0x00124b0000000001/availability", r#"{"state":"online"}"#),
                message("old room/availability", ""),
                message("room/availability", r#"{"state":"offline"}"#),
            ]
        );
        let _ = std::fs::remove_dir_all(dir);
    }

    fn attributes(payload: Json) -> Vec<(String, String)> {
        let mut out = vec![];
        attribute_messages("lamp/", payload.as_object().unwrap(), &mut out);
        out
    }

    /// zigbee2mqtt controller.test.ts "Should publish entity state attribute output".
    #[test]
    fn attribute_output_like_zigbee2mqtt() {
        let out = attributes(json!({
            "state": "ON", "brightness": 200, "color_temp": 370, "linkquality": 99,
            "color": {"r": 100, "g": 50, "b": 10}, "test": null, "test1": [1, 2],
            "dummy": {"1": "yes", "2": "no"}, "on": true,
        }));
        let expected = [
            ("lamp/state", "ON"),
            ("lamp/brightness", "200"),
            ("lamp/color_temp", "370"),
            ("lamp/linkquality", "99"),
            ("lamp/color", "100,50,10"),
            ("lamp/test", ""),
            ("lamp/test1", "1,2"),
            ("lamp/dummy-1", "yes"),
            ("lamp/dummy-2", "no"),
            ("lamp/on", "true"),
        ];
        let out: Vec<(&str, &str)> = out.iter().map(|(t, p)| (t.as_str(), p.as_str())).collect();
        assert_eq!(out, expected);
    }

    /// A color without r/g/b (xy) is flattened like any object.
    #[test]
    fn xy_color_is_flattened() {
        let out = attributes(json!({"color": {"x": 0.4, "y": 0.5}}));
        assert_eq!(
            out,
            [
                ("lamp/color-x".to_string(), "0.4".to_string()),
                ("lamp/color-y".to_string(), "0.5".to_string())
            ]
        );
    }

    #[test]
    fn manufacturer_name_is_cut_at_nul() {
        let d: DeviceRecord = serde_json::from_value(json!({
            "id": 2, "type": "Router", "ieeeAddr": "0x01", "nwkAddr": 1234,
            "manufName": "IKEA\u{0}\u{0}", "manufId": 4476, "powerSource": "Mains (single phase)",
        }))
        .unwrap();
        let info = device_information("lamp", Some("LED1545G12"), &d);
        assert_eq!(info["manufacturerName"], "IKEA");
        assert_eq!(info["networkAddress"], 1234);
        assert_eq!(info["type"], "Router");
        assert_eq!(info["model"], "LED1545G12");
        // `undefined` in herdsman: left out
        assert!(info.get("applicationVersion").is_none());
        assert!(info.get("dateCode").is_none());
    }

    /// zigbee2mqtt `publishEntityState`: a device's or group's `qos` and `retention`
    /// (`messageExpiryInterval`) apply to its JSON state and to its attribute messages.
    #[tokio::test]
    async fn qos_and_retention_of_the_entity() {
        use crate::bus::Scope;

        let yaml = "homeassistant:\n  enabled: false\nmqtt:\n  version: 5\nadvanced:\n  output: attribute_and_json\n\
                    devices:\n  '0x00124b0000000001':\n    friendly_name: lamp\n    qos: 1\n    retention: 37\n\
                    groups:\n  '5':\n    friendly_name: room\n    retain: true\n    qos: 2\n    retention: 10\n";
        let (bridge, bus, dir) = super::super::test_support::test_bridge("retention", yaml);
        let mut rx = bus.subscribe();

        let state = |v: Json| v.as_object().unwrap().clone();
        bridge.publish_device_state(Ieee(0x0012_4b00_0000_0001), state(json!({"state": "ON"})));
        bridge.publish_group_state(5, state(json!({"state": "OFF"})));
        let published: Vec<_> = std::iter::from_fn(|| rx.try_recv().ok())
            .map(|p| (p.topic.clone(), p.scope, p.retain, p.qos, p.expiry))
            .collect();
        assert_eq!(
            published,
            [
                ("lamp/state".to_string(), Scope::Mqtt, false, 1, Some(37)),
                ("lamp".to_string(), Scope::All, false, 1, Some(37)),
                ("room/state".to_string(), Scope::Mqtt, true, 2, Some(10)),
                ("room".to_string(), Scope::All, true, 2, Some(10)),
            ]
        );
        let _ = std::fs::remove_dir_all(dir);
    }

    /// The WebSocket embeds a payload as it was published. For everything the bridge publishes
    /// that is byte for byte the frame it sent before, when it parsed the payload and
    /// serialised it again.
    #[tokio::test]
    async fn websocket_frames_are_unchanged() {
        use std::sync::Arc;

        use crate::bus::{Bus, frame, tests::reference_frame};
        use app::ota::Ota;
        use app::test_support::{controller_in, test_dir};
        use app::{AppEvent, Event};
        use model::tasks::Tasks;
        use zigbee::CoreEvent;

        let smoke = Ieee(0xc4d8_c8ff_fe12_1215);
        let records = [
            json!({
                "id": 2, "type": "EndDevice", "ieeeAddr": smoke, "nwkAddr": 59453,
                "manufName": "_TZE284_0zaf1cr8", "modelId": "TS0601", "epList": [1],
                "endpoints": {}, "interviewCompleted": true, "meta": {}, "lastSeen": 1_700_000_000_000_i64
            }),
            json!({
                "id": 3, "type": "EndDevice", "ieeeAddr": "0xa4c1380f2d12ffff", "nwkAddr": 27563,
                "manufName": "SONOFF", "modelId": "SNZB-02DR2", "epList": [1],
                "endpoints": {}, "interviewCompleted": true, "meta": {"configured": 1}
            }),
            json!({
                "id": 4, "type": "EndDevice", "ieeeAddr": "0x00158d0001234567", "nwkAddr": 4660,
                "manufName": "Shelly", "modelId": "BLU Remote Control ZB", "epList": [1],
                "endpoints": {}, "interviewCompleted": true, "meta": {}
            }),
        ];
        let yaml = "homeassistant:\n  enabled: false\ndevices:\n  '0xc4d8c8fffe121215':\n    friendly_name: Kuchyň \"kouř\"\ngroups:\n  '5':\n    friendly_name: room\n";
        let dir = test_dir("frames");
        let app = controller_in(&dir, yaml, &records);
        let (ota_extension, ota) = Ota::new(&dir);
        app::test_support::spawn_extension(&app, ota_extension);
        let bus = Arc::new(Bus::new());
        let bridge = Bridge::new(
            app,
            bus.clone(),
            ota,
            json!({"type": "object"}),
            Tasks::new(),
        );
        let mut rx = bus.subscribe();

        let state = |v: Json| v.as_object().unwrap().clone();
        bridge.publish_all();
        bridge.publish_device_state(
            smoke,
            state(json!({"smoke": false, "battery": 100, "temperature": 21.37, "humidity": 48.1})),
        );
        bridge.publish_group_state(5, state(json!({"state": "ON", "brightness": 254})));
        bridge.on_event(Event::Core(CoreEvent::DeviceJoined { ieee: smoke }));
        bridge.on_event(Event::App(AppEvent::DeviceRemoved {
            ieee: smoke,
            friendly_name: "Kuchyň \"kouř\"".into(),
        }));
        bridge.bus.log("info", "z2m: \"quoted\" \\ line\nbreak");
        bridge.flush().await;

        let messages: Vec<_> = std::iter::from_fn(|| rx.try_recv().ok()).collect();
        let topics: Vec<&str> = messages.iter().map(|p| p.topic.as_str()).collect();
        for topic in [
            "bridge/info",
            "bridge/devices",
            "bridge/groups",
            "bridge/definitions",
        ] {
            assert!(topics.contains(&topic), "{topic} in {topics:?}");
        }
        for p in &messages {
            assert_eq!(
                frame(&p.topic, &p.payload),
                reference_frame(&p.topic, &p.payload),
                "{}",
                p.topic
            );
        }
        std::fs::remove_dir_all(dir).ok();
    }
}
