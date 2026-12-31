//! The deCONZ front-end: a ConBee II over the deCONZ serial protocol.
//!
//! As the firmware does, it queues received frames and delivery confirms and announces them
//! through the device state, which the host polls for.

mod params;

use std::collections::{BTreeMap, HashMap, VecDeque};
use std::time::Duration;

use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt};
use zigbee_deconz::ids::{device_state, net_state, status};
use zigbee_deconz::{
    Address, ApsConfirm, ApsIndication, ApsRequest, Decoder, Frame, Request, Response,
};
use zigbee_primitives::{Ieee, Key};

use crate::device::Outgoing;
use crate::mesh::{Addressing, Confirm, Delivery, HostEvent, Mesh, MeshEvent};
use crate::ncp::{Connection, Front, SimError};

/// The firmware version the simulator reports (a ConBee II).
const FIRMWARE: u32 = 0x2678_0700;
/// Confirm statuses: no acknowledgement; the sleeping child never polled.
const NO_ACK: u8 = 0xE9;
const TRANSACTION_EXPIRED: u8 = 0xF0;

/// A frame for the host that is not a reply.
#[derive(Debug)]
pub(crate) enum Pending {
    /// Tell the host the device state changed.
    StateChanged,
}

pub(crate) struct DeconzFront {
    params: HashMap<u8, Vec<u8>>,
    indications: VecDeque<ApsIndication>,
    confirms: VecDeque<ApsConfirm>,
    pub link_keys: BTreeMap<Ieee, Key>,
}

impl DeconzFront {
    pub fn new() -> DeconzFront {
        DeconzFront {
            params: HashMap::new(),
            indications: VecDeque::new(),
            confirms: VecDeque::new(),
            link_keys: BTreeMap::new(),
        }
    }

    fn state(&self, mesh: &Mesh) -> u8 {
        let mut s = if mesh.up {
            net_state::CONNECTED
        } else {
            net_state::OFFLINE
        };
        if !self.confirms.is_empty() {
            s |= device_state::CONFIRM_PENDING;
        }
        if !self.indications.is_empty() {
            s |= device_state::INDICATION_PENDING;
        }
        s | device_state::REQUEST_FREE
    }

    /// Go offline or online; online with parameters written meanwhile forms a new network.
    fn change_state(&mut self, mesh: &mut Mesh, state: u8) -> u8 {
        match state {
            net_state::OFFLINE => {
                mesh.up = false;
                mesh.permit_until = None;
            }
            net_state::CONNECTED if mesh.up => return status::SUCCESS,
            net_state::CONNECTED => {
                if !self.connect(mesh) {
                    return status::FAILURE;
                }
            }
            _ => return status::INVALID_VALUE,
        }
        let changed = HostEvent::Deconz(Pending::StateChanged);
        mesh.tell(Duration::from_millis(5), changed);
        status::SUCCESS
    }

    /// The response to a request of the host, and its status.
    fn request(&mut self, mesh: &mut Mesh, request: Request) -> (Response, u8) {
        let ok = status::SUCCESS;
        match request {
            Request::Version => (Response::Version { version: FIRMWARE }, ok),
            Request::ReadParameter { param, extra } => {
                let value = self.read(mesh, param, &extra);
                let status = value.as_ref().map_or(status::UNSUPPORTED, |_| ok);
                let value = value.unwrap_or_default();
                (Response::ReadParameter { param, value }, status)
            }
            Request::WriteParameter { param, value } => {
                let status = self.write(mesh, param, &value);
                (Response::WriteParameter { param }, status)
            }
            Request::DeviceState => (self.device_state(mesh), ok),
            Request::ChangeNetworkState { state } => {
                let status = self.change_state(mesh, state);
                (Response::ChangeNetworkState { state }, status)
            }
            Request::ApsDataRequest(a) => {
                let request_id = a.request_id;
                let status = self.send(mesh, *a);
                let device_state = self.state(mesh);
                let response = Response::ApsDataRequest {
                    device_state,
                    request_id,
                };
                (response, status)
            }
            Request::ApsDataConfirm => match self.confirms.pop_front() {
                Some(mut c) => {
                    c.device_state = self.state(mesh);
                    (Response::ApsDataConfirm(Box::new(c)), ok)
                }
                None => (self.device_state(mesh), status::FAILURE),
            },
            Request::ApsDataIndication => match self.indications.pop_front() {
                Some(mut i) => {
                    i.device_state = self.state(mesh);
                    (Response::ApsDataIndication(Box::new(i)), ok)
                }
                None => (self.device_state(mesh), status::FAILURE),
            },
        }
    }

    fn device_state(&self, mesh: &Mesh) -> Response {
        Response::DeviceState {
            device_state: self.state(mesh),
        }
    }

