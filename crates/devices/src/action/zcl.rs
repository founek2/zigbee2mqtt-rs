//! Requests to one cluster of the device: [`ZclAction`], its options and answers.

use serde_json::{Map, Value as Json};

use super::{CommandKey, CommandPayload, ZclCommand};
use crate::Payload;
use anyhow::Result;
use model::database::BindTarget;
use protocol::zcl::specific::ClusterCommand;
use protocol::zcl::{Clusters, Selector, SendPolicy};

/// herdsman's options of a ZCL request (`endpoint.read(.., options)`, ..) that a [`ZclAction`]
/// doesn't carry itself; [`Action::WithOptions`] attaches them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ZclOptions {
    /// `{profileId}` (`None`: Home Automation)
    pub profile: Option<u16>,
    /// `{sendPolicy}` (`None`: herdsman's default for the command)
    pub send_policy: Option<SendPolicy>,
    /// `{disableRecovery}`
    pub disable_recovery: bool,
    /// `{srcEndpoint}`: the coordinator endpoint it is sent from (`None`: endpoint 1)
    pub src_endpoint: Option<u8>,
    /// `{manufacturerCode: null}`: sent without a manufacturer code, the cluster's included
    pub no_manufacturer_code: bool,
    /// `{timeout}` in milliseconds: how long the response is waited for (`None`: herdsman's
    /// 10 s)
    pub timeout_ms: Option<u32>,
    /// `{disableDefaultResponse: false}` of a read or write: the frame asks for a default
    /// response (herdsman's default for them asks for none)
    pub default_response: bool,
    /// `{writeUndiv: true}` of a write: a Write Attributes Undivided, whose response herdsman
    /// doesn't wait for
    pub write_undivided: bool,
    /// `{transactionSequenceNumber}`: the frame's sequence number (`None`: a new one)
    pub tsn: Option<u8>,
    /// `{reservedBits}`: the frame control's reserved bits (0 to 7; Livolo sets 3)
    pub reserved_bits: u8,
    /// `{direction}`: `Some(true)` server to client (`None`: the request's own direction)
    pub server_to_client: Option<bool>,
}

impl ZclOptions {
    /// `{profileId}` alone.
    pub fn profile(profile: u16) -> Self {
        Self {
            profile: Some(profile),
            ..Self::default()
        }
    }

    /// `{sendPolicy}` alone.
    pub fn send_policy(policy: SendPolicy) -> Self {
        Self {
            send_policy: Some(policy),
            ..Self::default()
        }
    }
}

