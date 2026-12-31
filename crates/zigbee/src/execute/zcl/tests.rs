use serde_json::json;

use crate::test_support::{Sleepy, test_core_on};
use adapter::Destination;
use devices::{Answer, ReportingItem, StructuredRecord, ZclAction, ZclOptions};
use protocol::types::Ieee;
use protocol::zcl::{Indicator, Selector, cmd, dt};

/// herdsman's `write(.., {disableResponse: true})` sends a Write (`writeUndiv` aside, never a
/// Write No Response) and doesn't wait for its response; `disableDefaultResponse` changes
/// nothing in a write (the frame asks for no default response anyway).
#[tokio::test]
async fn a_write_without_response_is_still_a_write() {
    const IEEE: Ieee = Ieee(0x0015_8d00_0123_4567);
    let record = json!({
        "id": 2, "type": "Router", "ieeeAddr": IEEE, "nwkAddr": 0x1234, "epList": [1],
        "endpoints": {"1": {"epId": 1, "inClusterList": [0, 6], "outClusterList": []}},
        "interviewCompleted": true, "meta": {}
    });
    let sleepy = Sleepy::default();
    let (c, _host) = test_core_on("write-no-response", &[record], Some(sleepy.link()));
    sleepy.wake(true);
    let on_time = || ZclAction::write("genOnOff", vec![("onTime".into(), None, json!(10))]);
    let options = ZclOptions::default();
    // returns without an answer from the device
    c.execute_zcl(IEEE, &on_time().disable_response(true), &options)
        .await
        .unwrap();
    let without_ddr = on_time().disable_default_response(true);
    assert_eq!(without_ddr, on_time(), "a no-op for a write");
    let frames = sleepy.take_delivered();
    assert_eq!(frames.len(), 1);
    // global, client to server, disable default response; Write; onTime (0x4001) uint16 10
    assert_eq!(frames[0][0], 0x10);
    assert_eq!(frames[0][2..], [cmd::WRITE, 0x01, 0x40, dt::UINT16, 10, 0]);

    // `{writeUndiv: true}`: herdsman's table has no response to it, so none is waited for
    let options = ZclOptions {
        write_undivided: true,
        ..ZclOptions::default()
    };
    c.execute_zcl(IEEE, &on_time(), &options).await.unwrap();
    let frames = sleepy.take_delivered();
    let undivided = [cmd::WRITE_UNDIVIDED, 0x01, 0x40, dt::UINT16, 10, 0];
    assert_eq!(frames[0][2..], undivided);
}

/// herdsman's `commandResponse(cluster, command, payload, {}, tsn)` and
/// `defaultResponse(command, status, cluster, tsn)`: server to client, no default response
/// asked for, the device's transaction number, not waited for.
#[tokio::test]
async fn responses_answer_with_the_devices_transaction() {
    const IEEE: Ieee = Ieee(0x0015_8d00_0123_4567);
    let record = json!({
        "id": 2, "type": "EndDevice", "ieeeAddr": IEEE, "nwkAddr": 0x1234, "epList": [1],
        "endpoints": {"1": {"epId": 1, "inClusterList": [0, 0x0501], "outClusterList": []}},
        "interviewCompleted": true, "meta": {}
    });
    let sleepy = Sleepy::default();
    let (c, _host) = test_core_on("responses", &[record], Some(sleepy.link()));
    sleepy.wake(true);
    let response = |answer| ZclAction::Response {
        endpoint: None,
        cluster: "ssIasAce".into(),
        answer,
    };
    let options = ZclOptions::default();
    // getPanelStatusRsp: exit delay, 30 s left, audible notification 1
    let panel = Answer::command(0x05, vec![4, 30, 1, 0], Some(42));
    c.execute_zcl(IEEE, &response(panel), &options)
        .await
        .unwrap();
    let arm = Answer::Default {
        command: 0x00,
        status: 0,
        tsn: 7,
    };
    c.execute_zcl(IEEE, &response(arm), &options).await.unwrap();
    assert_eq!(
        sleepy.take_delivered_to(),
        [
            // cluster specific, server to client, disable default response
            (1, vec![0x19, 42, 0x05, 4, 30, 1, 0]),
            // global defaultRsp to command 0 with SUCCESS
            (1, vec![0x18, 7, cmd::DEFAULT_RSP, 0x00, 0]),
        ]
    );
}

