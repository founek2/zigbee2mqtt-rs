//! zigbee-herdsman compatible `database.db` (newline delimited JSON, one entity per line).
//!
//! Unknown fields are preserved (`extra`), so a database written by this program can be
//! handed back to zigbee2mqtt.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value as Json};

use protocol::types::{DeviceType, Ieee};

mod scenes;
mod store;
pub use scenes::{SceneInfo, SceneKey, SceneRecord, scene_list};
pub use store::{Change, Database};

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct EndpointRecord {
    /// herdsman leaves it `undefined` (out of the record) on an endpoint without a simple
    /// descriptor, like one `createEndpoint` adds.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub prof_id: Option<u16>,
    pub ep_id: u8,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dev_id: Option<u16>,
    #[serde(default)]
    pub in_cluster_list: Vec<u16>,
    #[serde(default)]
    pub out_cluster_list: Vec<u16>,
    /// `{ "<clusterName>": { "attributes": { "<attr>": value } } }`
    #[serde(default)]
    pub clusters: Map<String, Json>,
    #[serde(default, deserialize_with = "known_records")]
    pub binds: Vec<BindRecord>,
    #[serde(default, deserialize_with = "known_records")]
    pub configured_reportings: Vec<ReportingRecord>,
    #[serde(default)]
    pub meta: Map<String, Json>,
    #[serde(flatten)]
    pub extra: Map<String, Json>,
}

/// A binding of an endpoint (zigbee-herdsman `endpoint.binds`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BindRecord {
    pub cluster: u16,
    #[serde(flatten)]
    pub target: BindTarget,
}

/// Where a binding sends: `{"type": "endpoint", "deviceIeeeAddress", "endpointID"}` or
/// `{"type": "group", "groupID"}`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum BindTarget {
    Endpoint {
        #[serde(rename = "deviceIeeeAddress")]
        ieee: Ieee,
        #[serde(rename = "endpointID")]
        endpoint: u8,
    },
    Group {
        #[serde(rename = "groupID")]
        id: u16,
    },
}

/// A configured attribute report (zigbee-herdsman `endpoint.configuredReportings`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ReportingRecord {
    pub cluster: u16,
    #[serde(rename = "attrId")]
    pub attribute: u16,
    #[serde(rename = "minRepIntval")]
    pub min: u16,
    #[serde(rename = "maxRepIntval")]
    pub max: u16,
    #[serde(rename = "repChange", default)]
    pub change: Json,
    /// Other fields (`manufacturerCode`).
    #[serde(flatten)]
    pub extra: Map<String, Json>,
}

impl ReportingRecord {
    pub fn new(cluster: u16, attribute: u16, min: u16, max: u16, change: Json) -> Self {
        Self {
            cluster,
            attribute,
            min,
            max,
            change,
            extra: Map::new(),
        }
    }

    /// herdsman's `manufacturerCode` of the configuration (written only when there is one).
    #[must_use]
    pub fn with_manufacturer_code(mut self, code: Option<u16>) -> Self {
        match code {
            Some(code) => self.extra.insert("manufacturerCode".into(), code.into()),
            None => self.extra.remove("manufacturerCode"),
        };
        self
    }

    pub fn manufacturer_code(&self) -> Option<u16> {
        let code = self.extra.get("manufacturerCode")?.as_u64()?;
        u16::try_from(code).ok()
    }
}

/// A list of records; entries that don't have the expected shape are dropped (logged), so one
/// odd entry doesn't make the whole device unreadable.
fn known_records<'de, D: serde::Deserializer<'de>, T: serde::de::DeserializeOwned>(
    d: D,
) -> Result<Vec<T>, D::Error> {
    let entries = Vec::<Json>::deserialize(d)?;
    Ok(entries
        .into_iter()
        .filter_map(|e| match T::deserialize(&e) {
            Ok(r) => Some(r),
            Err(err) => {
                tracing::warn!("Ignoring database entry {e}: {err}");
                None
            }
        })
        .collect())
}

