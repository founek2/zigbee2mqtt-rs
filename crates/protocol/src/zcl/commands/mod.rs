//! Cluster specific commands by name (zigbee-herdsman's `commands` of `Zcl.Clusters`) and the
//! encoding of their parameters (`ZclFrame.writePayloadCluster`, `BuffaloZcl.write`), for the
//! generic `command` / `zclcommand` converters; the decoding of the commands devices send is in
//! [`decode`].

mod decode;

pub use decode::decode_command;

use std::sync::LazyLock;

use anyhow::{Result, anyhow, bail};
use indexmap::IndexMap;
use serde::Deserialize;
use serde_json::{Map, Value as Json};

use super::clusters::HERDSMAN;
use super::status::status_name;

/// ZCL statuses of herdsman's `ZclStatusError`s thrown here.
const UNSUP_COMMAND: u8 = 0x81;
const INVALID_VALUE: u8 = 0x87;
const UNSUPPORTED_CLUSTER: u8 = 0xc3;
use super::types::{dt, write_value};

/// A cluster specific command (client to server, or a response of the server: herdsman's
/// `commandsResponse`).
#[derive(Debug, Deserialize)]
pub struct Command {
    #[serde(rename = "ID")]
    pub id: u8,
    pub name: String,
    /// The cluster specific command the device answers with (herdsman `command.response`).
    #[serde(default)]
    pub response: Option<u8>,
    #[serde(default)]
    parameters: Vec<Parameter>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Parameter {
    name: String,
    #[serde(rename = "type")]
    data_type: u16,
    min: Option<f64>,
    max: Option<f64>,
    min_excl: Option<f64>,
    max_excl: Option<f64>,
    length: Option<usize>,
    min_len: Option<usize>,
    max_len: Option<usize>,
    /// Values outside the restrictions with a special meaning (keys of herdsman's `special`)
    special: Option<Map<String, Json>>,
    #[serde(default)]
    conditions: Vec<Condition>,
}

/// herdsman `ParameterCondition`.
#[derive(Debug, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
enum Condition {
    /// Read only when this many bytes are left (an optional trailing parameter).
    MinimumRemainingBufferBytes {
        #[serde(default)]
        value: usize,
    },
    BitMaskSet {
        param: String,
        mask: u64,
        #[serde(default)]
        reversed: bool,
    },
    BitFieldEnum {
        param: String,
        offset: u32,
        size: u32,
        value: u64,
    },
    #[serde(rename = "fieldEquals")]
    FieldEqual {
        field: String,
        value: Json,
        #[serde(default)]
        reversed: bool,
    },
    #[serde(rename = "fieldGT")]
    FieldGt { field: String, value: f64 },
}

/// herdsman `BuffaloZclDataType`: the encodings beyond the ZCL data types.
mod buffalo {
    pub const USE_DATA_TYPE: u16 = 1000;
    pub const LIST_UINT8: u16 = 1001;
    pub const LIST_UINT16: u16 = 1002;
    pub const LIST_UINT24: u16 = 1003;
    pub const LIST_UINT32: u16 = 1004;
    pub const LIST_ZONEINFO: u16 = 1005;
    pub const EXTENSION_FIELD_SETS: u16 = 1006;
    pub const LIST_THERMO_TRANSITIONS: u16 = 1007;
    pub const BUFFER: u16 = 1008;
    pub const STRUCTURED_SELECTOR: u16 = 1010;
    pub const LIST_TUYA_DATAPOINT_VALUES: u16 = 1011;
    pub const LIST_MIBOXER_ZONES: u16 = 1012;
    pub const BIG_ENDIAN_UINT24: u16 = 1013;
}

#[derive(Deserialize)]
struct RawCluster {
    #[serde(rename = "ID")]
    id: Option<u16>,
    #[serde(default)]
    commands: IndexMap<String, Command>,
    #[serde(default, rename = "commandsResponse")]
    commands_response: IndexMap<String, Command>,
}

/// The commands of a cluster of herdsman's table.
struct ClusterCommands {
    name: String,
    id: u16,
    /// client to server
    commands: Vec<Command>,
    /// server to client (herdsman `commandsResponse`)
    responses: Vec<Command>,
}

/// The clusters of herdsman's table in file order.
static COMMANDS: LazyLock<Vec<ClusterCommands>> = LazyLock::new(|| {
    let raw: IndexMap<String, RawCluster> =
        serde_json::from_str(HERDSMAN.clusters.get()).expect("herdsman_clusters.json clusters");
    raw.into_iter()
        .filter_map(|(name, c)| {
            Some(ClusterCommands {
                name,
                id: c.id?,
                commands: c.commands.into_values().collect(),
                responses: c.commands_response.into_values().collect(),
            })
        })
        .collect()
});

/// herdsman `Zcl.Utils.getClusterCommand`: the command `key` (a name, or the command ID) of the
/// cluster `cluster_name` (the cluster with `cluster_id` when the name isn't a known cluster).
pub fn find_command(cluster_name: &str, cluster_id: u16, key: &Json) -> Result<&'static Command> {
    let cluster = COMMANDS
        .iter()
        .find(|c| c.name == cluster_name)
        .or_else(|| COMMANDS.iter().find(|c| c.id == cluster_id));
    let found = cluster.map(|c| &c.commands).and_then(|commands| match key {
        Json::Number(n) => n
            .as_u64()
            .and_then(|id| commands.iter().find(|c| u64::from(c.id) == id)),
        Json::String(name) => commands.iter().find(|c| &c.name == name),
        _ => None,
    });
    found.ok_or_else(|| {
        let name = cluster.map_or(cluster_name, |c| c.name.as_str());
        let key = key.as_str().map_or_else(|| key.to_string(), String::from);
        anyhow!("Status '{}' {name}:{key}", status_name(UNSUP_COMMAND))
    })
}