/// herdsman `commandResponse` takes the custom cluster's `manufacturerCode` (an Aqara plug
/// with `manuSpecificLumi`, code 0x115f).
#[tokio::test]
async fn responses_carry_the_custom_clusters_manufacturer_code() {
    const IEEE: Ieee = Ieee(0x0015_8d00_0aaa_0001);
    let record = json!({
        "id": 2, "type": "Router", "ieeeAddr": IEEE, "nwkAddr": 0x2222,
        "manufName": "LUMI", "modelId": "lumi.plug.maeu01", "epList": [1],
        "endpoints": {"1": {"epId": 1, "inClusterList": [0, 6, 0xfcc0], "outClusterList": []}},
        "interviewCompleted": true, "meta": {}
    });
    let sleepy = Sleepy::default();
    let (c, _host) = test_core_on("response-manufacturer", &[record], Some(sleepy.link()));
    sleepy.wake(true);
    let action = ZclAction::Response {
        endpoint: None,
        cluster: "manuSpecificLumi".into(),
        answer: Answer::command(0x02, vec![7], Some(9)),
    };
    c.execute_zcl(IEEE, &action, &ZclOptions::default())
        .await
        .unwrap();
    assert_eq!(
        sleepy.take_delivered(),
        // cluster specific, manufacturer specific, server to client, disable default response
        [vec![0x1d, 0x5f, 0x11, 9, 0x02, 7]]
    );
}

/// A Tuya TS0043 (its definition extends genOnOff with `addTuyaGenOnOffCluster()`).
fn tuya_buttons() -> serde_json::Value {
    json!({
        "id": 2, "type": "EndDevice", "ieeeAddr": Ieee(0xa4c1_3800_0000_0043), "nwkAddr": 0x4343,
        "manufName": "_TZ3000_bi6lpsew", "modelId": "TS0043", "epList": [1],
        "endpoints": {"1": {"epId": 1, "inClusterList": [0, 6], "outClusterList": []}},
        "interviewCompleted": true, "meta": {}
    })
}

/// herdsman's `endpoint.command("genOnOff", "tuyaAction2", {value: 3})` on a device whose
/// definition adds the command: looked up and encoded with the device's custom clusters
/// (herdsman: `1101fc03` with `disableDefaultResponse`, `0101fc03` without).
#[tokio::test]
async fn custom_cluster_commands_go_by_name() {
    const IEEE: Ieee = Ieee(0xa4c1_3800_0000_0043);
    let sleepy = Sleepy::default();
    let (c, _host) = test_core_on("custom-command", &[tuya_buttons()], Some(sleepy.link()));
    sleepy.wake(true);
    let options = ZclOptions::default();
    let action = ZclAction::named_command("genOnOff", "tuyaAction2", json!({"value": 3}))
        .disable_response(true);
    c.execute_zcl(IEEE, &action, &options).await.unwrap();
    let frames = sleepy.take_delivered();
    assert_eq!(frames.len(), 1);
    assert_eq!((frames[0][0], &frames[0][2..]), (0x01, &[0xfc, 3][..]));
}

/// herdsman's errors of a command it can't look up or encode, unchanged.
#[tokio::test]
async fn commands_fail_with_herdsmans_errors() {
    const IEEE: Ieee = Ieee(0xa4c1_3800_0000_0043);
    let (c, _host) = test_core_on("command-errors", &[tuya_buttons()], None);
    let options = ZclOptions::default();
    let cases = [
        (
            "genNothing",
            "on",
            "Status 'UNSUPPORTED_CLUSTER' genNothing",
        ),
        ("genOnOff", "dance", "Status 'UNSUP_COMMAND' genOnOff:dance"),
        ("genOnOff", "tuyaAction2", "Parameter 'value' is missing"),
    ];
    for (cluster, command, expected) in cases {
        let action = ZclAction::named_command(cluster, command, json!({}));
        let e = c.execute_zcl(IEEE, &action, &options).await.unwrap_err();
        assert_eq!(format!("{e:#}"), expected);
    }
}