/// A request addressed to one cluster of the device. `endpoint: None` picks the first endpoint
/// implementing the cluster.
#[derive(Debug, Clone, PartialEq)]
pub enum ZclAction {
    Command(ZclCommand),
    Read {
        endpoint: Option<u8>,
        cluster: String,
        attributes: Vec<String>,
        manufacturer_code: Option<u16>,
        /// `{disableResponse}`: the read is sent, its response not waited for (nothing read)
        disable_response: bool,
    },
    Write {
        endpoint: Option<u8>,
        cluster: String,
        /// `(attribute name or id, explicit data type, value)`
        attributes: Vec<(String, Option<u8>, Json)>,
        manufacturer_code: Option<u16>,
        /// herdsman `disableResponse`: a Write (not a Write No Response, which herdsman never
        /// sends) whose write response isn't waited for or checked.
        disable_response: bool,
    },
    /// herdsman `endpoint.writeStructured(cluster, records, options)`: a Write Attributes
    /// Structured, whose response is waited for but not checked (herdsman doesn't check it
    /// yet). Its manufacturer code is the one given, else the cluster's. Groups skip it.
    WriteStructured {
        endpoint: Option<u8>,
        cluster: String,
        records: Vec<StructuredRecord>,
        manufacturer_code: Option<u16>,
        /// herdsman `disableResponse`: not waited for
        disable_response: bool,
    },
    /// herdsman `endpoint.report(cluster, attributes, options)`: a Report Attributes command
    /// to the device, the attributes as a [`Self::Write`]'s (Shelly's BLU TRV gets the room
    /// temperature as the report of a bound sensor). Groups skip it.
    Report {
        endpoint: Option<u8>,
        cluster: String,
        /// `(attribute name or id, explicit data type, value)`
        attributes: Vec<(String, Option<u8>, Json)>,
        manufacturer_code: Option<u16>,
        /// herdsman `{direction: Zcl.Direction.SERVER_TO_CLIENT}`: sent as a server reporting
        /// to a client (herdsman's default is client to server)
        server_to_client: bool,
        /// herdsman `disableResponse`: not waited for
        disable_response: bool,
    },
    /// herdsman `endpoint.bind(cluster, target)`, recorded in the database.
    Bind {
        endpoint: Option<u8>,
        cluster: String,
        /// Where it binds to; `None`: the coordinator endpoint (herdsman `coordinatorEndpoint`).
        to: Option<BindTarget>,
    },
    /// herdsman `endpoint.unbind(cluster, target)`: skipped when the database records no
    /// binding of the cluster to the target ("no bind present, skipping").
    Unbind {
        endpoint: Option<u8>,
        cluster: String,
        /// What it unbinds from; `None`: the coordinator endpoint (herdsman `coordinatorEndpoint`).
        to: Option<BindTarget>,
    },
    /// herdsman `endpoint.configureReporting(cluster, items, {manufacturerCode})`: one frame
    /// for all the items, recorded in the database.
    ConfigureReporting {
        endpoint: Option<u8>,
        cluster: String,
        items: Vec<ReportingItem>,
        manufacturer_code: Option<u16>,
    },
    /// herdsman `endpoint.readReportingConfig(cluster, [{attribute}, ..])`: reads how the
    /// device reports the attributes; what it answers is recorded in the database, as the
    /// `device/reporting/read` request does. Groups skip it.
    ReadReportingConfig {
        endpoint: Option<u8>,
        cluster: String,
        attributes: Vec<String>,
    },
    /// herdsman `endpoint.saveClusterAttributeKeyValue`: stores attribute values in the
    /// database cache without talking to the device (e.g. fixed divisors).
    SaveAttributes {
        endpoint: Option<u8>,
        cluster: String,
        data: Payload,
    },
    /// herdsman `endpoint.zclCommandBroadcast(endpoint, address, cluster, command, payload,
    /// options)`: `command` to every device behind the broadcast `address` that has the cluster
    /// on `endpoint` (0xff: on any). The command's own endpoint is the source endpoint. Groups
    /// skip it.
    Broadcast {
        command: ZclCommand,
        address: u16,
        endpoint: u8,
    },
    /// An answer to the device, sent server to client and not waited for: herdsman
    /// `endpoint.commandResponse(..)` / `endpoint.defaultResponse(..)` (responders answering a
    /// command, `tz.arm_mode`). Groups skip it.
    Response {
        endpoint: Option<u8>,
        cluster: String,
        answer: Answer,
    },
}

/// One record of a [`ZclAction::WriteStructured`] (herdsman's `{attrId, selector, dataType,
/// elementData}`).
#[derive(Debug, Clone, PartialEq)]
pub struct StructuredRecord {
    /// The attribute's name or ID
    pub attribute: String,
    /// `None`: herdsman's `selector: null`, which writes no selector
    pub selector: Option<Selector>,
    /// `None`: herdsman's `undefined` (type 0, the value's bytes as they are)
    pub data_type: Option<u8>,
    pub value: Json,
}

/// One attribute of a [`ZclAction::ConfigureReporting`] (herdsman's `ConfigureReportingItem`).
#[derive(Debug, Clone, PartialEq)]
pub struct ReportingItem {
    pub attribute: String,
    /// `minimumReportInterval`
    pub min: u16,
    /// `maximumReportInterval` (0xffff disables reporting)
    pub max: u16,
    /// `reportableChange`
    pub change: Json,
    /// herdsman's attribute `{ID, type}`: the data type sent instead of the cluster's
    /// (Heiman reports a float attribute as `UINT16`).
    pub data_type: Option<u8>,
}

impl ReportingItem {
    pub fn new(attribute: impl Into<String>, min: u16, max: u16, change: Json) -> Self {
        Self {
            attribute: attribute.into(),
            min,
            max,
            change,
            data_type: None,
        }
    }
}