/// Whether herdsman's table gives the client to server command `command` of the cluster
/// `cluster_id` a response command (herdsman `command.response`): zigbee-herdsman sends no
/// default response to such a command (`Device.onZclData`).
pub fn has_response(cluster_id: u16, command: u8) -> bool {
    COMMANDS
        .iter()
        .find(|c| c.id == cluster_id)
        .and_then(|c| c.commands.iter().find(|c| c.id == command))
        .is_some_and(|c| c.response.is_some())
}

/// The cluster ID and the command `command` (a name or an ID) of `cluster` (a name or a numeric
/// ID).
pub fn lookup(cluster: &str, command: Json) -> Result<(u16, &'static Command)> {
    let id = super::clusters::resolve_cluster(cluster)
        .ok_or_else(|| anyhow!("Status '{}' {cluster}", status_name(UNSUPPORTED_CLUSTER)))?;
    Ok((id, find_command(cluster, id, &command)?))
}

/// The ID of the command `command` (a name or an ID) of `cluster`.
pub fn command_id(cluster: &str, command: impl Into<Json>) -> Result<u8> {
    lookup(cluster, command.into()).map(|(_, c)| c.id)
}

/// herdsman `endpoint.command(cluster, command, payload)` for a cluster of herdsman's table:
/// `(cluster ID, command ID, encoded parameters)`. The cluster is a name (or a numeric ID), the
/// command a name (or its ID), `payload` an object of parameters (or `null` for none).
pub fn encode_command(
    cluster: &str,
    command: impl Into<Json>,
    payload: &Json,
) -> Result<(u16, u8, Vec<u8>)> {
    let (id, command) = lookup(cluster, command.into())?;
    Ok((id, command.id, command.encode_payload(payload)?))
}

impl Command {
    /// [`Self::encode`] of a payload object (or `null` for none).
    pub fn encode_payload(&self, payload: &Json) -> Result<Vec<u8>> {
        match payload {
            Json::Null => self.encode(&Map::new()),
            Json::Object(params) => self.encode(params),
            other => bail!("payload is not a object, got {other}"),
        }
    }