/// herdsman `endpoint.bind(cluster, groupNumber)`: `Group.byGroupID(target) ||
/// Group.create(target)` before the bind request, so the group exists even when the device
/// doesn't answer (IKEA remotes bound to the default bind group 901).
#[tokio::test]
async fn a_bind_to_a_group_number_creates_the_group() {
    use model::database::BindTarget;
    const IEEE: Ieee = Ieee(0x0015_8d00_0123_4567);
    let record = json!({
        "id": 2, "type": "EndDevice", "ieeeAddr": IEEE, "nwkAddr": 0x1234, "epList": [1],
        "endpoints": {"1": {"epId": 1, "inClusterList": [0], "outClusterList": [6]}},
        "interviewCompleted": true, "meta": {}
    });
    let (c, _host) = crate::test_support::test_core("bind-group-number", &[record]);
    let action = |to| ZclAction::Bind {
        endpoint: Some(1),
        cluster: "genOnOff".into(),
        to: Some(to),
    };
    let options = ZclOptions::default();
    assert!(c.read(|v| v.db.group(901).is_none()));
    let bind = action(BindTarget::Group { id: 901 });
    assert!(c.execute_zcl(IEEE, &bind, &options).await.is_err());
    assert!(c.read(|v| v.db.group(901).is_some()));
}

/// herdsman `endpoint.unbind(cluster, target)`: "no bind present, skipping" unless the
/// database records a binding of the cluster to the target (the coordinator without one; a
/// binding to a group doesn't count).
#[tokio::test]
async fn an_unbind_needs_a_binding_to_its_target() {
    const IEEE: Ieee = Ieee(0x0015_8d00_0123_4567);
    let record = |binds: serde_json::Value| {
        json!({
            "id": 2, "type": "EndDevice", "ieeeAddr": IEEE, "nwkAddr": 0x1234, "epList": [1],
            "endpoints": {"1": {"epId": 1, "inClusterList": [0, 0x20], "outClusterList": [],
                "binds": binds}},
            "interviewCompleted": true, "meta": {}
        })
    };
    let unbind = ZclAction::Unbind {
        endpoint: Some(1),
        cluster: "genPollCtrl".into(),
        to: None,
    };
    let options = ZclOptions::default();
    let to_group = json!([{"cluster": 0x20, "type": "group", "groupID": 901}]);
    let (c, _host) = crate::test_support::test_core("unbind-group-only", &[record(to_group)]);
    // skipped: the core without an adapter would fail any request
    c.execute_zcl(IEEE, &unbind, &options).await.unwrap();

    let coordinator = crate::test_support::network().ieee;
    let to_coordinator = json!([{"cluster": 0x20, "type": "endpoint",
        "deviceIeeeAddress": coordinator, "endpointID": 1}]);
    let (c, _host) =
        crate::test_support::test_core("unbind-coordinator", &[record(to_coordinator)]);
    assert!(
        c.execute_zcl(IEEE, &unbind, &options).await.is_err(),
        "sent"
    );

    // `endpoint.unbind(cluster, endpoint)` (NodOn's wired input, bound to itself): only a
    // binding to that endpoint counts
    let to_itself = ZclAction::Unbind {
        endpoint: Some(1),
        cluster: "genPollCtrl".into(),
        to: Some(model::database::BindTarget::Endpoint {
            ieee: IEEE,
            endpoint: 1,
        }),
    };
    let (c, _host) = crate::test_support::test_core(
        "unbind-itself-coordinator",
        &[record(
            json!([{"cluster": 0x20, "type": "endpoint", "deviceIeeeAddress": coordinator,
            "endpointID": 1}]),
        )],
    );
    c.execute_zcl(IEEE, &to_itself, &options).await.unwrap();
    let (c, _host) = crate::test_support::test_core(
        "unbind-itself",
        &[record(
            json!([{"cluster": 0x20, "type": "endpoint", "deviceIeeeAddress": IEEE, "endpointID": 1}]),
        )],
    );
    assert!(
        c.execute_zcl(IEEE, &to_itself, &options).await.is_err(),
        "sent"
    );
}

