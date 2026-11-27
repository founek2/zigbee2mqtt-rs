//! Minimal Zigbee Cluster Library codec.
//!
//! Covers what the PoC devices need: the ZCL frame header, the common data types, the
//! global commands (read / write / configure reporting / report / default response) and a
//! small cluster table used to map numeric ids to the names zigbee-herdsman uses (so the
//! `msg.data` objects handed to converters look the same as in zigbee2mqtt).

use anyhow::{Result, bail};
use serde_json::{Map, Value as Json, json};

// ---------------------------------------------------------------------------------------
// Data types
// ---------------------------------------------------------------------------------------

pub mod dt {
    pub const NO_DATA: u8 = 0x00;
    pub const DATA8: u8 = 0x08;
    pub const BOOL: u8 = 0x10;
    pub const BITMAP8: u8 = 0x18;
    pub const BITMAP16: u8 = 0x19;
    pub const BITMAP32: u8 = 0x1b;
    pub const UINT8: u8 = 0x20;
    pub const UINT16: u8 = 0x21;
    pub const UINT24: u8 = 0x22;
    pub const UINT32: u8 = 0x23;
    pub const UINT48: u8 = 0x25;
    pub const INT8: u8 = 0x28;
    pub const INT16: u8 = 0x29;
    pub const INT24: u8 = 0x2a;
    pub const INT32: u8 = 0x2b;
    pub const ENUM8: u8 = 0x30;
    pub const ENUM16: u8 = 0x31;
    pub const SINGLE: u8 = 0x39;
    pub const DOUBLE: u8 = 0x3a;
    pub const OCTET_STR: u8 = 0x41;
    pub const CHAR_STR: u8 = 0x42;
    pub const IEEE_ADDR: u8 = 0xf0;
}

/// Parse a data type from its zigbee-herdsman style name (as used in device scripts).
pub fn data_type_from_name(name: &str) -> Option<u8> {
    Some(match name.to_ascii_lowercase().as_str() {
        "bool" | "boolean" => dt::BOOL,
        "data8" => dt::DATA8,
        "bitmap8" => dt::BITMAP8,
        "bitmap16" => dt::BITMAP16,
        "bitmap32" => dt::BITMAP32,
        "uint8" => dt::UINT8,
        "uint16" => dt::UINT16,
        "uint24" => dt::UINT24,
        "uint32" => dt::UINT32,
        "uint48" => dt::UINT48,
        "int8" => dt::INT8,
        "int16" => dt::INT16,
        "int24" => dt::INT24,
        "int32" => dt::INT32,
        "enum8" => dt::ENUM8,
        "enum16" => dt::ENUM16,
        "single" | "float" => dt::SINGLE,
        "double" => dt::DOUBLE,
        "octet_str" | "octetstr" => dt::OCTET_STR,
        "char_str" | "charstr" | "string" => dt::CHAR_STR,
        "ieee_addr" | "ieee" => dt::IEEE_ADDR,
        _ => return None,
    })
}

/// Byte reader with bounds checking.
pub struct Reader<'a> {
    buf: &'a [u8],
    pos: usize,
}

impl<'a> Reader<'a> {
    pub fn new(buf: &'a [u8]) -> Self {
        Self { buf, pos: 0 }
    }
    pub fn remaining(&self) -> usize {
        self.buf.len().saturating_sub(self.pos)
    }
    pub fn take(&mut self, n: usize) -> Option<&'a [u8]> {
        if self.remaining() < n {
            return None;
        }
        let s = &self.buf[self.pos..self.pos + n];
        self.pos += n;
        Some(s)
    }
    pub fn u8(&mut self) -> Option<u8> {
        self.take(1).map(|b| b[0])
    }
    pub fn u16(&mut self) -> Option<u16> {
        self.take(2).map(|b| u16::from_le_bytes([b[0], b[1]]))
    }
    pub fn uint_n(&mut self, n: usize) -> Option<u64> {
        self.take(n).map(|b| b.iter().rev().fold(0u64, |acc, &x| (acc << 8) | u64::from(x)))
    }
    pub fn int_n(&mut self, n: usize) -> Option<i64> {
        let raw = self.uint_n(n)?;
        let shift = 64 - 8 * n as u32;
        Some(((raw << shift) as i64) >> shift)
    }
    pub fn ieee(&mut self) -> Option<u64> {
        self.uint_n(8)
    }
    pub fn rest(&mut self) -> &'a [u8] {
        let s = &self.buf[self.pos.min(self.buf.len())..];
        self.pos = self.buf.len();
        s
    }
}

