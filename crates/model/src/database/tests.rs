use super::*;

pub(super) const LINE: &str = r#"{"id":2,"type":"EndDevice","ieeeAddr":"0x00124b0012345678","nwkAddr":12345,"manufId":4742,"manufName":"eWeLink","powerSource":"Battery","modelId":"DS01","epList":[1],"endpoints":{"1":{"profId":260,"epId":1,"devId":1026,"inClusterList":[0,3,1280,1],"outClusterList":[3],"clusters":{"genBasic":{"attributes":{"modelId":"DS01"}}},"binds":[],"configuredReportings":[],"meta":{}}},"appVersion":0,"stackVersion":0,"hwVersion":1,"dateCode":"20201026","swBuildId":"2.0","zclVersion":1,"interviewCompleted":true,"interviewState":"SUCCESSFUL","meta":{"configured":332242049},"lastSeen":1700000000000,"checkinInterval":null,"futureField":42}"#;

/// herdsman `configureReporting`: the configuration is recorded with its `manufacturerCode`
/// and replaces that of the attribute with the same code or one recorded without; a maximum
/// interval of 0xffff only removes it.
#[test]
fn reportings_are_recorded_with_their_manufacturer_code() {
    let mut ep = EndpointRecord::default();
    let record = |code, max| {
        ReportingRecord::new(0x0101, 0x4000, 0, max, Json::from(1)).with_manufacturer_code(code)
    };
    ep.record_reporting(record(None, 60));
    ep.record_reporting(record(Some(0x1337), 3600));
    assert_eq!(ep.configured_reportings.len(), 1);
    let json = serde_json::to_value(&ep.configured_reportings[0]).unwrap();
    assert_eq!(
        json,
        serde_json::json!({"cluster": 257, "attrId": 16384, "minRepIntval": 0,
                           "maxRepIntval": 3600, "repChange": 1, "manufacturerCode": 4919})
    );
    // another manufacturer's attribute with the same ID is kept
    ep.record_reporting(record(Some(0x1234), 600));
    assert_eq!(ep.configured_reportings.len(), 2);
    ep.record_reporting(record(Some(0x1337), 0xffff));
    let codes: Vec<_> = (ep.configured_reportings.iter())
        .map(ReportingRecord::manufacturer_code)
        .collect();
    assert_eq!(codes, [Some(0x1234)]);
}

/// herdsman reads a stored `null` as present (`null * 1000` is 0) and writes integral
/// intervals without a fraction.
#[test]
fn checkin_interval_is_kept_like_herdsman() {
    let mut dev: DeviceRecord = serde_json::from_str(LINE).unwrap();
    assert_eq!(dev.checkin_interval(), Some(0.0));
    dev.set_checkin_interval(Some(900.0));
    assert_eq!(dev.extra["checkinInterval"].to_string(), "900");
    dev.set_checkin_interval(Some(7.5));
    assert_eq!(dev.checkin_interval(), Some(7.5));
    dev.set_checkin_interval(None);
    assert!(!dev.extra.contains_key("checkinInterval"));
    assert_eq!(dev.checkin_interval(), None);
}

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

