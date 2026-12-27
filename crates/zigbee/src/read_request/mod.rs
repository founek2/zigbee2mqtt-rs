//! Read requests a device sends to the coordinator (zigbee-herdsman `Device.onZclData`, `read`):
//! genTime is answered with the coordinator's time (or a definition's `customTimeResponse`),
//! genBasic with the spec defaults (or a definition's custom genBasic `default`s), anything else
//! with UNSUPPORTED_ATTRIBUTE. A definition's `customReadResponse` comes first.

use std::sync::Arc;

use serde_json::{Value as Json, json};

use super::Zigbee;
use adapter::{COORDINATOR_ENDPOINT, HA_PROFILE};
use devices::{
    CachedReads, CustomCluster, CustomReadResponse, Definition, DefinitionBody, FixedReads,
    FixedValue,
};
use model::database::DeviceRecord;
use model::time_service::time_attributes;
use protocol::zcl::{self, Frame, cmd, dt};

const GEN_BASIC: u16 = 0x0000;
const GEN_TIME: u16 = 0x000a;
const UNSUPPORTED_ATTRIBUTE: u8 = 0x86;

/// `(id, data type, default)` of the genBasic attributes with a default in the spec.
fn basic_default(id: u16) -> Option<(u8, Json)> {
    Some(match id {
        0x0000 => (dt::UINT8, json!(8)),
        0x0001..=0x0003 => (dt::UINT8, json!(0)),
        0x0004..=0x0006 | 0x000b..=0x000e | 0x0010 | 0x4000 => (dt::CHAR_STR, json!("")),
        0x0007..=0x0009 => (dt::ENUM8, json!(255)),
        0x000a => (dt::OCTET_STR, json!([])),
        0x0011 => (dt::ENUM8, json!(0)),
        0x0012 => (dt::BOOL, json!(1)),
        0x0013 | 0x0014 => (dt::BITMAP8, json!(0)),
        _ => return None,
    })
}

/// The genTime attribute `id`, `None` when the cluster has no such attribute.
fn time_value(id: u16) -> Option<(u8, Json)> {
    let t = time_attributes();
    Some(match id {
        0x0000 => (dt::UTC, json!(t.time)),
        0x0001 => (dt::BITMAP8, json!(t.time_status)),
        0x0002 => (dt::INT32, json!(t.time_zone)),
        0x0003 => (dt::UINT32, json!(t.dst_start)),
        0x0004 => (dt::UINT32, json!(t.dst_end)),
        0x0005 => (dt::INT32, json!(t.dst_shift)),
        0x0006 => (dt::UINT32, json!(t.standard_time)),
        0x0007 => (dt::UINT32, json!(t.local_time)),
        0x0008 => (dt::UTC, json!(t.last_set_time)),
        0x0009 => (dt::UTC, json!(t.valid_until_time)),
        _ => return None,
    })
}

/// Attribute ID → its data type and value, `None` for one that isn't supported.
type Answers = Vec<(u16, Option<(u8, Json)>)>;

/// herdsman `device.customReadResponse`: the attributes answered whatever was asked (as herdsman
/// does), or `None` for a request it doesn't handle.
fn custom_response(
    custom: CustomReadResponse,
    cluster: u16,
    attributes: &[u16],
) -> Option<Answers> {
    // `value` of a genBasic version, alone, when the request asks for it
    let basic = |id: u16, value: u8| {
        (cluster == GEN_BASIC && attributes.contains(&id))
            .then(|| vec![(id, Some((dt::UINT8, json!(value))))])
    };
    match custom {
        CustomReadResponse::ZclVersion => basic(0x0000, 1),
        CustomReadResponse::AppVersion => basic(0x0001, 99),
        _ if cluster == GEN_TIME => custom_time(custom),
        _ => None,
    }
}

