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
    let key = PendingKey::Zcl {
        nwk: 0x1234,
        seq: 7,
    };
    let rx = r.register(key.clone());
    assert!(
        !r.resolve_zcl(&reply(0x1234, 6, &read_rsp(8))),
        "other sequence number"
    );
    assert!(
        !r.resolve_zcl(&reply(0x4321, 6, &read_rsp(7))),
        "other device"
    );
    assert!(r.resolve_zcl(&reply(0x1234, 6, &read_rsp(7))));
    assert!(
        matches!(r.wait(key, rx, "read").await, Ok(Response::Zcl(f)) if f.frame.header.seq == 7)
    );
    assert!(r.pending.lock().is_empty());

    let key = PendingKey::Zdo {
        nwk: 0x1234,
        cluster: 0x8005,
        seq: 3,
    };
    let rx = r.register(key.clone());
    assert!(
        !r.resolve_zdo(0x1234, 0x0005, vec![3, 0]),
        "request cluster, not a response"
    );
    assert!(r.resolve_zdo(0x1234, 0x8005, vec![3, 0]));
    assert!(matches!(r.wait(key, rx, "active ep").await, Ok(Response::Zdo(d)) if d == [3, 0]));
}

#[tokio::test]
async fn unanswered_requests_time_out_and_are_forgotten() {
    let r = Requests::with_timeout(Duration::from_millis(10));
    let key = PendingKey::Zcl { nwk: 1, seq: 1 };
    let rx = r.register(key.clone());
    let e = r.wait(key, rx, "ZCL genBasic to 0x0001").await.unwrap_err();
    assert!(e.to_string().contains("timeout"), "{e}");
    assert!(r.pending.lock().is_empty());
    assert!(
        !r.resolve_zcl(&reply(1, 6, &read_rsp(1))),
        "late response is ignored"
    );
}

#[tokio::test]
async fn cluster_specific_responses_only_when_expected() {
    let r = Requests::default();
    let key = PendingKey::Zcl { nwk: 1, seq: 9 };
    let mut add_rsp = read_rsp(9);
    add_rsp.header.cluster_specific = true;
    add_rsp.header.command = 0x00;
    let _plain = r.register(key.clone());
    assert!(
        !r.resolve_zcl(&reply(1, 0x0004, &add_rsp)),
        "not waited for"
    );
    let rx = r.register_specific(key.clone(), Some((0x0004, 0x00)));
    assert!(!r.resolve_zcl(&reply(1, 0x0006, &add_rsp)), "other cluster");
    assert!(r.resolve_zcl(&reply(1, 0x0004, &add_rsp)));
    assert!(matches!(r.wait(key, rx, "add").await, Ok(Response::Zcl(_))));
}
