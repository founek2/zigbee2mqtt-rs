fn reply(nwk: u16, cluster: u16, frame: &Frame) -> ZclReply {
    ZclReply {
        frame: frame.clone(),
        nwk,
        cluster,
        endpoint: 1,
        lqi: 0,
        group: 0,
    }
}

use super::*;

fn read_rsp(seq: u8) -> Frame {
    Frame {
        header: zcl::Header {
            cluster_specific: false,
            reserved_frame_type: false,
            reserved_bits: 0,
            manufacturer_code: None,
            server_to_client: true,
            disable_default_response: true,
            seq,
            command: cmd::READ_RSP,
        },
        payload: vec![],
    }
}

#[tokio::test]
async fn responses_are_matched_by_address_and_sequence() {
    let r = Requests::default();
    let key = ZclKey {
        nwk: 0x1234,
        seq: 7,
    };
    let waiter = r.zcl.register(key, None);
    assert!(
        !r.resolve_zcl(&reply(0x1234, 6, &read_rsp(8))),
        "other sequence number"
    );
    assert!(
        !r.resolve_zcl(&reply(0x4321, 6, &read_rsp(7))),
        "other device"
    );
    assert!(r.resolve_zcl(&reply(0x1234, 6, &read_rsp(7))));
    assert!(matches!(r.wait(waiter, "read").await, Ok(f) if f.frame.header.seq == 7));
    assert!(r.zcl.is_empty());

    let key = ZdoKey {
        nwk: 0x1234,
        cluster: 0x8005,
        seq: 3,
    };
    let waiter = r.zdo.register(key, ());
    assert!(
        !r.resolve_zdo(0x1234, 0x0005, vec![3, 0]),
        "request cluster, not a response"
    );
    assert!(r.resolve_zdo(0x1234, 0x8005, vec![3, 0]));
    assert!(matches!(r.wait(waiter, "active ep").await, Ok(d) if d == [3, 0]));
    assert!(r.zdo.is_empty());
}

/// A Write Attributes Structured is answered with its own response (0x10), which herdsman's
/// waitress takes like the other global responses.
#[tokio::test]
async fn a_write_structured_response_answers_its_request() {
    let r = Requests::default();
    let waiter = r.zcl.register(ZclKey { nwk: 1, seq: 4 }, None);
    let mut response = read_rsp(4);
    response.header.command = cmd::WRITE_STRUCTURED_RSP;
    response.payload = vec![0];
    assert!(r.resolve_zcl(&reply(1, 0xfc00, &response)));
    assert!(r.wait(waiter, "writeStructured").await.is_ok());
}

#[tokio::test]
async fn unanswered_requests_time_out_and_are_forgotten() {
    let r = Requests::with_timeout(Duration::from_millis(10));
    let key = ZclKey { nwk: 1, seq: 1 };
    let waiter = r.zcl.register(key, None);
    let e = r.wait(waiter, "ZCL genBasic to 0x0001").await.unwrap_err();
    assert!(e.to_string().contains("timeout"), "{e}");
    assert!(r.zcl.is_empty());
    assert!(
        !r.resolve_zcl(&reply(1, 6, &read_rsp(1))),
        "late response is ignored"
    );
}

#[tokio::test]
async fn cluster_specific_responses_only_when_expected() {
    let r = Requests::default();
    let key = ZclKey { nwk: 1, seq: 9 };
    let mut add_rsp = read_rsp(9);
    add_rsp.header.cluster_specific = true;
    add_rsp.header.command = 0x00;
    let _plain = r.zcl.register(key.clone(), None);
    assert!(
        !r.resolve_zcl(&reply(1, 0x0004, &add_rsp)),
        "not waited for"
    );
    let waiter = r.zcl.register(key, Some((0x0004, 0x00)));
    assert!(!r.resolve_zcl(&reply(1, 0x0006, &add_rsp)), "other cluster");
    assert!(r.resolve_zcl(&reply(1, 0x0004, &add_rsp)));
    assert!(r.wait(waiter, "add").await.is_ok());
}

/// A request dropped before its response (cancelled, or its send failed) is forgotten: a late
/// response finds no one waiting.
#[tokio::test]
async fn a_dropped_request_is_forgotten() {
    let r = Requests::default();
    drop(r.zcl.register(ZclKey { nwk: 1, seq: 4 }, None));
    assert!(r.zcl.is_empty());
    assert!(!r.resolve_zcl(&reply(1, 6, &read_rsp(4))));
}

/// herdsman's request options: the profile (Home Automation without one), `sendPolicy` and
/// `disableRecovery` go into the request.
#[test]
fn request_options_go_into_the_request() {
    use devices::ZclOptions;
    let read = || ZclRequest::global(0x1234, 1, 0, cmd::READ, vec![]);
    let plain = read().options(&ZclOptions::default());
    assert_eq!(
        (plain.profile, plain.send_policy, plain.disable_recovery),
        (HA_PROFILE, None, false)
    );
    let options = ZclOptions {
        profile: Some(0xc001),
        send_policy: Some(SendPolicy::Queue),
        disable_recovery: true,
        src_endpoint: Some(110),
        no_manufacturer_code: false,
        timeout_ms: Some(3000),
        default_response: true,
        write_undivided: false,
        tsn: None,
        reserved_bits: 0,
        server_to_client: None,
    };
    let req = read().options(&options);
    assert_eq!(
        (req.profile, req.send_policy, req.disable_recovery),
        (0xc001, Some(SendPolicy::Queue), true)
    );
    assert_eq!(
        (plain.timeout, req.timeout),
        (None, Some(Duration::from_secs(3)))
    );
    assert_eq!((plain.src_endpoint, req.src_endpoint), (1, 110));
    assert_eq!(
        (plain.disable_default_response, req.disable_default_response),
        (None, Some(false))
    );
    // herdsman's `{manufacturerCode: null}` drops even the cluster's code
    let coded = || read().manufacturer(Some(0x120b));
    assert_eq!(
        coded().options(&ZclOptions::default()).manufacturer_code,
        Some(0x120b)
    );
    let none = ZclOptions {
        no_manufacturer_code: true,
        ..ZclOptions::default()
    };
    assert_eq!(coded().options(&none).manufacturer_code, None);
}

/// Livolo's frame options: `{transactionSequenceNumber: 0xe9, reservedBits: 3, direction: 1}`
/// go into the frame; without them the request keeps its own (an answer's sequence number and
/// direction).
#[test]
fn frame_options_go_into_the_frame() {
    use devices::ZclOptions;
    let livolo = ZclOptions {
        tsn: Some(0xe9),
        reserved_bits: 3,
        server_to_client: Some(true),
        ..ZclOptions::default()
    };
    let write = ZclRequest::global(0x1234, 6, 1, cmd::WRITE, vec![])
        .manufacturer(Some(0x1ad2))
        .options(&livolo);
    assert_eq!(
        (write.tsn, write.reserved_bits, write.server_to_client),
        (Some(0xe9), 3, true)
    );
    let answer = ZclRequest::global(0x1234, 6, 1, cmd::READ_RSP, vec![])
        .reply(true, Some(7))
        .options(&ZclOptions::default());
    assert_eq!((answer.tsn, answer.server_to_client), (Some(7), true));
}
