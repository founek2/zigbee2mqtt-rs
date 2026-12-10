//! The retained snapshots `bridge/devices`, `bridge/groups` and `bridge/definitions`
//! (zigbee2mqtt `publishDevices`, `publishGroups`, `publishDefinitions`).

use std::collections::{BTreeMap, HashSet};
use std::sync::Arc;

use serde::Serialize;
use serde_json::Value as Json;
use serde_json::value::RawValue;

use super::Bridge;
use app::config::DeviceSettings;
use devices::{Definition, DefinitionPayload};
use model::database::{
    BindTarget, DeviceRecord, EndpointRecord, InterviewState, SceneInfo, scene_list,
};
use protocol::types::{DeviceType, Ieee};
use protocol::zcl::{self, CustomAttribute, CustomCluster};

/// What a bind can point to: herdsman leaves out a bind whose target is not in the database.
struct Targets {
    groups: HashSet<u16>,
    endpoints: HashSet<(Ieee, u8)>,
}

/// A device of `bridge/devices`.
#[derive(Serialize)]
struct DevicePayload<'a> {
    ieee_address: Ieee,
    #[serde(rename = "type")]
    device_type: DeviceType,
    network_address: u16,
    supported: bool,
    friendly_name: &'a str,
    disabled: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    description: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    definition: Option<DefinitionPayload<'a>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    power_source: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    software_build_id: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    date_code: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    model_id: Option<&'a str>,
    /// deprecated by zigbee2mqtt (`interview_state`), still sent
    interviewing: bool,
    interview_completed: bool,
    interview_state: InterviewState,
    #[serde(skip_serializing_if = "Option::is_none")]
    manufacturer: Option<&'a str>,
    endpoints: BTreeMap<u8, EndpointPayload<'a>>,
}

#[derive(Serialize)]
struct EndpointPayload<'a> {
    /// zigbee2mqtt `device.endpointName`: unnamed (and `default`) endpoints have none
    #[serde(skip_serializing_if = "Option::is_none")]
    name: Option<String>,
    scenes: Vec<SceneInfo>,
    bindings: Vec<Binding>,
    configured_reportings: Vec<Reporting<'a>>,
    clusters: ClusterLists,
}

#[derive(Serialize)]
struct Binding {
    cluster: String,
    target: BindingTarget,
}

#[derive(Serialize)]
#[serde(tag = "type", rename_all = "lowercase")]
enum BindingTarget {
    Group { id: u16 },
    Endpoint { ieee_address: Ieee, endpoint: u8 },
}

#[derive(Serialize)]
struct Reporting<'a> {
    cluster: String,
    attribute: String,
    minimum_report_interval: u16,
    maximum_report_interval: u16,
    reportable_change: &'a Json,
}

#[derive(Serialize)]
struct ClusterLists {
    input: Vec<String>,
    output: Vec<String>,
}

/// A group of `bridge/groups`.
#[derive(Serialize)]
struct GroupPayload {
    id: u16,
    friendly_name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    description: Option<String>,
    scenes: Vec<SceneInfo>,
    members: Vec<Member>,
}

#[derive(Serialize)]
struct Member {
    ieee_address: Ieee,
    endpoint: u8,
}

/// `bridge/definitions`: herdsman's cluster table and action names embedded as they are, and
/// the custom clusters of the devices by IEEE address.
#[derive(Serialize)]
struct DefinitionsPayload<'a> {
    clusters: &'a RawValue,
    custom_clusters: BTreeMap<String, BTreeMap<&'a str, ClusterPayload<'a>>>,
    actions: &'a RawValue,
}

/// A custom cluster as herdsman defines it (`ClusterDefinition`); one named like a cluster of
/// herdsman's table holds that cluster's attributes and commands too (herdsman's
/// `addCustomCluster` merges them).
#[derive(Serialize)]
struct ClusterPayload<'a> {
    name: &'a str,
    #[serde(rename = "ID")]
    id: u16,
    attributes: BTreeMap<&'a str, Entry<'a, AttributePayload<'a>>>,
    commands: BTreeMap<&'a str, Entry<'a, &'a zcl::Command>>,
    #[serde(rename = "commandsResponse")]
    commands_response: BTreeMap<&'a str, Entry<'a, &'a zcl::Command>>,
    #[serde(rename = "manufacturerCode", skip_serializing_if = "Option::is_none")]
    manufacturer_code: Option<u16>,
}

/// An attribute or command of a custom cluster: of herdsman's table as it writes it, or the
/// definition's own.
#[derive(Serialize)]
#[serde(untagged)]
enum Entry<'a, T> {
    Table(&'a RawValue),
    Own(T),
}