pub fn ieee_to_string(ieee: u64) -> String {
    format!("0x{ieee:016x}")
}

pub fn ieee_from_string(s: &str) -> Option<u64> {
    u64::from_str_radix(s.trim_start_matches("0x"), 16).ok()
}

/// Read one ZCL value of the given type and convert it to the JSON shape herdsman produces.
pub fn read_value(r: &mut Reader, data_type: u8) -> Option<Json> {
    Some(match data_type {
        dt::NO_DATA => Json::Null,
        // herdsman decodes booleans as plain numbers (fz.on_off checks `onOff === 1`)
        dt::BOOL => json!(r.u8()?),
        // dataN / bitmapN / uintN / enumN are all plain unsigned numbers
        0x08..=0x0f | 0x18..=0x1f | 0x20..=0x27 | 0x30 | 0x31 => {
            let n = match data_type {
                0x30 => 1,
                0x31 => 2,
                t => usize::from(t & 0x07) + 1,
            };
            json!(r.uint_n(n)?)
        }
        0x28..=0x2f => json!(r.int_n(usize::from(data_type & 0x07) + 1)?),
        0x38 => {
            // semi precision float
            let raw = r.u16()?;
            json!(half_to_f32(raw))
        }
        dt::SINGLE => json!(f32::from_le_bytes(r.take(4)?.try_into().ok()?)),
        dt::DOUBLE => json!(f64::from_le_bytes(r.take(8)?.try_into().ok()?)),
        dt::OCTET_STR => {
            let len = r.u8()?;
            if len == 0xff {
                json!([])
            } else {
                json!(r.take(len.into())?.to_vec())
            }
        }
        dt::CHAR_STR => {
            let len = r.u8()?;
            if len == 0xff {
                json!("")
            } else {
                json!(String::from_utf8_lossy(r.take(len.into())?).trim_end_matches('\0'))
            }
        }
        0x43 => {
            let len = r.u16()?;
            json!(r.take(len.into())?.to_vec())
        }
        0x44 => {
            let len = r.u16()?;
            json!(String::from_utf8_lossy(r.take(len.into())?))
        }
        0xe0..=0xe2 => json!(r.uint_n(4)?), // time of day / date / UTC
        0xe8 | 0xe9 => json!(r.u16()?),      // cluster id / attribute id
        0xea => json!(r.uint_n(4)?),         // BACnet OID
        dt::IEEE_ADDR => json!(ieee_to_string(r.ieee()?)),
        0xf1 => json!(r.take(16)?.to_vec()),
        _ => return None,
    })
}

fn half_to_f32(h: u16) -> f32 {
    let sign = if h & 0x8000 != 0 { -1.0 } else { 1.0 };
    let exp = i32::from((h >> 10) & 0x1f);
    let frac = f32::from(h & 0x3ff);
    match exp {
        0 => sign * frac * 2f32.powi(-24),
        31 => f32::NAN,
        _ => sign * (1.0 + frac / 1024.0) * 2f32.powi(exp - 15),
    }
}

/// Parse a Xiaomi/Lumi "struct" (attribute 0xFF01 of genBasic, or the octet string in
/// attribute 0x00F7 of manuSpecificLumi): repeated `[index][type][value]` records.
/// Mirrors `buffer2DataObject` / `readMiStruct` from zigbee-herdsman(-converters).
pub fn parse_lumi_struct(data: &[u8]) -> Map<String, Json> {
    let mut out = Map::new();
    let mut r = Reader::new(data);
    while r.remaining() >= 2 {
        let index = r.u8().unwrap_or_default();
        let data_type = r.u8().unwrap_or_default();
        match read_value(&mut r, data_type) {
            Some(v) => {
                out.insert(index.to_string(), v);
            }
            None => break, // unknown type, we cannot know its length
        }
    }
    out
}