    /// `ZclFrame.writePayloadCluster`: the parameters of `payload` in order; a parameter whose
    /// conditions don't hold is left out.
    pub fn encode(&self, payload: &Map<String, Json>) -> Result<Vec<u8>> {
        let mut out = vec![];
        for p in &self.parameters {
            if !p.conditions.iter().all(|c| c.holds(payload, None)) {
                continue;
            }
            let Some(value) = payload.get(&p.name).filter(|v| !v.is_null()) else {
                if p.conditions
                    .iter()
                    .any(|c| matches!(c, Condition::MinimumRemainingBufferBytes { .. }))
                {
                    continue;
                }
                bail!("Parameter '{}' is missing", p.name);
            };
            p.check(value)?;
            write(&mut out, p.data_type, value)?;
        }
        Ok(out)
    }
}

impl Condition {
    /// herdsman `ZclFrame.conditionsValid` on the parameters so far; `remaining`: the bytes
    /// left to read (`None` when writing, where a minimum is always met).
    fn holds(&self, payload: &Map<String, Json>, remaining: Option<usize>) -> bool {
        let int = |k: &str| payload.get(k).and_then(Json::as_u64).unwrap_or(0);
        match self {
            Self::MinimumRemainingBufferBytes { value } => remaining.is_none_or(|r| r >= *value),
            Self::BitMaskSet {
                param,
                mask,
                reversed,
            } => ((int(param) & mask) == *mask) != *reversed,
            Self::BitFieldEnum {
                param,
                offset,
                size,
                value,
            } => (int(param) >> offset) & ((1 << size) - 1) == *value,
            Self::FieldEqual {
                field,
                value,
                reversed,
            } => (payload.get(field) == Some(value)) != *reversed,
            Self::FieldGt { field, value } => payload
                .get(field)
                .and_then(Json::as_f64)
                .is_some_and(|v| v > *value),
        }
    }
}

impl Parameter {
    /// herdsman `processParameterWrite` / `processRestrictions`.
    fn check(&self, value: &Json) -> Result<()> {
        let special = |v: &Json| {
            let key = v.as_str().map_or_else(|| v.to_string(), String::from);
            self.special.as_ref().is_some_and(|s| s.contains_key(&key))
        };
        if special(value) {
            return Ok(());
        }
        let name = &self.name;
        let invalid = |what: String| {
            anyhow!(
                "Status '{}' {name} requires {what}",
                status_name(INVALID_VALUE)
            )
        };
        if let Some(v) = value.as_f64() {
            if let Some(min) = self.min.filter(|m| v < *m) {
                return Err(invalid(format!("min of {min}")));
            }
            if let Some(min) = self.min_excl.filter(|m| v <= *m) {
                return Err(invalid(format!("min exclusive of {min}")));
            }
            if let Some(max) = self.max.filter(|m| v > *m) {
                return Err(invalid(format!("max of {max}")));
            }
            if let Some(max) = self.max_excl.filter(|m| v >= *m) {
                return Err(invalid(format!("max exclusive of {max}")));
            }
        }
        let len = match value {
            Json::String(s) => Some(s.len()),
            Json::Array(a) => Some(a.len()),
            _ => None,
        };
        if let Some(len) = len {
            if let Some(l) = self.length.filter(|l| len != *l) {
                return Err(invalid(format!("length of {l}")));
            }
            if let Some(l) = self.min_len.filter(|l| len < *l) {
                return Err(invalid(format!("min length of {l}")));
            }
            if let Some(l) = self.max_len.filter(|l| len > *l) {
                return Err(invalid(format!("max length of {l}")));
            }
        }
        Ok(())
    }
}

/// The bytes of a herdsman buffer: a list of numbers or a serialised `Buffer`
/// (`{"type": "Buffer", "data": [..]}`).
fn bytes(value: &Json) -> Result<Vec<u8>> {
    let list = value.get("data").unwrap_or(value);
    serde_json::from_value(list.clone()).map_err(|_| anyhow!("not a byte list: {value}"))
}

fn list(value: &Json) -> Result<&Vec<Json>> {
    value
        .as_array()
        .ok_or_else(|| anyhow!("not a list: {value}"))
}

