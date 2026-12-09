//! The retained snapshots `bridge/devices`, `bridge/groups` and `bridge/definitions`
//! (zigbee2mqtt `publishDevices`, `publishGroups`, `publishDefinitions`).

use std::collections::HashSet;
use std::sync::Arc;

use serde_json::{Map, Value as Json, json};

use super::Bridge;
use crate::config::DeviceSettings;
use crate::database::{BindTarget, DeviceRecord, EndpointRecord, InterviewState, scene_list};
use crate::protocol::zcl;
use crate::types::Ieee;

/// What a bind can point to: herdsman leaves out a bind whose target is not in the database.
struct Targets {
    groups: HashSet<u16>,
    endpoints: HashSet<(Ieee, u8)>,
}

impl Bridge {
    pub fn devices_json(&self) -> Json {
        let records = self.app.zigbee().devices();
        let targets = Targets {
            groups: (self.app.zigbee())
                .read(|v| v.db.groups().iter().map(|g| g.group_id).collect()),
            endpoints: (records.iter())
                .flat_map(|d| d.endpoints.keys().map(|ep| (d.ieee_addr, *ep)))
                .collect(),
        };
        let devices: Vec<(Arc<DeviceRecord>, Arc<DeviceSettings>, String)> = self.app.read(|v| {
            records
                .into_iter()
                .map(|d| {
                    let ieee = d.ieee_addr;
                    (d, v.config.device(ieee), v.config.friendly_name(ieee))
                })
                .collect()
        });
        Json::Array(
            devices
                .iter()
                .map(|(d, settings, name)| self.device_json(d, settings, name, &targets))
                .collect(),
        )
    }

    fn device_json(
        &self,
        d: &DeviceRecord,
        settings: &DeviceSettings,
        friendly_name: &str,
        targets: &Targets,
    ) -> Json {
        let definition = self.app.zigbee().definition_for(d);
        let disabled = settings.disabled.unwrap_or(false);
        // herdsman-converters adds a device's custom clusters on its `start` event, which
        // zigbee2mqtt doesn't send to a disabled device
        let clusters = (definition.as_ref())
            .filter(|_| !disabled)
            .map(|def| def.clusters())
            .unwrap_or_default();
        let endpoints: Map<String, Json> = (d.endpoints.iter())
            .map(|(id, ep)| {
                // zigbee2mqtt `device.endpointName`: unnamed (and `default`) endpoints have no
                // `name` key (`undefined` is left out of the JSON)
                let name = (definition.as_ref())
                    .and_then(|def| def.endpoints.name_of(Some(d), ep.ep_id))
                    .filter(|n| n != "default");
                (id.to_string(), endpoint_json(ep, name, clusters, targets))
            })
            .collect();
        let state = d.interview_state();
        let mut entry = json!({
            "ieee_address": d.ieee_addr,
            "type": d.device_type,
            "network_address": d.nwk_addr,
            "supported": d.is_coordinator() || definition.as_ref().is_some_and(|d| d.is_supported()),
            "friendly_name": if d.is_coordinator() { "Coordinator" } else { friendly_name },
            "disabled": disabled,
            "description": settings.description,
            "power_source": d.power_source,
            "software_build_id": d.sw_build_id,
            "date_code": d.date_code,
            "model_id": d.model_id,
            "interviewing": state == InterviewState::InProgress,
            "interview_completed": state == InterviewState::Successful,
            "interview_state": state,
            "manufacturer": d.manuf_name,
            "endpoints": endpoints,
        });
        if let Some(def) = &definition {
            entry["definition"] = def.payload_with(Some(d), &settings.options);
        }
        // zigbee2mqtt omits undefined values
        if let Some(m) = entry.as_object_mut() {
            m.retain(|_, v| !v.is_null());
        }
        entry
    }

    pub(super) fn publish_devices(&self) {
        self.bus
            .publish("bridge/devices", self.devices_json().to_string(), true);
    }

    /// `bridge/groups`: `[{id, friendly_name, description?, scenes, members: [{ieee_address, endpoint}]}]`.
    pub fn groups_json(&self) -> Json {
        let groups = self.app.groups();
        Json::Array(
            groups
                .into_iter()
                .map(|g| {
                    let mut entry = json!({
                        "id": g.id,
                        "friendly_name": g.settings.friendly_name.unwrap_or_else(|| g.id.to_string()),
                        "description": g.settings.description,
                        "scenes": self.app.zigbee().group_scenes(g.id),
                        "members": g.members.iter().map(|m| json!({"ieee_address": m.device_ieee_addr, "endpoint": m.endpoint_id})).collect::<Vec<_>>(),
                    });
                    if let Some(m) = entry.as_object_mut() {
                        m.retain(|_, v| !v.is_null());
                    }
                    entry
                })
                .collect(),
        )
    }

    pub(super) fn publish_groups(&self) {
        self.bus
            .publish("bridge/groups", self.groups_json().to_string(), true);
    }