/// Encode a JSON value as the given ZCL data type.
pub fn write_value(out: &mut Vec<u8>, data_type: u8, value: &Json) -> Result<()> {
    let as_u64 = || -> Result<u64> {
        match value {
            Json::Bool(b) => Ok(u64::from(*b)),
            Json::Number(n) => n
                .as_u64()
                .or_else(|| n.as_f64().map(|f| f as u64))
                .ok_or_else(|| anyhow::anyhow!("not an unsigned number: {value}")),
            _ => bail!("not a number: {value}"),
        }
    };
    match data_type {
        dt::BOOL => out.push(u8::from(as_u64()? != 0)),
        0x08..=0x0f | 0x18..=0x1f | 0x20..=0x27 | 0x30 | 0x31 => {
            let n = match data_type {
                0x30 => 1,
                0x31 => 2,
                t => usize::from(t & 0x07) + 1,
            };
            out.extend_from_slice(&as_u64()?.to_le_bytes()[..n]);
        }
        0x28..=0x2f => {
            let v = value.as_i64().ok_or_else(|| anyhow::anyhow!("not an integer: {value}"))?;
            let n = usize::from(data_type & 0x07) + 1;
            out.extend_from_slice(&v.to_le_bytes()[..n]);
        }
        dt::SINGLE => {
            let v = value.as_f64().ok_or_else(|| anyhow::anyhow!("not a number: {value}"))?;
            out.extend_from_slice(&(v as f32).to_le_bytes());
        }
        dt::DOUBLE => {
            let v = value.as_f64().ok_or_else(|| anyhow::anyhow!("not a number: {value}"))?;
            out.extend_from_slice(&v.to_le_bytes());
        }
        dt::OCTET_STR => {
            let bytes: Vec<u8> = serde_json::from_value(value.clone())?;
            out.push(u8::try_from(bytes.len())?);
            out.extend_from_slice(&bytes);
        }
        dt::CHAR_STR => {
            let s = value.as_str().unwrap_or_default();
            out.push(u8::try_from(s.len())?);
            out.extend_from_slice(s.as_bytes());
        }
        dt::IEEE_ADDR => {
            let ieee = value
                .as_str()
                .and_then(ieee_from_string)
                .ok_or_else(|| anyhow::anyhow!("not an IEEE address: {value}"))?;
            out.extend_from_slice(&ieee.to_le_bytes());
        }
        _ => bail!("writing data type {data_type:#04x} is not supported"),
    }
    Ok(())
}

// ---------------------------------------------------------------------------------------
// Frame
// ---------------------------------------------------------------------------------------