/// herdsman's `configureReporting(cluster, [{attribute: {ID, type}, ..}])`: the action's type
/// replaces the cluster's (Heiman HS2AQ-EF-3.0 reports pm25Measurement's float `measuredValue`
/// as `UINT16`).
#[tokio::test(start_paused = true)]
async fn a_reporting_is_sent_with_the_actions_data_type() {
    const IEEE: Ieee = Ieee(0x0015_8d00_0123_4567);
    let record = json!({
        "id": 2, "type": "Router", "ieeeAddr": IEEE, "nwkAddr": 0x1234, "epList": [1],
        "endpoints": {"1": {"epId": 1, "inClusterList": [0, 0x042a], "outClusterList": []}},
        "interviewCompleted": true, "meta": {}
    });
    let sleepy = Sleepy::default();
    let (c, _host) = test_core_on("reporting-type", &[record], Some(sleepy.link()));
    sleepy.wake(true);
    let report = |data_type| {
        let item = ReportingItem {
            data_type,
            ..ReportingItem::new("0", 0, 3600, json!(1))
        };
        ZclAction::configure_reporting("pm25Measurement", item)
    };
    let options = ZclOptions::default();
    for (data_type, sent, change) in [
        (Some(dt::UINT16), dt::UINT16, &[1, 0][..]),
        (None, dt::SINGLE, &[0, 0, 0x80, 0x3f][..]),
    ] {
        // the device never answers
        let _ = c.execute_zcl(IEEE, &report(data_type), &options).await;
        let frames = sleepy.take_delivered();
        let mut expected = vec![cmd::CONFIGURE_REPORTING, 0, 0, 0, sent, 0, 0, 0x10, 0x0e];
        expected.extend_from_slice(change);
        assert_eq!(frames[0][2..], expected);
    }
}

/// herdsman's `configureReporting("closuresDoorLock", [5 items], {manufacturerCode: 0x1337})`
/// (Datek 0402946): one manufacturer specific frame with a record per item; the attributes
/// come from the definition's custom cluster, discrete ones without a reportable change.
#[tokio::test(start_paused = true)]
async fn a_reporting_of_several_attributes_is_one_frame() {
    const IEEE: Ieee = Ieee(0x0015_8d00_0123_4567);
    let record = json!({
        "id": 2, "type": "EndDevice", "ieeeAddr": IEEE, "nwkAddr": 0x1234, "epList": [1],
        "manufName": "Datek", "modelId": "ID Lock 150",
        "endpoints": {"1": {"epId": 1, "inClusterList": [0, 0x0101], "outClusterList": []}},
        "interviewCompleted": true, "meta": {}
    });
    let sleepy = Sleepy::default();
    let (c, _host) = test_core_on("reporting-items", &[record], Some(sleepy.link()));
    sleepy.wake(true);
    let names = [
        "masterPinMode",
        "rfidEnable",
        "serviceMode",
        "lockMode",
        "relockEnabled",
    ];
    let items = names
        .map(|a| ReportingItem::new(a, 0, 3600, json!(1)))
        .to_vec();
    let report = ZclAction::ConfigureReporting {
        endpoint: None,
        cluster: "closuresDoorLock".into(),
        items,
        manufacturer_code: Some(0x1337),
    };
    // the device never answers
    let _ = c.execute_zcl(IEEE, &report, &ZclOptions::default()).await;
    let frames = sleepy.take_delivered();
    assert_eq!(frames.len(), 1);
    // global, manufacturer specific, disable default response; 0x1337; tsn
    assert_eq!(frames[0][..3], [0x14, 0x37, 0x13]);
    let record = |id: u16, data_type, change: &[u8]| {
        let mut r = vec![0];
        r.extend(id.to_le_bytes());
        r.extend([data_type, 0, 0, 0x10, 0x0e]);
        r.extend(change);
        r
    };
    let mut expected = vec![cmd::CONFIGURE_REPORTING];
    expected.extend(record(0x4000, dt::BOOL, &[]));
    expected.extend(record(0x4001, dt::BOOL, &[]));
    expected.extend(record(0x4003, dt::UINT8, &[1]));
    expected.extend(record(0x4004, dt::UINT8, &[1]));
    expected.extend(record(0x4005, dt::BOOL, &[]));
    assert_eq!(frames[0][4..], expected);
}

