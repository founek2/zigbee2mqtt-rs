//! herdsman's pending queue (`requestQueue.js`, `request.js`, `endpoint.sendRequest`, the
//! timeout of `Device.fromDatabaseEntry`).

use anyhow::anyhow;
use serde_json::{Value as Json, json};
use tokio::sync::oneshot;

use super::*;
use model::database::DeviceRecord;
use protocol::zcl::{dt, encode_write};

const IEEE: Ieee = Ieee(0x0015_8d00_0123_4567);
const NOW: i64 = 1_700_000_000_000;
/// herdsman's default for a genPollCtrl device whose check-in interval isn't known
const DAY: i64 = 86_400_000;

fn record(fields: Json) -> DeviceRecord {
    let mut line = json!({
        "id": 2, "type": "EndDevice", "ieeeAddr": IEEE, "nwkAddr": 4660, "epList": [1],
        "endpoints": {"1": {"epId": 1, "inClusterList": [0, 1], "outClusterList": []}}
    });
    line.as_object_mut()
        .unwrap()
        .extend(fields.as_object().unwrap().clone());
    serde_json::from_value(line).unwrap()
}

fn read(attrs: &[u16]) -> ZclRequest {
    ZclRequest::global(4660, 1, 0x0006, cmd::READ, zcl::encode_read(attrs))
}

fn write(command: u8, attrs: &[(u16, u64)]) -> ZclRequest {
    let records: Vec<(u16, Option<u8>, Json)> = (attrs.iter())
        .map(|(id, v)| (*id, Some(dt::UINT8), json!(v)))
        .collect();
    ZclRequest::global(4660, 1, 0x0006, command, encode_write(&records).unwrap())
}

/// A queue whose device waits `timeout` ms for requests.
fn pending(timeout: i64) -> PendingRequests {
    let mut p = PendingRequests::default();
    p.timeouts.insert(IEEE, timeout);
    p
}

/// Queues `req` (as if sending it failed), returns what its caller gets.
fn queued(p: &mut PendingRequests, req: ZclRequest) -> oneshot::Receiver<Outcome> {
    let admitted = p.admit(IEEE, req, NOW);
    p.queue(IEEE, admitted, Some(anyhow!("MAC_NO_ACK")))
}

fn payloads(p: &PendingRequests) -> Vec<Vec<u8>> {
    let q = p.queues.get(&(IEEE, 1));
    (q.into_iter().flat_map(|q| &q.entries))
        .map(|e| e.req.payload.clone())
        .collect()
}

fn error(rx: &mut oneshot::Receiver<Outcome>) -> String {
    match rx.try_recv() {
        Ok(Err(e)) => e.to_string(),
        other => panic!("not an error: {:?}", other.map(|r| r.is_ok())),
    }
}

#[test]
fn the_timeout_at_load_is_herdsmans() {
    let poll_ctrl = json!({"1": {"epId": 1, "inClusterList": [0, 32], "outClusterList": []}});
    let load = |fields: Json| PendingRequests::load([&record(fields)]).timeout(IEEE);
    assert_eq!(load(json!({})), 0);
    assert_eq!(load(json!({"endpoints": poll_ctrl})), DAY);
    assert_eq!(load(json!({"checkinInterval": 3600})), 3_600_000);
    assert_eq!(
        load(json!({"endpoints": poll_ctrl, "checkinInterval": 7.5})),
        7500
    );
    // herdsman's `null * 1000`
    assert_eq!(
        load(json!({"endpoints": poll_ctrl, "checkinInterval": null})),
        0
    );

    let mut p = PendingRequests::default();
    p.reset_timeout(IEEE, Some(900.0));
    assert_eq!(p.timeout(IEEE), 900_000);
    p.reset_timeout(IEEE, None);
    assert_eq!(p.timeout(IEEE), 0);
}

/// `endpoint.sendRequest`: `immediate` or no timeout is sent, `bulk` queued, anything else sent
/// and queued on failure. The default policy goes by command ID alone, cluster specific ones too
/// (genOnOff `on`, ID 1, is `immediate` like a read attributes response).
#[test]
fn the_send_policy_decides_how_a_request_goes_out() {
    let dispatch = |timeout, req: ZclRequest| pending(timeout).admit(IEEE, req, NOW).dispatch;
    let with = |policy| read(&[0]).send_policy(Some(policy));
    for policy in [SendPolicy::Bulk, SendPolicy::Queue, SendPolicy::KeepPayload] {
        assert_eq!(dispatch(0, with(policy)), Dispatch::Send, "{policy}");
    }
    assert_eq!(dispatch(DAY, with(SendPolicy::Immediate)), Dispatch::Send);
    assert_eq!(dispatch(DAY, with(SendPolicy::Bulk)), Dispatch::Queue);
    assert_eq!(
        dispatch(DAY, with(SendPolicy::Queue)),
        Dispatch::SendOrQueue
    );
    assert_eq!(dispatch(DAY, read(&[0])), Dispatch::SendOrQueue);
    let on = ZclRequest::specific(4660, 1, 0x0006, 1, vec![]);
    assert_eq!(dispatch(DAY, on), Dispatch::Send);
    let toggle = ZclRequest::specific(4660, 1, 0x0006, 2, vec![]);
    assert_eq!(dispatch(DAY, toggle), Dispatch::SendOrQueue);
    assert_eq!(pending(DAY).admit(IEEE, read(&[0]), NOW).expires, NOW + DAY);
}