pub mod cmd {
    pub const READ: u8 = 0x00;
    pub const READ_RSP: u8 = 0x01;
    pub const WRITE: u8 = 0x02;
    pub const WRITE_RSP: u8 = 0x04;
    pub const WRITE_NO_RSP: u8 = 0x05;
    pub const CONFIGURE_REPORTING: u8 = 0x06;
    pub const CONFIGURE_REPORTING_RSP: u8 = 0x07;
    pub const REPORT: u8 = 0x0a;
    pub const DEFAULT_RSP: u8 = 0x0b;
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Header {
    /// `true` = cluster specific command, `false` = global (profile wide) command.
    pub cluster_specific: bool,
    pub manufacturer_code: Option<u16>,
    /// `true` when the frame travels server -> client.
    pub server_to_client: bool,
    pub disable_default_response: bool,
    pub seq: u8,
    pub command: u8,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Frame {
    pub header: Header,
    pub payload: Vec<u8>,
}

impl Frame {
    pub fn parse(data: &[u8]) -> Result<Self> {
        let mut r = Reader::new(data);
        let Some(fc) = r.u8() else { bail!("empty ZCL frame") };
        let manufacturer_code = if fc & 0x04 != 0 {
            Some(r.u16().ok_or_else(|| anyhow::anyhow!("truncated ZCL header"))?)
        } else {
            None
        };
        let (Some(seq), Some(command)) = (r.u8(), r.u8()) else { bail!("truncated ZCL header") };
        Ok(Self {
            header: Header {
                cluster_specific: fc & 0x03 == 0x01,
                manufacturer_code,
                server_to_client: fc & 0x08 != 0,
                disable_default_response: fc & 0x10 != 0,
                seq,
                command,
            },
            payload: r.rest().to_vec(),
        })
    }

    pub fn encode(&self) -> Vec<u8> {
        let h = &self.header;
        let mut fc = u8::from(h.cluster_specific);
        if h.manufacturer_code.is_some() {
            fc |= 0x04;
        }
        if h.server_to_client {
            fc |= 0x08;
        }
        if h.disable_default_response {
            fc |= 0x10;
        }
        let mut out = vec![fc];
        if let Some(code) = h.manufacturer_code {
            out.extend_from_slice(&code.to_le_bytes());
        }
        out.push(h.seq);
        out.push(h.command);
        out.extend_from_slice(&self.payload);
        out
    }

    /// A client -> server request frame.
    pub fn request(cluster_specific: bool, command: u8, seq: u8, manufacturer_code: Option<u16>, payload: Vec<u8>) -> Self {
        Self {
            header: Header {
                cluster_specific,
                manufacturer_code,
                server_to_client: false,
                disable_default_response: true,
                seq,
                command,
            },
            payload,
        }
    }
}

/// `[attrId u16][type u8][value]...` as used by attribute reports.
pub fn parse_report(payload: &[u8]) -> Vec<(u16, Json)> {
    let mut r = Reader::new(payload);
    let mut out = vec![];
    while r.remaining() >= 3 {
        let (Some(id), Some(data_type)) = (r.u16(), r.u8()) else { break };
        // [workaround] parse char str as Xiaomi struct for attribute 0xff01 (same as herdsman)
        if id == 0xff01 && data_type == dt::CHAR_STR {
            let Some(len) = r.u8() else { break };
            let Some(bytes) = r.take(len.into()) else { break };
            out.push((id, Json::Object(parse_lumi_struct(bytes))));
            continue;
        }
        match read_value(&mut r, data_type) {
            Some(v) => out.push((id, v)),
            None => break,
        }
    }
    out
}

/// `[attrId u16][status u8]([type u8][value])?...` as used by read attributes responses.
pub fn parse_read_response(payload: &[u8]) -> Vec<(u16, Result<Json, u8>)> {
    let mut r = Reader::new(payload);
    let mut out = vec![];
    while r.remaining() >= 3 {
        let (Some(id), Some(status)) = (r.u16(), r.u8()) else { break };
        if status != 0 {
            out.push((id, Err(status)));
            continue;
        }
        let Some(data_type) = r.u8() else { break };
        if id == 0xff01 && data_type == dt::CHAR_STR {
            let Some(len) = r.u8() else { break };
            let Some(bytes) = r.take(len.into()) else { break };
            out.push((id, Ok(Json::Object(parse_lumi_struct(bytes)))));
            continue;
        }
        match read_value(&mut r, data_type) {
            Some(v) => out.push((id, Ok(v))),
            None => break,
        }
    }
    out
}

pub fn encode_read(attrs: &[u16]) -> Vec<u8> {
    attrs.iter().flat_map(|a| a.to_le_bytes()).collect()
}

pub fn encode_write(attrs: &[(u16, u8, Json)]) -> Result<Vec<u8>> {
    let mut out = vec![];
    for (id, data_type, value) in attrs {
        out.extend_from_slice(&id.to_le_bytes());
        out.push(*data_type);
        write_value(&mut out, *data_type, value)?;
    }
    Ok(out)
}

pub fn encode_configure_reporting(attr: u16, data_type: u8, min: u16, max: u16, change: &Json) -> Result<Vec<u8>> {
    let mut out = vec![0x00]; // direction: reported
    out.extend_from_slice(&attr.to_le_bytes());
    out.push(data_type);
    out.extend_from_slice(&min.to_le_bytes());
    out.extend_from_slice(&max.to_le_bytes());
    // Reportable change is only present for analog data types.
    if is_analog(data_type) {
        write_value(&mut out, data_type, change)?;
    }
    Ok(out)
}

fn is_analog(data_type: u8) -> bool {
    matches!(data_type, 0x20..=0x2f | 0x38..=0x3a | 0xe0..=0xe2)
}

/// Status codes of write / configure reporting responses (an all-success response is just `[0x00]`).
pub fn parse_status_records(payload: &[u8]) -> Vec<u8> {
    if payload.len() == 1 {
        return vec![payload[0]];
    }
    payload.chunks(3).map(|c| c[0]).collect()
}

// ---------------------------------------------------------------------------------------
// Cluster table (subset of zigbee-herdsman's cluster definitions)
// ---------------------------------------------------------------------------------------

pub struct Attribute {
    pub id: u16,
    pub name: &'static str,
    pub data_type: u8,
}

pub struct Cluster {
    pub id: u16,
    pub name: &'static str,
    pub attributes: &'static [Attribute],
}

macro_rules! attrs {
    ($(($id:expr, $name:expr, $t:expr)),* $(,)?) => {
        &[$(Attribute { id: $id, name: $name, data_type: $t }),*]
    };
}

pub static CLUSTERS: &[Cluster] = &[
    Cluster {
        id: 0x0000,
        name: "genBasic",
        attributes: attrs![
            (0x0000, "zclVersion", dt::UINT8),
            (0x0001, "appVersion", dt::UINT8),
            (0x0002, "stackVersion", dt::UINT8),
            (0x0003, "hwVersion", dt::UINT8),
            (0x0004, "manufacturerName", dt::CHAR_STR),
            (0x0005, "modelId", dt::CHAR_STR),
            (0x0006, "dateCode", dt::CHAR_STR),
            (0x0007, "powerSource", dt::ENUM8),
            (0x4000, "swBuildId", dt::CHAR_STR),
        ],
    },
    Cluster {
        id: 0x0001,
        name: "genPowerCfg",
        attributes: attrs![
            (0x0020, "batteryVoltage", dt::UINT8),
            (0x0021, "batteryPercentageRemaining", dt::UINT8),
            (0x003e, "batteryAlarmState", dt::BITMAP32),
        ],
    },
    Cluster {
        id: 0x0002,
        name: "genDeviceTempCfg",
        attributes: attrs![(0x0000, "currentTemperature", dt::INT16)],
    },
    Cluster { id: 0x0003, name: "genIdentify", attributes: attrs![(0x0000, "identifyTime", dt::UINT16)] },
    Cluster { id: 0x0004, name: "genGroups", attributes: &[] },
    Cluster { id: 0x0005, name: "genScenes", attributes: &[] },
    Cluster {
        id: 0x0006,
        name: "genOnOff",
        attributes: attrs![(0x0000, "onOff", dt::BOOL), (0x4003, "startUpOnOff", dt::ENUM8)],
    },
    Cluster {
        id: 0x0008,
        name: "genLevelCtrl",
        attributes: attrs![
            (0x0000, "currentLevel", dt::UINT8),
            (0x0001, "remainingTime", dt::UINT16),
            (0x000f, "options", dt::BITMAP8),
            (0x0010, "onOffTransitionTime", dt::UINT16),
            (0x0011, "onLevel", dt::UINT8),
            (0x0012, "onTransitionTime", dt::UINT16),
            (0x0013, "offTransitionTime", dt::UINT16),
            (0x4000, "startUpCurrentLevel", dt::UINT8),
        ],
    },
    Cluster { id: 0x000a, name: "genTime", attributes: &[] },
    Cluster {
        id: 0x000c,
        name: "genAnalogInput",
        attributes: attrs![(0x0055, "presentValue", dt::SINGLE)],
    },
    Cluster { id: 0x000d, name: "genAnalogOutput", attributes: &[] },
    Cluster { id: 0x0012, name: "genMultistateInput", attributes: &[] },
    Cluster { id: 0x0019, name: "genOta", attributes: &[] },
    Cluster { id: 0x0020, name: "genPollCtrl", attributes: &[] },
    Cluster {
        id: 0x0500,
        name: "ssIasZone",
        attributes: attrs![
            (0x0000, "zoneState", dt::ENUM8),
            (0x0001, "zoneType", dt::ENUM16),
            (0x0002, "zoneStatus", dt::BITMAP16),
            (0x0010, "iasCieAddr", dt::IEEE_ADDR),
            (0x0011, "zoneId", dt::UINT8),
        ],
    },
    Cluster {
        id: 0x0702,
        name: "seMetering",
        attributes: attrs![
            (0x0000, "currentSummDelivered", dt::UINT48),
            (0x0001, "currentSummReceived", dt::UINT48),
            (0x0300, "unitOfMeasure", dt::ENUM8),
            (0x0301, "multiplier", dt::UINT24),
            (0x0302, "divisor", dt::UINT24),
            (0x0400, "instantaneousDemand", dt::INT24),
        ],
    },
    Cluster {
        id: 0x0300,
        name: "lightingColorCtrl",
        attributes: attrs![
            (0x0000, "currentHue", dt::UINT8),
            (0x0001, "currentSaturation", dt::UINT8),
            (0x0003, "currentX", dt::UINT16),
            (0x0004, "currentY", dt::UINT16),
            (0x0007, "colorTemperature", dt::UINT16),
            (0x0008, "colorMode", dt::ENUM8),
            (0x000f, "options", dt::BITMAP8),
            (0x4000, "enhancedCurrentHue", dt::UINT16),
            (0x4001, "enhancedColorMode", dt::ENUM8),
            (0x400a, "colorCapabilities", dt::BITMAP16),
            (0x400b, "colorTempPhysicalMin", dt::UINT16),
            (0x400c, "colorTempPhysicalMax", dt::UINT16),
            (0x4010, "startUpColorTemperature", dt::UINT16),
        ],
    },
    Cluster {
        id: 0x0402,
        name: "msTemperatureMeasurement",
        attributes: attrs![(0x0000, "measuredValue", dt::INT16)],
    },
    Cluster {
        id: 0x0405,
        name: "msRelativeHumidity",
        attributes: attrs![(0x0000, "measuredValue", dt::UINT16)],
    },
    Cluster { id: 0x0b05, name: "haDiagnostic", attributes: &[] },
    Cluster {
        id: 0x0b04,
        name: "haElectricalMeasurement",
        attributes: attrs![
            (0x0300, "acFrequency", dt::UINT16),
            (0x0505, "rmsVoltage", dt::UINT16),
            (0x0508, "rmsCurrent", dt::UINT16),
            (0x050b, "activePower", dt::INT16),
            (0x050f, "apparentPower", dt::UINT16),
            (0x0510, "powerFactor", dt::INT8),
            (0x0600, "acVoltageMultiplier", dt::UINT16),
            (0x0601, "acVoltageDivisor", dt::UINT16),
            (0x0602, "acCurrentMultiplier", dt::UINT16),
            (0x0603, "acCurrentDivisor", dt::UINT16),
            (0x0604, "acPowerMultiplier", dt::UINT16),
            (0x0605, "acPowerDivisor", dt::UINT16),
        ],
    },
    Cluster { id: 0x1000, name: "touchlink", attributes: &[] },
    Cluster {
        id: 0xfcc0,
        name: "manuSpecificLumi",
        attributes: attrs![(0x0009, "mode", dt::UINT8)],
    },
    Cluster { id: 0xef00, name: "manuSpecificTuya", attributes: &[] },
];

/// An attribute added by herdsman-converters `deviceAddCustomCluster`.
#[derive(Clone, Debug, PartialEq)]
pub struct CustomAttribute {
    pub id: u16,
    pub name: String,
    pub data_type: u8,
    pub manufacturer_code: Option<u16>,
}

/// herdsman-converters `deviceAddCustomCluster`: a manufacturer cluster, or extra attributes of a
/// standard cluster (same name), known only to the devices of one definition.
#[derive(Clone, Debug, PartialEq)]
pub struct CustomCluster {
    pub id: u16,
    pub name: String,
    pub attributes: Vec<CustomAttribute>,
}

/// Cluster / attribute name resolution for one device: its custom clusters first, then the
/// standard table (like herdsman's `Zcl.Utils.getCluster(.., device.customClusters)`).
#[derive(Clone, Copy, Default)]
pub struct Clusters<'a> {
    pub custom: &'a [CustomCluster],
}

impl<'a> Clusters<'a> {
    pub fn new(custom: &'a [CustomCluster]) -> Self {
        Self { custom }
    }

