//! The messages `fromZigbee` converters get: [`ZclMessage`] and its [`MessageType`].

use super::Payload;
use anyhow::Result;
use serde_json::Value as Json;

/// The type of a message handed to `fromZigbee` converters (herdsman `msg.type`).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum MessageType {
    /// `attributeReport`
    AttributeReport,
    /// `readResponse`
    ReadResponse,
    /// `command<Name>`: a cluster specific command, by herdsman name (`on`,
    /// `statusChangeNotification`, `mcuSyncTime`, ...) or by id when unknown (`command17`).
    Command(String),
    /// `raw`: a cluster command herdsman cannot parse; the frame is [`ZclMessage::frame`]
    /// (scripts see it as `msg.data.raw`).
    Raw,
    /// `write`: the device writes attributes of the coordinator (scene buttons of Müller Licht /
    /// Paulmann remotes); the data are the written attributes, as in a report.
    Write,
    /// `read`: the device reads attributes of the coordinator, after zigbee-herdsman answered
    /// it. herdsman's data is the list of attribute names (the ID of an unknown one); here
    /// they are the keys of `data`, with `null` values (`"localTime" in msg.data` works as on
    /// the array, an index doesn't).
    Read,
}

impl MessageType {
    pub fn command(name: impl Into<String>) -> Self {
        Self::Command(name.into())
    }

    /// The command name of a `command<Name>` message.
    pub fn command_name(&self) -> Option<&str> {
        match self {
            Self::Command(name) => Some(name),
            _ => None,
        }
    }

    /// Attribute values (report or read response), cached in the database.
    pub fn is_attribute_data(&self) -> bool {
        matches!(self, Self::AttributeReport | Self::ReadResponse)
    }
}

/// `attributeReport` and `readResponse`, the types of most attribute converters.
pub const REPORT: [MessageType; 2] = [MessageType::AttributeReport, MessageType::ReadResponse];

/// `command<Name>` types for the given command names.
pub fn command_types<const N: usize>(names: [&str; N]) -> [MessageType; N] {
    names.map(MessageType::command)
}

impl std::fmt::Display for MessageType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::AttributeReport => f.write_str("attributeReport"),
            Self::ReadResponse => f.write_str("readResponse"),
            Self::Command(name) => write!(f, "command{}", model::util::capitalize(name)),
            Self::Raw => f.write_str("raw"),
            Self::Read => f.write_str("read"),
            Self::Write => f.write_str("write"),
        }
    }
}

/// Error for a string that is not a herdsman message type.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error(
    "invalid message type '{0}' (attributeReport, readResponse, raw, write, read or command<Name>)"
)]
pub struct InvalidMessageType(String);

impl std::str::FromStr for MessageType {
    type Err = InvalidMessageType;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "attributeReport" => Ok(Self::AttributeReport),
            "readResponse" => Ok(Self::ReadResponse),
            "raw" => Ok(Self::Raw),
            "write" => Ok(Self::Write),
            "read" => Ok(Self::Read),
            _ => match s.strip_prefix("command") {
                Some(name) if !name.is_empty() => {
                    let mut c = name.chars();
                    let first = c.next().expect("not empty");
                    Ok(Self::Command(
                        first.to_lowercase().collect::<String>() + c.as_str(),
                    ))
                }
                _ => Err(InvalidMessageType(s.to_string())),
            },
        }
    }
}

/// A decoded ZCL message, shaped like zigbee-herdsman's message passed to `fromZigbee`.
#[derive(Debug, Clone)]
pub struct ZclMessage {
    /// Cluster name, e.g. `genOnOff`.
    pub cluster: String,
    pub msg_type: MessageType,
    pub endpoint: u8,
    pub data: Payload,
    pub linkquality: u8,
    /// ZCL transaction sequence number (`msg.meta.zclTransactionSequenceNumber`)
    pub tsn: u8,
    /// The whole ZCL frame (herdsman `msg.meta.rawData`, and the `msg.data` buffer of
    /// [`MessageType::Raw`] messages).
    pub raw: Vec<u8>,
    /// The APS group the frame was sent to, 0 for none (herdsman `msg.groupID`).
    pub group_id: u16,
}

impl ZclMessage {
    /// The whole ZCL frame, `None` when the message was not received as a frame.
    pub fn frame(&self) -> Option<&[u8]> {
        (!self.raw.is_empty()).then_some(self.raw.as_slice())
    }

    /// The data as zigbee2mqtt logs it (`Received Zigbee message ..., data '..'`): the frame
    /// buffer of a [`MessageType::Raw`] message, else the payload.
    pub fn logged_data(&self) -> String {
        if self.msg_type == MessageType::Raw {
            serde_json::json!({"data": self.raw, "type": "Buffer"}).to_string()
        } else {
            protocol::js::stable_stringify(&Json::Object(self.data.clone()))
        }
    }
}
