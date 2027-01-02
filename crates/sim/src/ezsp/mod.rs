//! The EZSP front-end: an EmberZNet NCP over ASH.

mod command;
mod keys;
mod network;
mod rehearsal;
mod send;
mod wire;

use std::collections::BTreeMap;

use tokio::io::{AsyncRead, AsyncWrite};
use zigbee_ash::{Config as AshConfig, Event as AshEvent, Link, LinkEvent, Role};
use zigbee_ezsp::frame::{self, CONTROL_ASYNC_CALLBACK, CONTROL_RESPONSE, Format};
use zigbee_ezsp::ids::{self, tc_decision};
use zigbee_ezsp::types::{InitialSecurityState, StackVersion};
use zigbee_ezsp::{ApsFrame, Callback, Command, ProtocolVersion, Response, RxPacketInfo, Status};
use zigbee_primitives::{Ieee, Key};

use crate::NcpFault;
use crate::mesh::{Addressing, Confirm, Delivery, HostEvent, Mesh, MeshEvent};
use crate::ncp::{Connection, Front, SimError};

/// EZSP_ERROR_INVALID_FRAME_ID
const INVALID_FRAME_ID: u8 = 0x31;

pub(crate) struct EzspFront {
    protocol: u8,
    rehearsal: bool,
    stack_version: StackVersion,
    key_table_size: u16,
    security: Option<InitialSecurityState>,
    pub key_table: BTreeMap<u16, (Ieee, Key)>,
    custom_eui: Option<Ieee>,
    custom_eui_pending: Option<Ieee>,
    pending_frame_counter: Option<u32>,
    /// The NWK frame counter as the stack keeps it in NVM3, in 4096 steps.
    nonce: network::Nonce,
    /// The multicast table: (group, endpoint) by index.
    multicast_table: BTreeMap<u8, (u16, u8)>,
}

/// The EmberZNet version an EZSP protocol version implies.
fn stack_version(protocol: u8) -> StackVersion {
    let (build, major, minor, patch) = match protocol {
        14.. => (75, 8, 0, 2),
        13 => (380, 7, 4, 4),
        // the last EM35x release
        _ => (104, 6, 7, 10),
    };
    StackVersion {
        build,
        major,
        minor,
        patch,
        special: 0,
        kind: 0xAA,
    }
}

impl EzspFront {
    pub fn new(protocol: u8, key_table_size: u16) -> EzspFront {
        EzspFront {
            protocol,
            rehearsal: false,
            stack_version: stack_version(protocol),
            key_table_size,
            security: None,
            key_table: BTreeMap::new(),
            custom_eui: None,
            custom_eui_pending: None,
            pending_frame_counter: None,
            nonce: network::Nonce::Tracks,
            multicast_table: BTreeMap::new(),
        }
    }

    /// The NCP reset (RST): the stack restarts, the stored network stays.
    fn reset(&mut self, mesh: &mut Mesh) {
        mesh.reset();
        self.security = None;
        self.multicast_table.clear();
        if let Some(eui) = self.custom_eui_pending.take() {
            self.custom_eui = Some(eui);
        }
        mesh.ieee_override = self.custom_eui;
    }

    fn set_tc_policy(mesh: &mut Mesh, decision: u8) {
        mesh.allow_joins = decision & tc_decision::ALLOW_JOINS != 0;
        mesh.install_code_only = decision & tc_decision::JOINS_USE_INSTALL_CODE_KEY != 0;
    }

    /// The response to a command frame.
    fn respond(&mut self, mesh: &mut Mesh, frame_id: u16, params: &[u8]) -> Response {
        let v = ProtocolVersion(self.protocol);
        if let Some(response) = self.group_command(mesh, v, frame_id, params) {
            return response;
        }
        match Command::decode(v, frame_id, params) {
            Ok(command) => {
                tracing::trace!(?command, "sim: command");
                self.command(mesh, v, command)
            }
            Err(e) => {
                tracing::debug!(frame_id, error = %e, "sim: invalid command");
                Response::InvalidCommand {
                    reason: INVALID_FRAME_ID,
                }
            }
        }
    }

