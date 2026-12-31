//! The acknowledgement timer, resends and the reject condition, as zigbee-herdsman's `ash.ts`
//! (`sendExec`, `startRetransmission`, `rejectFrame`).

use super::*;

/// A data frame from the NCP, not a resend.
fn data(frame_num: u8, ack_num: u8) -> AshFrame {
    AshFrame::Data {
        frame_num,
        ack_num,
        retransmit: false,
        payload: vec![frame_num],
    }
}

/// The frames of a resend, as (number, payload, retransmit bit).
fn resent(outbound: &Outbound) -> Vec<(u8, Vec<u8>, bool)> {
    let Outbound::Resend(frames) = outbound else {
        panic!("expected a resend, got {outbound:?}");
    };
    frames
        .iter()
        .map(|frame| match frame {
            AshFrame::Data {
                frame_num,
                payload,
                retransmit,
                ..
            } => (*frame_num, payload.clone(), *retransmit),
            other => panic!("a resend of {other:?}"),
        })
        .collect()
}

#[test]
fn a_nak_resends_every_unacknowledged_frame_with_the_retransmit_bit_set() {
    // herdsman `startRetransmission`: from `ackRx` to `frmTx`, not just the
    // oldest. The bit is how the NCP tells a resend from a wrapped number.
    let mut connection = connected();
    connection.send_data(vec![0x11], t0()).expect("sends");
    connection.send_data(vec![0x22], t0()).expect("sends");
    let nak = AshFrame::Nak {
        ack_num: 0,
        not_ready: false,
    };
    let (_, outbound) = connection.on_frame(&nak, at(10));
    assert_eq!(
        resent(&outbound),
        [(0, vec![0x11], true), (1, vec![0x22], true)]
    );
    assert_eq!(
        connection.ack_deadline(),
        Some(at(10 + 800)),
        "the timer starts again"
    );
}

#[test]
fn a_frame_nobody_acknowledges_is_resent_when_the_timer_expires() {
    let mut connection = connected();
    connection.send_data(vec![0x11], t0()).expect("sends");
    assert_eq!(connection.ack_deadline(), Some(at(800)));
    assert_eq!(connection.on_ack_timeout(at(799)), Outbound::Nothing);

    let outbound = connection.on_ack_timeout(at(800));
    assert_eq!(resent(&outbound), [(0, vec![0x11], true)]);
    assert_eq!(
        connection.ack_deadline(),
        Some(at(800 + 1600)),
        "the period doubles"
    );
}

#[test]
fn six_expiries_in_a_row_fail_the_link() {
    // ASH_MAX_TIMEOUTS: 800 + 1600 + 4 x 2400 ms, then `hostDisconnect(ASH_ERROR_TIMEOUTS)`
    let mut connection = connected();
    connection.send_data(vec![0x11], t0()).expect("sends");
    let mut expiries = Vec::new();
    while let Some(deadline) = connection.ack_deadline() {
        expiries.push(deadline.duration_since(t0()).as_millis());
        connection.on_ack_timeout(deadline);
    }
    assert_eq!(expiries, [800, 2400, 4800, 7200, 9600, 12_000]);
    assert_eq!(connection.state(), ConnectionState::Failed);
    assert_eq!(connection.fault(), Some(&AshError::AckTimeouts));
    assert_eq!(connection.on_ack_timeout(at(60_000)), Outbound::Nothing);
}

#[test]
fn an_acknowledgement_restarts_the_count_of_expiries() {
    let mut connection = connected();
    connection.send_data(vec![0x11], t0()).expect("sends");
    for _ in 1..MAX_TIMEOUTS {
        let deadline = connection.ack_deadline().expect("runs");
        connection.on_ack_timeout(deadline);
    }
    let ack = AshFrame::Ack {
        ack_num: 1,
        not_ready: false,
    };
    connection.on_frame(&ack, at(20_000));
    assert_eq!(connection.ack_deadline(), None, "nothing is in flight");

    connection.send_data(vec![0x22], at(20_000)).expect("sends");
    let deadline = connection.ack_deadline().expect("runs");
    let outbound = connection.on_ack_timeout(deadline);
    assert_eq!(resent(&outbound), [(1, vec![0x22], true)]);
    assert!(connection.is_connected());
}

#[test]
fn the_timer_follows_how_long_acknowledgements_take() {
    // (7 x 800 + 4 x 100) / 8 = 750
    let mut connection = connected();
    connection.send_data(vec![0x11], t0()).expect("sends");
    connection.send_data(vec![0x22], at(50)).expect("sends");
    let ack = |ack_num| AshFrame::Ack {
        ack_num,
        not_ready: false,
    };
    connection.on_frame(&ack(1), at(100));
    assert_eq!(
        connection.ack_deadline(),
        Some(at(100 + 750)),
        "it runs on for the frame still in flight"
    );
    connection.on_frame(&ack(2), at(200));
    assert_eq!(connection.ack_deadline(), None);
}

#[test]
fn an_out_of_sequence_frame_is_rejected_with_one_nak() {
    // herdsman `rejectFrame`: one NAK, then the reject condition until the
    // frame expected arrives. A gap is never filled by guessing.
    let mut connection = connected();
    let nak = |ack_num| {
        Outbound::Send(AshFrame::Nak {
            ack_num,
            not_ready: false,
        })
    };
    assert_eq!(connection.on_frame(&data(3, 0), t0()), (None, nak(0)));
    assert_eq!(
        connection.on_frame(&data(4, 0), t0()),
        (None, Outbound::Nothing)
    );

    let (payload, outbound) = connection.on_frame(&data(0, 0), t0());
    assert_eq!(payload, Some(vec![0]));
    assert!(matches!(
        outbound,
        Outbound::Send(AshFrame::Ack { ack_num: 1, .. })
    ));
    assert_eq!(
        connection.on_frame(&data(2, 0), t0()),
        (None, nak(1)),
        "the next gap is rejected again"
    );
}

#[test]
fn an_ack_number_for_a_frame_never_sent_is_rejected() {
    // herdsman: not `withinRange(ackRx, ackNum, frmTx)`, the frame is invalid
    let mut connection = connected();
    connection.send_data(vec![0x11], t0()).expect("sends");
    let (payload, outbound) = connection.on_frame(&data(0, 5), t0());
    assert_eq!(payload, None);
    assert!(matches!(outbound, Outbound::Send(AshFrame::Nak { .. })));
    let ack = AshFrame::Ack {
        ack_num: 3,
        not_ready: false,
    };
    assert_eq!(connection.on_frame(&ack, t0()), (None, Outbound::Nothing));
    assert_eq!(connection.in_flight(), 1, "nothing was acknowledged");
}

#[test]
fn data_before_the_handshake_is_ignored() {
    let mut connection = Connection::new();
    connection.begin_reset();
    assert_eq!(
        connection.on_frame(&data(0, 0), t0()),
        (None, Outbound::Nothing)
    );
}