/// `customTimeResponse(start)`, `None` for a response that isn't about the time.
fn custom_time(start: CustomReadResponse) -> Option<Answers> {
    let now = chrono::Utc::now();
    let offset = i64::from(chrono::Local::now().offset().local_minus_utc());
    Some(match start {
        CustomReadResponse::Unix => {
            let time = now.timestamp();
            vec![
                (0x0000, Some((dt::UTC, json!(time)))),
                (0x0007, Some((dt::UINT32, json!(time + offset)))),
            ]
        }
        CustomReadResponse::Local2000 => {
            let seconds = now.timestamp() - zcl::UTC_EPOCH;
            vec![(0x0000, Some((dt::UTC, json!(seconds + offset))))]
        }
        // `{time, timeZone, localTime, dstStart: 0, dstEnd: 0, dstShift}` in this order
        CustomReadResponse::ZeroDst => {
            let t = time_attributes();
            vec![
                (0x0000, Some((dt::UTC, json!(t.time)))),
                (0x0002, Some((dt::INT32, json!(t.time_zone)))),
                (0x0007, Some((dt::UINT32, json!(t.local_time)))),
                (0x0003, Some((dt::UINT32, json!(0)))),
                (0x0004, Some((dt::UINT32, json!(0)))),
                (0x0005, Some((dt::INT32, json!(t.dst_shift)))),
            ]
        }
        CustomReadResponse::ZclVersion
        | CustomReadResponse::AppVersion
        | CustomReadResponse::Cached(_)
        | CustomReadResponse::Fixed(_)
        | CustomReadResponse::Ignore(_) => return None,
    })
}

/// [`CustomReadResponse::Cached`]: what `device` has cached for its `endpoint`. An attribute
/// with an `otherwise` is answered first: herdsman gives it by ID, and JavaScript lists an
/// object's number keys before the others.
fn cached(
    reads: &CachedReads,
    attributes: &[u16],
    device: &DeviceRecord,
    endpoint: u8,
) -> Option<Answers> {
    let values = (device.endpoint(endpoint)).and_then(|e| e.clusters.get(reads.cluster_name));
    let (mut by_id, mut by_name) = (vec![], vec![]);
    for id in attributes {
        let read = reads.attributes.iter().find(|a| a.id == *id)?;
        let value = (values.and_then(|c| c["attributes"].get(read.name)))
            .filter(|v| v.is_number())
            .cloned()
            .or(read.otherwise.map(Json::from))?;
        let answers = if read.otherwise.is_some() {
            &mut by_id
        } else {
            &mut by_name
        };
        if !answers.iter().any(|(known, _)| known == id) {
            answers.push((*id, Some((read.data_type, value))));
        }
    }
    by_id.append(&mut by_name);
    Some(by_id)
}

/// [`CustomReadResponse::Fixed`]: the listed attributes asked for, by ascending ID and once
/// each, as herdsman's `readResponse` goes through a JavaScript object's number keys.
fn fixed(reads: &FixedReads, attributes: &[u16], device: Option<&DeviceRecord>) -> Answers {
    let mut ids = attributes.to_vec();
    ids.sort_unstable();
    ids.dedup();
    let value = |id: u16| {
        let read = reads.attributes.iter().find(|a| a.id == id)?;
        let value = match read.value {
            FixedValue::Number(n) => Json::from(n),
            // a missing value is herdsman's `undefined` (unsupported); a stored `null` is
            // answered, and fails to encode as herdsman's `writeIeeeAddr(null)` throws
            FixedValue::DeviceMeta(key) => device?.meta.get(key)?.clone(),
        };
        Some((read.data_type, value))
    };
    ids.into_iter().map(|id| (id, value(id))).collect()
}

/// The genBasic attribute `id` as a definition's custom genBasic declares it (herdsman's
/// `addCustomCluster` extends the table's attributes): its `default`, or none. `None` when it
/// declares no such attribute.
fn custom_basic(custom: &[CustomCluster], id: u16) -> Option<Option<(u8, Json)>> {
    let attribute = (custom.iter().rev())
        .filter(|c| c.id == GEN_BASIC)
        .find_map(|c| {
            c.attributes
                .iter()
                .find(|a| a.id == id && a.manufacturer_code.is_none())
        })?;
    Some((attribute.default.clone()).map(|default| (attribute.data_type, default)))
}