fn field<'a>(entry: &'a Json, key: &str) -> &'a Json {
    entry.get(key).unwrap_or(&Json::Null)
}

/// `BuffaloZcl.write`.
fn write(out: &mut Vec<u8>, data_type: u16, value: &Json) -> Result<()> {
    if let Ok(t) = u8::try_from(data_type) {
        return write_value(out, t, value);
    }
    let each = |out: &mut Vec<u8>, t: u8| -> Result<()> {
        list(value)?.iter().try_for_each(|v| write_value(out, t, v))
    };
    match data_type {
        buffalo::LIST_UINT8 => each(out, dt::UINT8)?,
        buffalo::LIST_UINT16 => each(out, dt::UINT16)?,
        buffalo::LIST_UINT24 => each(out, dt::UINT24)?,
        buffalo::LIST_UINT32 => each(out, dt::UINT32)?,
        buffalo::USE_DATA_TYPE | buffalo::BUFFER => out.extend(bytes(value)?),
        buffalo::LIST_ZONEINFO => {
            for e in list(value)? {
                write_value(out, dt::UINT8, field(e, "zoneID"))?;
                write_value(out, dt::UINT16, field(e, "zoneStatus"))?;
            }
        }
        buffalo::EXTENSION_FIELD_SETS => write_extension_field_sets(out, value)?,
        buffalo::LIST_THERMO_TRANSITIONS => {
            for e in list(value)? {
                write_value(out, dt::UINT16, field(e, "transitionTime"))?;
                for k in ["heatSetpoint", "coolSetpoint"] {
                    if !field(e, k).is_null() {
                        write_value(out, dt::INT16, field(e, k))?;
                    }
                }
            }
        }
        buffalo::STRUCTURED_SELECTOR if !value.is_null() => {
            let indexes = field(value, "indexes")
                .as_array()
                .cloned()
                .unwrap_or_default();
            let indicator_type = field(value, "indicatorType").as_u64().unwrap_or(0);
            let indicator = u64::try_from(indexes.len())? + indicator_type;
            write_value(out, dt::UINT8, &Json::from(indicator))?;
            indexes
                .iter()
                .try_for_each(|i| write_value(out, dt::UINT16, i))?;
        }
        buffalo::STRUCTURED_SELECTOR => {}
        buffalo::LIST_TUYA_DATAPOINT_VALUES => {
            for e in list(value)? {
                write_value(out, dt::UINT8, field(e, "dp"))?;
                write_value(out, dt::UINT8, field(e, "datatype"))?;
                let data = bytes(field(e, "data"))?;
                out.extend_from_slice(&u16::try_from(data.len())?.to_be_bytes());
                out.extend(data);
            }
        }
        buffalo::LIST_MIBOXER_ZONES => {
            let zones = list(value)?;
            out.push(u8::try_from(zones.len())?);
            for e in zones {
                write_value(out, dt::UINT16, field(e, "groupId"))?;
                write_value(out, dt::UINT8, field(e, "zoneNum"))?;
            }
        }
        buffalo::BIG_ENDIAN_UINT24 => {
            let v = u32::try_from(
                value
                    .as_u64()
                    .ok_or_else(|| anyhow!("not a number: {value}"))?,
            )?;
            out.extend_from_slice(&v.to_be_bytes()[1..]);
        }
        // herdsman writes other values that are byte lists as they are
        _ if value.is_array() => out.extend(bytes(value)?),
        _ => bail!("Write for '{data_type}' not available"),
    }
    Ok(())
}

/// The value types of an extension field set of `cluster` (herdsman's
/// `EXTENSION_FIELD_SETS_DATA_TYPE`).
pub(super) fn extension_field_types(cluster: u16) -> &'static [u8] {
    match cluster {
        6 | 8 => &[dt::UINT8],
        258 => &[dt::UINT8, dt::UINT8],
        768 => &[
            dt::UINT16,
            dt::UINT16,
            dt::UINT16,
            dt::UINT8,
            dt::UINT8,
            dt::UINT8,
            dt::UINT16,
            dt::UINT16,
        ],
        _ => &[],
    }
}

