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
    device: (&str, &str, u8),
    cached: Json,
    read: (u16, &[u16]),
    manufacturer_code: Option<u16>,
) -> (u8, Option<u16>, Vec<u8>) {
    let answer = answer_if_any(device, cached, read, manufacturer_code).await;
    answer.expect("an answer")
}

/// [`answer`], `None` when no answer is sent.
async fn answer_if_any(
    (model, manufacturer, endpoint): (&str, &str, u8),
    cached: Json,
    (cluster, attributes): (u16, &[u16]),
    manufacturer_code: Option<u16>,
) -> Option<(u8, Option<u16>, Vec<u8>)> {
    let record = json!({
        "id": 2, "type": "EndDevice", "ieeeAddr": THERMOSTAT, "nwkAddr": NWK,
        "manufName": manufacturer, "modelId": model, "epList": [endpoint],
        "endpoints": {}, "interviewCompleted": true, "meta": {}
    });
    read_answer(
        record,
        endpoint,
        cached,
        (cluster, attributes),
        manufacturer_code,
    )
    .await
}

/// The answer to a read of `attributes` of `cluster` on `endpoint` by the device of `record`
/// (whose `hvacThermostat` has the attributes `cached`), `None` when no answer is sent.
async fn read_answer(
    record: Json,
    endpoint: u8,
    cached: Json,
    (cluster, attributes): (u16, &[u16]),
    manufacturer_code: Option<u16>,
) -> Option<(u8, Option<u16>, Vec<u8>)> {
    let sleepy = Sleepy::default();
    sleepy.wake(true);
    let (core, _host) = test_core_on("read-request", &[record], Some(sleepy.link()));
    core.update_device(THERMOSTAT, Change::Volatile, |d| {
        let values = cached.as_object().expect("attributes");
        (d.endpoint_mut(endpoint)).cache_attributes("hvacThermostat", values);
    });
    let dev = core.device(THERMOSTAT).expect("the device");
    let request = Frame {
        header: zcl::Header {
            cluster_specific: false,
            reserved_frame_type: false,
            reserved_bits: 0,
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
    let mut sent = None;
    for _ in 0..100 {
        tokio::task::yield_now().await;
        sent = sleepy.take_delivered_from().pop();
        if sent.is_some() {
            break;
        }
    }
    let sent = sent?;
    let frame = Frame::parse(&sent.2).expect("a frame");
    assert_eq!((sent.1, frame.header.seq), (endpoint, 7));
    Some((sent.0, frame.header.manufacturer_code, frame.payload))
}

/// Woolley's BSD29/BSD59 keeps asking for the time: herdsman's `customReadResponse` returns
/// `true` for `genTime`, so the read gets no answer; other reads as usual.
#[tokio::test]
async fn ignored_reads_get_no_answer() {
    const PLUG: (&str, &str, u8) = ("CK-BL702-SWP-01(7020)", "", 1);
    let time = answer_if_any(PLUG, json!({}), (GEN_TIME, &[0x0000]), None).await;
    assert_eq!(time, None);
    let basic = answer(PLUG, json!({}), (GEN_BASIC, &[0x0000]), None).await;
    assert_eq!(basic, (1, None, vec![0x00, 0x00, 0x00, dt::UINT8, 8]));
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
        let (from, code, payload) = answer(device, json!({}), (GEN_TIME, &[0x0000]), None).await;
        assert_eq!((from, code), (1, None), "{model}");
        let (header, time) = payload.split_at_checked(4).expect("a time");
        assert_eq!(header, [0x00, 0x00, 0x00, dt::UTC], "{model}");
        let time = u32::from_le_bytes(time.try_into().expect("4 bytes"));
        assert!((before..=now()).contains(&i64::from(time)), "{model}");
    }
}

/// The payload [`encode`] gives `records`.
fn bytes(records: &[(u16, Option<(u8, Json)>)]) -> Vec<u8> {
    encode(records).expect("the values encode")
}

/// Control4's SR260 reads its controller identity: herdsman's `customReadResponse` answers
/// attributes 8-10 (9 is `meta.c4Coordinator`), anything else unsupported. A missing address is
/// `undefined`, unsupported; a stored `null` makes `writeIeeeAddr` throw, so nothing is sent.
#[tokio::test]
async fn sr260_identity_answers() {
    let sr260 = |meta: Json| {
        json!({
            "id": 2, "type": "EndDevice", "ieeeAddr": THERMOSTAT, "nwkAddr": NWK,
            "modelId": "C4-Zigbee", "epList": [2], "endpoints": {},
            "interviewCompleted": true, "meta": meta
        })
    };
    let read = (0x0001, &[0x000a, 0x0009, 0x0008, 0x000c, 0x0009][..]);
    let coordinator = json!({"c4Coordinator": "0x00124b0012345678"});
    let (from, code, payload) = (read_answer(sr260(coordinator), 2, json!({}), read, None))
        .await
        .expect("an answer");
    let mut expected = vec![0x08, 0x00, 0x00, dt::UINT16, 0, 0];
    expected.extend([0x09, 0x00, 0x00, dt::IEEE_ADDR]);
    expected.extend(0x0012_4b00_1234_5678_u64.to_le_bytes());
    expected.extend([0x0a, 0x00, 0x00, dt::UINT8, 2, 0x0c, 0x00, 0x86]);
    assert_eq!((from, code, payload), (2, None, expected));

    let (_, _, missing) = (read_answer(sr260(json!({})), 2, json!({}), (0x0001, &[9]), None))
        .await
        .expect("an answer");
    assert_eq!(missing, vec![0x09, 0x00, 0x86]);
    let null = json!({"c4Coordinator": null});
    let none = read_answer(sr260(null), 2, json!({}), (0x0001, &[8, 9]), None).await;
    assert_eq!(none, None);
}

/// A value that doesn't encode fails the whole response, as herdsman's `readResponse` throws.
#[test]
fn a_value_that_does_not_encode_fails_the_response() {
    let records = [(0x0000, Some((dt::UINT8, json!(256))))];
    let error = encode(&records).expect_err("out of range");
    // Node's `writeUInt8(256)`
    let range = r#"The value of "value" is out of range. It must be >= 0 and <= 255. Received 256"#;
    assert_eq!(error.to_string(), range);
}

#[test]
fn unsupported_and_basic_defaults() {
    // genBasic zclVersion (8) and an unknown attribute
    let r = records(GEN_BASIC, &[0x0000, 0x00ff], None);
    assert_eq!(
        bytes(&r),
        vec![0x00, 0x00, 0x00, dt::UINT8, 8, 0xff, 0x00, 0x86]
    );
    // other clusters: unsupported
    assert_eq!(bytes(&records(0x0006, &[0x0000], None)), vec![0, 0, 0x86]);
    // genTime time is UTC (4 bytes) since 2000
    let t = records(GEN_TIME, &[0x0000], None);
    assert_eq!(bytes(&t).len(), 2 + 1 + 1 + 4);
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
        bytes(&records(GEN_BASIC, &[0x0004, 0x0000], Some(&bosch))),
        vec![0x00, 0x00, 0x00, dt::UINT8, 1]
    );
    let name = bytes(&records(GEN_BASIC, &[0x0004], Some(&bosch)));
    assert_eq!(name, vec![0x04, 0x00, 0x00, dt::CHAR_STR, 0]);
    assert_eq!(records(GEN_TIME, &[0x0000], Some(&bosch)).len(), 1);
    // IKEA handleAppVersionReadRequest: appVersion 99
    let ikea = time(CustomReadResponse::AppVersion);
    assert_eq!(
        bytes(&records(GEN_BASIC, &[0x0000, 0x0001], Some(&ikea))),
        vec![0x01, 0x00, 0x00, dt::UINT8, 99]
    );
    assert_eq!(
        bytes(&records(GEN_BASIC, &[0x0000], Some(&ikea))),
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
    assert_eq!(bytes(&r), expected);
}
