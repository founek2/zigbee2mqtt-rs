//! herdsman `BuffaloZclDataType.GPD_FRAME` (`BuffaloZcl.readGpdFrame` / `writeGpdFrame`): the
//! command frame of a Green Power device inside greenPower `notification` /
//! `commissioningNotification`, and the frame for the device inside greenPower `response`.

use serde_json::{Map, Value as Json, json};

use super::field;
use crate::zcl::Clusters;
use crate::zcl::reader::Reader;
use crate::zcl::types::{dt, read_value, write_value};

/// GPD commands with a frame of their own (Green Power spec A.4.1).
mod command {
    pub const COMMISSIONING: u64 = 0xe0;
    pub const CHANNEL_REQUEST: u64 = 0xe3;
    pub const ATTRIBUTE_REPORTING: u64 = 0xa0;
    pub const MANUFACTURER_ATTRIBUTE_REPORTING: u64 = 0xa1;
    pub const MULTI_CLUSTER_REPORTING: u64 = 0xa2;
    pub const MANUFACTURER_MULTI_CLUSTER_REPORTING: u64 = 0xa3;
    pub const REQUEST_ATTRIBUTES: u64 = 0xa4;
    pub const READ_ATTRIBUTES_RESPONSE: u64 = 0xa5;
    pub const COMMISSIONING_REPLY: u64 = 0xf0;
    pub const CHANNEL_CONFIGURATION: u64 = 0xf3;
}

/// Up to `n` bytes (herdsman `readBuffer` is a `subarray`: fewer at the end of the frame).
fn bytes_up_to(r: &mut Reader, n: usize) -> Json {
    let n = n.min(r.remaining());
    json!(r.take(n).unwrap_or_default())
}

/// `readGpdFrame`: the frame by `commandID`, read within `payloadSize` bytes; `None` where
/// herdsman throws (no `payloadSize` read before it, a fixed size value past the end).
pub(super) fn read(r: &mut Reader, payload: &Map<String, Json>) -> Option<Json> {
    // a NaN `payloadSize` (0xff, herdsman's non-value) is `null` here
    let size = payload.get("payloadSize")?;
    let Some(size) = size.as_u64().filter(|s| *s != 0) else {
        return Some(json!({}));
    };
    let size = usize::try_from(size).ok()?;
    let start = r.position();
    let frame = match payload.get("commandID").and_then(Json::as_u64) {
        Some(command::COMMISSIONING) => commissioning(r)?,
        Some(command::CHANNEL_REQUEST) => {
            let options = r.u8()?;
            json!({"nextChannel": options & 0xf, "nextNextChannel": options >> 4})
        }
        Some(command::ATTRIBUTE_REPORTING) => attribute_report(r, start, size, None)?,
        Some(command::MANUFACTURER_ATTRIBUTE_REPORTING) => {
            let manufacturer = r.u16()?;
            attribute_report(r, start, size, Some(manufacturer))?
        }
        Some(command::MULTI_CLUSTER_REPORTING) => multi_cluster_report(r, start, size, None)?,
        Some(command::MANUFACTURER_MULTI_CLUSTER_REPORTING) => {
            let manufacturer = r.u16()?;
            multi_cluster_report(r, start, size, Some(manufacturer))?
        }
        Some(command::REQUEST_ATTRIBUTES) => request_attributes(r, start, size)?,
        Some(command::READ_ATTRIBUTES_RESPONSE) => read_attributes_response(r, start, size)?,
        // may be followed by `gppNwkAddr`, `gppGpdLink` and `mic`: limited by `payloadSize`
        _ => return Some(json!({"raw": bytes_up_to(r, size)})),
    };
    r.seek(start + size);
    Some(frame)
}

