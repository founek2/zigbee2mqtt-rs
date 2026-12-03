//! Entities: ids, names, options and the `device` object of discovery configs.

use serde_json::{Map, Value as Json, json};

use super::{Entity, HomeAssistant};
use crate::herdsman::GroupInfo;
use crate::js;
use crate::services::DeviceIo;

impl<C: DeviceIo> HomeAssistant<C> {
    pub(super) fn device_ids(&self) -> Vec<String> {
        self.io
            .devices()
            .into_iter()
            .filter(|d| !d.is_coordinator())
            .map(|d| d.ieee_addr)
            .collect()
    }

    pub(super) fn group_ids(&self) -> Vec<u16> {
        self.io.groups().into_iter().map(|g| g.id).collect()
    }

    pub(super) fn group(&self, id: u16) -> Option<GroupInfo> {
        self.io.groups().into_iter().find(|g| g.id == id)
    }

    /// The key of the entity in [`super::Discovered`] (zigbee2mqtt's `entity.ID`).
    pub(super) fn id(&self, entity: &Entity) -> String {
        match entity {
            Entity::Bridge => self.bridge.ieee.clone(),
            Entity::Device(ieee) => ieee.clone(),
            Entity::Group(id) => id.to_string(),
        }
    }

    pub(super) fn name(&self, entity: &Entity) -> String {
        match entity {
            Entity::Bridge => "bridge".into(),
            Entity::Device(ieee) => self.io.friendly_name(ieee),
            Entity::Group(id) => self
                .group(*id)
                .and_then(|g| g.settings.friendly_name)
                .unwrap_or_else(|| id.to_string()),
        }
    }

    /// `entity.options` (device options from configuration.yaml, the bridge's fixed ones).
    pub(super) fn entity_options(&self, entity: &Entity) -> Map<String, Json> {
        match entity {
            Entity::Bridge => {
                let mut o = Map::new();
                o.insert("ID".into(), json!(format!("bridge_{}", self.bridge.ieee)));
                o.insert(
                    "homeassistant".into(),
                    json!({"name": "Zigbee2MQTT Bridge"}),
                );
                o
            }
            Entity::Device(ieee) => {
                let s = self.io.device_settings(ieee);
                let mut o = s.options;
                o.insert("ID".into(), json!(ieee));
                if let Some(d) = s.disabled {
                    o.insert("disabled".into(), json!(d));
                }
                o
            }
            Entity::Group(id) => {
                let mut o = self
                    .group(*id)
                    .map(|g| g.settings.options)
                    .unwrap_or_default();
                o.insert("ID".into(), json!(id));
                o
            }
        }
    }

    pub(super) fn origin(&self) -> Json {
        json!({"name": "Zigbee2MQTT", "sw": self.options.version, "url": "https://www.zigbee2mqtt.io"})
    }

    pub(super) fn bridge_identifier(&self) -> String {
        format!("zigbee2mqtt_bridge_{}", self.bridge.ieee)
    }

    /// `getDevicePayload`; `None` for a device without definition.
    pub(super) fn device_payload(
        &self,
        entity: &Entity,
        options: &Map<String, Json>,
    ) -> Option<Json> {
        let mut name = self.name(entity);
        if let Some(n) = options
            .get("homeassistant")
            .and_then(|h| h.get("name"))
            .and_then(Json::as_str)
        {
            name = n.to_string();
        }
        let id = options.get("ID").map(js::string).unwrap_or_default();
        let identifier = match entity {
            Entity::Group(_) => format!("zigbee2mqtt_{}_{id}", self.encoded_base_topic()),
            _ => format!("zigbee2mqtt_{id}"),
        };
        let mut p = Map::new();
        p.insert("identifiers".into(), json!([identifier]));
        p.insert("name".into(), json!(name));
        p.insert(
            "sw_version".into(),
            json!(format!("Zigbee2MQTT {}", self.options.version)),
        );
        let url = self.options.frontend_url.clone().unwrap_or_default();
        match entity {
            Entity::Device(ieee) => {
                let dev = self.io.device(ieee)?;
                let def = self.io.definition_for(&dev)?;
                p.insert("model".into(), json!(def.description));
                p.insert("model_id".into(), json!(def.model));
                p.insert("manufacturer".into(), json!(def.vendor));
                if let Some(sw) = &dev.sw_build_id {
                    p.insert("sw_version".into(), json!(sw));
                }
                if let Some(hw) = dev.hw_version {
                    p.insert("hw_version".into(), json!(hw.to_string()));
                }
                // windfront (the default frontend) URLs contain the instance id
                p.insert(
                    "configuration_url".into(),
                    json!(format!("{url}/#/device/0/{ieee}/info")),
                );
            }
            Entity::Group(id) => {
                p.insert("model".into(), json!("Group"));
                p.insert("manufacturer".into(), json!("Zigbee2MQTT"));
                p.insert(
                    "configuration_url".into(),
                    json!(format!("{url}/#/group/0/{id}")),
                );
            }
            Entity::Bridge => {
                p.insert("model".into(), json!("Bridge"));
                p.insert("manufacturer".into(), json!("Zigbee2MQTT"));
                p.insert(
                    "hw_version".into(),
                    json!(format!(
                        "{} {}",
                        self.bridge.coordinator_type, self.bridge.firmware
                    )),
                );
                p.insert("sw_version".into(), json!(self.options.version));
                p.insert(
                    "configuration_url".into(),
                    json!(format!("{url}/#/settings")),
                );
            }
        }
        if url.is_empty() {
            p.shift_remove("configuration_url");
        }
        if *entity != Entity::Bridge {
            p.insert("via_device".into(), json!(self.bridge_identifier()));
        }
        Some(Json::Object(p))
    }

    /// `isAvailabilityEnabledForEntity` of a group: enabled for all its member devices.
    pub(super) fn group_availability_enabled(&self, id: u16) -> bool {
        self.group(id).is_none_or(|g| {
            g.members
                .iter()
                .filter(|m| self.io.device(&m.device_ieee_addr).is_some())
                .all(|m| {
                    let entity = Entity::Device(m.device_ieee_addr.clone());
                    self.availability_enabled(&self.entity_options(&entity))
                })
        })
    }

    pub(super) fn availability_enabled(&self, options: &Map<String, Json>) -> bool {
        if options.get("disabled").is_some_and(js::truthy) {
            return false;
        }
        match options.get("availability") {
            Some(a) if !a.is_null() => js::truthy(a),
            _ => self.options.availability,
        }
    }

    /// The `<id>` part of discovery topics: the IEEE address, `<encoded base topic>_<ieee>` for
    /// the bridge, `<encoded base topic>_<group id>` for groups.
    pub(super) fn discovery_key(&self, entity: &Entity) -> String {
        match entity {
            Entity::Device(ieee) => ieee.clone(),
            Entity::Bridge => format!("{}_{}", self.encoded_base_topic(), self.bridge.ieee),
            Entity::Group(id) => format!("{}_{id}", self.encoded_base_topic()),
        }
    }

    /// `getEncodedBaseTopic`: the char codes of `base_topic`, concatenated.
    pub(super) fn encoded_base_topic(&self) -> String {
        self.options
            .base_topic
            .encode_utf16()
            .map(|c| c.to_string())
            .collect()
    }
}
