//! The ZNP front-end: a Z-Stack 3 coordinator over MT.

mod data;
mod network;
mod nv;
mod request;

use std::collections::{BTreeMap, HashMap};
use std::time::Duration;

use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt};
use zigbee_primitives::{Ieee, Key};
use zigbee_znp::ids::{self, state};
use zigbee_znp::{Decoded, Decoder, Frame, Indication, Kind, Request};

use crate::mesh::{HostEvent, Mesh, MeshEvent, Scheduled};
use crate::ncp::{Connection, Front, SimError};

/// How long Z-Stack waits for a joiner to ask for its own link key before it removes it.
const KEY_EXCHANGE_TIMEOUT: Duration = Duration::from_millis(300);

pub(crate) struct ZnpFront {
    product: u8,
    nv: HashMap<u16, Vec<u8>>,
    nv_ex: HashMap<(u8, u16, u16), Vec<u8>>,
    extaddr_pending: Option<Ieee>,
    zdo_callbacks: bool,
    primary_mask: u32,
    state: u8,
    require_key_exchange: bool,
    pub link_keys: BTreeMap<Ieee, Key>,
    /// the commands answered late ([`crate::NcpFault::SlowAnswer`])
    slow: HashMap<(u8, u8), Duration>,
}

impl ZnpFront {
    pub fn new(product: u8) -> ZnpFront {
        let mut front = ZnpFront {
            product,
            nv: HashMap::new(),
            nv_ex: HashMap::new(),
            extaddr_pending: None,
            zdo_callbacks: false,
            primary_mask: 0,
            state: state::HOLD,
            require_key_exchange: false,
            link_keys: BTreeMap::new(),
            slow: HashMap::new(),
        };
        front.empty_device_tables();
        front
    }

    /// [`crate::NcpFault::SlowAnswer`]: the command is answered after `delay`.
    pub fn slow_answer(&mut self, subsystem: u8, id: u8, delay: Duration) {
        self.slow.insert((subsystem, id), delay);
    }

    /// The answer to a frame of the host, and how long it takes.
    fn answer(&mut self, mesh: &mut Mesh, frame: &Frame) -> Option<(Duration, Frame)> {
        let delay = (self.slow.get(&(frame.subsystem, frame.id)).copied()).unwrap_or_default();
        self.answer_now(mesh, frame).map(|answer| (delay, answer))
    }

    fn answer_now(&mut self, mesh: &mut Mesh, frame: &Frame) -> Option<Frame> {
        match Request::decode(frame) {
            Ok(Request::SysReset { .. }) => {
                self.reset(mesh);
                let reset = Indication::Reset {
                    reason: 1,
                    transport: 2,
                    product: self.product,
                    major: 2,
                    minor: 7,
                    hw: 1,
                };
                Some(reset.encode())
            }
            Ok(request) => {
                tracing::trace!(?request, "sim: znp request");
                let data = self.request(mesh, request);
                Some(Frame::new(Kind::Srsp, frame.subsystem, frame.id, data))
            }
            Err(_) if frame.kind == Kind::Sreq => {
                // RPC error: invalid command
                let error = vec![2, frame.command().0, frame.id];
                let subsystem = ids::subsystem::RPC_ERROR;
                Some(Frame::new(Kind::Srsp, subsystem, 0, error))
            }
            Err(_) => None,
        }
    }

    /// The indications for what the host gets to see.
    fn indications(&self, mesh: &mut Mesh, event: HostEvent) -> Vec<Indication> {
        match event {
            HostEvent::Znp(indication) => vec![indication],
            HostEvent::Mesh(event) => {
                if let MeshEvent::Joined {
                    ieee,
                    key_exchange: false,
                    rejoin: false,
                    ..
                } = event
                    && self.require_key_exchange
                {
                    mesh.schedule(KEY_EXCHANGE_TIMEOUT, Scheduled::Remove(ieee));
                }
                self.translate(event)
            }
            HostEvent::Ezsp(_) | HostEvent::Deconz(_) | HostEvent::Ncp(_) => Vec::new(),
        }
    }
}

fn with_front<R>(
    connection: &Connection,
    f: impl FnOnce(&mut ZnpFront, &mut Mesh) -> R,
) -> Option<R> {
    let mut s = connection.lock();
    let s = &mut *s;
    match &mut s.front {
        Front::Znp(front) => Some(f(front, &mut s.mesh)),
        _ => None,
    }
}

/// Serve one host connection over `io` until it ends.
pub(crate) async fn serve<T>(connection: &Connection, io: T) -> Result<(), SimError>
where
    T: AsyncRead + AsyncWrite + Send + 'static,
{
    let (mut read, mut write) = tokio::io::split(io);
    let mut decoder = Decoder::new();
    let mut buf = [0u8; 256];
    // answers that take time, in the order they are due
    let mut late: Vec<(tokio::time::Instant, Frame)> = vec![];
    loop {
        let due = late.first().map(|(at, _)| *at);
        let frames: Vec<Frame> = tokio::select! {
            () = tokio::time::sleep_until(due.unwrap_or_else(tokio::time::Instant::now)),
                if due.is_some() =>
            {
                vec![late.remove(0).1]
            }
            n = read.read(&mut buf) => {
                let n = n.map_err(|e| SimError::closed(e.to_string()))?;
                if n == 0 {
                    return Err(SimError::closed("host closed the port"));
                }
                let decoded = decoder.push(buf.get(..n).unwrap_or(&[]));
                let answers = decoded.into_iter().filter_map(|decoded| {
                    let Decoded::Frame(frame) = decoded else { return None };
                    with_front(connection, |front, mesh| front.answer(mesh, &frame)).flatten()
                });
                let mut now = vec![];
                for (delay, answer) in answers {
                    if delay.is_zero() {
                        now.push(answer);
                    } else {
                        late.push((tokio::time::Instant::now() + delay, answer));
                        late.sort_by_key(|(at, _)| *at);
                    }
                }
                now
            }
            event = connection.next_event() => {
                let event = event?;
                let indications =
                    with_front(connection, |front, mesh| front.indications(mesh, event));
                indications.iter().flatten().map(Indication::encode).collect()
            }
        };
        for frame in frames {
            let Ok(bytes) = frame.encode() else { continue };
            if write.write_all(&bytes).await.is_err() {
                return Err(SimError::closed("write failed"));
            }
        }
    }
}