/// 0xe0 Commissioning, with herdsman's defaults for the fields the options leave out.
fn commissioning(r: &mut Reader) -> Option<Json> {
    let device_id = r.u8()?;
    let options = r.u8()?;
    let extended = if options & 0x80 != 0 { r.u8()? } else { 0 };
    let security_key = if extended & 0x20 != 0 {
        bytes_up_to(r, 16)
    } else {
        json!(vec![0u8; 16])
    };
    let key_mic = if extended & 0x40 != 0 { r.u32()? } else { 0 };
    let outgoing_counter = if extended & 0x80 != 0 { r.u32()? } else { 0 };
    let application_info = if options & 0x04 != 0 { r.u8()? } else { 0 };
    let manufacturer_id = if application_info & 0x01 != 0 {
        r.u16()?
    } else {
        0
    };
    let model_id = if application_info & 0x02 != 0 {
        r.u16()?
    } else {
        0
    };
    let (mut commands, mut num_commands) = (json!([]), 0);
    if application_info & 0x04 != 0 {
        num_commands = r.u8()?;
        commands = bytes_up_to(r, num_commands.into());
    }
    let (mut num_server, mut num_client) = (0, 0);
    let (mut server, mut client) = (json!([]), json!([]));
    if application_info & 0x08 != 0 {
        let len = r.u8()?;
        num_server = len & 0xf;
        num_client = (len >> 4) & 0xf;
        server = bytes_up_to(r, 2 * usize::from(num_server));
        client = bytes_up_to(r, 2 * usize::from(num_client));
    }
    let (mut switch_config, mut contact_status) = (0, 0);
    if application_info & 0x10 != 0 {
        let len = r.u8()?;
        if len >= 1 {
            switch_config = r.u8()?;
        }
        if len >= 2 {
            contact_status = r.u8()?;
        }
    }
    Some(json!({
        "deviceID": device_id,
        "options": options,
        "extendedOptions": extended,
        "securityKey": security_key,
        "keyMic": key_mic,
        "outgoingCounter": outgoing_counter,
        "applicationInfo": application_info,
        "manufacturerID": manufacturer_id,
        "modelID": model_id,
        "numGpdCommands": num_commands,
        "gpdCommandIdList": commands,
        "numServerClusters": num_server,
        "numClientClusters": num_client,
        "gpdServerClusters": server,
        "gpdClientClusters": client,
        "genericSwitchConfig": switch_config,
        "currentContactStatus": contact_status,
    }))
}

/// Whether bytes of the frame are left (`position - start < payloadSize`).
fn within(r: &Reader, start: usize, size: usize) -> bool {
    r.position() - start < size
}

/// herdsman `getClusterAttribute(..)?.name ?? attributeId`.
fn attribute_key(cluster: u16, attribute: u16, manufacturer: Option<u16>) -> Json {
    Clusters::default()
        .find_attribute_name(cluster, attribute, manufacturer)
        .map_or_else(|| json!(attribute), Json::from)
}

/// An attribute value of a report: `this.read(dataType, options)`.
fn attribute_value(r: &mut Reader) -> Option<(u8, Json)> {
    let data_type = r.u8()?;
    Some((data_type, read_value(r, data_type)?))
}

/// 0xa0 / 0xa1 (Manufacturer-specific) Attribute Reporting.
fn attribute_report(
    r: &mut Reader,
    start: usize,
    size: usize,
    manufacturer: Option<u16>,
) -> Option<Json> {
    let cluster = r.u16()?;
    let mut attributes = Map::new();
    while within(r, start, size) {
        let attribute = r.u16()?;
        let (_, value) = attribute_value(r)?;
        let key = attribute_key(cluster, attribute, manufacturer);
        attributes.insert(
            key.as_str().map_or_else(|| key.to_string(), String::from),
            value,
        );
    }
    let mut frame = Map::new();
    if let Some(code) = manufacturer {
        frame.insert("manufacturerCode".into(), json!(code));
    }
    frame.insert("clusterID".into(), json!(cluster));
    frame.insert(
        "clusterName".into(),
        json!(Clusters::default().cluster_name(cluster)),
    );
    frame.insert("attributes".into(), Json::Object(attributes));
    Some(Json::Object(frame))
}

/// 0xa2 / 0xa3 (Manufacturer-specific) Multi-Cluster Reporting.
fn multi_cluster_report(
    r: &mut Reader,
    start: usize,
    size: usize,
    manufacturer: Option<u16>,
) -> Option<Json> {
    let mut reports = vec![];
    while within(r, start, size) {
        let cluster = r.u16()?;
        let attribute = r.u16()?;
        let (_, value) = attribute_value(r)?;
        reports.push(json!({
            "clusterID": cluster,
            "clusterName": Clusters::default().cluster_name(cluster),
            "attribute": attribute_key(cluster, attribute, manufacturer),
            "attrData": value,
        }));
    }
    Some(match manufacturer {
        Some(code) => json!({"manufacturerCode": code, "reports": reports}),
        None => json!({"reports": reports}),
    })
}

