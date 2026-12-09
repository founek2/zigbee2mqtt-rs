//! zigbee-herdsman's `sendPolicy`: what happens to a ZCL request to a device that may be asleep
//! (one with a `pendingRequestTimeout`), and its default by command.

use std::fmt;
use std::str::FromStr;

/// herdsman `SendPolicy` (`endpoint.sendRequest`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SendPolicy {
    /// Sent right away, never queued.
    Immediate,
    /// Queued and sent on the device's next check-in only.
    Bulk,
    /// Sent; queued until the device is awake when that fails. Not merged with others.
    Queue,
    /// Like `Queue`; a queued request of the same command with the same payload is merged
    /// into the new one.
    KeepPayload,
    /// Like `Queue`; the attributes the new request covers are removed from queued requests of
    /// the same command (an emptied one is rejected with `Request superseded`).
    KeepCommand,
    /// Like `KeepCommand`, but a queued request is only rejected as a whole, never split.
    KeepCmdUndiv,
}

impl SendPolicy {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Immediate => "immediate",
            Self::Bulk => "bulk",
            Self::Queue => "queue",
            Self::KeepPayload => "keep-payload",
            Self::KeepCommand => "keep-command",
            Self::KeepCmdUndiv => "keep-cmd-undiv",
        }
    }

    /// herdsman `Request.defaultSendPolicy[frame.command.ID]`: looked up by the command ID
    /// alone, so cluster specific commands get the policy of the global command with their
    /// ID (genOnOff `off` (0) `keep-payload`, `on` (1) `immediate`, `toggle` (2)
    /// `keep-command`); IDs above 22 have none.
    pub fn default_for(command: u8) -> Option<Self> {
        use SendPolicy::{Immediate, KeepCmdUndiv, KeepCommand, KeepPayload};
        Some(match command {
            // read attributes, configure reporting, read reporting configuration, report,
            // discover attributes, read / write structured, discover commands received /
            // generated, discover attributes extended
            0 | 6 | 8 | 10 | 12 | 14 | 15 | 17 | 19 | 21 => KeepPayload,
            // write attributes, write attributes no response
            2 | 5 => KeepCommand,
            // write attributes undivided
            3 => KeepCmdUndiv,
            // the responses, default response
            1 | 4 | 7 | 9 | 11 | 13 | 16 | 18 | 20 | 22 => Immediate,
            _ => return None,
        })
    }
}

impl fmt::Display for SendPolicy {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for SendPolicy {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(match s {
            "immediate" => Self::Immediate,
            "bulk" => Self::Bulk,
            "queue" => Self::Queue,
            "keep-payload" => Self::KeepPayload,
            "keep-command" => Self::KeepCommand,
            "keep-cmd-undiv" => Self::KeepCmdUndiv,
            _ => {
                return Err(format!(
                    "unknown send policy '{s}', use immediate, bulk, queue, keep-payload, keep-command or keep-cmd-undiv"
                ));
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::SendPolicy::{self, *};

    /// zigbee-herdsman `Request.defaultSendPolicy` (`controller/helpers/request.ts`), entry by
    /// entry.
    #[test]
    fn defaults_are_herdsmans_table() {
        let table = [
            KeepPayload,  // 0 read
            Immediate,    // 1 readRsp
            KeepCommand,  // 2 write
            KeepCmdUndiv, // 3 writeUndiv
            Immediate,    // 4 writeRsp
            KeepCommand,  // 5 writeNoRsp
            KeepPayload,  // 6 configReport
            Immediate,    // 7 configReportRsp
            KeepPayload,  // 8 readReportConfig
            Immediate,    // 9 readReportConfigRsp
            KeepPayload,  // 10 report
            Immediate,    // 11 defaultRsp
            KeepPayload,  // 12 discover
            Immediate,    // 13 discoverRsp
            KeepPayload,  // 14 readStructured
            KeepPayload,  // 15 writeStructured
            Immediate,    // 16 writeStructuredRsp
            KeepPayload,  // 17 discoverCommands
            Immediate,    // 18 discoverCommandsRsp
            KeepPayload,  // 19 discoverCommandsGen
            Immediate,    // 20 discoverCommandsGenRsp
            KeepPayload,  // 21 discoverExt
            Immediate,    // 22 discoverExtRsp
        ];
        for (id, policy) in table.into_iter().enumerate() {
            let id = u8::try_from(id).unwrap();
            assert_eq!(SendPolicy::default_for(id), Some(policy), "command {id}");
        }
        assert_eq!(SendPolicy::default_for(23), None);
        assert_eq!(SendPolicy::default_for(0x40), None);
    }

    #[test]
    fn names_round_trip() {
        for p in [
            Immediate,
            Bulk,
            Queue,
            KeepPayload,
            KeepCommand,
            KeepCmdUndiv,
        ] {
            assert_eq!(p.as_str().parse::<SendPolicy>(), Ok(p));
        }
        assert!("keep_payload".parse::<SendPolicy>().is_err());
    }
}
