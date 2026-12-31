//! The ASH connection state machine.
//!
//! ASH state is small but every piece of it is load-bearing: two sequence
//! counters, a retransmit queue, and a connection phase. Held as separate
//! booleans it becomes possible to be half-connected, or to acknowledge a frame
//! that was never received, so the phase is an enum and the counters live
//! behind methods that maintain their own invariants.
//!
//! # Sans-I/O
//!
//! This type performs no I/O and owns no timer. It is fed received frames and
//! asked what to send; the caller does the writing and the waiting. That is
//! what makes a reset handshake, a retransmission and a sequence rollover all
//! testable without a serial port or a clock.

use crate::ash::error::{AshError, RESET_SOFTWARE, failed_code};
use crate::ash::frame::{ASH_VERSION, AshFrame, MAX_DATA_FIELD_LEN, next_sequence};

/// How many times a reset is attempted before giving up.
pub const MAX_RESET_ATTEMPTS: u8 = 5;

/// How many times a data frame is resent before the link is declared dead.
pub const MAX_RETRANSMITS: u8 = 3;

/// How many frames may be unacknowledged at once.
///
/// Seven, one short of the eight-value sequence space, and the shortfall is
/// the point. With all eight outstanding, an `ack_num` of 0 means both "none
/// acknowledged" and "all eight acknowledged" -- the counter has wrapped onto
/// itself and there is nothing in the frame to distinguish the two. Bounding
/// the window one below the modulus makes that state unreachable.
pub const MAX_WINDOW: usize = 7;

/// Where the connection is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConnectionState {
    /// Nothing has been sent; no NCP known to be there.
    Disconnected,
    /// A reset has been sent and `RSTACK` is awaited.
    Resetting {
        /// How many resets have been sent.
        attempts: u8,
    },
    /// The NCP answered and frames may flow.
    Connected,
    /// The link failed in a way a reset will not fix.
    Failed,
}

/// Something the caller should send.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outbound {
    /// Write this frame to the port.
    Send(AshFrame),
    /// Nothing to do.
    Nothing,
}

/// An in-flight data frame awaiting acknowledgement.
#[derive(Debug, Clone)]
struct InFlight {
    frame_num: u8,
    payload: Vec<u8>,
    sends: u8,
}

/// The ASH half of a connection.
#[derive(Debug)]
pub struct Connection {
    state: ConnectionState,
    /// The number the next data frame we send will carry.
    next_tx_frame: u8,
    /// The number of the next data frame we expect to receive.
    next_rx_frame: u8,
    /// Frames sent and not yet acknowledged, oldest first.
    in_flight: Vec<InFlight>,
    /// Set when a received frame needs acknowledging.
    ack_pending: bool,
    /// Set when a received frame was bad and the NCP should resend.
    nak_pending: bool,
    /// Why the link failed, once it failed in a way only a reset fixes.
    fault: Option<AshError>,
}

impl Default for Connection {
    fn default() -> Self {
        Self::new()
    }
}

impl Connection {
    /// A fresh, disconnected connection.
    pub const fn new() -> Self {
        Self {
            state: ConnectionState::Disconnected,
            next_tx_frame: 0,
            next_rx_frame: 0,
            in_flight: Vec::new(),
            ack_pending: false,
            nak_pending: false,
            fault: None,
        }
    }

    /// Where the connection is.
    pub const fn state(&self) -> ConnectionState {
        self.state
    }

    /// Whether data may be sent.
    pub const fn is_connected(&self) -> bool {
        matches!(self.state, ConnectionState::Connected)
    }

    /// Why the link failed: an RSTACK or an ERROR frame once connected, an RSTACK with another
    /// ASH version, or a frame the NCP rejected each time. Kept until the next reset, which is
    /// the only thing that repairs it (zigbee-herdsman's `hostDisconnect` / `ncpDisconnect`).
    pub const fn fault(&self) -> Option<&AshError> {
        self.fault.as_ref()
    }

    /// Marks the link failed for `fault`.
    fn fail(&mut self, fault: AshError) {
        self.state = ConnectionState::Failed;
        self.in_flight.clear();
        self.fault = Some(fault);
    }

    /// How many frames are awaiting acknowledgement.
    pub fn in_flight(&self) -> usize {
        self.in_flight.len()
    }