/// The options of 0xa4 / 0xa5 and the manufacturer they announce (herdsman's `undefined` is
/// left out).
fn options_and_manufacturer(r: &mut Reader) -> Option<(Map<String, Json>, Option<u16>)> {
    let options = r.u8()?;
    let mut frame = Map::new();
    frame.insert("options".into(), json!(options));
    let manufacturer = if options & 0x02 != 0 {
        let code = r.u16()?;
        frame.insert("manufacturerID".into(), json!(code));
        Some(code)
    } else {
        None
    };
    Some((frame, manufacturer))
}

/// 0xa4 Request Attributes.
fn request_attributes(r: &mut Reader, start: usize, size: usize) -> Option<Json> {
    let (mut frame, _) = options_and_manufacturer(r)?;
    let mut records = vec![];
    while within(r, start, size) {
        let cluster = r.u16()?;
        // the length in bytes: `readUInt8() / 2` attributes
        let count = usize::from(r.u8()? / 2);
        let attributes: Option<Vec<u16>> = (0..count).map(|_| r.u16()).collect();
        records.push(json!({"clusterID": cluster, "attributes": attributes?}));
    }
    frame.insert("records".into(), json!(records));
    Some(Json::Object(frame))
}

/// 0xa5 Read Attributes Response.
fn read_attributes_response(r: &mut Reader, start: usize, size: usize) -> Option<Json> {
    let (mut frame, manufacturer) = options_and_manufacturer(r)?;
    let mut records = vec![];
    while within(r, start, size) {
        let cluster = r.u16()?;
        let length = usize::from(r.u8()?);
        let mut attributes = Map::new();
        let mut read = 0;
        while read < length {
            let before = r.position();
            let attribute = r.u16()?;
            let status = r.u8()?;
            let (_, value) = attribute_value(r)?;
            let key = attribute_key(cluster, attribute, manufacturer);
            attributes.insert(
                key.as_str().map_or_else(|| key.to_string(), String::from),
                json!({"status": status, "attrData": value}),
            );
            read += r.position() - before;
        }
        records.push(json!({
            "clusterID": cluster,
            "clusterName": Clusters::default().cluster_name(cluster),
            "attributes": attributes,
        }));
    }
    frame.insert("records".into(), json!(records));
    Some(Json::Object(frame))
}

fn number(value: &Json, key: &str) -> u64 {
    field(value, key).as_u64().unwrap_or(0)
}

/// `writeGpdFrame`: a frame for the device by its `commandID`; nothing for the commands herdsman
/// has no writer for (0xf1, 0xf2, 0xf6).
pub(super) fn write(out: &mut Vec<u8>, value: &Json) -> anyhow::Result<()> {
    match field(value, "commandID").as_u64() {
        Some(command::COMMISSIONING_REPLY) => {
            let options = number(value, "options");
            let pan_id = options & 0x1 != 0;
            let key = options & 0x2 != 0;
            let key_encryption = (options >> 2) & 0x1 != 0;
            let security_level = (options >> 3) & 0x3;
            let key_mic = key_encryption && key;
            let frame_counter = key && key_encryption && matches!(security_level, 0b10 | 0b11);
            let length = 1
                + if pan_id { 2 } else { 0 }
                + if key { 16 } else { 0 }
                + if key_mic { 4 } else { 0 }
                + if frame_counter { 4 } else { 0 };
            out.push(length);
            write_value(out, dt::UINT8, field(value, "options"))?;
            if pan_id {
                write_value(out, dt::UINT16, &json!(number(value, "panID")))?;
            }
            if key {
                let k = super::bytes(field(value, "securityKey")).unwrap_or_default();
                out.extend((0..16).map(|i| k.get(i).copied().unwrap_or(0)));
            }
            if key_mic {
                write_value(out, dt::UINT32, &json!(number(value, "keyMic")))?;
            }
            if frame_counter {
                write_value(out, dt::UINT32, &json!(number(value, "frameCounter")))?;
            }
        }
        Some(command::CHANNEL_CONFIGURATION) => {
            out.push(1);
            let basic = u64::from(field(value, "basic").as_bool().unwrap_or(false));
            let channel = (number(value, "operationalChannel") & 0xf) | (basic << 4);
            out.push(u8::try_from(channel)?);
        }
        Some(0xf4 | 0xf5 | 0xf7..=0xff) => {
            let buffer = super::bytes(field(value, "buffer"))?;
            out.push(u8::try_from(buffer.len())?);
            out.extend(buffer);
        }
        _ => {}
    }
    Ok(())
}
