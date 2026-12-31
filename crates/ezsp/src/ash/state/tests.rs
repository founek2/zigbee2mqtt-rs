//! The ASH state machine, without a port or a clock.

use super::*;

/// A connection that has completed the handshake.
fn connected() -> Connection {
    let mut connection = Connection::new();
    assert_eq!(connection.begin_reset(), Outbound::Send(AshFrame::Rst));
    connection.on_frame(&AshFrame::RstAck {
        version: 2,
        reset_code: 0x0b,
    });
    assert!(connection.is_connected());
    connection
}

#[test]
fn data_is_refused_before_the_handshake_completes() {
    // Sending data to an NCP that has not answered a reset produces no
    // reply and no diagnosis. Refusing names the step that was skipped.
    let mut connection = Connection::new();
    assert!(matches!(
        connection.send_data(vec![0x00]),
        Err(AshError::NotConnected)
    ));

    connection.begin_reset();
    assert!(
        connection.send_data(vec![0x00]).is_err(),
        "a reset that has not been answered is not a connection"
    );
}

#[test]
fn a_payload_too_long_for_one_frame_changes_nothing() {
    // Refused before it takes a frame number or a place in the window, so
    // the next frame goes out as if this one had never been tried.
    let mut connection = connected();
    assert!(matches!(
        connection.send_data(vec![0x00; MAX_DATA_FIELD_LEN + 1]),
        Err(AshError::TooLong {
            length: 221,
            maximum: 220
        })
    ));
    assert_eq!(connection.in_flight(), 0);
    assert!(connection.is_connected());
    assert!(connection.fault().is_none());

    let next = connection
        .send_data(vec![0x00; MAX_DATA_FIELD_LEN])
        .expect("the longest payload fits");
    assert!(matches!(next, AshFrame::Data { frame_num: 0, .. }));
}

#[test]
fn the_handshake_resets_both_counters() {
    // After a reset the NCP starts from frame zero. A host that kept its
    // old numbering sends a frame the NCP rejects as out of sequence, and
    // the link appears to connect and then go silent.
    let mut connection = connected();
    connection.send_data(vec![0x01]).expect("sends");
    connection.send_data(vec![0x02]).expect("sends");
    assert_eq!(connection.next_tx_frame, 2);

    connection.begin_reset();
    connection.on_frame(&AshFrame::RstAck {
        version: 2,
        reset_code: 0x0b,
    });
    assert_eq!(connection.next_tx_frame, 0);
    assert_eq!(connection.next_rx_frame, 0);
    assert_eq!(
        connection.in_flight(),
        0,
        "frames in flight belong to the connection that just went away"
    );
}

#[test]
fn an_rstack_once_connected_fails_the_link() {
    // zigbee-herdsman `ash.ts`: "Received unexpected reset from adapter". The NCP has
    // forgotten the negotiated version and the network; carrying on would talk to a stack
    // that does nothing.
    let mut connection = connected();
    connection.send_data(vec![0x11]).expect("sends");
    connection.on_frame(&AshFrame::RstAck {
        version: 2,
        reset_code: 0x03,
    });
    assert_eq!(connection.state(), ConnectionState::Failed);
    assert_eq!(connection.in_flight(), 0);
    assert_eq!(
        connection.fault(),
        Some(&AshError::NcpReset {
            version: 2,
            code: 0x03
        })
    );
    // and only a reset repairs it
    connection.begin_reset();
    assert_eq!(connection.fault(), None);
}

#[test]
fn an_rstack_nobody_asked_for_before_the_reset_is_ignored() {
    let mut connection = Connection::new();
    connection.on_frame(&AshFrame::RstAck {
        version: 2,
        reset_code: 0x02,
    });
    assert_eq!(connection.state(), ConnectionState::Disconnected);
    assert_eq!(connection.fault(), None);
}

#[test]
fn the_handshake_takes_only_the_answer_to_the_hosts_reset() {
    // `ash.ts`: an RSTACK of another reset (power on, watchdog) while connecting is ignored,
    // the one of the RST (`RESET_SOFTWARE`) connects.
    let mut connection = Connection::new();
    connection.begin_reset();
    connection.on_frame(&AshFrame::RstAck {
        version: 2,
        reset_code: 0x02,
    });
    assert_eq!(
        connection.state(),
        ConnectionState::Resetting { attempts: 1 }
    );
    connection.on_frame(&AshFrame::RstAck {
        version: 2,
        reset_code: 0x0b,
    });
    assert!(connection.is_connected());
}