    /// Begins the reset handshake.
    ///
    /// Counters go back to zero here rather than on `RSTACK`: after a reset the
    /// NCP starts from frame zero, and a host that kept its old numbering
    /// would send a frame the NCP rejects as out of sequence.
    pub fn begin_reset(&mut self) -> Outbound {
        let attempts = match self.state {
            ConnectionState::Resetting { attempts } => attempts,
            _ => 0,
        };
        if attempts >= MAX_RESET_ATTEMPTS {
            self.state = ConnectionState::Failed;
            return Outbound::Nothing;
        }
        self.state = ConnectionState::Resetting {
            attempts: attempts.saturating_add(1),
        };
        self.next_tx_frame = 0;
        self.next_rx_frame = 0;
        self.in_flight.clear();
        self.ack_pending = false;
        self.nak_pending = false;
        self.fault = None;
        Outbound::Send(AshFrame::Rst)
    }

    /// Queues a payload and returns the data frame to send.
    ///
    /// # Errors
    ///
    /// [`AshError::NotConnected`] before the handshake completes -- sending
    /// data to an NCP that has not answered a reset produces no reply and no
    /// diagnosis, so refusing says which step was skipped -- and
    /// [`AshError::WindowFull`] when seven frames are already outstanding, and
    /// [`AshError::TooLong`] for a payload above [`MAX_DATA_FIELD_LEN`].
    pub fn send_data(&mut self, payload: Vec<u8>) -> Result<AshFrame, AshError> {
        if !self.is_connected() {
            return Err(AshError::NotConnected);
        }
        // Checked before anything changes: a frame that can't be encoded
        // must not take a frame number or a place in the window.
        if payload.len() > MAX_DATA_FIELD_LEN {
            return Err(AshError::TooLong {
                length: payload.len(),
                maximum: MAX_DATA_FIELD_LEN,
            });
        }
        if self.in_flight.len() >= MAX_WINDOW {
            return Err(AshError::WindowFull {
                outstanding: self.in_flight.len(),
                limit: MAX_WINDOW,
            });
        }
        let frame_num = self.next_tx_frame;
        self.next_tx_frame = next_sequence(frame_num);
        self.in_flight.push(InFlight {
            frame_num,
            payload: payload.clone(),
            sends: 1,
        });
        self.ack_pending = false;
        Ok(AshFrame::Data {
            frame_num,
            ack_num: self.next_rx_frame,
            retransmit: false,
            payload,
        })
    }

    /// What a received frame means, and what to send back.
    ///
    /// Returns the payload of a data frame when one arrived, alongside whatever
    /// the caller should write. Both, because a data frame simultaneously
    /// delivers a payload and obliges an acknowledgement, and returning only
    /// one of those invites forgetting the other.
    pub fn on_frame(&mut self, frame: &AshFrame) -> (Option<Vec<u8>>, Outbound) {
        match frame {
            AshFrame::RstAck {
                version,
                reset_code,
            } => {
                self.on_reset_ack(*version, *reset_code);
                (None, Outbound::Nothing)
            }
            AshFrame::Error {
                version,
                error_code,
            } => {
                self.on_error(*version, *error_code);
                (None, Outbound::Nothing)
            }
            AshFrame::Ack { ack_num, .. } => {
                self.retire_acknowledged(*ack_num);
                (None, Outbound::Nothing)
            }
            AshFrame::Nak { ack_num, .. } => {
                self.retire_acknowledged(*ack_num);
                (None, self.retransmit_oldest())
            }
            AshFrame::Rst => {
                // The host sends these; an NCP does not. Ignored rather than
                // treated as an error, because a loopback or an echoing
                // adapter can produce one and it means nothing.
                (None, Outbound::Nothing)
            }
            AshFrame::Data {
                frame_num,
                ack_num,
                payload,
                ..
            } => {
                self.retire_acknowledged(*ack_num);

                if *frame_num == self.next_rx_frame {
                    self.next_rx_frame = next_sequence(*frame_num);
                    self.nak_pending = false;
                    let ack = AshFrame::Ack {
                        ack_num: self.next_rx_frame,
                        not_ready: false,
                    };
                    (Some(payload.clone()), Outbound::Send(ack))
                } else {
                    // Either a duplicate the NCP resent because our ack was
                    // lost, or a genuine gap. Both are answered by
                    // re-acknowledging what we do have: a duplicate must not
                    // be delivered twice, and a gap must not be filled by
                    // accepting a frame out of order.
                    tracing::debug!(
                        received = frame_num,
                        expected = self.next_rx_frame,
                        "out-of-sequence ASH data frame"
                    );
                    let ack = AshFrame::Ack {
                        ack_num: self.next_rx_frame,
                        not_ready: false,
                    };
                    (None, Outbound::Send(ack))
                }
            }
        }
    }