/// herdsman's `{...existing, ...added}`: the table's entries, those of the custom cluster
/// replacing the ones with their names.
fn merged<'a, T>(
    table: Option<&'a indexmap::IndexMap<&'static str, &'static RawValue>>,
    own: impl IntoIterator<Item = (&'a str, T)>,
) -> BTreeMap<&'a str, Entry<'a, T>> {
    let table = table.into_iter().flatten();
    let mut out: BTreeMap<_, _> = table.map(|(k, v)| (*k, Entry::Table(v))).collect();
    out.extend(own.into_iter().map(|(k, v)| (k, Entry::Own(v))));
    out
}

#[derive(Serialize)]
struct AttributePayload<'a> {
    name: &'a str,
    #[serde(rename = "ID")]
    id: u16,
    #[serde(rename = "type")]
    data_type: u8,
    #[serde(rename = "manufacturerCode", skip_serializing_if = "Option::is_none")]
    manufacturer_code: Option<u16>,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    write: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    min: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    max: Option<i64>,
}

impl<'a> ClusterPayload<'a> {
    fn of(c: &'a CustomCluster) -> Self {
        let attribute = |a: &'a CustomAttribute| AttributePayload {
            name: &a.name,
            id: a.id,
            data_type: a.data_type,
            manufacturer_code: a.manufacturer_code,
            write: a.write,
            min: a.min,
            max: a.max,
        };
        let table = zcl::herdsman_cluster_raw(&c.name);
        let commands = |list: &'a [zcl::Command]| list.iter().map(|c| (&*c.name, c));
        Self {
            name: &c.name,
            id: c.id,
            attributes: merged(
                table.map(|t| &t.attributes),
                (c.attributes.iter()).map(|a| (&*a.name, attribute(a))),
            ),
            commands: merged(table.map(|t| &t.commands), commands(&c.commands)),
            commands_response: merged(
                table.map(|t| &t.commands_response),
                commands(&c.commands_response),
            ),
            manufacturer_code: c.manufacturer_code,
        }
    }
}

/// A device with what its payload is built from.
struct DeviceView {
    record: Arc<DeviceRecord>,
    settings: Arc<DeviceSettings>,
    friendly_name: String,
    definition: Option<Arc<Definition>>,
}

impl Bridge {
    /// `bridge/devices`.
    pub(super) fn publish_devices(&self) {
        let records = self.app.zigbee().devices();
        let targets = Targets {
            groups: (self.app.zigbee())
                .read(|v| v.db.groups().iter().map(|g| g.group_id).collect()),
            endpoints: (records.iter())
                .flat_map(|d| d.endpoints.keys().map(|ep| (d.ieee_addr, *ep)))
                .collect(),
        };
        let named: Vec<(Arc<DeviceRecord>, Arc<DeviceSettings>, String)> = self.app.read(|v| {
            (records.into_iter())
                .map(|d| {
                    let ieee = d.ieee_addr;
                    (d, v.config.device(ieee), v.config.friendly_name(ieee))
                })
                .collect()
        });
        let devices: Vec<DeviceView> = (named.into_iter())
            .map(|(record, settings, friendly_name)| DeviceView {
                definition: self.app.zigbee().definition_for(&record),
                record,
                settings,
                friendly_name,
            })
            .collect();
        let payload: Vec<DevicePayload<'_>> = devices
            .iter()
            .map(|d| device_payload(d, &targets))
            .collect();
        let payload = serde_json::to_string(&payload).expect("bridge/devices serializes");
        self.bus.publish("bridge/devices", payload, true);
    }

    /// `bridge/groups`.
    pub(super) fn publish_groups(&self) {
        let payload: Vec<GroupPayload> = (self.app.groups().into_iter())
            .map(|g| GroupPayload {
                id: g.id,
                friendly_name: g.settings.friendly_name.unwrap_or_else(|| g.id.to_string()),
                description: g.settings.description,
                scenes: self.app.zigbee().group_scenes(g.id),
                members: (g.members.iter())
                    .map(|m| Member {
                        ieee_address: m.device_ieee_addr,
                        endpoint: m.endpoint_id,
                    })
                    .collect(),
            })
            .collect();
        let payload = serde_json::to_string(&payload).expect("bridge/groups serializes");
        self.bus.publish("bridge/groups", payload, true);
    }