/// `endpoints`: the JSON object's keys are endpoint IDs. (A map with integer keys can't be
/// deserialized directly in a struct with `#[serde(flatten)]`.) Keys that aren't an endpoint
/// ID are dropped (logged).
fn endpoint_map<'de, D: serde::Deserializer<'de>>(
    d: D,
) -> Result<BTreeMap<u8, EndpointRecord>, D::Error> {
    let entries = BTreeMap::<String, EndpointRecord>::deserialize(d)?;
    Ok(entries
        .into_iter()
        .filter_map(|(key, ep)| match key.parse() {
            Ok(id) => Some((id, ep)),
            Err(_) => {
                tracing::warn!("Ignoring database endpoint '{key}'");
                None
            }
        })
        .collect())
}

impl EndpointRecord {
    pub fn cached_attribute(&self, cluster: &str, attribute: &str) -> Option<&Json> {
        self.clusters
            .get(cluster)?
            .get("attributes")?
            .get(attribute)
    }

    /// Records (or with `max` 0xffff, which disables reporting, forgets) a configured report.
    pub fn record_reporting(&mut self, record: ReportingRecord) {
        // herdsman: replaces the configuration of the attribute with the same manufacturer code,
        // or one recorded without
        let code = record.manufacturer_code();
        self.configured_reportings.retain(|r| {
            r.cluster != record.cluster
                || r.attribute != record.attribute
                || r.extra.contains_key("manufacturerCode") && r.manufacturer_code() != code
        });
        // like zigbee-herdsman: a maximum interval of 0xffff disables reporting
        if record.max != 0xffff {
            self.configured_reportings.push(record);
        }
    }

    /// Records a binding, or forgets it with `unbind`.
    pub fn record_bind(&mut self, record: BindRecord, unbind: bool) {
        self.binds.retain(|b| *b != record);
        if !unbind {
            self.binds.push(record);
        }
    }

    pub fn cache_attributes(&mut self, cluster: &str, data: &Map<String, Json>) {
        let entry = self
            .clusters
            .entry(cluster.to_string())
            .or_insert_with(|| serde_json::json!({ "attributes": {} }));
        if let Some(attrs) = entry.get_mut("attributes").and_then(Json::as_object_mut) {
            for (k, v) in data {
                attrs.insert(k.clone(), v.clone());
            }
        }
    }
}

/// A device of `database.db`. Not `Clone`: the database shares its records as
/// `Arc<DeviceRecord>` snapshots and copies one only when it changes a record someone still
/// holds (`DeviceRecord::duplicate`).
#[derive(Debug, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct DeviceRecord {
    pub id: u64,
    #[serde(rename = "type")]
    pub device_type: DeviceType,
    pub ieee_addr: Ieee,
    pub nwk_addr: u16,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub manuf_id: Option<u16>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub manuf_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub power_source: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model_id: Option<String>,
    #[serde(default)]
    pub ep_list: Vec<u8>,
    /// Keyed by endpoint ID, written in ascending order like Node writes integer keys.
    #[serde(default, deserialize_with = "endpoint_map")]
    pub endpoints: BTreeMap<u8, EndpointRecord>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub app_version: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stack_version: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hw_version: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date_code: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sw_build_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub zcl_version: Option<u64>,
    #[serde(default)]
    pub interview_completed: bool,
    /// an interview that runs is written as `PENDING` ([`stored_interview_state`])
    #[serde(default, serialize_with = "stored_interview_state")]
    pub interview_state: Option<InterviewState>,
    #[serde(default)]
    pub meta: Map<String, Json>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_seen: Option<i64>,
    /// herdsman `gpSecurityKey`: a Green Power device's key from its commissioning frame.
    #[serde(
        default,
        rename = "gpSecurityKey",
        skip_serializing_if = "Option::is_none"
    )]
    pub gp_security_key: Option<Vec<u8>>,
    #[serde(flatten)]
    pub extra: Map<String, Json>,
    /// herdsman `scheduledOta`: the update to run on the device's next Query Next Image Request.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scheduled_ota: Option<OtaSource>,
}

/// herdsman `OtaSource`: an index / image file instead of zigbee-OTA, downgrade instead of
/// upgrade.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct OtaSource {
    #[serde(default)]
    pub downgrade: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
}

/// zigbee-herdsman `InterviewState`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum InterviewState {
    Pending,
    InProgress,
    Successful,
    Failed,
}