    fn custom_by_id(&self, id: u16) -> impl Iterator<Item = &'a CustomCluster> {
        self.custom.iter().filter(move |c| c.id == id)
    }

    pub fn cluster_name(&self, id: u16) -> String {
        self.custom_by_id(id).next().map_or_else(|| cluster_name(id), |c| c.name.clone())
    }

    pub fn resolve_cluster(&self, name: &str) -> Option<u16> {
        self.custom.iter().find(|c| c.name == name).map(|c| c.id).or_else(|| resolve_cluster(name))
    }

    /// Attribute name for a received attribute id, preferring an attribute with a matching
    /// manufacturer code.
    pub fn attribute_name(&self, cluster: u16, attr: u16, manufacturer_code: Option<u16>) -> String {
        let custom: Vec<&CustomAttribute> = self.custom_by_id(cluster).flat_map(|c| &c.attributes).filter(|a| a.id == attr).collect();
        custom
            .iter()
            .find(|a| a.manufacturer_code == manufacturer_code)
            .or_else(|| custom.iter().find(|a| a.manufacturer_code.is_none()))
            .map_or_else(|| attribute_name(cluster, attr), |a| a.name.clone())
    }

    /// `(id, data type, manufacturer code)` of an attribute given by name or number.
    pub fn resolve_attribute(&self, cluster: u16, name: &str) -> Option<(u16, Option<u8>, Option<u16>)> {
        let custom = || self.custom_by_id(cluster).flat_map(|c| &c.attributes);
        if let Some(a) = custom().find(|a| a.name == name) {
            return Some((a.id, Some(a.data_type), a.manufacturer_code));
        }
        let (id, dt) = resolve_attribute(cluster, name)?;
        if dt.is_none()
            && let Some(a) = custom().find(|a| a.id == id && a.manufacturer_code.is_none()).or_else(|| custom().find(|a| a.id == id))
        {
            return Some((id, Some(a.data_type), a.manufacturer_code));
        }
        Some((id, dt, None))
    }

