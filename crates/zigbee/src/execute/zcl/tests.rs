use serde_json::json;

use crate::test_support::{Sleepy, test_core_on};
use devices::{Answer, ZclAction, ZclOptions};
use protocol::types::Ieee;
use protocol::zcl::{cmd, dt};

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
    let panel = Answer::Command {
        command: 0x05,
        payload: vec![4, 30, 1, 0],
        tsn: Some(42),
    };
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

/// herdsman `endpoint.unbind(cluster, coordinatorEndpoint)`: "no bind present, skipping"
/// unless the database records a binding of the cluster to the coordinator (a binding to a
/// group doesn't count).
#[tokio::test]
async fn an_unbind_needs_a_binding_to_the_coordinator() {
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
}
