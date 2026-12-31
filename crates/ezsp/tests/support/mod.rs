//! What the tests that feed an [`Ncp`] after it connected share: a transport the test keeps
//! the sending end of, whose writes it can read, and the frames of a connected NCP.

#![allow(
    dead_code,
    reason = "each test binary that includes this module uses part of it"
)]

use std::sync::{Arc, Mutex};

use rsezsp::ash::{AshFrame, encode};
use rsezsp::transport::{Transport, TransportError};
use rsezsp::{Eui64, Ncp};
use tokio::sync::mpsc;

/// Reads from a channel the test keeps the sending end of; records writes.
pub struct ChannelTransport {
    incoming: mpsc::UnboundedReceiver<Vec<u8>>,
    written: Arc<Mutex<Vec<u8>>>,
}

impl Transport for ChannelTransport {
    fn write(&mut self, data: &[u8]) -> impl Future<Output = Result<(), TransportError>> + Send {
        self.written
            .lock()
            .expect("not poisoned")
            .extend_from_slice(data);
        std::future::ready(Ok(()))
    }

    async fn read(&mut self) -> Result<Vec<u8>, TransportError> {
        // `recv` is cancel safe, like a tokio `AsyncRead::read`.
        self.incoming.recv().await.ok_or(TransportError::Closed)
    }
}

/// A connected [`Ncp`] and the NCP's end of its transport.
pub struct Harness {
    pub ncp: Ncp<ChannelTransport>,
    to_ncp: mpsc::UnboundedSender<Vec<u8>>,
    written: Arc<Mutex<Vec<u8>>>,
}

impl Harness {
    /// An NCP that answered the reset and both `version` commands (host frames 0 and 1).
    pub async fn connected() -> Self {
        let (to_ncp, incoming) = mpsc::unbounded_channel();
        for chunk in connected_prelude() {
            to_ncp.send(chunk).expect("open");
        }
        let written = Arc::new(Mutex::new(Vec::new()));
        let transport = ChannelTransport {
            incoming,
            written: written.clone(),
        };
        let ncp = Ncp::connect(transport).await.expect("connects");
        Self {
            ncp,
            to_ncp,
            written,
        }
    }

    /// The NCP's end alone, to drive while the [`Ncp`] is borrowed by a command.
    pub fn remote(&self) -> Remote {
        Remote {
            to_ncp: self.to_ncp.clone(),
            written: self.written.clone(),
        }
    }

    /// Bytes the NCP sends.
    pub fn arrive(&self, bytes: Vec<u8>) {
        self.to_ncp.send(bytes).expect("open");
    }

    /// How many bytes the host wrote.
    pub fn written_len(&self) -> usize {
        self.written.lock().expect("not poisoned").len()
    }
}

/// The NCP's end of a [`Harness`]'s transport.
pub struct Remote {
    to_ncp: mpsc::UnboundedSender<Vec<u8>>,
    written: Arc<Mutex<Vec<u8>>>,
}

impl Remote {
    /// Bytes the NCP sends.
    pub fn arrive(&self, bytes: Vec<u8>) {
        self.to_ncp.send(bytes).expect("open");
    }

    /// Everything the host wrote.
    pub fn written(&self) -> Vec<u8> {
        self.written.lock().expect("not poisoned").clone()
    }
}

/// An ASH data frame of the NCP carrying an EZSP frame.
pub fn ash_data(frame_num: u8, ack_num: u8, ezsp: Vec<u8>) -> Vec<u8> {
    encode(&AshFrame::Data {
        frame_num,
        ack_num,
        retransmit: false,
        payload: ezsp,
    })
    .expect("encodes")
}

/// The NCP's side of the handshake and of both `version` exchanges.
pub fn connected_prelude() -> Vec<Vec<u8>> {
    vec![
        encode(&AshFrame::RstAck {
            version: 2,
            reset_code: 0x0b,
        })
        .expect("encodes"),
        ash_data(0, 1, vec![0, 0x80, 0x00, 0x0d, 0x02, 0x40, 0x74]),
        ash_data(
            1,
            2,
            vec![1, 0x80, 0x01, 0x00, 0x00, 0x0d, 0x02, 0x40, 0x74],
        ),
    ]
}

/// An extended-header `getEui64` response.
pub fn eui64_response(sequence: u8, address: Eui64) -> Vec<u8> {
    let mut bytes = vec![sequence, 0x80, 0x01, 0x26, 0x00];
    bytes.extend_from_slice(&address.to_wire());
    bytes
}

/// The address `getEui64` answers with.
pub const DEVICE: Eui64 = Eui64::new(0xa4c1_3814_2d62_ffff);