    pub fn named_data(self, cluster: u16, manufacturer_code: Option<u16>, attrs: impl IntoIterator<Item = (u16, Json)>) -> Map<String, Json> {
        attrs.into_iter().map(|(id, v)| (self.attribute_name(cluster, id, manufacturer_code), v)).collect()
    }
}

pub fn cluster_by_id(id: u16) -> Option<&'static Cluster> {
    CLUSTERS.iter().find(|c| c.id == id)
}

pub fn cluster_by_name(name: &str) -> Option<&'static Cluster> {
    CLUSTERS.iter().find(|c| c.name == name)
}

/// Cluster name as herdsman reports it, falling back to the numeric id.
pub fn cluster_name(id: u16) -> String {
    cluster_by_id(id).map_or_else(|| id.to_string(), |c| c.name.to_string())
}

/// Resolve a cluster given either by name or as a number.
pub fn resolve_cluster(name: &str) -> Option<u16> {
    cluster_by_name(name).map(|c| c.id).or_else(|| parse_number(name))
}

pub fn attribute_name(cluster: u16, attr: u16) -> String {
    cluster_by_id(cluster)
        .and_then(|c| c.attributes.iter().find(|a| a.id == attr))
        .map_or_else(|| attr.to_string(), |a| a.name.to_string())
}