    /// `bridge/definitions`: herdsman's cluster table, the custom clusters of the devices (by
    /// IEEE address) and the action names, as zigbee2mqtt publishes them.
    pub(super) fn publish_definitions(&self) {
        let definitions: Vec<(Ieee, Arc<Definition>)> = (self.app.zigbee().devices().iter())
            .filter_map(|d| Some((d.ieee_addr, self.app.zigbee().definition_for(d)?)))
            .filter(|(_, def)| !def.custom_clusters.is_empty())
            .collect();
        let herdsman = &*zcl::HERDSMAN;
        let payload = DefinitionsPayload {
            clusters: herdsman.clusters,
            custom_clusters: (definitions.iter())
                .map(|(ieee, def)| {
                    let clusters = def.custom_clusters.iter();
                    let clusters = clusters
                        .map(|c| (&*c.name, ClusterPayload::of(c)))
                        .collect();
                    (ieee.to_string(), clusters)
                })
                .collect(),
            actions: herdsman.actions,
        };
        let payload = serde_json::to_string(&payload).expect("bridge/definitions serializes");
        self.bus.publish("bridge/definitions", payload, true);
    }
}

fn device_payload<'a>(device: &'a DeviceView, targets: &Targets) -> DevicePayload<'a> {
    let d = &*device.record;
    let definition = device.definition.as_deref();
    let disabled = device.settings.disabled.unwrap_or(false);
    // herdsman-converters adds a device's custom clusters on its `start` event, which
    // zigbee2mqtt doesn't send to a disabled device
    let clusters = (definition.filter(|_| !disabled))
        .map(Definition::clusters)
        .unwrap_or_default();
    let endpoints = (d.endpoints.iter())
        .map(|(id, ep)| {
            let name = definition
                .and_then(|def| def.endpoints.name_of(Some(d), ep.ep_id))
                .filter(|n| n != "default");
            (*id, endpoint_payload(ep, name, clusters, targets))
        })
        .collect();
    let state = d.interview_state();
    DevicePayload {
        ieee_address: d.ieee_addr,
        device_type: d.device_type,
        network_address: d.nwk_addr,
        supported: d.is_coordinator() || definition.is_some_and(Definition::is_supported),
        friendly_name: if d.is_coordinator() {
            "Coordinator"
        } else {
            &device.friendly_name
        },
        disabled,
        description: device.settings.description.as_deref(),
        definition: definition.map(|def| def.payload_with(Some(d), &device.settings.options)),
        power_source: d.power_source.as_deref(),
        software_build_id: d.sw_build_id.as_deref(),
        date_code: d.date_code.as_deref(),
        model_id: d.model_id.as_deref(),
        interviewing: state == InterviewState::InProgress,
        interview_completed: state == InterviewState::Successful,
        interview_state: state,
        manufacturer: d.manuf_name.as_deref(),
        endpoints,
    }
}

/// An endpoint of `bridge/devices`; cluster and attribute names as herdsman gives them with the
/// device's custom clusters.
fn endpoint_payload<'a>(
    ep: &'a EndpointRecord,
    name: Option<String>,
    clusters: zcl::Clusters<'_>,
    targets: &Targets,
) -> EndpointPayload<'a> {
    let bindings = (ep.binds.iter())
        .filter_map(|b| {
            let target = match b.target {
                BindTarget::Group { id } => {
                    (targets.groups.contains(&id)).then_some(BindingTarget::Group { id })?
                }
                BindTarget::Endpoint { ieee, endpoint } => (targets
                    .endpoints
                    .contains(&(ieee, endpoint)))
                .then_some(BindingTarget::Endpoint {
                    ieee_address: ieee,
                    endpoint,
                })?,
            };
            let cluster = clusters.cluster_name(b.cluster);
            Some(Binding { cluster, target })
        })
        .collect();
    let configured_reportings = (ep.configured_reportings.iter().enumerate())
        .map(|(i, r)| {
            let manufacturer = (r.extra.get("manufacturerCode").and_then(Json::as_u64))
                .and_then(|m| u16::try_from(m).ok());
            // herdsman names an attribute it doesn't know `attr<index>`
            let attribute = clusters
                .find_attribute_name(r.cluster, r.attribute, manufacturer)
                .unwrap_or_else(|| format!("attr{i}"));
            Reporting {
                cluster: clusters.cluster_name(r.cluster),
                attribute,
                minimum_report_interval: r.min,
                maximum_report_interval: r.max,
                reportable_change: &r.change,
            }
        })
        .collect();
    let names =
        |list: &[u16]| -> Vec<String> { list.iter().map(|c| clusters.cluster_name(*c)).collect() };
    EndpointPayload {
        name,
        scenes: scene_list([ep], 0),
        bindings,
        configured_reportings,
        clusters: ClusterLists {
            input: names(&ep.in_cluster_list),
            output: names(&ep.out_cluster_list),
        },
    }
}
