//! ASH-layer failures.

/// What can go wrong framing or unframing ASH.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum AshError {
    /// The frame's CRC did not match its contents.
    ///
    /// Almost always line noise or a baud-rate mismatch rather than a protocol
    /// error, which is why it is distinguished from a malformed frame: the
    /// recovery is to NAK and let the NCP resend, not to give up.
    #[error("ASH CRC mismatch: computed {computed:#06x}, frame carried {carried:#06x}")]
    BadCrc {
        /// What the receiver computed.
        computed: u16,
        /// What the frame claimed.
        carried: u16,
    },

    /// The frame was shorter than its type permits.
    #[error("ASH frame is {length} bytes, shorter than the minimum {minimum}")]
    TooShort {
        /// The length seen.
        length: usize,
        /// The minimum for this frame type.
        minimum: usize,
    },

    /// The frame was longer than ASH permits.
    #[error("ASH frame is {length} bytes, longer than the maximum {maximum}")]
    TooLong {
        /// The length seen.
        length: usize,
        /// The protocol maximum.
        maximum: usize,
    },

    /// The control byte matched no frame type, or matched one whose fixed
    /// length disagrees with the frame.
    #[error("ASH control byte {control:#04x} is not a valid frame of {length} bytes")]
    InvalidControl {
        /// The control byte.
        control: u8,
        /// The frame length it arrived with.
        length: usize,
    },

    /// The NCP sent `CANCEL`, abandoning the frame in progress.
    ///
    /// Normal during startup: the NCP cancels partial output when it resets.
    #[error("the NCP cancelled the frame in progress")]
    Cancelled,

    /// The NCP sent `SUBSTITUTE`, marking the frame as corrupt in transit.
    #[error("the NCP reported a corrupted frame")]
    Substituted,

    /// The NCP sent an ERROR frame once connected: it needs a reset. In zigbee-herdsman's words
    /// (`ash.ts`), with the code's `NcpFailedCode` name.
    #[error("Received ERROR from adapter, with code={}.", failed_code(*code))]
    NcpError {
        /// ASH protocol version the NCP reported.
        version: u8,
        /// The error code.
        code: u8,
    },

    /// The NCP reset on its own once connected (it sent an RSTACK nobody asked for). Every
    /// pending command is lost, and so is the negotiated version and the network state. In
    /// zigbee-herdsman's words (`ash.ts`), with the reset code's `NcpFailedCode` name.
    #[error("Received unexpected reset from adapter, with reason={}.", failed_code(*code))]
    NcpReset {
        /// ASH protocol version the NCP reported.
        version: u8,
        /// The reset code.
        code: u8,
    },

    /// The NCP answered a reset with an ASH version other than 2 (zigbee-herdsman's
    /// `ASH_ERROR_VERSION`).
    #[error("the NCP speaks ASH version {version}, this host speaks version 2")]
    UnsupportedVersion {
        /// The version the NCP reported.
        version: u8,
    },

    /// The NCP rejected (`NAKed`) a data frame each time it was sent.
    #[error("the NCP rejected frame {frame_num} {sends} times")]
    RetransmitsExhausted {
        /// The frame's number.
        frame_num: u8,
        /// How many times it was sent.
        sends: u8,
    },

    /// The reset handshake did not complete.
    #[error("the NCP did not answer a reset within the allowed attempts")]
    ResetFailed,

    /// A data frame arrived with a frame number that is not the next expected.
    ///
    /// Reported rather than silently accepted: out-of-order delivery means a
    /// frame was lost, and the NCP must be `NAKed` so it resends.
    #[error("ASH frame number {received} arrived while expecting {expected}")]
    OutOfSequence {
        /// The number that arrived.
        received: u8,
        /// The number expected.
        expected: u8,
    },

    /// The host is not connected to an NCP.
    #[error("ASH is not connected")]
    NotConnected,

    /// No frame arrived within the timeout.
    #[error("ASH timed out waiting for the NCP")]
    Timeout,

    /// The send window is full; wait for an acknowledgement.
    ///
    /// The window is bounded at seven, one short of the sequence space,
    /// because with all eight outstanding an acknowledgement is ambiguous: a
    /// three-bit `ack_num` of 0 would mean both "none acknowledged" and "all
    /// eight acknowledged", and there is no way to tell which.
    #[error("the ASH send window is full ({outstanding} of {limit} frames unacknowledged)")]
    WindowFull {
        /// How many frames are awaiting acknowledgement.
        outstanding: usize,
        /// The window size.
        limit: usize,
    },
}

impl AshError {
    /// Whether the right response is to ask the NCP to resend.
    ///
    /// A bad CRC or a corrupted frame is recoverable by NAK. A protocol
    /// violation is not, and `NAKing` one would loop.
    pub const fn is_recoverable_by_nak(&self) -> bool {
        matches!(self, Self::BadCrc { .. } | Self::Substituted)
    }

    /// Whether the link is gone until the NCP is reset and set up again: zigbee-herdsman's
    /// `hostDisconnect` / `ncpDisconnect`. A frame that didn't decode or encode is not.
    pub const fn needs_reset(&self) -> bool {
        matches!(
            self,
            Self::NcpError { .. }
                | Self::NcpReset { .. }
                | Self::UnsupportedVersion { .. }
                | Self::RetransmitsExhausted { .. }
                | Self::ResetFailed
                | Self::NotConnected
                | Self::Timeout
                | Self::WindowFull { .. }
        )
    }
}

/// The name of an `NcpFailedCode` (the reset or error code of an RSTACK or ERROR frame), as
/// zigbee-herdsman's `enums.ts` names it; the code in hex for one it doesn't know.
pub fn failed_code(code: u8) -> String {
    let name = match code {
        0x00 => "RESET_UNKNOWN_REASON",
        0x01 => "RESET_EXTERNAL",
        0x02 => "RESET_POWERON",
        0x03 => "RESET_WATCHDOG",
        0x06 => "RESET_ASSERT",
        0x09 => "RESET_BOOTLOADER",
        0x0b => "RESET_SOFTWARE",
        0x51 => "ERROR_EXCEEDED_MAXIMUM_ACK_TIMEOUT_COUNT",
        0x80 => "CHIP_SPECIFIC_ERROR_RESET_CODE",
        _ => return format!("{code:#04x}"),
    };
    name.to_owned()
}

/// The reset code of the RSTACK that answers the host's RST (`NcpFailedCode.RESET_SOFTWARE`).
pub const RESET_SOFTWARE: u8 = 0x0b;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn faults_are_worded_as_zigbee_herdsman_logs_them() {
        let reset = AshError::NcpReset {
            version: 2,
            code: 0x03,
        };
        assert_eq!(
            reset.to_string(),
            "Received unexpected reset from adapter, with reason=RESET_WATCHDOG."
        );
        let error = AshError::NcpError {
            version: 2,
            code: 0x51,
        };
        assert_eq!(
            error.to_string(),
            "Received ERROR from adapter, with code=ERROR_EXCEEDED_MAXIMUM_ACK_TIMEOUT_COUNT."
        );
        assert_eq!(failed_code(0x42), "0x42");
    }

    #[test]
    fn only_a_lost_link_needs_a_reset() {
        assert!(
            AshError::NcpReset {
                version: 2,
                code: 3
            }
            .needs_reset()
        );
        assert!(AshError::UnsupportedVersion { version: 3 }.needs_reset());
        assert!(
            !AshError::BadCrc {
                computed: 1,
                carried: 2
            }
            .needs_reset()
        );
        assert!(
            !AshError::TooLong {
                length: 300,
                maximum: 128
            }
            .needs_reset()
        );
    }
}