    /// herdsman's cluster table, the custom clusters of the devices (by IEEE address) and the
    /// action names, as zigbee2mqtt publishes them.
    pub(super) fn publish_definitions(&self) {
        let mut custom = Map::new();
        for d in self.app.zigbee().devices() {
            let Some(def) = self.app.zigbee().definition_for(&d) else {
                continue;
            };
            if def.custom_clusters.is_empty() {
                continue;
            }
            let clusters: Map<String, Json> = def
                .custom_clusters
                .iter()
                .map(|c| {
                    let attributes: Map<String, Json> = c
                        .attributes
                        .iter()
                        .map(|a| {
                            let mut attr = json!({"name": a.name, "ID": a.id, "type": a.data_type});
                            if let Some(m) = a.manufacturer_code {
                                attr["manufacturerCode"] = json!(m);
                            }
                            if a.write {
                                attr["write"] = json!(true);
                            }
                            for (key, bound) in [("min", a.min), ("max", a.max)] {
                                if let Some(bound) = bound {
                                    attr[key] = json!(bound);
                                }
                            }
                            (a.name.clone(), attr)
                        })
                        .collect();
                    let mut cluster = json!({"name": c.name, "ID": c.id, "attributes": attributes,
                                             "commands": {}, "commandsResponse": {}});
                    if let Some(m) = c.manufacturer_code {
                        cluster["manufacturerCode"] = json!(m);
                    }
                    (c.name.clone(), cluster)
                })
                .collect();
            custom.insert(d.ieee_addr.to_string(), Json::Object(clusters));
        }
        self.bus
            .publish("bridge/definitions", definitions_payload(&custom), true);
    }
}

/// An endpoint of `bridge/devices`; cluster and attribute names as herdsman gives them with the
/// device's custom clusters.
fn endpoint_json(
    ep: &EndpointRecord,
    name: Option<String>,
    clusters: zcl::Clusters<'_>,
    targets: &Targets,
) -> Json {
    let bindings: Vec<Json> = (ep.binds.iter())
        .filter_map(|b| {
            let target = match b.target {
                BindTarget::Group { id } => {
                    (targets.groups.contains(&id)).then(|| json!({"type": "group", "id": id}))?
                }
                BindTarget::Endpoint { ieee, endpoint } => {
                    (targets.endpoints).contains(&(ieee, endpoint)).then(
                        || json!({"type": "endpoint", "ieee_address": ieee, "endpoint": endpoint}),
                    )?
                }
            };
            Some(json!({"cluster": clusters.cluster_name(b.cluster), "target": target}))
        })
        .collect();
    let reportings: Vec<Json> = (ep.configured_reportings.iter().enumerate())
        .map(|(i, r)| {
            let manufacturer = (r.extra.get("manufacturerCode").and_then(Json::as_u64))
                .and_then(|m| u16::try_from(m).ok());
            // herdsman names an attribute it doesn't know `attr<index>`
            let attribute = clusters
                .find_attribute_name(r.cluster, r.attribute, manufacturer)
                .unwrap_or_else(|| format!("attr{i}"));
            json!({
                "cluster": clusters.cluster_name(r.cluster),
                "attribute": attribute,
                "minimum_report_interval": r.min,
                "maximum_report_interval": r.max,
                "reportable_change": r.change,
            })
        })
        .collect();
    let names =
        |list: &[u16]| -> Vec<String> { list.iter().map(|c| clusters.cluster_name(*c)).collect() };
    let mut endpoint = json!({
        "scenes": scene_list([ep], 0),
        "bindings": bindings,
        "configured_reportings": reportings,
        "clusters": {"input": names(&ep.in_cluster_list), "output": names(&ep.out_cluster_list)},
    });
    if let Some(name) = name {
        endpoint["name"] = json!(name);
    }
    endpoint
}

/// The `bridge/definitions` payload: herdsman's cluster table and action names spliced in as
/// the embedded JSON text (no copy of the large table is parsed / built per publish).
fn definitions_payload(custom: &Map<String, Json>) -> String {
    let h = &*zcl::HERDSMAN;
    let custom = serde_json::to_string(custom).unwrap_or_else(|_| "{}".into());
    let (clusters, actions) = (h.clusters.get(), h.actions.get());
    let mut out = String::with_capacity(clusters.len() + custom.len() + actions.len() + 48);
    out.push_str(r#"{"clusters":"#);
    out.push_str(clusters);
    out.push_str(r#","custom_clusters":"#);
    out.push_str(&custom);
    out.push_str(r#","actions":"#);
    out.push_str(actions);
    out.push('}');
    out
}

#[cfg(test)]
mod definitions_tests {
    use super::*;
    use crate::devices::PayloadExt;

    /// The spliced payload is byte for byte what serializing the parsed table gives (the
    /// payload zigbee2mqtt-rs published before, over MQTT and the WebSocket alike).
    #[test]
    fn definitions_payload_matches_serialized_table() {
        let table: Json =
            serde_json::from_str(include_str!("../../protocol/zcl/herdsman_clusters.json"))
                .expect("table");
        let mut custom = Map::new();
        custom.set("0x00158d0001", json!({"manuSpecificX": {"name": "manuSpecificX", "ID": 64704,
                "attributes": {"mode": {"name": "mode", "ID": 9, "type": 32, "manufacturerCode": 4447}},
                "commands": {}, "commandsResponse": {}}}));
        for custom in [Map::new(), custom] {
            let expected = json!({"clusters": table["clusters"], "custom_clusters": custom,
                                  "actions": table["actions"]})
            .to_string();
            assert!(definitions_payload(&custom) == expected, "payload differs");
        }
    }
}