/// `keep-payload` (read attributes): the same request is sent once, for every caller.
#[tokio::test]
async fn the_same_read_is_sent_once() {
    let mut p = pending(DAY);
    let mut first = queued(&mut p, read(&[0]));
    let mut other = queued(&mut p, read(&[0x4003]));
    let again = p.admit(IEEE, read(&[0]), NOW);
    assert_eq!(
        payloads(&p),
        [vec![0x03, 0x40]],
        "merged into the new request"
    );
    assert!(again.settle(Ok(None)).is_ok());
    assert!(matches!(first.try_recv(), Ok(Ok(None))));
    assert!(other.try_recv().is_err(), "still waiting");
}

/// `keep-command` (write attributes): the attributes written again leave the older write; a
/// write left empty is superseded, unless it was the same write.
#[tokio::test]
async fn a_newer_write_trims_the_queued_one() {
    let mut p = pending(DAY);
    let mut both = queued(&mut p, write(cmd::WRITE, &[(0x10, 1), (0x11, 2)]));
    let mut one = queued(&mut p, write(cmd::WRITE, &[(0x10, 3)]));
    let _ = p.admit(IEEE, write(cmd::WRITE, &[(0x10, 4)]), NOW);
    assert_eq!(payloads(&p), [write(cmd::WRITE, &[(0x11, 2)]).payload]);
    assert_eq!(error(&mut one), "Request superseded");
    assert!(both.try_recv().is_err(), "still waiting");

    let same = p.admit(IEEE, write(cmd::WRITE, &[(0x11, 2)]), NOW);
    assert!(payloads(&p).is_empty());
    assert!(same.settle(Ok(None)).is_ok());
    assert!(matches!(both.try_recv(), Ok(Ok(None))));
}

/// `keep-cmd-undiv` (write attributes undivided): a write is dropped whole or not at all.
#[test]
fn an_undivided_write_is_not_trimmed() {
    let mut p = pending(DAY);
    let both = write(cmd::WRITE_UNDIVIDED, &[(0x10, 1), (0x11, 2)]);
    let _rx = queued(&mut p, both.clone());
    let _ = p.admit(IEEE, write(cmd::WRITE_UNDIVIDED, &[(0x10, 4)]), NOW);
    assert_eq!(payloads(&p), [both.payload]);
}

/// Requests queued with `bulk`, `queue` or `immediate` stay, and a `bulk` request filters
/// nothing.
#[test]
fn some_policies_are_never_filtered() {
    for policy in [SendPolicy::Bulk, SendPolicy::Queue, SendPolicy::Immediate] {
        let mut p = pending(DAY);
        let _rx = queued(&mut p, read(&[0]).send_policy(Some(policy)));
        let _ = p.admit(IEEE, read(&[0]), NOW);
        assert_eq!(payloads(&p).len(), 1, "{policy}");
    }
    let mut p = pending(DAY);
    let _rx = queued(&mut p, read(&[0]));
    let _ = p.admit(IEEE, read(&[0]).send_policy(Some(SendPolicy::Bulk)), NOW);
    assert_eq!(payloads(&p).len(), 1);
}

/// `RequestQueue.send`: expired requests fail with their last error (`Request rejected before
/// first send` for one never sent), `bulk` ones wait for fast polling, a send in progress is
/// not started again (unless fast polling), a success answers the caller.
#[tokio::test]
async fn sending_what_waits() {
    let mut p = pending(DAY);
    let bulk = read(&[1]).send_policy(Some(SendPolicy::Bulk));
    let admitted = p.admit(IEEE, bulk, NOW - DAY - 1);
    let mut expired = p.queue(IEEE, admitted, None);
    let admitted = p.admit(IEEE, read(&[2]).send_policy(Some(SendPolicy::Bulk)), NOW);
    let mut bulk = p.queue(IEEE, admitted, None);
    let mut plain = queued(&mut p, read(&[3]));

    let ids = p.start_flush(IEEE, 1, false, NOW).unwrap();
    assert_eq!(error(&mut expired), "Request rejected before first send");
    assert_eq!(ids.len(), 2);
    assert!(p.start_flush(IEEE, 1, false, NOW).is_none(), "in progress");
    assert!(p.to_send(IEEE, 1, ids[0], false).is_none(), "bulk");
    let req = p.to_send(IEEE, 1, ids[1], false).unwrap();
    assert_eq!(req.payload, [3, 0]);
    p.finish(IEEE, 1, ids[1], Err(anyhow!("MAC_NO_ACK again")));
    p.end_flush(IEEE, 1);

    let ids = p.start_flush(IEEE, 1, true, NOW + DAY).unwrap();
    assert!(p.to_send(IEEE, 1, ids[0], true).is_some(), "fast polling");
    p.finish(IEEE, 1, ids[0], Ok(None));
    p.end_flush(IEEE, 1);
    assert!(matches!(bulk.try_recv(), Ok(Ok(None))));
    assert!(p.has_pending(IEEE));

    p.start_flush(IEEE, 1, false, NOW + DAY + 1);
    assert_eq!(error(&mut plain), "MAC_NO_ACK again");
    p.end_flush(IEEE, 1);
    assert!(!p.has_pending(IEEE));
    assert!(p.queues.is_empty());
}

/// A device forgotten takes its timeout and queue along; its callers fail.
#[test]
fn forgetting_a_device_fails_its_requests() {
    let mut p = pending(DAY);
    let mut rx = queued(&mut p, read(&[0]));
    p.forget(IEEE);
    assert_eq!(error(&mut rx), "MAC_NO_ACK");
    assert_eq!(p.timeout(IEEE), 0);
    assert!(!p.has_pending(IEEE));

    let mut p = pending(DAY);
    let mut rx = queued(&mut p, read(&[0]));
    p.reject_all();
    assert_eq!(error(&mut rx), "MAC_NO_ACK");
}