/// herdsman `configureReporting`: the response is `configReportRsp` (a first SUCCESS is the
/// whole answer, whatever records follow) or a default response, which its waitress also
/// takes; `checkStatus` fails on any other status, and the reporting is then not saved.
#[tokio::test(start_paused = true)]
async fn a_reporting_response_is_read_as_herdsman_reads_it() {
    const IEEE: Ieee = Ieee(0x0015_8d00_0123_4567);
    let record = json!({
        "id": 2, "type": "Router", "ieeeAddr": IEEE, "nwkAddr": 0x1234, "epList": [1],
        "endpoints": {"1": {"epId": 1, "inClusterList": [0, 6], "outClusterList": []}},
        "interviewCompleted": true, "meta": {}
    });
    let sleepy = Sleepy::default();
    let (c, _host) = test_core_on("reporting-response", &[record], Some(sleepy.link()));
    sleepy.wake(true);
    let report =
        ZclAction::configure_reporting("genOnOff", ReportingItem::new("onOff", 0, 3600, json!(0)));
    let options = ZclOptions::default();
    let reportings = || {
        c.device(IEEE)
            .unwrap()
            .endpoint(1)
            .unwrap()
            .configured_reportings
            .len()
    };
    // the device's answer to the frame sent: (command, payload)
    let cases: [(u8, &[u8], Option<&str>); 4] = [
        (
            cmd::CONFIGURE_REPORTING_RSP,
            &[0x8c, 0x00, 0x00, 0x00],
            Some("configure reporting genOnOff/onOff failed (Status 'UNREPORTABLE_ATTRIBUTE')"),
        ),
        // a success record per attribute (3-byte records would read 0x03 as a status)
        (
            cmd::CONFIGURE_REPORTING_RSP,
            &[0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x03, 0x40],
            None,
        ),
        (cmd::CONFIGURE_REPORTING_RSP, &[0x00], None),
        // a default response to Configure Reporting
        (cmd::DEFAULT_RSP, &[cmd::CONFIGURE_REPORTING, 0x00], None),
    ];
    for (command, payload, error) in cases {
        let answer = async {
            tokio::time::sleep(std::time::Duration::from_millis(10)).await;
            let sent = sleepy.take_delivered();
            // global, server to client, disable default response; the request's transaction
            let mut data = vec![0x18, sent[0][1], command];
            data.extend_from_slice(payload);
            c.handle_event(adapter::AdapterEvent::Message {
                sender: 0x1234,
                profile: 0x0104,
                cluster: 6,
                src_endpoint: 1,
                lqi: 200,
                group: 0,
                broadcast: false,
                data,
            });
        };
        let (result, ()) = tokio::join!(c.execute_zcl(IEEE, &report, &options), answer);
        match error {
            Some(error) => {
                assert_eq!(format!("{:#}", result.unwrap_err()), error);
                assert_eq!(reportings(), 0, "not saved");
            }
            None => {
                result.unwrap_or_else(|e| panic!("{payload:02x?}: {e:#}"));
                assert_eq!(reportings(), 1, "{payload:02x?}");
            }
        }
    }
}

/// A Shelly BLU TRV, which takes the room temperature as a report of a bound sensor.
fn trv() -> serde_json::Value {
    json!({
        "id": 2, "type": "EndDevice", "ieeeAddr": Ieee(0x8c65_a3ff_fe00_0001), "nwkAddr": 0x5151,
        "manufName": "Shelly", "modelId": "BLU TRV", "epList": [1],
        "endpoints": {"1": {"epId": 1, "inClusterList": [0, 0x0201], "outClusterList": [0x0402]}},
        "interviewCompleted": true, "meta": {}
    })
}