/// herdsman `toDatabaseEntry` writes an interview that runs as `PENDING`; what the file holds
/// is read as it is (herdsman `fromDatabaseEntry`), `IN_PROGRESS` included.
#[test]
fn an_interview_in_progress_is_stored_as_pending() {
    let line = |state: &str| {
        LINE.replace(
            r#""interviewState":"SUCCESSFUL""#,
            &format!(r#""interviewState":"{state}""#),
        )
    };
    assert_ne!(line("X"), LINE, "the test line has an interview state");
    let mut d: DeviceRecord = serde_json::from_str(LINE).unwrap();
    d.interview_state = Some(InterviewState::InProgress);
    let written = serde_json::to_value(&d).unwrap();
    assert_eq!(written["interviewState"], "PENDING");
    let read: DeviceRecord = serde_json::from_str(&line("IN_PROGRESS")).unwrap();
    assert_eq!(read.interview_state, Some(InterviewState::InProgress));
    for state in ["PENDING", "SUCCESSFUL", "FAILED"] {
        let d: DeviceRecord = serde_json::from_str(&line(state)).unwrap();
        assert_eq!(serde_json::to_value(&d).unwrap()["interviewState"], state);
    }
}

/// A Green Power device as herdsman's `Device.create("GreenPower", ..)` and its first
/// message (`createEndpoint(242)`) save it.
#[test]
fn green_power_devices_roundtrip() {
    let line = r#"{"id":5,"type":"GreenPower","ieeeAddr":"0x000000000155a1b2","nwkAddr":41394,"modelId":"GreenPower_2","epList":[242],"endpoints":{"242":{"epId":242,"inClusterList":[],"outClusterList":[],"clusters":{},"binds":[],"configuredReportings":[],"meta":{}}},"interviewCompleted":true,"interviewState":"SUCCESSFUL","meta":{},"lastSeen":1700000000000,"gpSecurityKey":[33,34,35,36,37,38,39,40,41,42,43,44,45,46,47,48]}"#;
    let d: DeviceRecord = serde_json::from_str(line).unwrap();
    assert_eq!(d.device_type, DeviceType::GreenPower);
    assert_eq!(d.gp_security_key.as_deref().map(<[u8]>::len), Some(16));
    let back: Json = serde_json::to_value(&d).unwrap();
    assert_eq!(back, serde_json::from_str::<Json>(line).unwrap());
}

/// `JSON.stringify` writes integer-like keys in ascending numeric order (herdsman's
/// `endpoints` object), not in string order.
#[test]
fn endpoints_are_written_in_node_order() {
    let endpoints =
        r#""endpoints":{"1":{"epId":1},"2":{"epId":2},"10":{"epId":10},"242":{"epId":242}}"#;
    let line = format!(
        r#"{{"id":3,"type":"Router","ieeeAddr":"0x00124b0012345679","nwkAddr":1,{endpoints}}}"#
    );
    let d: DeviceRecord = serde_json::from_str(&line).unwrap();
    assert_eq!(
        d.endpoints.keys().copied().collect::<Vec<_>>(),
        [1, 2, 10, 242]
    );
    let order = |text: &str| ["\"1\"", "\"2\"", "\"10\"", "\"242\""].map(|k| text.find(k));
    let text = serde_json::to_string(&d).unwrap();
    assert!(order(&text).is_sorted(), "{text}");

    let bad = line.replace(r#""242":"#, r#""x":"#);
    let d: DeviceRecord = serde_json::from_str(&bad).unwrap();
    assert_eq!(d.endpoints.len(), 3, "the odd key is dropped");
    assert!(serde_json::from_str::<DeviceRecord>(&line.replace("0x00124b", "plug")).is_err());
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
    assert_eq!(record.configured_reportings[0].max, 300);
    let out = serde_json::to_value(&record).unwrap();
    assert_eq!(out["binds"][0], ep["binds"][0]);
    assert_eq!(out["binds"][1], ep["binds"][1]);
    assert_eq!(out["configuredReportings"], ep["configuredReportings"]);
}

/// herdsman `device.endpoints.splice(..)`: the endpoint leaves `epList` and the endpoints,
/// whichever of the two has it; one the device doesn't have changes nothing.
#[test]
fn an_endpoint_is_removed_from_both_lists() {
    let line = LINE.replace(r#""epList":[1]"#, r#""epList":[1,3]"#);
    let mut d: DeviceRecord = serde_json::from_str(&line).unwrap();
    d.endpoint_mut(2);
    assert!([1, 2, 3].map(|ep| d.has_endpoint(ep)) == [true; 3]);
    assert!(d.remove_endpoint(2), "a record without an epList entry");
    assert!(d.remove_endpoint(3), "an epList entry without a record");
    assert!(!d.remove_endpoint(4), "an endpoint the device doesn't have");
    assert_eq!(d.ep_list, [1]);
    assert_eq!(d.endpoints.keys().copied().collect::<Vec<_>>(), [1]);
}