    /// The callbacks for what the host gets to see.
    fn callbacks(&self, event: HostEvent) -> Vec<Callback> {
        match event {
            HostEvent::Ezsp(callback) => vec![callback],
            HostEvent::Mesh(event) => self.translate(event),
            HostEvent::Znp(_) | HostEvent::Deconz(_) | HostEvent::Ncp(_) => Vec::new(),
        }
    }

    fn translate(&self, event: MeshEvent) -> Vec<Callback> {
        let v = ProtocolVersion(self.protocol);
        match event {
            joined @ MeshEvent::Joined { .. } => joined_callbacks(joined),
            MeshEvent::Denied { nwk, ieee, parent } => vec![Callback::TrustCenterJoin {
                node_id: nwk,
                ieee,
                status: ids::device_update::UNSECURED_JOIN,
                decision: ids::join_decision::DENY_JOIN,
                parent,
            }],
            MeshEvent::Left { nwk, ieee } => vec![Callback::TrustCenterJoin {
                node_id: nwk,
                ieee,
                status: ids::device_update::DEVICE_LEFT,
                decision: ids::join_decision::NO_ACTION,
                parent: 0,
            }],
            MeshEvent::Incoming {
                nwk,
                ieee,
                lqi,
                rssi,
                aps_seq,
                to,
                out,
            } => {
                let (kind, group_id) = match to {
                    Addressing::Unicast => (ids::incoming::UNICAST, 0),
                    // only the groups in the multicast table reach the host
                    Addressing::Group(group) => {
                        if !self.multicast_table.values().any(|(g, _)| *g == group) {
                            return Vec::new();
                        }
                        (ids::incoming::MULTICAST, group)
                    }
                    Addressing::Broadcast(_) => (ids::incoming::BROADCAST, 0),
                };
                vec![Callback::IncomingMessage {
                    kind,
                    aps: ApsFrame {
                        profile_id: out.profile,
                        cluster_id: out.cluster,
                        source_endpoint: out.source_endpoint,
                        destination_endpoint: out.destination_endpoint,
                        options: 0,
                        group_id,
                        sequence: aps_seq,
                    },
                    info: RxPacketInfo {
                        sender: nwk,
                        sender_ieee: v.sl_status().then_some(ieee),
                        binding_index: 0xFF,
                        address_index: 0xFF,
                        last_hop_lqi: lqi,
                        last_hop_rssi: rssi,
                        last_hop_timestamp: 0,
                    },
                    payload: out.payload,
                }]
            }
            MeshEvent::Sent {
                confirm:
                    Confirm::Ezsp {
                        kind,
                        destination,
                        aps,
                        tag,
                    },
                delivery,
            } => vec![Callback::MessageSent {
                status: match delivery {
                    Delivery::Done => Status::ok(v),
                    Delivery::NoAck | Delivery::Expired => Status::delivery_failed(v),
                },
                kind,
                destination,
                aps,
                tag,
            }],
            MeshEvent::Sent { .. } => Vec::new(),
        }
    }
}

fn joined_callbacks(event: MeshEvent) -> Vec<Callback> {
    let MeshEvent::Joined {
        nwk,
        ieee,
        parent,
        end_device,
        key_exchange,
        rejoin,
    } = event
    else {
        return Vec::new();
    };
    let (status, decision) = if rejoin {
        let status = ids::device_update::SECURED_REJOIN;
        (status, ids::join_decision::NO_ACTION)
    } else {
        let status = ids::device_update::UNSECURED_JOIN;
        (status, ids::join_decision::USE_PRECONFIGURED_KEY)
    };
    let mut out = vec![Callback::TrustCenterJoin {
        node_id: nwk,
        ieee,
        status,
        decision,
        parent,
    }];
    if let Some(sleepy) = end_device.filter(|_| parent == 0) {
        out.push(Callback::ChildJoin {
            index: 0,
            joining: true,
            node_id: nwk,
            ieee,
            node_type: if sleepy {
                ids::node_type::SLEEPY_END_DEVICE
            } else {
                ids::node_type::END_DEVICE
            },
        });
    }
    if key_exchange {
        out.push(Callback::ZigbeeKeyEstablishment {
            partner: ieee,
            status: ids::key_status::TC_RESPONDED_TO_KEY_REQUEST,
        });
    }
    out
}