/// What a [`ZclAction::Response`] sends.
#[derive(Debug, Clone, PartialEq)]
pub enum Answer {
    /// herdsman `commandResponse(cluster, command, payload, {}, tsn)`: a response command of
    /// the cluster's `commandsResponse` (a custom cluster's included) by name or ID, with its
    /// parameters or its encoded payload, and the transaction sequence number of the command it
    /// answers (`None`: a new one). It carries the cluster's manufacturer code.
    Command {
        command: CommandKey,
        payload: CommandPayload,
        tsn: Option<u8>,
    },
    /// herdsman `defaultResponse(command, status, cluster, tsn)`.
    Default { command: u8, status: u8, tsn: u8 },
    /// herdsman `readResponse(cluster, tsn, attributes, options)`: the attributes as a
    /// [`ZclAction::Write`]'s (an attribute given by number without a type is herdsman's
    /// `undefined`), sent server to client with the manufacturer code given, else the
    /// cluster's (Livolo answers its devices' pairing frames so).
    ReadResponse {
        tsn: u8,
        attributes: Vec<(String, Option<u8>, Json)>,
        manufacturer_code: Option<u16>,
    },
}

impl Answer {
    /// The response command `command` with the encoded `payload`, answering `tsn`.
    pub fn command(command: u8, payload: Vec<u8>, tsn: Option<u8>) -> Self {
        Self::Command {
            command: CommandKey::Id(command),
            payload: CommandPayload::Bytes(payload),
            tsn,
        }
    }
}

/// The ID and the encoded payload of the response command `command` of the cluster
/// `cluster_name` (`cluster_id`) with `clusters` (herdsman `getClusterCommandResponse` and
/// `Zcl.Frame.create(..)`). One given by ID with its bytes needs no definition.
pub fn encode_response(
    clusters: &Clusters<'_>,
    cluster_name: &str,
    cluster_id: u16,
    command: &CommandKey,
    payload: &CommandPayload,
) -> Result<(u8, Vec<u8>)> {
    if let (CommandKey::Id(id), CommandPayload::Bytes(bytes)) = (command, payload) {
        return Ok((*id, bytes.clone()));
    }
    let def = clusters.find_command_response(cluster_name, cluster_id, &command.to_json())?;
    let payload = match payload {
        CommandPayload::Bytes(bytes) => bytes.clone(),
        CommandPayload::Params(params) => def.encode(params)?,
    };
    Ok((def.id, payload))
}

/// Builders: `ZclAction::read("genBasic", ["modelId"]).manufacturer(0x115f).endpoint(1)`.
impl ZclAction {
    /// `endpoint.read(cluster, attributes)` (names or numeric ids).
    pub fn read<A: Into<String>>(
        cluster: impl Into<String>,
        attributes: impl IntoIterator<Item = A>,
    ) -> Self {
        Self::Read {
            endpoint: None,
            cluster: cluster.into(),
            attributes: attributes.into_iter().map(Into::into).collect(),
            manufacturer_code: None,
            disable_response: false,
        }
    }

    /// `endpoint.configureReporting(cluster, [item])`
    pub fn configure_reporting(cluster: impl Into<String>, item: ReportingItem) -> Self {
        Self::ConfigureReporting {
            endpoint: None,
            cluster: cluster.into(),
            items: vec![item],
            manufacturer_code: None,
        }
    }

    /// `endpoint.write(cluster, {attribute: {value, type}})`: `(attribute, explicit data type,
    /// value)`; without a data type it comes from the cluster definition.
    pub fn write(cluster: impl Into<String>, attributes: Vec<(String, Option<u8>, Json)>) -> Self {
        Self::Write {
            endpoint: None,
            cluster: cluster.into(),
            attributes,
            manufacturer_code: None,
            disable_response: false,
        }
    }

    /// `endpoint.command(cluster, name, parameters)` for a command of herdsman's cluster table
    /// (`zcl::specific`): `ZclAction::cluster_command(&gen_on_off::Toggle)`.
    pub fn cluster_command<C: ClusterCommand>(command: &C) -> Self {
        Self::Command(ZclCommand::cluster_command(command))
    }

    /// `endpoint.command(cluster, command, payload)`: a cluster specific command with its
    /// payload already encoded (clusters herdsman's table doesn't know).
    pub fn command(cluster: impl Into<String>, command: u8, payload: Vec<u8>) -> Self {
        Self::Command(ZclCommand::new(cluster, command, payload))
    }

    /// `endpoint.command(cluster, command, payload)` by name, its parameters encoded when it is
    /// sent (with the device's custom clusters).
    pub fn named_command(cluster: impl Into<String>, command: &str, params: Json) -> Self {
        let params = match params {
            Json::Object(p) => p,
            _ => Map::new(),
        };
        Self::Command(ZclCommand::named(
            cluster,
            CommandKey::Name(command.into()),
            params,
        ))
    }

