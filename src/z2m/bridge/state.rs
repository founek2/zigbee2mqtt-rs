//! Device and group state messages (zigbee2mqtt `controller.publishEntityState`): `last_seen`,
//! `device` (`mqtt.include_device_information`), and `advanced.output` (`<name>` with the JSON
//! state and / or `<name>/<attribute>` per attribute).

use serde_json::{Map, Value as Json, json};

use super::Bridge;
use crate::config::Output;
use crate::database::DeviceRecord;
use crate::devices::PayloadExt;

/// `advanced.last_seen` formatting of a device's last seen time.
fn format_last_seen(ts: i64, mode: &str) -> Option<Json> {
    let dt = chrono::DateTime::from_timestamp_millis(ts)?;
    match mode {
        "ISO_8601" => Some(json!(
            dt.to_rfc3339_opts(chrono::SecondsFormat::Millis, true)
        )),
        "ISO_8601_local" => Some(json!(
            dt.with_timezone(&chrono::Local)
                .to_rfc3339_opts(chrono::SecondsFormat::Millis, false)
        )),
        "epoch" => Some(json!(ts)),
        _ => None,
    }
}

/// zigbee2mqtt `mqtt.include_device_information`: the `device` object of a state message.
fn device_information(friendly_name: &str, model: Option<&str>, d: &DeviceRecord) -> Json {
    json!({
        "friendlyName": friendly_name,
        "model": model,
        "ieeeAddr": d.ieee_addr,
        "networkAddress": d.nwk_addr,
        "type": d.device_type,
        "manufacturerID": d.manuf_id,
        "powerSource": d.power_source,
        "applicationVersion": d.app_version,
        "stackVersion": d.stack_version,
        "zclVersion": d.zcl_version,
        "hardwareVersion": d.hw_version,
        "dateCode": d.date_code,
        "softwareBuildID": d.sw_build_id,
        // the manufacturer name can contain \u0000 (home-assistant/core#85691)
        "manufacturerName": d.manuf_name.as_deref().map(|n| n.split('\0').next().unwrap_or(n)),
    })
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
            .map(|c| json!([c["r"], c["g"], c["b"]]));
        let value = rgb.as_ref().unwrap_or(value);
        let message = match value {
            Json::Null => String::new(),
            Json::Array(items) => items
                .iter()
                .map(crate::js::string)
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

/// How an entity's state messages are published: its `retain` and `retention` settings.
#[derive(Debug, Clone, Copy)]
struct Delivery {
    retain: bool,
    /// MQTT 5 message expiry (seconds)
    expiry: Option<u32>,
}

impl Bridge {
    /// `<friendly_name>`: the device state with `last_seen`, retained if configured.
    pub(super) fn publish_device_state(&self, ieee: &str, mut message: Map<String, Json>) {
        let dev = self.controller.device(ieee);
        let definition = dev.as_ref().and_then(|d| self.controller.definition_for(d));
        let (topic, delivery, homeassistant, output) = self.controller.read(|v| {
            let settings = &v.config.settings;
            let name = v.config.friendly_name(ieee);
            if settings.mqtt.include_device_information
                && let Some(d) = &dev
            {
                let model = definition.as_ref().map(|def| def.model.as_str());
                message.set("device", device_information(&name, model, d));
            }
            let last_seen = &settings.advanced.last_seen;
            if let Some(ts) = v.db.by_ieee(ieee).and_then(|d| d.last_seen)
                && let Some(value) = format_last_seen(ts, last_seen)
            {
                message.set("last_seen", value);
            }
            let device = v.config.device(ieee);
            (
                name,
                Delivery {
                    retain: device.retain.unwrap_or(false),
                    expiry: device.retention(),
                },
                settings.homeassistant.enabled,
                settings.advanced.output,
            )
        });
        if homeassistant {
            let supports_ota = definition.as_ref().is_some_and(|def| def.ota.is_some());
            crate::services::homeassistant::adjust_message(&mut message, supports_ota);
        }
        self.publish_entity_state(&topic, message, delivery, output);
    }

    /// `<group friendly_name>`: the group state, retained if configured.
    pub(super) fn publish_group_state(&self, id: u16, mut message: Map<String, Json>) {
        let settings = self.controller.group_settings(id);
        let (homeassistant, output) = self.controller.read(|v| {
            let s = &v.config.settings;
            (s.homeassistant.enabled, s.advanced.output)
        });
        if homeassistant {
            crate::services::homeassistant::adjust_message(&mut message, false);
        }
        let topic = settings
            .friendly_name
            .clone()
            .unwrap_or_else(|| id.to_string());
        let delivery = Delivery {
            retain: settings.retain.unwrap_or(false),
            expiry: settings.retention(),
        };
        self.publish_entity_state(&topic, message, delivery, output);
    }

    /// The JSON state (to MQTT and the frontend) and / or the attribute messages (MQTT only,
    /// zigbee2mqtt's frontend gets the JSON state only).
    fn publish_entity_state(
        &self,
        topic: &str,
        message: Map<String, Json>,
        Delivery { retain, expiry }: Delivery,
        output: Output,
    ) {
        if message.is_empty() {
            return;
        }
        if output.attributes() {
            let mut messages = vec![];
            attribute_messages(&format!("{topic}/"), &message, &mut messages);
            for (attribute_topic, payload) in messages {
                self.bus
                    .publish_mqtt(&attribute_topic, payload, retain, expiry);
            }
        }
        if output.json() {
            let payload = Json::Object(message).to_string();
            self.bus.publish_state(topic, payload, retain, expiry);
        } else {
            // the frontend still gets the state (zigbee2mqtt frontend `onPublishEntityState`)
            self.bus
                .publish_frontend(topic, Json::Object(message).to_string());
        }
    }

    /// zigbee2mqtt `advanced.cache_state_send_on_startup`: the cached state of every device and
    /// group, published at start.
    pub(super) fn publish_cached_states(&self) {
        let (send, devices, groups) = self.controller.read(|v| {
            let a = &v.config.settings.advanced;
            let devices: Vec<_> = (v.db.devices().iter())
                .filter(|d| !d.is_coordinator())
                .filter_map(|d| Some((d.ieee_addr.clone(), v.states.get(&d.ieee_addr)?.clone())))
                .collect();
            let groups: Vec<_> = (v.config.settings.groups.keys())
                .filter_map(|id| Some((id.parse::<u16>().ok()?, v.states.get(id)?.clone())))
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
            self.publish_device_state(&ieee, state);
        }
        for (id, state) in groups {
            self.publish_group_state(id, state);
        }
    }

    /// Device states sent to a newly connected WebSocket client.
    pub fn all_states(&self) -> Vec<(String, Json)> {
        self.controller.read(|v| {
            let last_seen = &v.config.settings.advanced.last_seen;
            v.db.devices()
                .iter()
                .filter(|d| !d.is_coordinator())
                .map(|d| {
                    let mut s = v.states.get(&d.ieee_addr).cloned().unwrap_or_default();
                    if let Some(value) = d.last_seen.and_then(|ts| format_last_seen(ts, last_seen))
                    {
                        s.set("last_seen", value);
                    }
                    (v.config.friendly_name(&d.ieee_addr), Json::Object(s))
                })
                .chain(v.config.settings.groups.iter().filter_map(|(id, g)| {
                    let state = v.states.get(id)?;
                    let name = g.friendly_name.clone().unwrap_or_else(|| id.clone());
                    Some((name, Json::Object(state.clone())))
                }))
                .collect()
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
    }

    /// zigbee2mqtt `publishEntityState`: a device's or group's `retention` is the
    /// `messageExpiryInterval` of its JSON state and of its attribute messages.
    #[tokio::test]
    async fn retention_is_the_message_expiry() {
        use crate::adapter::NetworkInfo;
        use crate::bus::{Bus, Scope};
        use crate::config::Config;
        use crate::database::Database;
        use crate::devices::Registry;
        use crate::herdsman::Controller;
        use std::sync::Arc;

        let dir = std::env::temp_dir().join(format!("z2m-rs-retention-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let yaml = "homeassistant: false\nmqtt:\n  version: 5\nadvanced:\n  output: attribute_and_json\n\
                    devices:\n  '0x01':\n    friendly_name: lamp\n    retention: 37\n\
                    groups:\n  '5':\n    friendly_name: room\n    retain: true\n    retention: 10\n";
        std::fs::write(dir.join("configuration.yaml"), yaml).unwrap();
        std::fs::write(dir.join("database.db"), "").unwrap();
        let network = NetworkInfo {
            pan_id: 0x1a62,
            extended_pan_id: "0xdddddddddddddddd".into(),
            channel: 11,
            ieee: "0x00124b0011223344".into(),
            firmware: "test".into(),
            coordinator_type: "zStack3x0",
        };
        let config = Config::load(&dir.join("configuration.yaml")).unwrap();
        let db = Database::load(&dir.join("database.db")).unwrap();
        let registry = Registry::bundled_for_tests();
        let controller = Arc::new(Controller::new(None, network, registry, config, db, &dir));
        let ota = crate::services::ota::Ota::spawn(
            controller.clone(),
            Default::default(),
            &dir,
            controller.subscribe(),
        );
        let bus = Arc::new(Bus::new());
        let bridge = Bridge::new(controller, bus.clone(), ota);
        let mut rx = bus.subscribe();

        let state = |v: Json| v.as_object().unwrap().clone();
        bridge.publish_device_state("0x01", state(json!({"state": "ON"})));
        bridge.publish_group_state(5, state(json!({"state": "OFF"})));
        let published: Vec<_> = std::iter::from_fn(|| rx.try_recv().ok())
            .map(|p| (p.topic, p.scope, p.retain, p.expiry))
            .collect();
        assert_eq!(
            published,
            [
                ("lamp/state".to_string(), Scope::Mqtt, false, Some(37)),
                ("lamp".to_string(), Scope::All, false, Some(37)),
                ("room/state".to_string(), Scope::Mqtt, true, Some(10)),
                ("room".to_string(), Scope::All, true, Some(10)),
            ]
        );
        let _ = std::fs::remove_dir_all(dir);
    }
}