/// herdsman `toDatabaseEntry`: an interview that runs is written as pending, so a file left by
/// a stop during one doesn't hold a device "already in progress" forever.
fn stored_interview_state<S: serde::Serializer>(
    state: &Option<InterviewState>,
    serializer: S,
) -> Result<S::Ok, S::Error> {
    let stored = state.map(|s| match s {
        InterviewState::InProgress => InterviewState::Pending,
        s => s,
    });
    stored.serialize(serializer)
}

/// herdsman's name of the device's poll control check-in interval.
const CHECKIN_INTERVAL: &str = "checkinInterval";

impl DeviceRecord {
    /// A deep copy, for the database's copy-on-write. Every field is listed, so a new one
    /// can't be forgotten.
    fn duplicate(&self) -> Self {
        Self {
            id: self.id,
            device_type: self.device_type,
            ieee_addr: self.ieee_addr,
            nwk_addr: self.nwk_addr,
            manuf_id: self.manuf_id,
            manuf_name: self.manuf_name.clone(),
            power_source: self.power_source.clone(),
            model_id: self.model_id.clone(),
            ep_list: self.ep_list.clone(),
            endpoints: self.endpoints.clone(),
            app_version: self.app_version,
            stack_version: self.stack_version,
            hw_version: self.hw_version,
            date_code: self.date_code.clone(),
            sw_build_id: self.sw_build_id.clone(),
            zcl_version: self.zcl_version,
            interview_completed: self.interview_completed,
            interview_state: self.interview_state,
            meta: self.meta.clone(),
            last_seen: self.last_seen,
            gp_security_key: self.gp_security_key.clone(),
            extra: self.extra.clone(),
            scheduled_ota: self.scheduled_ota.clone(),
        }
    }

    /// A deep copy of a record in tests (a fixture changed per case).
    #[cfg(any(test, feature = "test-support"))]
    pub fn test_copy(&self) -> Self {
        self.duplicate()
    }

    /// herdsman `device.endpoints[0]`: the first endpoint, if the device has any.
    pub fn first_endpoint(&self) -> Option<u8> {
        self.ep_list.first().copied()
    }

    /// [`Self::first_endpoint`], endpoint 1 for a device without endpoints.
    pub fn default_endpoint(&self) -> u8 {
        self.first_endpoint().unwrap_or(1)
    }

    pub fn endpoint(&self, id: u8) -> Option<&EndpointRecord> {
        self.endpoints.get(&id)
    }

    pub fn endpoint_mut(&mut self, id: u8) -> &mut EndpointRecord {
        self.endpoints.entry(id).or_insert_with(|| EndpointRecord {
            ep_id: id,
            ..Default::default()
        })
    }

    /// herdsman `createEndpoint`: adds the endpoint `id` to `epList` and the endpoints (if
    /// missing).
    pub fn add_endpoint(&mut self, id: u8) {
        if !self.ep_list.contains(&id) {
            self.ep_list.push(id);
        }
        self.endpoint_mut(id);
    }

    /// herdsman `device.getEndpoint(id) !== undefined`: the endpoint is in `epList` or has a
    /// record (herdsman writes both from its one list of endpoints).
    pub fn has_endpoint(&self, id: u8) -> bool {
        self.ep_list.contains(&id) || self.endpoints.contains_key(&id)
    }

    /// herdsman `device.endpoints.splice(index, 1)`: removes the endpoint `id` from `epList` and
    /// the endpoints; whether the device had it ([`Self::has_endpoint`]).
    pub fn remove_endpoint(&mut self, id: u8) -> bool {
        let had = self.has_endpoint(id);
        self.ep_list.retain(|&e| e != id);
        self.endpoints.remove(&id);
        had
    }

    /// Whether an endpoint has `cluster` as input cluster (herdsman `supportsInputCluster`).
    pub fn has_input_cluster(&self, cluster: u16) -> bool {
        (self.endpoints.values()).any(|e| e.in_cluster_list.contains(&cluster))
    }

