//! zigbee-herdsman compatible `database.db` (newline delimited JSON, one entity per line).
//!
//! Unknown fields are preserved (`extra`), so a database written by this program can be
//! handed back to zigbee2mqtt.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value as Json};

use crate::types::{DeviceType, Ieee, InvalidIeee};
use crate::util::FileWrite;

mod scenes;
pub use scenes::{SceneInfo, SceneKey, SceneRecord, scene_list};

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct EndpointRecord {
    pub prof_id: Option<u16>,
    pub ep_id: u8,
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
        ieee: String,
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

impl EndpointRecord {
    pub fn cached_attribute(&self, cluster: &str, attribute: &str) -> Option<&Json> {
        self.clusters
            .get(cluster)?
            .get("attributes")?
            .get(attribute)
    }

    /// Records (or with `max` 0xffff, which disables reporting, forgets) a configured report.
    pub fn record_reporting(&mut self, record: ReportingRecord) {
        self.configured_reportings
            .retain(|r| r.cluster != record.cluster || r.attribute != record.attribute);
        // like zigbee-herdsman: a maximum interval of 0xffff disables reporting
        if record.max != 0xffff {
            self.configured_reportings.push(record);
        }
    }

    /// `endpoint.binds.some((b) => b.cluster.ID === cluster)`: bound to any target.
    pub fn is_bound(&self, cluster: u16) -> bool {
        self.binds.iter().any(|b| b.cluster == cluster)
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

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct DeviceRecord {
    pub id: u64,
    #[serde(rename = "type")]
    pub device_type: DeviceType,
    pub ieee_addr: String,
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
    #[serde(default)]
    pub endpoints: BTreeMap<String, EndpointRecord>,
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
    #[serde(default)]
    pub interview_state: Option<InterviewState>,
    #[serde(default)]
    pub meta: Map<String, Json>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_seen: Option<i64>,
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

impl DeviceRecord {
    /// herdsman `device.endpoints[0]`: the first endpoint, if the device has any.
    pub fn first_endpoint(&self) -> Option<u8> {
        self.ep_list.first().copied()
    }

    /// [`Self::first_endpoint`], endpoint 1 for a device without endpoints.
    pub fn default_endpoint(&self) -> u8 {
        self.first_endpoint().unwrap_or(1)
    }

    pub fn endpoint(&self, id: u8) -> Option<&EndpointRecord> {
        self.endpoints.get(&id.to_string())
    }

    pub fn endpoint_mut(&mut self, id: u8) -> &mut EndpointRecord {
        self.endpoints
            .entry(id.to_string())
            .or_insert_with(|| EndpointRecord {
                ep_id: id,
                ..Default::default()
            })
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

    pub fn ieee(&self) -> Result<Ieee, InvalidIeee> {
        self.ieee_addr.parse()
    }
}

/// A member of a group: an endpoint of a device.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct GroupMember {
    pub device_ieee_addr: String,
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
    #[serde(default)]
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

/// The device database. Every mutable access marks it dirty, [`Database::take_dirty`]
/// returns what to write back.
pub struct Database {
    path: PathBuf,
    devices: Vec<DeviceRecord>,
    groups: Vec<GroupRecord>,
    /// Lines we do not model (Green Power devices, ...) are kept verbatim.
    other: Vec<Json>,
    dirty: bool,
}

impl Database {
    pub fn load(path: &Path) -> Result<Self> {
        let mut devices = vec![];
        let mut groups = vec![];
        let mut other = vec![];
        if path.exists() {
            let text = std::fs::read_to_string(path)
                .with_context(|| format!("reading {}", path.display()))?;
            for (n, line) in text
                .lines()
                .enumerate()
                .filter(|(_, l)| !l.trim().is_empty())
            {
                let json: Json = serde_json::from_str(line)
                    .with_context(|| format!("{}:{}", path.display(), n + 1))?;
                // devices we model; groups, Green Power devices, ... are kept verbatim
                let is_device = json
                    .get("type")
                    .and_then(Json::as_str)
                    .is_some_and(|t| t.parse::<DeviceType>().is_ok());
                let is_group = json.get("type").and_then(Json::as_str) == Some("Group");
                if is_device {
                    devices.push(
                        serde_json::from_value(json)
                            .with_context(|| format!("{}:{}", path.display(), n + 1))?,
                    );
                } else if is_group {
                    groups.push(
                        serde_json::from_value(json)
                            .with_context(|| format!("{}:{}", path.display(), n + 1))?,
                    );
                } else {
                    other.push(json);
                }
            }
        }
        Ok(Self {
            path: path.to_path_buf(),
            devices,
            groups,
            other,
            dirty: false,
        })
    }

    /// The whole database as `database.db` lines.
    fn snapshot(&self) -> Result<FileWrite> {
        let mut lines = vec![];
        for d in &self.devices {
            lines.push(serde_json::to_string(d)?);
        }
        for g in &self.groups {
            lines.push(serde_json::to_string(g)?);
        }
        for o in &self.other {
            lines.push(serde_json::to_string(o)?);
        }
        Ok(FileWrite::new(self.path.clone(), lines.join("\n")))
    }

    /// The file to write when the database changed since the last call, and clears the dirty
    /// flag. Call [`Database::mark_dirty`] when writing it fails.
    pub fn take_dirty(&mut self) -> Result<Vec<FileWrite>> {
        if !std::mem::take(&mut self.dirty) {
            return Ok(vec![]);
        }
        Ok(vec![self.snapshot()?])
    }

    pub fn mark_dirty(&mut self) {
        self.dirty = true;
    }

    pub fn devices(&self) -> &[DeviceRecord] {
        &self.devices
    }

    /// Adds a device; the coordinator goes first, like in herdsman's database.
    pub fn add(&mut self, device: DeviceRecord) {
        self.dirty = true;
        if device.is_coordinator() {
            self.devices.insert(0, device);
        } else {
            self.devices.push(device);
        }
    }

    pub fn next_id(&self) -> u64 {
        let max_dev = self.devices.iter().map(|d| d.id).max().unwrap_or(0);
        let max_group = self.groups.iter().map(|g| g.id).max().unwrap_or(0);
        let max_other = self
            .other
            .iter()
            .filter_map(|o| o.get("id").and_then(Json::as_u64))
            .max()
            .unwrap_or(0);
        max_dev.max(max_group).max(max_other) + 1
    }

    pub fn by_ieee(&self, ieee: &str) -> Option<&DeviceRecord> {
        self.devices.iter().find(|d| d.ieee_addr == ieee)
    }

    pub fn by_ieee_mut(&mut self, ieee: &str) -> Option<&mut DeviceRecord> {
        self.dirty = true;
        self.devices.iter_mut().find(|d| d.ieee_addr == ieee)
    }

    pub fn by_nwk(&self, nwk: u16) -> Option<&DeviceRecord> {
        self.devices.iter().find(|d| d.nwk_addr == nwk)
    }

    /// zigbee-herdsman `database.clear()` (after the network was reset).
    pub fn clear(&mut self) {
        self.dirty = true;
        self.devices.clear();
        self.groups.clear();
        self.other.clear();
    }

    /// Removes a device and its group memberships.
    pub fn remove(&mut self, ieee: &str) {
        self.dirty = true;
        self.devices.retain(|d| d.ieee_addr != ieee);
        for g in &mut self.groups {
            g.members.retain(|m| m.device_ieee_addr != ieee);
        }
    }

    #[cfg(test)]
    pub fn groups(&self) -> &[GroupRecord] {
        &self.groups
    }

    pub fn group(&self, group_id: u16) -> Option<&GroupRecord> {
        self.groups.iter().find(|g| g.group_id == group_id)
    }

    pub fn group_mut(&mut self, group_id: u16) -> Option<&mut GroupRecord> {
        self.dirty = true;
        self.groups.iter_mut().find(|g| g.group_id == group_id)
    }

    /// Adds an empty group (no-op when it exists).
    pub fn add_group(&mut self, group_id: u16) {
        if self.group(group_id).is_some() {
            return;
        }
        let id = self.next_id();
        self.dirty = true;
        self.groups.push(GroupRecord {
            id,
            group_id,
            ..Default::default()
        });
    }

    pub fn remove_group(&mut self, group_id: u16) {
        self.dirty = true;
        self.groups.retain(|g| g.group_id != group_id);
    }

    /// Groups the endpoint of a device is a member of.
    pub fn groups_of(&self, ieee: &str, endpoint: Option<u8>) -> Vec<u16> {
        self.groups
            .iter()
            .filter(|g| {
                g.members.iter().any(|m| {
                    m.device_ieee_addr == ieee && endpoint.is_none_or(|e| e == m.endpoint_id)
                })
            })
            .map(|g| g.group_id)
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const LINE: &str = r#"{"id":2,"type":"EndDevice","ieeeAddr":"0x00124b0012345678","nwkAddr":12345,"manufId":4742,"manufName":"eWeLink","powerSource":"Battery","modelId":"DS01","epList":[1],"endpoints":{"1":{"profId":260,"epId":1,"devId":1026,"inClusterList":[0,3,1280,1],"outClusterList":[3],"clusters":{"genBasic":{"attributes":{"modelId":"DS01"}}},"binds":[],"configuredReportings":[],"meta":{}}},"appVersion":0,"stackVersion":0,"hwVersion":1,"dateCode":"20201026","swBuildId":"2.0","zclVersion":1,"interviewCompleted":true,"interviewState":"SUCCESSFUL","meta":{"configured":332242049},"lastSeen":1700000000000,"checkinInterval":null,"futureField":42}"#;

    /// zigbee2mqtt `Device.interviewed`: a failed (re-)interview keeps the definition, e.g. a
    /// sleeping sensor not answering the re-interview after an OTA update.
    #[test]
    fn definition_after_failed_interview() {
        let dev = |state, completed| DeviceRecord {
            interview_state: Some(state),
            interview_completed: completed,
            ..Default::default()
        };
        assert!(dev(InterviewState::Successful, true).has_definition());
        assert!(dev(InterviewState::Failed, false).has_definition());
        // a re-interview keeps the definition of the previous successful one
        assert!(dev(InterviewState::InProgress, true).has_definition());
        assert!(!dev(InterviewState::InProgress, false).has_definition());
        assert!(!dev(InterviewState::Pending, false).has_definition());
        assert!(!dev(InterviewState::Failed, false).is_interviewed());
    }

    #[test]
    fn groups_roundtrip() {
        let line = r#"{"id":5,"type":"Group","groupID":3,"members":[{"deviceIeeeAddr":"0x00124b0012345678","endpointID":1}],"meta":{},"future":1}"#;
        let g: GroupRecord = serde_json::from_str(line).unwrap();
        assert_eq!((g.group_id, g.members.len()), (3, 1));
        let back: Json = serde_json::to_value(&g).unwrap();
        assert_eq!(back, serde_json::from_str::<Json>(line).unwrap());

        let dir = std::env::temp_dir().join(format!("z2m-rs-db-groups-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("database.db");
        std::fs::write(&path, format!("{LINE}\n{line}")).unwrap();
        let mut db = Database::load(&path).unwrap();
        assert_eq!(db.groups_of("0x00124b0012345678", Some(1)), [3]);
        db.add_group(7);
        assert_eq!(db.group(7).unwrap().id, 6);
        db.remove("0x00124b0012345678");
        assert!(db.group(3).unwrap().members.is_empty());
        db.snapshot().unwrap().write().unwrap();
        let db = Database::load(&path).unwrap();
        assert_eq!(db.groups().len(), 2);
        let _ = std::fs::remove_dir_all(dir);
    }

    /// herdsman `toDatabaseEntry` writes `scheduledOta` last, `url` only when set.
    #[test]
    fn scheduled_ota_roundtrips() {
        let line = LINE.replace(
            r#""futureField":42}"#,
            r#""futureField":42,"scheduledOta":{"downgrade":true,"url":"/data/ota/x.ota"}}"#,
        );
        let d: DeviceRecord = serde_json::from_str(&line).unwrap();
        assert_eq!(
            d.scheduled_ota,
            Some(OtaSource {
                downgrade: true,
                url: Some("/data/ota/x.ota".into())
            })
        );
        assert!(!d.extra.contains_key("scheduledOta"));
        assert_eq!(serde_json::to_string(&d).unwrap(), line);
        let mut d = d;
        d.scheduled_ota = Some(OtaSource::default());
        let text = serde_json::to_string(&d).unwrap();
        assert!(
            text.ends_with(r#""scheduledOta":{"downgrade":false}}"#),
            "{text}"
        );
    }

    #[test]
    fn roundtrip_preserves_unknown_fields() {
        let d: DeviceRecord = serde_json::from_str(LINE).unwrap();
        assert_eq!(d.model_id.as_deref(), Some("DS01"));
        assert_eq!(
            d.endpoint(1)
                .unwrap()
                .cached_attribute("genBasic", "modelId")
                .unwrap(),
            "DS01"
        );
        let back: Json = serde_json::to_value(&d).unwrap();
        let orig: Json = serde_json::from_str(LINE).unwrap();
        assert_eq!(back, orig);
    }

    #[test]
    fn mutable_access_marks_dirty() {
        let dir = std::env::temp_dir().join(format!("z2m-rs-db-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("database.db");
        std::fs::write(&path, LINE).unwrap();
        let mut db = Database::load(&path).unwrap();
        assert!(!db.dirty);
        let _ = db.by_ieee("0x00124b0012345678");
        assert!(!db.dirty, "reading does not mark dirty");
        db.by_ieee_mut("0x00124b0012345678").unwrap().sw_build_id = Some("3.0".into());
        assert!(db.dirty);
        for f in db.take_dirty().unwrap() {
            f.write().unwrap();
        }
        assert!(!db.dirty);
        assert_eq!(
            Database::load(&path)
                .unwrap()
                .by_ieee("0x00124b0012345678")
                .unwrap()
                .sw_build_id
                .as_deref(),
            Some("3.0")
        );
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn binds_and_reportings_keep_herdsmans_format() {
        let ep = serde_json::json!({
            "epId": 1,
            "binds": [
                {"cluster": 6, "type": "endpoint", "deviceIeeeAddress": "0x00124b0011223344", "endpointID": 1},
                {"cluster": 8, "type": "group", "groupID": 901},
                {"cluster": 8, "type": "somethingElse"}
            ],
            "configuredReportings": [
                {"cluster": 6, "attrId": 0, "minRepIntval": 0, "maxRepIntval": 300, "repChange": 1, "manufacturerCode": 4447}
            ]
        });
        let record: EndpointRecord = serde_json::from_value(ep.clone()).unwrap();
        assert_eq!(record.binds.len(), 2, "the odd entry is dropped");
        assert_eq!(record.binds[1].target, BindTarget::Group { id: 901 });
        assert!(record.is_bound(6) && record.is_bound(8), "any target");
        assert!(!record.is_bound(0x20));
        assert_eq!(record.configured_reportings[0].max, 300);
        let out = serde_json::to_value(&record).unwrap();
        assert_eq!(out["binds"][0], ep["binds"][0]);
        assert_eq!(out["binds"][1], ep["binds"][1]);
        assert_eq!(out["configuredReportings"], ep["configuredReportings"]);
    }
}
