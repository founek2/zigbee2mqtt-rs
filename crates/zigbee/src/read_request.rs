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
        | CustomReadResponse::Fixed(_) => return None,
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
            FixedValue::DeviceMeta(key) => device?.meta.get(key).filter(|v| !v.is_null())?.clone(),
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
        let response = Frame {
            header: zcl::Header {
                cluster_specific: false,
                manufacturer_code,
                server_to_client: true,
                disable_default_response: true,
                seq: request.header.seq,
                command: cmd::READ_RSP,
            },
            payload: encode(&records),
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
mod tests {
    use super::*;
    use crate::test_support::{Sleepy, test_core_on};
    use devices::CustomAttribute;
    use model::database::Change;
    use protocol::types::Ieee;

    const THERMOSTAT: Ieee = Ieee(0x0015_8d00_0123_4567);
    const NWK: u16 = 0x1234;

    /// A thermostat that reads from the coordinator's cache, and the answer to its read of
    /// `attributes` of `cluster`: the coordinator endpoint it comes from, its manufacturer code
    /// and payload.
    async fn answer(
        (model, manufacturer, endpoint): (&str, &str, u8),
        cached: Json,
        (cluster, attributes): (u16, &[u16]),
        manufacturer_code: Option<u16>,
    ) -> (u8, Option<u16>, Vec<u8>) {
        let sleepy = Sleepy::default();
        sleepy.wake(true);
        let record = json!({
            "id": 2, "type": "EndDevice", "ieeeAddr": THERMOSTAT, "nwkAddr": NWK,
            "manufName": manufacturer, "modelId": model, "epList": [endpoint],
            "endpoints": {}, "interviewCompleted": true, "meta": {}
        });
        let (core, _host) = test_core_on("read-request", &[record], Some(sleepy.link()));
        core.update_device(THERMOSTAT, Change::Volatile, |d| {
            let values = cached.as_object().expect("attributes");
            (d.endpoint_mut(endpoint)).cache_attributes("hvacThermostat", values);
        });
        let dev = core.device(THERMOSTAT).expect("the device");
        let request = Frame {
            header: zcl::Header {
                cluster_specific: false,
                manufacturer_code,
                server_to_client: false,
                disable_default_response: false,
                seq: 7,
                command: cmd::READ,
            },
            payload: attributes.iter().flat_map(|a| a.to_le_bytes()).collect(),
        };
        let def = core.definition_for(&dev);
        core.answer_read_request(NWK, endpoint, cluster, &request, def.as_deref());
        let sent = loop {
            tokio::task::yield_now().await;
            if let Some(sent) = sleepy.take_delivered_from().pop() {
                break sent;
            }
        };
        let frame = Frame::parse(&sent.2).expect("a frame");
        assert_eq!((sent.1, frame.header.seq), (endpoint, 7));
        (sent.0, frame.header.manufacturer_code, frame.payload)
    }

    /// herdsman `cctfr6400InstallCustomReadResponse`: from endpoint 3, the whole frame
    /// unsupported when an attribute isn't one it knows or has no number cached.
    #[tokio::test]
    async fn cctfr6400_reads_are_answered_from_the_cache() {
        const DEVICE: (&str, &str, u8) = ("Thermostat", "Schneider Electric", 1);
        let cached = || json!({"occupiedHeatingSetpoint": 2150, "systemMode": 4});
        let setpoint = [0x12, 0x00, 0x00, dt::INT16, 0x66, 0x08];
        let mode = [0x1c, 0x00, 0x00, dt::ENUM8, 4];
        let read = |attributes| answer(DEVICE, cached(), (0x0201, attributes), None);
        assert_eq!(
            read(&[0x0012, 0x001c]).await,
            (3, None, [&setpoint[..], &mode].concat())
        );
        // not cached; not one of the attributes
        assert_eq!(
            read(&[0x0012, 0x0008]).await,
            (1, None, vec![0x12, 0x00, 0x86, 0x08, 0x00, 0x86])
        );
        assert_eq!(read(&[0x0000]).await, (1, None, vec![0x00, 0x00, 0x86]));
        // the manufacturer code of the request is repeated
        let coded = answer(DEVICE, cached(), (0x0201, &[0x0012]), Some(0x105e)).await;
        assert_eq!(coded, (3, Some(0x105e), setpoint.to_vec()));
        // other clusters as usual
        let basic = answer(DEVICE, cached(), (GEN_BASIC, &[0x0000]), None).await;
        assert_eq!(basic, (1, None, vec![0x00, 0x00, 0x00, dt::UINT8, 8]));
    }

    /// herdsman `wiserRtsInstallCustomReadResponse`: from endpoint 11; the zone mode, 1 when
    /// none is cached, comes first (JavaScript's order of an object's number keys).
    #[tokio::test]
    async fn wiser_reads_are_answered_from_the_cache() {
        for model in ["EH-ZB-RTS", "EH-ZB-VACT"] {
            let read = |cached, attributes| {
                let code = Some(0x105e);
                answer(
                    (model, "Schneider Electric", 11),
                    cached,
                    (0x0201, attributes),
                    code,
                )
            };
            let cached = json!({"occupiedHeatingSetpoint": 2150});
            let setpoint = [0x12, 0x00, 0x00, dt::INT16, 0x66, 0x08];
            let zone = |mode| [0x10, 0xe0, 0x00, dt::ENUM8, mode];
            assert_eq!(
                read(cached, &[0x0012, 0xe010]).await,
                (11, Some(0x105e), [&zone(1)[..], &setpoint].concat())
            );
            assert_eq!(
                read(json!({"wiserSmartZoneMode": 3}), &[0xe010]).await,
                (11, Some(0x105e), zone(3).to_vec())
            );
            assert_eq!(
                read(json!({}), &[0x0012]).await,
                (1, None, vec![0x12, 0x00, 0x86])
            );
        }
    }

    /// The time of a thermostat whose other reads are answered from the cache: "genBasic/genTime
    /// reads are answered by zigbee-herdsman itself" (herdsman-converters' schneider_electric.ts).
    #[tokio::test]
    async fn cached_reads_leave_the_time_to_herdsman() {
        for (model, endpoint) in [("Thermostat", 1), ("EH-ZB-RTS", 11), ("EH-ZB-VACT", 11)] {
            let device = (model, "Schneider Electric", endpoint);
            let now = || chrono::Utc::now().timestamp() - zcl::UTC_EPOCH;
            let before = now();
            let (from, code, payload) =
                answer(device, json!({}), (GEN_TIME, &[0x0000]), None).await;
            assert_eq!((from, code), (1, None), "{model}");
            let (header, time) = payload.split_at_checked(4).expect("a time");
            assert_eq!(header, [0x00, 0x00, 0x00, dt::UTC], "{model}");
            let time = u32::from_le_bytes(time.try_into().expect("4 bytes"));
            assert!((before..=now()).contains(&i64::from(time)), "{model}");
        }
    }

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
        let time = |start| DefinitionBody {
            read_response: Some(start),
            ..DefinitionBody::default()
        };
        // customTimeResponse("1970_UTC"): time and localTime whatever is asked
        let c = records(GEN_TIME, &[0x0001], Some(&time(CustomReadResponse::Unix)));
        assert_eq!(c.iter().map(|(id, _)| *id).collect::<Vec<_>>(), vec![0, 7]);
        // Bosch handleZclVersionReadRequest: zclVersion 1 alone when it is asked for, whatever
        // else is; other requests as usual
        let bosch = time(CustomReadResponse::ZclVersion);
        assert_eq!(
            encode(&records(GEN_BASIC, &[0x0004, 0x0000], Some(&bosch))),
            vec![0x00, 0x00, 0x00, dt::UINT8, 1]
        );
        let name = encode(&records(GEN_BASIC, &[0x0004], Some(&bosch)));
        assert_eq!(name, vec![0x04, 0x00, 0x00, dt::CHAR_STR, 0]);
        assert_eq!(records(GEN_TIME, &[0x0000], Some(&bosch)).len(), 1);
        // IKEA handleAppVersionReadRequest: appVersion 99
        let ikea = time(CustomReadResponse::AppVersion);
        assert_eq!(
            encode(&records(GEN_BASIC, &[0x0000, 0x0001], Some(&ikea))),
            vec![0x01, 0x00, 0x00, dt::UINT8, 99]
        );
        assert_eq!(
            encode(&records(GEN_BASIC, &[0x0000], Some(&ikea))),
            vec![0x00, 0x00, 0x00, dt::UINT8, 8]
        );
        // swvznGenTimeCompatResponse: time, timeZone, localTime, dstStart 0, dstEnd 0, dstShift
        let z = records(
            GEN_TIME,
            &[0x0000],
            Some(&time(CustomReadResponse::ZeroDst)),
        );
        assert_eq!(
            z.iter().map(|(id, _)| *id).collect::<Vec<_>>(),
            vec![0, 2, 7, 3, 4, 5]
        );
        assert_eq!(
            (&z[3].1, &z[4].1),
            (&Some((dt::UINT32, json!(0))), &Some((dt::UINT32, json!(0))))
        );
    }

    /// Salus' `addGatewayBasic`: a custom genBasic whose manufacturerName and modelId have
    /// a `default` ("Computime", "SAU2AG1"); the other attributes keep the spec's defaults, an
    /// attribute declared without a default is unsupported.
    #[test]
    fn custom_basic_defaults() {
        let attribute = |id, name, default: Option<&str>| CustomAttribute {
            max_len: Some(32),
            default: default.map(|d| json!(d)),
            ..CustomAttribute::new(id, name, dt::CHAR_STR)
        };
        let basic = CustomCluster {
            attributes: vec![
                attribute(0x0004, "manufacturerName", Some("Computime")),
                attribute(0x0005, "modelId", Some("SAU2AG1")),
                attribute(0x4000, "swBuildId", None),
            ],
            ..CustomCluster::new(GEN_BASIC, "genBasic", &[], None)
        };
        let def = DefinitionBody {
            custom_clusters: vec![basic],
            ..DefinitionBody::default()
        };
        let r = records(GEN_BASIC, &[0x0004, 0x0005, 0x0000, 0x4000], Some(&def));
        let mut expected = vec![0x04, 0x00, 0x00, dt::CHAR_STR, 9];
        expected.extend_from_slice(b"Computime");
        expected.extend([0x05, 0x00, 0x00, dt::CHAR_STR, 7]);
        expected.extend_from_slice(b"SAU2AG1");
        expected.extend([0x00, 0x00, 0x00, dt::UINT8, 8, 0x00, 0x40, 0x86]);
        assert_eq!(encode(&r), expected);
    }
}