/// `writeExtensionFieldSets`.
fn write_extension_field_sets(out: &mut Vec<u8>, value: &Json) -> Result<()> {
    for set in list(value)? {
        let cluster = field(set, "clstId").as_u64().unwrap_or(0);
        let types = u16::try_from(cluster).map_or(&[][..], extension_field_types);
        write_value(out, dt::UINT16, field(set, "clstId"))?;
        write_value(out, dt::UINT8, field(set, "len"))?;
        for (i, entry) in list(field(set, "extField"))?.iter().enumerate() {
            let t = types
                .get(i)
                .ok_or_else(|| anyhow!("Write for 'undefined' not available"))?;
            write_value(out, *t, entry)?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn encode(cluster: &str, command: Json, payload: Json) -> Result<Vec<u8>> {
        encode_command(cluster, command, &payload).map(|(_, _, p)| p)
    }

    /// Expected bytes as herdsman's `Zcl.Frame.create(..).toBuffer()` writes the payloads.
    #[test]
    fn encodes_like_herdsman() {
        assert_eq!(
            encode(
                "genLevelCtrl",
                json!("moveToLevelWithOnOff"),
                json!({"level": 254, "transtime": 10})
            )
            .unwrap(),
            [254, 10, 0]
        );
        // by command ID
        assert_eq!(
            encode("genOnOff", json!(1), json!({})).unwrap(),
            [] as [u8; 0]
        );
        assert_eq!(
            encode(
                "genOnOff",
                json!("onWithTimedOff"),
                json!({"ctrlbits": 0, "ontime": 300, "offwaittime": 0})
            )
            .unwrap(),
            [0, 0x2c, 0x01, 0, 0]
        );
        assert_eq!(
            encode(
                "genScenes",
                json!("add"),
                json!({"groupid": 3, "sceneid": 1, "transtime": 0, "scenename": "",
                       "extensionfieldsets": [{"clstId": 6, "len": 1, "extField": [1]}]})
            )
            .unwrap(),
            [3, 0, 1, 0, 0, 0, 6, 0, 1, 1]
        );
    }

    #[test]
    fn errors_like_herdsman() {
        let missing = encode("genLevelCtrl", json!("moveToLevel"), json!({"level": 1}));
        assert_eq!(
            missing.unwrap_err().to_string(),
            "Parameter 'transtime' is missing"
        );
        let unknown = encode("genOnOff", json!("dance"), json!({}));
        assert_eq!(
            unknown.unwrap_err().to_string(),
            "Status 'UNSUP_COMMAND' genOnOff:dance"
        );
        let too_big = encode(
            "genLevelCtrl",
            json!("moveToLevel"),
            json!({"level": 300, "transtime": 0}),
        );
        assert_eq!(
            too_big.unwrap_err().to_string(),
            "Status 'INVALID_VALUE' level requires max of 255"
        );
    }

    #[test]
    fn conditional_parameters_follow_their_conditions() {
        // genOta `queryNextImageRequest`: `hardwareVersion` only with bit 0 of `fieldControl`
        let c = find_command("genOta", 25, &json!("queryNextImageRequest")).unwrap();
        let payload = |field_control: u8| {
            json!({"fieldControl": field_control, "manufacturerCode": 0x1286, "imageType": 1,
                   "fileVersion": 2, "hardwareVersion": 3})
        };
        let encode = |p: Json| c.encode(p.as_object().unwrap()).unwrap();
        assert_eq!(encode(payload(0)), [0, 0x86, 0x12, 1, 0, 2, 0, 0, 0]);
        assert_eq!(encode(payload(1)), [1, 0x86, 0x12, 1, 0, 2, 0, 0, 0, 3, 0]);
        // `reversed`: genRssiLocation `targetAddr` only while bit 2 of `info` is clear
        let c = find_command("genRssiLocation", 11, &json!("getLocationData")).unwrap();
        let p = json!({"info": 4, "numResponses": 1, "targetAddr": "0x0000000000000001"});
        assert_eq!(c.encode(p.as_object().unwrap()).unwrap(), [4, 1]);
    }
}