    fn send(&self, mesh: &mut Mesh, a: ApsRequest) -> u8 {
        if !mesh.up {
            return status::NO_NETWORK;
        }
        let confirm = Confirm::Deconz(Box::new(ApsConfirm {
            device_state: 0,
            request_id: a.request_id,
            destination: a.destination,
            destination_endpoint: a.destination_endpoint,
            source_endpoint: a.source_endpoint,
            status: 0,
        }));
        let out = Outgoing {
            profile: a.profile,
            cluster: a.cluster,
            source_endpoint: a.source_endpoint,
            destination_endpoint: a.destination_endpoint.unwrap_or(0),
            payload: a.asdu,
        };
        let nwk = match a.destination {
            Address::Group(group) => {
                mesh.groupcast(group, out, confirm);
                return status::SUCCESS;
            }
            Address::Nwk(nwk) | Address::NwkIeee(nwk, _) => nwk,
            // an unknown device doesn't acknowledge
            Address::Ieee(ieee) => mesh.nwk_of(ieee).unwrap_or(0xFFF7),
        };
        if mesh.is_busy(nwk, &out) {
            return status::BUSY;
        }
        mesh.send(nwk, out, confirm);
        status::SUCCESS
    }

    /// Queue what the network sent; returns whether the host should hear of a new device state.
    fn queue(&mut self, event: HostEvent) -> bool {
        match event {
            HostEvent::Deconz(Pending::StateChanged) => true,
            HostEvent::Mesh(MeshEvent::Incoming {
                nwk,
                ieee,
                lqi,
                rssi,
                to,
                out,
                ..
            }) => {
                self.indications.push_back(ApsIndication {
                    device_state: 0,
                    destination: match to {
                        Addressing::Unicast => Address::Nwk(0),
                        Addressing::Group(group) => Address::Group(group),
                        Addressing::Broadcast(address) => Address::Nwk(address),
                    },
                    destination_endpoint: out.destination_endpoint,
                    source: Address::NwkIeee(nwk, ieee),
                    source_endpoint: out.source_endpoint,
                    profile: out.profile,
                    cluster: out.cluster,
                    asdu: out.payload,
                    lqi: Some(lqi),
                    rssi: Some(rssi),
                });
                true
            }
            HostEvent::Mesh(MeshEvent::Sent {
                confirm: Confirm::Deconz(mut confirm),
                delivery,
            }) => {
                confirm.status = match delivery {
                    Delivery::Done => 0,
                    Delivery::NoAck => NO_ACK,
                    Delivery::Expired => TRANSACTION_EXPIRED,
                };
                self.confirms.push_back(*confirm);
                true
            }
            // the firmware reports neither joins nor leaves: the host learns of a device from
            // its announce
            HostEvent::Mesh(_) | HostEvent::Ezsp(_) | HostEvent::Znp(_) | HostEvent::Ncp(_) => {
                false
            }
        }
    }

    /// The answer to a frame of the host.
    fn answer(&mut self, mesh: &mut Mesh, frame: &Frame) -> Vec<u8> {
        let refusal = |status| Frame::new(frame.command, frame.seq, status, Vec::new());
        let reply = match Request::decode(frame) {
            Ok(request) => {
                tracing::trace!(?request, "sim: deconz request");
                let (response, status) = self.request(mesh, request);
                // a failure echoes the command with no payload
                if status == status::SUCCESS {
                    response.encode(frame.seq, status)
                } else {
                    refusal(status)
                }
            }
            Err(_) => refusal(status::UNSUPPORTED),
        };
        reply.encode()
    }
}

fn with_front<R>(
    connection: &Connection,
    f: impl FnOnce(&mut DeconzFront, &mut Mesh) -> R,
) -> Option<R> {
    let mut s = connection.lock();
    let s = &mut *s;
    match &mut s.front {
        Front::Deconz(front) => Some(f(front, &mut s.mesh)),
        _ => None,
    }
}

/// Serve one host connection over `io` until it ends.
pub(crate) async fn serve<T>(connection: &Connection, io: T) -> Result<(), SimError>
where
    T: AsyncRead + AsyncWrite + Send + 'static,
{
    let (mut read, mut write) = tokio::io::split(io);
    // the firmware keeps running between connections; what it queued is for nobody
    with_front(connection, |front, _| {
        front.indications.clear();
        front.confirms.clear();
    });
    let mut decoder = Decoder::new();
    let mut buf = [0u8; 256];
    let mut notice_seq: u8 = 0;
    loop {
        let frames: Vec<Vec<u8>> = tokio::select! {
            n = read.read(&mut buf) => {
                let n = n.map_err(|e| SimError::closed(e.to_string()))?;
                if n == 0 {
                    return Err(SimError::closed("host closed the port"));
                }
                let decoded = decoder.push(buf.get(..n).unwrap_or(&[]));
                let answers = decoded.into_iter().filter_map(|frame| {
                    let frame = frame.ok()?;
                    with_front(connection, |front, mesh| front.answer(mesh, &frame))
                });
                answers.collect()
            }
            event = connection.next_event() => {
                let event = event?;
                let state = with_front(connection, |front, mesh| {
                    front.queue(event).then(|| front.state(mesh))
                });
                let Some(device_state) = state.flatten() else { continue };
                notice_seq = notice_seq.wrapping_add(1);
                let changed = Response::DeviceStateChanged { device_state };
                vec![changed.encode(notice_seq, status::SUCCESS).encode()]
            }
        };
        for bytes in frames {
            if write.write_all(&bytes).await.is_err() {
                return Err(SimError::closed("write failed"));
            }
        }
    }
}