#[test]
fn an_ncp_of_another_ash_version_fails_the_handshake() {
    // `ash.ts`: `hostDisconnect(ASH_ERROR_VERSION)`
    let mut connection = Connection::new();
    connection.begin_reset();
    connection.on_frame(&AshFrame::RstAck {
        version: 3,
        reset_code: 0x0b,
    });
    assert_eq!(connection.state(), ConnectionState::Failed);
    assert_eq!(
        connection.fault(),
        Some(&AshError::UnsupportedVersion { version: 3 })
    );
}

#[test]
fn a_data_frame_is_delivered_and_acknowledged_together() {
    let mut connection = connected();
    let (payload, outbound) = connection.on_frame(&AshFrame::Data {
        frame_num: 0,
        ack_num: 0,
        retransmit: false,
        payload: vec![0xaa],
    });
    assert_eq!(payload, Some(vec![0xaa]));
    assert_eq!(
        outbound,
        Outbound::Send(AshFrame::Ack {
            ack_num: 1,
            not_ready: false
        }),
        "the ack names the next frame expected, not the one received"
    );
}

#[test]
fn a_duplicate_frame_is_acknowledged_but_not_delivered_twice() {
    // The NCP resends when our ack is lost. Delivering the payload again
    // would double every command's effect.
    let mut connection = connected();
    let first = AshFrame::Data {
        frame_num: 0,
        ack_num: 0,
        retransmit: false,
        payload: vec![0xaa],
    };
    assert_eq!(connection.on_frame(&first).0, Some(vec![0xaa]));

    let duplicate = AshFrame::Data {
        frame_num: 0,
        ack_num: 0,
        retransmit: true,
        payload: vec![0xaa],
    };
    let (payload, outbound) = connection.on_frame(&duplicate);
    assert_eq!(payload, None, "a duplicate must not be delivered again");
    assert!(
        matches!(outbound, Outbound::Send(AshFrame::Ack { ack_num: 1, .. })),
        "but it must still be acknowledged, or the NCP keeps resending"
    );
}

#[test]
fn an_out_of_sequence_frame_is_not_accepted_out_of_order() {
    let mut connection = connected();
    let (payload, outbound) = connection.on_frame(&AshFrame::Data {
        frame_num: 3,
        ack_num: 0,
        retransmit: false,
        payload: vec![0xbb],
    });
    assert_eq!(payload, None, "a gap must not be filled by guessing");
    assert!(matches!(
        outbound,
        Outbound::Send(AshFrame::Ack { ack_num: 0, .. })
    ));
}

#[test]
fn a_nak_resends_the_oldest_frame_with_the_retransmit_bit_set() {
    let mut connection = connected();
    connection.send_data(vec![0x11]).expect("sends");
    let (_, outbound) = connection.on_frame(&AshFrame::Nak {
        ack_num: 0,
        not_ready: false,
    });
    match outbound {
        Outbound::Send(AshFrame::Data {
            frame_num,
            retransmit,
            payload,
            ..
        }) => {
            assert_eq!(frame_num, 0);
            assert_eq!(payload, vec![0x11]);
            assert!(
                retransmit,
                "the bit is how the NCP tells a resend from a wrapped number"
            );
        }
        other => panic!("expected a resend, got {other:?}"),
    }
}

#[test]
fn an_ack_retires_frames_across_the_sequence_wrap() {
    // Three bits, so frame 6 acknowledged by ack_num 7 and frame 7 by
    // ack_num 0 are both normal. A plain `<` comparison gets the second
    // wrong -- the frame is never retired, the window fills, and the link
    // stalls after exactly eight frames.
    let mut connection = connected();
    for n in 0..u8::try_from(MAX_WINDOW).unwrap_or(u8::MAX) {
        connection.send_data(vec![n]).expect("sends");
    }
    assert_eq!(connection.in_flight(), MAX_WINDOW);

    // Frames 0..6 are outstanding, so "next expected 7" acknowledges all
    // of them.
    connection.on_frame(&AshFrame::Ack {
        ack_num: 7,
        not_ready: false,
    });
    assert_eq!(connection.in_flight(), 0);

    // Now push the numbering across the wrap: 7, 0, 1.
    for n in 0..3u8 {
        connection.send_data(vec![0x10 + n]).expect("sends");
    }
    // A partial ack: the NCP expects 0, so only frame 7 is acknowledged.
    connection.on_frame(&AshFrame::Ack {
        ack_num: 0,
        not_ready: false,
    });
    assert_eq!(
        connection.in_flight(),
        2,
        "an ack at the wrap point must retire exactly what it covers"
    );

    // And the rest.
    connection.on_frame(&AshFrame::Ack {
        ack_num: 2,
        not_ready: false,
    });
    assert_eq!(connection.in_flight(), 0);
}