    /// Sends to this endpoint (`None`: the first endpoint with the cluster).
    #[must_use]
    pub fn endpoint(mut self, ep: impl Into<Option<u8>>) -> Self {
        *self.endpoint_mut() = ep.into();
        self
    }

    /// The endpoint the action is sent to (`None`: the first endpoint with the cluster).
    fn endpoint_mut(&mut self) -> &mut Option<u8> {
        match self {
            Self::Command(ZclCommand { endpoint, .. })
            | Self::Broadcast {
                command: ZclCommand { endpoint, .. },
                ..
            }
            | Self::Read { endpoint, .. }
            | Self::Write { endpoint, .. }
            | Self::WriteStructured { endpoint, .. }
            | Self::Report { endpoint, .. }
            | Self::Bind { endpoint, .. }
            | Self::Unbind { endpoint, .. }
            | Self::ConfigureReporting { endpoint, .. }
            | Self::ReadReportingConfig { endpoint, .. }
            | Self::SaveAttributes { endpoint, .. }
            | Self::Response { endpoint, .. } => endpoint,
        }
    }

    /// `{manufacturerCode}` of a read / write / command / configure reporting.
    #[must_use]
    pub fn manufacturer(mut self, code: impl Into<Option<u16>>) -> Self {
        let code = code.into();
        if let Self::Command(ZclCommand {
            manufacturer_code, ..
        })
        | Self::Read {
            manufacturer_code, ..
        }
        | Self::Write {
            manufacturer_code, ..
        }
        | Self::WriteStructured {
            manufacturer_code, ..
        }
        | Self::Report {
            manufacturer_code, ..
        }
        | Self::ConfigureReporting {
            manufacturer_code, ..
        } = &mut self
        {
            *manufacturer_code = code;
        }
        self
    }

    /// herdsman's `{disableDefaultResponse: true}` of a command (see
    /// [`ZclCommand::disable_default_response`]). Reads, writes and the other global commands
    /// are sent with the flag set anyway (herdsman's default for them), so it changes nothing
    /// there; their `{disableDefaultResponse: false}` is [`ZclOptions::default_response`].
    #[must_use]
    pub fn disable_default_response(mut self, disable: bool) -> Self {
        if let Self::Command(c) = &mut self {
            c.disable_default_response |= disable;
        }
        self
    }

    /// herdsman's `{disableResponse}` of a write, report or command: sent without waiting for
    /// its response.
    #[must_use]
    pub fn disable_response(mut self, disable: bool) -> Self {
        if let Self::Command(ZclCommand {
            disable_response, ..
        })
        | Self::Read {
            disable_response, ..
        }
        | Self::Write {
            disable_response, ..
        }
        | Self::Report {
            disable_response, ..
        }
        | Self::WriteStructured {
            disable_response, ..
        } = &mut self
        {
            *disable_response = disable;
        }
        self
    }
}

impl ZclAction {
    pub fn with_default_endpoint(mut self, ep: u8) -> ZclAction {
        self.endpoint_mut().get_or_insert(ep);
        self
    }
}

impl ZclAction {
    /// The cluster (name or number) and the explicit endpoint the action targets.
    pub fn target(&self) -> (&str, Option<u8>) {
        match self {
            Self::Command(ZclCommand {
                cluster, endpoint, ..
            })
            | Self::Broadcast {
                command: ZclCommand {
                    cluster, endpoint, ..
                },
                ..
            }
            | Self::Read {
                cluster, endpoint, ..
            }
            | Self::Write {
                cluster, endpoint, ..
            }
            | Self::WriteStructured {
                cluster, endpoint, ..
            }
            | Self::Report {
                cluster, endpoint, ..
            }
            | Self::ReadReportingConfig {
                cluster, endpoint, ..
            }
            | Self::Bind {
                cluster, endpoint, ..
            }
            | Self::Unbind {
                cluster, endpoint, ..
            }
            | Self::ConfigureReporting {
                cluster, endpoint, ..
            }
            | Self::SaveAttributes {
                cluster, endpoint, ..
            }
            | Self::Response {
                cluster, endpoint, ..
            } => (cluster, *endpoint),
        }
    }
}