/// The read response records for `attributes` of `cluster`, for a device of `def`.
fn records(cluster: u16, attributes: &[u16], def: Option<&DefinitionBody>) -> Answers {
    let response = def.and_then(|d| d.read_response);
    if let Some(records) = response.and_then(|r| custom_response(r, cluster, attributes)) {
        return records;
    }
    let custom = def.map_or(&[][..], |d| &d.custom_clusters);
    attributes
        .iter()
        .map(|&id| {
            let value = match cluster {
                GEN_TIME => time_value(id),
                GEN_BASIC => custom_basic(custom, id).unwrap_or_else(|| basic_default(id)),
                _ => None,
            };
            (id, value)
        })
        .collect()
}

/// The payload of a read response; an error when a value doesn't encode, as herdsman's
/// `readResponse` throws then and sends nothing.
fn encode(records: &[(u16, Option<(u8, Json)>)]) -> anyhow::Result<Vec<u8>> {
    let mut out = vec![];
    for (id, value) in records {
        out.extend_from_slice(&id.to_le_bytes());
        match value {
            Some((data_type, v)) => {
                out.push(0);
                out.push(*data_type);
                zcl::write_value(&mut out, *data_type, v)?;
            }
            None => out.push(UNSUPPORTED_ATTRIBUTE),
        }
    }
    Ok(out)
}

impl Zigbee {
    /// Answers a read request of `nwk` (no default response: read has a response command).
    pub(super) fn answer_read_request(
        self: &Arc<Self>,
        nwk: u16,
        endpoint: u8,
        cluster: u16,
        request: &Frame,
        def: Option<&Definition>,
    ) {
        let attributes: Vec<u16> = request
            .payload
            .as_chunks::<2>()
            .0
            .iter()
            .map(|c| u16::from_le_bytes(*c))
            .collect();
        if def.and_then(|d| d.read_response) == Some(CustomReadResponse::Ignore(cluster)) {
            return;
        }
        let reads = match def.and_then(|d| d.read_response) {
            Some(CustomReadResponse::Cached(reads)) if reads.cluster == cluster => Some(reads),
            _ => None,
        };
        let fixed_reads = match def.and_then(|d| d.read_response) {
            Some(CustomReadResponse::Fixed(f))
                if (f.cluster, f.endpoint) == (cluster, endpoint) =>
            {
                Some(f)
            }
            _ => None,
        };
        let device = (reads.is_some() || fixed_reads.is_some())
            .then(|| self.device_by_nwk(nwk))
            .flatten();
        let from_cache = reads
            .zip(device.as_deref())
            .and_then(|(reads, dev)| cached(reads, &attributes, dev, endpoint).map(|a| (reads, a)));
        // Schneider Electric's answers repeat the manufacturer code of the request
        let (from, manufacturer_code, records) = match (from_cache, fixed_reads) {
            (Some((reads, answers)), _) => {
                let code = request.header.manufacturer_code;
                ((reads.src_endpoint, HA_PROFILE), code, answers)
            }
            (None, Some(f)) => {
                let answers = fixed(f, &attributes, device.as_deref());
                ((f.src_endpoint, f.profile), None, answers)
            }
            (None, None) => {
                let answers = records(cluster, &attributes, def.map(|d| &*d.body));
                ((COORDINATOR_ENDPOINT, HA_PROFILE), None, answers)
            }
        };
        let payload = match encode(&records) {
            Ok(payload) => payload,
            Err(e) => {
                tracing::error!("Read response to {nwk:#06x} failed ({e})");
                return;
            }
        };
        let response = Frame {
            header: zcl::Header {
                cluster_specific: false,
                manufacturer_code,
                server_to_client: true,
                disable_default_response: true,
                seq: request.header.seq,
                command: cmd::READ_RSP,
            },
            payload,
        };
        let this = self.clone();
        self.tasks.spawn(async move {
            let answer = this.send_frame_from(from, nwk, endpoint, cluster, &response);
            if let Err(e) = answer.await {
                tracing::error!("Read response to {nwk:#06x} failed ({e})");
            }
        });
    }
}

#[cfg(test)]
mod tests;