    /// herdsman `checkinInterval` in seconds, kept verbatim in [`Self::extra`] (a stored `null`
    /// counts, as 0).
    pub fn checkin_interval(&self) -> Option<f64> {
        self.extra.get(CHECKIN_INTERVAL).map(protocol::js::number)
    }

    /// Sets herdsman `checkinInterval` (`None`: removed, herdsman's `undefined`).
    pub fn set_checkin_interval(&mut self, seconds: Option<f64>) {
        match seconds {
            Some(s) => {
                let value = protocol::js::number_json(s);
                self.extra.insert(CHECKIN_INTERVAL.into(), value);
            }
            None => {
                self.extra.remove(CHECKIN_INTERVAL);
            }
        }
    }

    pub fn is_coordinator(&self) -> bool {
        self.device_type == DeviceType::Coordinator
    }

    /// The interview state; databases written before herdsman had it only know `interviewCompleted`.
    pub fn interview_state(&self) -> InterviewState {
        self.interview_state.unwrap_or(if self.interview_completed {
            InterviewState::Successful
        } else {
            InterviewState::Pending
        })
    }

    pub fn is_interviewed(&self) -> bool {
        self.interview_state() == InterviewState::Successful
    }

    /// zigbee2mqtt `Device.interviewed`: the interview succeeded or failed (a failed one still
    /// leaves the device configurable).
    pub fn interview_ended(&self) -> bool {
        matches!(
            self.interview_state(),
            InterviewState::Successful | InterviewState::Failed
        )
    }

    /// The device has a definition: zigbee2mqtt's `Device.interviewed` (interview successful or
    /// failed: a failed re-interview, e.g. of a sleeping device after an OTA update, keeps the
    /// device working), and during a re-interview the definition zigbee2mqtt keeps from the
    /// previous successful one.
    pub fn has_definition(&self) -> bool {
        match self.interview_state() {
            InterviewState::Successful | InterviewState::Failed => true,
            InterviewState::InProgress => self.interview_completed,
            InterviewState::Pending => false,
        }
    }

    /// herdsman `firmwareSupportFeaturesVersion(version, higher ? "higher" : "lower", {modelID})`:
    /// the firmware (`softwareBuildID`) is at least / below `version`. Missing firmware or another
    /// model is unsupported.
    pub fn firmware_supports(&self, version: &str, higher: bool, model_id: Option<&str>) -> bool {
        if model_id.is_some_and(|m| self.model_id.as_deref() != Some(m)) {
            return false;
        }
        let Some(current) = self.sw_build_id.as_deref() else {
            return false;
        };
        let parse = |s: &str| {
            s.split('.')
                .map(|p| p.parse::<f64>().ok())
                .collect::<Vec<_>>()
        };
        let (cur, target) = (parse(current), parse(version));
        for i in 0..cur.len().max(target.len()) {
            let c = cur.get(i).copied().flatten().unwrap_or(0.0);
            let t = target.get(i).copied().flatten().unwrap_or(0.0);
            if c < t {
                return !higher;
            }
            if c > t {
                return higher;
            }
        }
        higher
    }

    /// First endpoint that implements `cluster` as an input (server) cluster.
    pub fn endpoint_with_input_cluster(&self, cluster: u16) -> Option<u8> {
        self.endpoints
            .values()
            .find(|e| e.in_cluster_list.contains(&cluster))
            .map(|e| e.ep_id)
    }
}

/// A member of a group: an endpoint of a device.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct GroupMember {
    pub device_ieee_addr: Ieee,
    #[serde(rename = "endpointID")]
    pub endpoint_id: u8,
}

/// A group (zigbee-herdsman `Group`): `{"id", "type": "Group", "groupID", "members", "meta"}`.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct GroupRecord {
    pub id: u64,
    #[serde(rename = "type")]
    pub kind: GroupKind,
    #[serde(rename = "groupID")]
    pub group_id: u16,
    #[serde(default, deserialize_with = "known_records")]
    pub members: Vec<GroupMember>,
    #[serde(default)]
    pub meta: Map<String, Json>,
    #[serde(flatten)]
    pub extra: Map<String, Json>,
}

/// The `type` of a group line.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, Default, PartialEq, Eq)]
pub enum GroupKind {
    #[default]
    Group,
}

#[cfg(test)]
mod tests;