/// herdsman's `endpoint.report("msTemperatureMeasurement", {measuredValue: 2150},
/// {direction: SERVER_TO_CLIENT, disableResponse: true})`: a global Report Attributes command,
/// server to client, asking for no default response, the attribute with the cluster's type.
#[tokio::test]
async fn a_report_is_sent_as_the_attributes_server() {
    const IEEE: Ieee = Ieee(0x8c65_a3ff_fe00_0001);
    let sleepy = Sleepy::default();
    let (c, _host) = test_core_on("report-attributes", &[trv()], Some(sleepy.link()));
    sleepy.wake(true);
    let report = ZclAction::Report {
        endpoint: Some(1),
        cluster: "msTemperatureMeasurement".into(),
        attributes: vec![("measuredValue".into(), None, json!(2150))],
        manufacturer_code: None,
        server_to_client: true,
        disable_response: true,
    };
    // returns without an answer from the device
    c.execute_zcl(IEEE, &report, &ZclOptions::default())
        .await
        .unwrap();
    let frames = sleepy.take_delivered_to();
    assert_eq!(frames.len(), 1);
    let (endpoint, frame) = &frames[0];
    assert_eq!(*endpoint, 1);
    // global, server to client, disable default response
    assert_eq!(frame[0], 0x18);
    // Report Attributes; measuredValue (0x0000) int16 2150
    assert_eq!(frame[2..], [cmd::REPORT, 0, 0, dt::INT16, 0x66, 0x08]);
}

/// herdsman's `{timeout: 3000}`: the response is waited for that long instead of 10 s.
#[tokio::test(start_paused = true)]
async fn a_request_waits_for_its_own_timeout() {
    const IEEE: Ieee = Ieee(0x8c65_a3ff_fe00_0001);
    let sleepy = Sleepy::default();
    let (c, _host) = test_core_on("request-timeout", &[trv()], Some(sleepy.link()));
    sleepy.wake(true);
    let read = ZclAction::read("hvacThermostat", ["localTemp"]);
    let options = ZclOptions {
        timeout_ms: Some(3000),
        disable_recovery: true,
        ..ZclOptions::default()
    };
    let start = tokio::time::Instant::now();
    // the device never answers
    let e = c.execute_zcl(IEEE, &read, &options).await.unwrap_err();
    assert!(e.to_string().contains("timeout after 3s"), "{e:#}");
    assert_eq!(start.elapsed(), std::time::Duration::from_secs(3));
}

/// herdsman `endpoint.read(cluster, attributes, {disableResponse: true})`: the read is sent and
/// returns `{}` right away, without waiting for the response.
#[tokio::test(start_paused = true)]
async fn a_read_without_response_is_only_sent() {
    const IEEE: Ieee = Ieee(0x8c65_a3ff_fe00_0001);
    let sleepy = Sleepy::default();
    let (c, _host) = test_core_on("read-no-response", &[trv()], Some(sleepy.link()));
    sleepy.wake(true);
    let read = ZclAction::read("hvacThermostat", ["localTemp"]).disable_response(true);
    let start = tokio::time::Instant::now();
    // the device never answers
    let values = c
        .execute_zcl(IEEE, &read, &ZclOptions::default())
        .await
        .unwrap();
    assert!(values.is_empty());
    assert_eq!(start.elapsed(), std::time::Duration::ZERO);
    let frames = sleepy.take_delivered_to();
    assert_eq!(frames.len(), 1);
    // Read Attributes of localTemp (0x0000)
    assert_eq!(frames[0].1[2..], [cmd::READ, 0, 0]);
}

/// herdsman's `endpoint.zclCommandBroadcast(255, 0xffff, ..)`: from the device's endpoint,
/// without a default response and not waited for.
#[tokio::test]
async fn a_command_broadcast() {
    const IEEE: Ieee = Ieee(0x0015_8d00_0123_4567);
    let record = json!({
        "id": 2, "type": "EndDevice", "ieeeAddr": IEEE, "nwkAddr": 0x1234, "epList": [1],
        "modelId": "RBSH-SD-ZB-EU",
        "endpoints": {"1": {"epId": 1, "inClusterList": [0, 0x0500], "outClusterList": []}},
        "interviewCompleted": true, "meta": {}
    });
    let sleepy = Sleepy::default();
    let (c, _host) = test_core_on("command-broadcast", &[record], Some(sleepy.link()));
    let params = json!({"alarmMode": 1, "alarmTimeout": 240});
    let ZclAction::Command(command) = ZclAction::named_command("ssIasZone", "alarmControl", params)
    else {
        unreachable!()
    };
    let broadcast = ZclAction::Broadcast {
        command: devices::ZclCommand {
            manufacturer_code: Some(0x1209),
            ..command
        },
        address: 0xffff,
        endpoint: 255,
    };
    c.execute_zcl(IEEE, &broadcast, &ZclOptions::default())
        .await
        .unwrap();
    let frames = sleepy.take_multicast();
    let [(destination, frame)] = &frames[..] else {
        panic!("{frames:?}");
    };
    let expected = Destination::Broadcast {
        address: 0xffff,
        endpoint: 255,
    };
    assert_eq!(*destination, expected);
    // cluster specific, manufacturer specific, no default response
    assert_eq!(frame[..3], [0x15, 0x09, 0x12]);
    assert_eq!(frame[4..], [0x80, 1, 240]);
}