#[test]
fn the_send_window_stops_one_short_of_the_sequence_space() {
    // Not an arbitrary limit. With all eight outstanding, an ack_num of 0
    // means both "none acknowledged" and "all eight acknowledged" -- the
    // counter has wrapped onto itself. Bounding the window at seven makes
    // that ambiguity unreachable rather than something to disambiguate.
    let mut connection = connected();
    for n in 0..u8::try_from(MAX_WINDOW).unwrap_or(u8::MAX) {
        connection.send_data(vec![n]).expect("sends");
    }
    assert!(matches!(
        connection.send_data(vec![0xff]),
        Err(AshError::WindowFull { .. })
    ));

    // And it reopens as frames are acknowledged.
    connection.on_frame(&AshFrame::Ack {
        ack_num: 3,
        not_ready: false,
    });
    assert!(connection.send_data(vec![0xff]).is_ok());
}

#[test]
fn an_ack_retires_only_what_it_covers() {
    let mut connection = connected();
    connection.send_data(vec![0]).expect("sends");
    connection.send_data(vec![1]).expect("sends");
    connection.send_data(vec![2]).expect("sends");

    // Next expected is 2, so frames 0 and 1 are acknowledged and 2 is not.
    connection.on_frame(&AshFrame::Ack {
        ack_num: 2,
        not_ready: false,
    });
    assert_eq!(connection.in_flight(), 1);
}

#[test]
fn the_link_fails_after_too_many_resends_rather_than_looping() {
    let mut connection = connected();
    connection.send_data(vec![0x11]).expect("sends");
    for _ in 0..MAX_RETRANSMITS {
        connection.retransmit_oldest();
    }
    assert_eq!(connection.state(), ConnectionState::Failed);
    assert_eq!(
        connection.fault(),
        Some(&AshError::RetransmitsExhausted {
            frame_num: 0,
            sends: MAX_RETRANSMITS
        })
    );
    assert_eq!(
        connection.retransmit_oldest(),
        Outbound::Nothing,
        "a failed link must stop resending"
    );
}

#[test]
fn reset_gives_up_after_a_bounded_number_of_attempts() {
    // A dongle that is not there, or is wedged, must produce a failure
    // rather than an infinite handshake.
    let mut connection = Connection::new();
    for _ in 0..MAX_RESET_ATTEMPTS {
        assert_eq!(connection.begin_reset(), Outbound::Send(AshFrame::Rst));
    }
    assert_eq!(connection.begin_reset(), Outbound::Nothing);
    assert_eq!(connection.state(), ConnectionState::Failed);
}

#[test]
fn an_ncp_error_frame_fails_the_link_without_retrying() {
    // The NCP is saying it needs a reset before it will do anything. A
    // retry would be answered with the same error.
    let mut connection = connected();
    connection.send_data(vec![0x11]).expect("sends");
    connection.on_frame(&AshFrame::Error {
        version: 2,
        error_code: 0x51,
    });
    assert_eq!(connection.state(), ConnectionState::Failed);
    assert_eq!(connection.in_flight(), 0);
    assert_eq!(
        connection.fault(),
        Some(&AshError::NcpError {
            version: 2,
            code: 0x51
        })
    );
}

#[test]
fn an_ncp_error_frame_while_connecting_is_only_logged() {
    // `ash.ts`: "let Ezsp retry logic handle error"
    let mut connection = Connection::new();
    connection.begin_reset();
    connection.on_frame(&AshFrame::Error {
        version: 2,
        error_code: 0x51,
    });
    assert_eq!(
        connection.state(),
        ConnectionState::Resetting { attempts: 1 }
    );
    assert_eq!(connection.fault(), None);
}

#[test]
fn a_bad_crc_produces_a_nak_and_a_protocol_error_does_not() {
    let mut connection = connected();
    let nak = connection.on_decode_failure(&AshError::BadCrc {
        computed: 1,
        carried: 2,
    });
    assert!(matches!(nak, Outbound::Send(AshFrame::Nak { .. })));

    let nothing = connection.on_decode_failure(&AshError::InvalidControl {
        control: 0xff,
        length: 0,
    });
    assert_eq!(
        nothing,
        Outbound::Nothing,
        "NAKing a protocol violation asks for the same bad frame again"
    );
}