    /// An RSTACK, as zigbee-herdsman's `ash.ts` `receiveFrame` takes it. While resetting it
    /// completes the handshake, if it speaks ASH version 2 (another version fails the link) and
    /// answers the host's RST (`RESET_SOFTWARE`; another reset code is ignored). Once connected
    /// the NCP reset on its own and has forgotten everything: the link fails.
    fn on_reset_ack(&mut self, version: u8, code: u8) {
        match self.state {
            ConnectionState::Resetting { .. } if version != ASH_VERSION => {
                self.fail(AshError::UnsupportedVersion { version });
            }
            ConnectionState::Resetting { .. } if code != RESET_SOFTWARE => {
                tracing::debug!(
                    reason = failed_code(code),
                    "RSTACK of another reset, ignored"
                );
            }
            ConnectionState::Resetting { .. } => {
                self.state = ConnectionState::Connected;
                self.next_tx_frame = 0;
                self.next_rx_frame = 0;
                self.in_flight.clear();
                self.ack_pending = false;
                self.nak_pending = false;
                tracing::debug!(ash_version = version, "NCP reset and ready");
            }
            ConnectionState::Connected => self.fail(AshError::NcpReset { version, code }),
            // nobody asked, and nobody listens
            ConnectionState::Disconnected | ConnectionState::Failed => {
                tracing::debug!(
                    reason = failed_code(code),
                    "RSTACK while not connected, ignored"
                );
            }
        }
    }

    /// An ERROR frame: once connected the NCP needs a reset before it does anything else. While
    /// resetting zigbee-herdsman only logs it, and the reset goes on.
    fn on_error(&mut self, version: u8, code: u8) {
        if self.is_connected() {
            self.fail(AshError::NcpError { version, code });
        } else {
            tracing::error!(
                "Received ERROR from adapter while connecting, with code={}.",
                failed_code(code)
            );
        }
    }

    /// What to send when a received frame failed to decode.
    ///
    /// A NAK for the recoverable cases, so the NCP resends. Anything else is
    /// left alone: `NAKing` a protocol violation asks for the same bad frame
    /// again.
    pub fn on_decode_failure(&mut self, error: &AshError) -> Outbound {
        if error.is_recoverable_by_nak() {
            self.nak_pending = true;
            Outbound::Send(AshFrame::Nak {
                ack_num: self.next_rx_frame,
                not_ready: false,
            })
        } else {
            Outbound::Nothing
        }
    }

    /// Resends the oldest unacknowledged frame, if there is one.
    ///
    /// Called on a NAK and on a timeout. The retransmit bit is set so the NCP
    /// can tell a genuine resend from a new frame that reuses the number after
    /// a wrap.
    pub fn retransmit_oldest(&mut self) -> Outbound {
        let ack_num = self.next_rx_frame;
        let Some(oldest) = self.in_flight.first_mut() else {
            return Outbound::Nothing;
        };
        if oldest.sends >= MAX_RETRANSMITS {
            let fault = AshError::RetransmitsExhausted {
                frame_num: oldest.frame_num,
                sends: oldest.sends,
            };
            self.fail(fault);
            return Outbound::Nothing;
        }
        oldest.sends = oldest.sends.saturating_add(1);
        Outbound::Send(AshFrame::Data {
            frame_num: oldest.frame_num,
            ack_num,
            retransmit: true,
            payload: oldest.payload.clone(),
        })
    }

    /// Drops frames the NCP has acknowledged.
    ///
    /// `ack_num` is the next frame the NCP expects, so every frame before it is
    /// acknowledged.
    ///
    /// Done positionally rather than with modular arithmetic. The queue is
    /// ordered oldest-first, so "everything before `ack_num`" is "everything
    /// ahead of the entry numbered `ack_num`" -- which needs no reasoning about
    /// the wrap and cannot be off by a window. A comparison on the numbers
    /// themselves has to decide whether `ack_num` 0 is before or after frame 7,
    /// and both answers are right in different situations.
    ///
    /// `ack_num` not being present means every outstanding frame is behind it,
    /// so the queue drains.
    fn retire_acknowledged(&mut self, ack_num: u8) {
        let cut = self
            .in_flight
            .iter()
            .position(|frame| frame.frame_num == ack_num)
            .unwrap_or(self.in_flight.len());
        self.in_flight.drain(..cut);
    }
}

#[cfg(test)]
mod tests;