/// herdsman's converters that change `meta.state` in an event: the state has it, nothing is
/// published.
#[tokio::test]
async fn a_cached_state_is_not_published() {
    use crate::execute::Target;
    use crate::host::Host;
    use protocol::types::EntityId;
    const IEEE: Ieee = Ieee(0x0015_8d00_0123_4567);
    let record = json!({
        "id": 2, "type": "Router", "ieeeAddr": IEEE, "nwkAddr": 0x1234, "epList": [1],
        "endpoints": {}, "interviewCompleted": true, "meta": {}
    });
    let (c, host) = crate::test_support::test_core("cache-state", &[record]);
    let state = devices::Payload::from_iter([("mode".to_string(), json!("heat"))]);
    c.execute_on(
        &Target::Device(IEEE),
        &devices::Action::CacheState(state.clone()),
    )
    .await
    .unwrap();
    assert_eq!(*host.state(EntityId::Device(IEEE)), state);
    assert_eq!(host.take_published(), []);
}

/// herdsman `endpoint.writeStructured(cluster, records, {manufacturerCode: null})` (Ubisys's
/// device setup on endpoint 232): one Write Attributes Structured, which waits for its
/// response (here it never comes); the frame asks for no default response.
#[tokio::test(start_paused = true)]
async fn a_structured_write_waits_for_its_response() {
    const IEEE: Ieee = Ieee(0x001f_ee00_0000_0001);
    let record = json!({
        "id": 2, "type": "Router", "ieeeAddr": IEEE, "nwkAddr": 0x1234, "epList": [1, 232],
        "endpoints": {"1": {"epId": 1, "inClusterList": [0, 6], "outClusterList": []},
                      "232": {"epId": 232, "inClusterList": [0], "outClusterList": []}},
        "interviewCompleted": true, "meta": {}
    });
    let sleepy = Sleepy::default();
    let (c, _host) = test_core_on("write-structured", &[record], Some(sleepy.link()));
    sleepy.wake(true);
    // the length of the array attribute 1 (its element 0)
    let length = StructuredRecord {
        attribute: "1".into(),
        selector: Some(Selector {
            indicator: Indicator::Whole,
            indexes: vec![0],
        }),
        data_type: Some(dt::UINT16),
        value: json!(2),
    };
    let write = ZclAction::WriteStructured {
        endpoint: Some(232),
        cluster: "genBasic".into(),
        records: vec![length],
        manufacturer_code: Some(0x10f2),
        disable_response: false,
    };
    let options = ZclOptions {
        no_manufacturer_code: true,
        timeout_ms: Some(1000),
        disable_recovery: true,
        ..ZclOptions::default()
    };
    let e = c.execute_zcl(IEEE, &write, &options).await.unwrap_err();
    assert!(e.to_string().contains("timeout"), "{e:#}");
    let frames = sleepy.take_delivered_to();
    let (endpoint, frame) = &frames[0];
    assert_eq!(*endpoint, 232);
    // global, client to server, disable default response, no manufacturer code
    assert_eq!(frame[0], 0x10);
    let payload = [cmd::WRITE_STRUCTURED, 1, 0, 1, 0, 0, dt::UINT16, 2, 0];
    assert_eq!(frame[2..], payload);
}