/// Resolve an attribute given either by name or as a number, with its data type if known.
pub fn resolve_attribute(cluster: u16, name: &str) -> Option<(u16, Option<u8>)> {
    if let Some(a) = cluster_by_id(cluster).and_then(|c| c.attributes.iter().find(|a| a.name == name)) {
        return Some((a.id, Some(a.data_type)));
    }
    let id = parse_number(name)?;
    let data_type = cluster_by_id(cluster)
        .and_then(|c| c.attributes.iter().find(|a| a.id == id))
        .map(|a| a.data_type);
    Some((id, data_type))
}

fn parse_number(s: &str) -> Option<u16> {
    match s.strip_prefix("0x") {
        Some(hex) => u16::from_str_radix(hex, 16).ok(),
        None => s.parse().ok(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frame_roundtrip_with_manufacturer_code() {
        let f = Frame::request(false, cmd::WRITE, 7, Some(0x115f), vec![1, 2, 3]);
        let bytes = f.encode();
        assert_eq!(bytes, vec![0x14, 0x5f, 0x11, 7, cmd::WRITE, 1, 2, 3]);
        assert_eq!(Frame::parse(&bytes).unwrap(), f);
    }

    #[test]
    fn parses_attribute_report() {
        // onOff = true, then a uint16 and a signed int16
        let payload = [0x00, 0x00, 0x10, 0x01, 0x21, 0x00, 0x21, 0x34, 0x12, 0x00, 0x00, 0x29, 0xfe, 0xff];
        let attrs = parse_report(&payload);
        assert_eq!(attrs, vec![(0, json!(1)), (0x21, json!(0x1234)), (0, json!(-2))]);
    }

    #[test]
    fn parses_read_response_with_failure() {
        let payload = [0x05, 0x00, 0x00, 0x42, 0x03, b'a', b'b', b'c', 0x06, 0x00, 0x86];
        let attrs = parse_read_response(&payload);
        assert_eq!(attrs, vec![(5, Ok(json!("abc"))), (6, Err(0x86))]);
    }

    #[test]
    fn parses_lumi_struct() {
        // 0x03 int8 = 30 (temperature), 0x64 bool = 1 (state), 0x98 float = 12.5 (power)
        let mut data = vec![0x03, 0x28, 30, 0x64, 0x10, 0x01, 0x98, 0x39];
        data.extend_from_slice(&12.5f32.to_le_bytes());
        let m = parse_lumi_struct(&data);
        assert_eq!(m["3"], json!(30));
        assert_eq!(m["100"], json!(1));
        assert_eq!(m["152"], json!(12.5));
    }

    #[test]
    fn xiaomi_ff01_in_report_is_struct() {
        let inner = [0x03, 0x28, 25u8];
        let mut payload = vec![0x01, 0xff, dt::CHAR_STR, inner.len() as u8];
        payload.extend_from_slice(&inner);
        let attrs = parse_report(&payload);
        assert_eq!(attrs[0].0, 0xff01);
        assert_eq!(attrs[0].1["3"], json!(25));
    }

    #[test]
    fn configure_reporting_encoding() {
        let p = encode_configure_reporting(0x0000, dt::BOOL, 0, 3600, &json!(0)).unwrap();
        assert_eq!(p, vec![0x00, 0x00, 0x00, dt::BOOL, 0x00, 0x00, 0x10, 0x0e]);
        let p = encode_configure_reporting(0x0021, dt::UINT8, 3600, 7200, &json!(2)).unwrap();
        assert_eq!(p, vec![0x00, 0x21, 0x00, dt::UINT8, 0x10, 0x0e, 0x20, 0x1c, 0x02]);
    }
}