/// Runs `f` on the front-end and its network.
fn with_front<R>(
    connection: &Connection,
    f: impl FnOnce(&mut EzspFront, &mut Mesh) -> R,
) -> Option<R> {
    let mut s = connection.lock();
    let s = &mut *s;
    match &mut s.front {
        Front::Ezsp(front) => Some(f(front, &mut s.mesh)),
        _ => None,
    }
}

/// The answer to a command frame of the host. `extended`: the frame format after the first
/// extended version command.
fn answer(connection: &Connection, data: &[u8], extended: &mut bool) -> Option<Vec<u8>> {
    let format = if *extended {
        Format::Extended
    } else {
        frame::detect_command_format(data)
    };
    let header = frame::parse(data, format).ok()?;
    if format == Format::Extended && header.frame_id == ids::frame::VERSION {
        *extended = true;
    }
    with_front(connection, |front, mesh| {
        if front.rehearsal
            && let Some(reply) = front.rehearsal_response(mesh, header.frame_id, header.params)
        {
            return frame::encode(
                format,
                header.seq,
                CONTROL_RESPONSE,
                header.frame_id,
                &reply,
            );
        }
        let response = front.respond(mesh, header.frame_id, header.params);
        let params = response.encode(ProtocolVersion(front.protocol));
        let id = response.frame_id();
        frame::encode(format, header.seq, CONTROL_RESPONSE, id, &params)
    })
}

/// Serve one host connection over `io` until it ends.
pub(crate) async fn serve<T>(connection: &Connection, io: T) -> Result<(), SimError>
where
    T: AsyncRead + AsyncWrite + Send + 'static,
{
    let (wire, io) = wire::Wire::spawn(io);
    let (link, mut link_events) = Link::spawn(io, Role::Ncp, AshConfig::default());
    let mut extended = false;
    let mut callback_seq: u8 = 0;
    loop {
        let frames: Vec<Vec<u8>> = tokio::select! {
            event = link_events.recv() => match event {
                None => return Err(SimError::closed("link task stopped")),
                Some(LinkEvent::Closed(why)) => return Err(SimError::closed(why)),
                Some(LinkEvent::Ash(AshEvent::Connected { .. })) => {
                    extended = false;
                    with_front(connection, EzspFront::reset);
                    continue;
                }
                Some(LinkEvent::Ash(AshEvent::Down(reason))) => {
                    tracing::debug!(?reason, "sim: link down");
                    continue;
                }
                Some(LinkEvent::Ash(AshEvent::Data(data))) => {
                    answer(connection, &data, &mut extended).into_iter().collect()
                }
            },
            event = connection.next_event() => {
                let event = event?;
                if let HostEvent::Ncp(fault) = event {
                    // the NCP's ASH waits for the host's RST, its stack starts over
                    let _ = link.reset().await;
                    if matches!(fault, NcpFault::Reset(_)) {
                        extended = false;
                        with_front(connection, EzspFront::reset);
                    }
                    wire.fail(fault);
                    continue;
                }
                // before the version command the NCP sends no callbacks
                if !extended {
                    continue;
                }
                let encoded = with_front(connection, |front, _| {
                    let v = ProtocolVersion(front.protocol);
                    let encode = |cb: &Callback| (cb.frame_id(), cb.encode(v));
                    front.callbacks(event).iter().map(encode).collect::<Vec<_>>()
                });
                let control = CONTROL_RESPONSE | CONTROL_ASYNC_CALLBACK;
                let encoded = encoded.into_iter().flatten().map(|(id, params)| {
                    callback_seq = callback_seq.wrapping_add(1);
                    frame::encode(Format::Extended, callback_seq, control, id, &params)
                });
                encoded.collect()
            }
        };
        for bytes in frames {
            if link.send(bytes).await.is_err() {
                return Err(SimError::closed("send failed"));
            }
        }
    }
}