/// Livolo's frames: a write with herdsman's `{reservedBits: 3, direction: 1,
/// transactionSequenceNumber: 0xe9}` and Livolo's data type 1, a structured write without
/// selector and data type, and the read response that keeps a device from leaving. None waits.
#[tokio::test(start_paused = true)]
async fn livolo_frames_are_sent_as_herdsman_builds_them() {
    const IEEE: Ieee = Ieee(0x0012_4b00_1803_93c7);
    let record = json!({
        "id": 2, "type": "Router", "ieeeAddr": IEEE, "nwkAddr": 0x1234, "epList": [6],
        "modelId": "TI0001-socket",
        "endpoints": {"6": {"epId": 6, "inClusterList": [0, 1, 6, 8], "outClusterList": []}},
        "interviewCompleted": true, "meta": {}
    });
    let sleepy = Sleepy::default();
    let (c, _host) = test_core_on("livolo", &[record], Some(sleepy.link()));
    sleepy.wake(true);
    let livolo = ZclOptions {
        tsn: Some(0xe9),
        reserved_bits: 3,
        server_to_client: Some(true),
        ..ZclOptions::default()
    };
    let on = json!([1, 0, 0, 0, 0, 0, 0, 0]);
    let write = ZclAction::write("genPowerCfg", vec![("1".into(), Some(1), on.clone())])
        .manufacturer(0x1ad2)
        .disable_response(true);
    c.execute_zcl(IEEE, &write, &livolo).await.unwrap();
    let cover = ZclAction::WriteStructured {
        endpoint: None,
        cluster: "genPowerCfg".into(),
        records: vec![StructuredRecord {
            attribute: "0".into(),
            selector: None,
            data_type: None,
            value: json!([4, 0, 0, 0, 0, 0, 0, 0]),
        }],
        manufacturer_code: Some(0x1ad2),
        disable_response: true,
    };
    c.execute_zcl(IEEE, &cover, &livolo).await.unwrap();
    let answer = ZclAction::Response {
        endpoint: Some(6),
        cluster: "genPowerCfg".into(),
        answer: Answer::ReadResponse {
            tsn: 0xe9,
            attributes: vec![("8194".into(), Some(0x0e), json!(0))],
            manufacturer_code: Some(0x1ad2),
        },
    };
    let reserved = ZclOptions {
        reserved_bits: 3,
        ..ZclOptions::default()
    };
    c.execute_zcl(IEEE, &answer, &reserved).await.unwrap();
    let frames: Vec<_> = (sleepy.take_delivered_to().into_iter())
        .map(|(endpoint, frame)| {
            assert_eq!(endpoint, 6);
            frame
        })
        .collect();
    // reserved bits 3, no default response, server to client, manufacturer specific: 0x7c
    let header = |command| vec![0x7c, 0xd2, 0x1a, 0xe9, command];
    let mut write = header(cmd::WRITE);
    write.extend([1, 0, 1, 1, 0, 0, 0, 0, 0, 0, 0]);
    let mut structured = header(cmd::WRITE_STRUCTURED);
    structured.extend([0, 0, 0, 4, 0, 0, 0, 0, 0, 0, 0]);
    let mut read_response = header(cmd::READ_RSP);
    read_response.extend([0x02, 0x20, 0, 0x0e, 0, 0, 0, 0, 0, 0, 0]);
    assert_eq!(frames, [write, structured, read_response]);
}

/// herdsman `tuya.configureMagicPacket` ignores only unsupported attributes: a device that
/// doesn't answer the read fails configure (it used to pass, any error ignored).
#[tokio::test(start_paused = true)]
async fn the_tuya_magic_packet_fails_without_an_answer() {
    const IEEE: Ieee = Ieee(0xa4c1_38ff_fe00_0001);
    let record = json!({
        "id": 2, "type": "Router", "ieeeAddr": IEEE, "nwkAddr": 0x1234, "epList": [1],
        "manufName": "_TZ3000_2iiimqs9", "modelId": "TS011F",
        "endpoints": {"1": {"epId": 1, "inClusterList": [0, 6], "outClusterList": []}},
        "interviewCompleted": true, "meta": {}
    });
    let sleepy = Sleepy::default();
    let (c, _host) = test_core_on("magic-packet", &[record], Some(sleepy.link()));
    sleepy.wake(true);
    // the device never answers
    let e = (c.execute(IEEE, &devices::tuya::configure_magic_packet()))
        .await
        .unwrap_err();
    assert!(e.to_string().contains("timeout"), "{e:#}");
    let frames = sleepy.take_delivered_to();
    assert_eq!(frames.first().map(|f| (f.0, f.1[2])), Some((1, cmd::READ)));
}
