//! Read requests a device sends to the coordinator (zigbee-herdsman `Device.onZclData`, `read`):
//! genTime is answered with the coordinator's time (or a definition's `customTimeResponse`),
//! genBasic with the spec defaults, anything else with UNSUPPORTED_ATTRIBUTE.

use std::sync::Arc;

use serde_json::{Value as Json, json};

use super::Controller;
use super::time_service::time_attributes;
use crate::adapter::{COORDINATOR_ENDPOINT, HA_PROFILE};
use crate::devices::TimeResponse;
use crate::protocol::zcl::{self, Frame, cmd, dt};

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

/// `customTimeResponse(start)`: the attributes answered whatever was asked (as herdsman does).
fn custom_time(start: TimeResponse) -> Vec<(u16, Option<(u8, Json)>)> {
    let now = chrono::Utc::now();
    let offset = i64::from(chrono::Local::now().offset().local_minus_utc());
    match start {
        TimeResponse::Unix => {
            let time = now.timestamp();
            vec![
                (0x0000, Some((dt::UTC, json!(time)))),
                (0x0007, Some((dt::UINT32, json!(time + offset)))),
            ]
        }
        TimeResponse::Local2000 => {
            let seconds = now.timestamp() - zcl::UTC_EPOCH;
            vec![(0x0000, Some((dt::UTC, json!(seconds + offset))))]
        }
        // `{time, timeZone, localTime, dstStart: 0, dstEnd: 0, dstShift}` in this order
        TimeResponse::ZeroDst => {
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
    }
}

/// The read response records for `attributes` of `cluster`.
fn records(
    cluster: u16,
    attributes: &[u16],
    custom: Option<TimeResponse>,
) -> Vec<(u16, Option<(u8, Json)>)> {
    if let (GEN_TIME, Some(start)) = (cluster, custom) {
        return custom_time(start);
    }
    attributes
        .iter()
        .map(|&id| {
            let value = match cluster {
                GEN_TIME => time_value(id),
                GEN_BASIC => basic_default(id),
                _ => None,
            };
            (id, value)
        })
        .collect()
}

fn encode(records: &[(u16, Option<(u8, Json)>)]) -> Vec<u8> {
    let mut out = vec![];
    for (id, value) in records {
        let start = out.len();
        out.extend_from_slice(&id.to_le_bytes());
        match value {
            Some((data_type, v)) => {
                out.push(0);
                out.push(*data_type);
                if zcl::write_value(&mut out, *data_type, v).is_err() {
                    out.truncate(start);
                    out.extend_from_slice(&id.to_le_bytes());
                    out.push(UNSUPPORTED_ATTRIBUTE);
                }
            }
            None => out.push(UNSUPPORTED_ATTRIBUTE),
        }
    }
    out
}

impl Controller {
    /// Answers a read request of `nwk` (no default response: read has a response command).
    pub(super) fn answer_read_request(
        self: &Arc<Self>,
        nwk: u16,
        endpoint: u8,
        cluster: u16,
        request: &Frame,
        custom: Option<TimeResponse>,
    ) {
        let attributes: Vec<u16> = request
            .payload
            .chunks_exact(2)
            .map(|c| u16::from_le_bytes([c[0], c[1]]))
            .collect();
        let response = Frame {
            header: zcl::Header {
                cluster_specific: false,
                manufacturer_code: None,
                server_to_client: true,
                disable_default_response: true,
                seq: request.header.seq,
                command: cmd::READ_RSP,
            },
            payload: encode(&records(cluster, &attributes, custom)),
        };
        let this = self.clone();
        tokio::spawn(async move {
            let Ok(adapter) = this.require_adapter() else {
                return;
            };
            if let Err(e) = adapter
                .send_unicast(
                    nwk,
                    HA_PROFILE,
                    cluster,
                    COORDINATOR_ENDPOINT,
                    endpoint,
                    &response.encode(),
                )
                .await
            {
                tracing::error!("Read response to {nwk:#06x} failed ({e})");
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unsupported_and_basic_defaults() {
        // genBasic zclVersion (8) and an unknown attribute
        let r = records(GEN_BASIC, &[0x0000, 0x00ff], None);
        assert_eq!(
            encode(&r),
            vec![0x00, 0x00, 0x00, dt::UINT8, 8, 0xff, 0x00, 0x86]
        );
        // other clusters: unsupported
        assert_eq!(encode(&records(0x0006, &[0x0000], None)), vec![0, 0, 0x86]);
        // genTime time is UTC (4 bytes) since 2000
        let t = records(GEN_TIME, &[0x0000], None);
        assert_eq!(encode(&t).len(), 2 + 1 + 1 + 4);
        // customTimeResponse("1970_UTC"): time and localTime whatever is asked
        let c = records(GEN_TIME, &[0x0001], Some(TimeResponse::Unix));
        assert_eq!(c.iter().map(|(id, _)| *id).collect::<Vec<_>>(), vec![0, 7]);
        // swvznGenTimeCompatResponse: time, timeZone, localTime, dstStart 0, dstEnd 0, dstShift
        let z = records(GEN_TIME, &[0x0000], Some(TimeResponse::ZeroDst));
        assert_eq!(
            z.iter().map(|(id, _)| *id).collect::<Vec<_>>(),
            vec![0, 2, 7, 3, 4, 5]
        );
        assert_eq!(
            (&z[3].1, &z[4].1),
            (&Some((dt::UINT32, json!(0))), &Some((dt::UINT32, json!(0))))
        );
    }
}
