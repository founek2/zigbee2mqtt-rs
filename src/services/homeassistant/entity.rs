//! Entities: ids, names, options and the `device` object of discovery configs.

use serde_json::{Map, Value as Json, json};

use super::{Entity, HomeAssistant};
use crate::devices::PayloadExt;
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
                o.set("ID", json!(format!("bridge_{}", self.bridge.ieee)));
                o.set("homeassistant", json!({"name": "Zigbee2MQTT Bridge"}));
                o
            }
            Entity::Device(ieee) => {
                let s = self.io.device_settings(ieee);
                let mut o = s.options;
                o.set("ID", json!(ieee));
                if let Some(d) = s.disabled {
                    o.set("disabled", d);
                }
                o
            }
            Entity::Group(id) => {
                let mut o = self
                    .group(*id)
                    .map(|g| g.settings.options)
                    .unwrap_or_default();
                o.set("ID", json!(id));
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
        p.set("identifiers", json!([identifier]));
        p.set("name", name);
        p.set(
            "sw_version",
            json!(format!("Zigbee2MQTT {}", self.options.version)),
        );
        let url = self.options.frontend_url.clone().unwrap_or_default();
        match entity {
            Entity::Device(ieee) => {
                let dev = self.io.device(ieee)?;
                let def = self.io.definition_for(&dev)?;
                p.set("model", json!(def.description));
                p.set("model_id", json!(def.model));
                p.set("manufacturer", json!(def.vendor));
                if let Some(sw) = &dev.sw_build_id {
                    p.set("sw_version", json!(sw));
                }
                if let Some(hw) = dev.hw_version {
                    p.set("hw_version", json!(hw.to_string()));
                }
                // windfront (the default frontend) URLs contain the instance id
                p.set(
                    "configuration_url",
                    json!(format!("{url}/#/device/0/{ieee}/info")),
                );
            }
            Entity::Group(id) => {
                p.set("model", "Group");
                p.set("manufacturer", "Zigbee2MQTT");
                p.set("configuration_url", json!(format!("{url}/#/group/0/{id}")));
            }
            Entity::Bridge => {
                p.set("model", "Bridge");
                p.set("manufacturer", "Zigbee2MQTT");
                p.set(
                    "hw_version",
                    json!(format!(
                        "{} {}",
                        self.bridge.coordinator_type, self.bridge.firmware
                    )),
                );
                p.set("sw_version", json!(self.options.version));
                p.set("configuration_url", json!(format!("{url}/#/settings")));
            }
        }
        if url.is_empty() {
            p.shift_remove("configuration_url");
        }
        if *entity != Entity::Bridge {
            p.set("via_device", json!(self.bridge_identifier()));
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
