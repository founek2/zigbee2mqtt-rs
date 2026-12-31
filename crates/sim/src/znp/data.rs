//! Frames to and from the network: AF data requests, raw ZDO frames, and the indications the
//! host gets for what arrives.

use zigbee_primitives::NodeId;
use zigbee_znp::ids::{addr_mode, status};
use zigbee_znp::{IncomingMsg, Indication};

use super::ZnpFront;
use crate::device::Outgoing;
use crate::mesh::{Addressing, Confirm, Delivery, HostEvent, Mesh, MeshEvent};

/// ZDO cluster of a device announce.
const DEVICE_ANNOUNCE: u16 = 0x0013;
/// macChannelAccessFailure: the air is busy.
const CHANNEL_ACCESS_FAILURE: u8 = 0xE1;
/// macTransactionExpired: the sleeping child never polled.
const TRANSACTION_EXPIRED: u8 = 0xF0;

/// An AF data request, without its destination.
pub(super) struct AfData {
    pub source_endpoint: u8,
    pub destination_endpoint: u8,
    pub cluster: u16,
    pub trans_id: u8,
    pub data: Vec<u8>,
}

impl ZnpFront {
    /// `AF_DATA_REQUEST` and `AF_DATA_REQUEST_EXT`.
    pub(super) fn send_af(
        &self,
        mesh: &mut Mesh,
        (mode, destination): (u8, u64),
        af: AfData,
    ) -> u8 {
        let endpoints = mesh.endpoints.iter();
        let mut endpoints = endpoints.filter(|e| e.endpoint == af.source_endpoint);
        let profile = endpoints.next().map(|e| e.profile_id);
        // afStatus_INVALID_PARAMETER without a registered source endpoint
        let Some(profile) = profile.filter(|_| mesh.up) else {
            return if mesh.up { 0x02 } else { status::FAILURE };
        };
        let confirm = Confirm::Znp {
            endpoint: af.source_endpoint,
            trans_id: af.trans_id,
        };
        let out = Outgoing {
            profile,
            cluster: af.cluster,
            source_endpoint: af.source_endpoint,
            destination_endpoint: af.destination_endpoint,
            payload: af.data,
        };
        let short = NodeId::try_from(destination).unwrap_or(0xFFFE);
        match mode {
            addr_mode::GROUP => mesh.groupcast(short, out, confirm),
            addr_mode::IEEE => {
                let nwk = mesh.nwk_of(zigbee_primitives::Ieee(destination));
                // nobody has this address, so an unknown device doesn't acknowledge
                mesh.send(nwk.unwrap_or(0xFFF7), out, confirm);
            }
            _ if mesh.is_busy(short, &out) => {
                let busy = Indication::DataConfirm {
                    status: CHANNEL_ACCESS_FAILURE,
                    endpoint: af.source_endpoint,
                    trans_id: af.trans_id,
                };
                mesh.tell(std::time::Duration::ZERO, HostEvent::Znp(busy));
            }
            _ => mesh.send(short, out, confirm),
        }
        status::SUCCESS
    }

    /// `ZDO_SEND_DATA`; `data` is the request after the sequence number.
    pub(super) fn send_zdo(
        &self,
        mesh: &mut Mesh,
        destination: NodeId,
        tsn: u8,
        cluster: u16,
        data: &[u8],
    ) -> u8 {
        if !mesh.up {
            return status::FAILURE;
        }
        let mut payload = vec![tsn];
        payload.extend_from_slice(data);
        let out = Outgoing {
            profile: 0,
            cluster,
            source_endpoint: 0,
            destination_endpoint: 0,
            payload,
        };
        mesh.send(destination, out, Confirm::None);
        status::SUCCESS
    }

    pub(super) fn translate(&self, event: MeshEvent) -> Vec<Indication> {
        match event {
            MeshEvent::Joined {
                nwk, ieee, parent, ..
            } => vec![Indication::TcDevice { nwk, ieee, parent }],
            MeshEvent::Left { nwk, ieee } => vec![Indication::Leave {
                nwk,
                ieee,
                request: false,
                remove_children: false,
                rejoin: false,
            }],
            incoming @ MeshEvent::Incoming { .. } => self.incoming(incoming),
            MeshEvent::Sent {
                confirm: Confirm::Znp { endpoint, trans_id },
                delivery,
            } => vec![Indication::DataConfirm {
                status: match delivery {
                    Delivery::Done => status::SUCCESS,
                    Delivery::NoAck => status::MAC_NO_ACK,
                    Delivery::Expired => TRANSACTION_EXPIRED,
                },
                endpoint,
                trans_id,
            }],
            // Z-Stack reports no refused join
            MeshEvent::Sent { .. } | MeshEvent::Denied { .. } => Vec::new(),
        }
    }

    fn incoming(&self, event: MeshEvent) -> Vec<Indication> {
        let MeshEvent::Incoming {
            nwk,
            ieee,
            lqi,
            aps_seq,
            to,
            out,
            ..
        } = event
        else {
            return Vec::new();
        };
        let broadcast = matches!(to, Addressing::Broadcast(_));
        if out.profile != 0 || out.destination_endpoint != 0 {
            return vec![Indication::Incoming(Box::new(IncomingMsg {
                group: match to {
                    Addressing::Group(group) => group,
                    _ => 0,
                },
                cluster: out.cluster,
                source: nwk,
                source_ieee: None,
                source_endpoint: out.source_endpoint,
                destination_endpoint: out.destination_endpoint,
                broadcast,
                lqi,
                secured: false,
                timestamp: 0,
                tsn: aps_seq,
                data: out.payload,
                last_hop: Some(nwk),
                extended: false,
            }))];
        }
        let mut indications = Vec::new();
        if out.cluster == DEVICE_ANNOUNCE {
            indications.push(Indication::DeviceAnnounce {
                source: nwk,
                nwk,
                ieee,
                capabilities: out.payload.get(11).copied().unwrap_or(0),
            });
        }
        if self.zdo_callbacks {
            let (tsn, data) = out.payload.split_first().unwrap_or((&0, &[]));
            indications.push(Indication::ZdoMessage {
                source: nwk,
                broadcast,
                cluster: out.cluster,
                secured: false,
                tsn: *tsn,
                mac_destination: 0x0000,
                data: data.to_vec(),
            });
        }
        indications
    }
}
