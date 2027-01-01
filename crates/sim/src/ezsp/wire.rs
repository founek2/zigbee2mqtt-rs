//! The serial line between the host and the NCP's ASH link, where the NCP's own failures
//! ([`NcpFault`]) happen: frames the link wouldn't send on its own, and silence.

use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt, DuplexStream};
use tokio::sync::mpsc;
use zigbee_ash::Frame;

use crate::NcpFault;

/// ASH's cancel byte: ends a partial frame on the host's side, so an injected frame never joins
/// one of the link's.
const CANCEL: u8 = 0x1a;

/// What the line does next.
enum Order {
    Write(Vec<u8>),
    Hang,
}

/// The NCP's end of the line, carrying bytes between the host and the link's end.
pub(super) struct Wire {
    orders: mpsc::UnboundedSender<Order>,
}

impl Wire {
    /// Joins `host` to the returned stream, for the link. The line ends with either side.
    pub fn spawn<T>(host: T) -> (Wire, DuplexStream)
    where
        T: AsyncRead + AsyncWrite + Send + 'static,
    {
        let (link_end, ours) = tokio::io::duplex(4096);
        let (orders, rx) = mpsc::unbounded_channel();
        tokio::spawn(carry(host, ours, rx));
        (Wire { orders }, link_end)
    }

    /// Puts `fault` on the line. The link is reset by the caller, so it waits for the host's RST.
    pub fn fail(&self, fault: NcpFault) {
        let frame = match fault {
            NcpFault::Reset(code) => Frame::RstAck { version: 2, code },
            NcpFault::Error(code) => Frame::Error { version: 2, code },
            NcpFault::Hang => {
                let _ = self.orders.send(Order::Hang);
                return;
            }
            // Z-Stack's, never sent as an event
            NcpFault::SlowAnswer { .. } => return,
        };
        let mut bytes = vec![CANCEL];
        bytes.extend(frame.encode());
        let _ = self.orders.send(Order::Write(bytes));
    }
}

async fn carry<T>(host: T, link: DuplexStream, mut orders: mpsc::UnboundedReceiver<Order>)
where
    T: AsyncRead + AsyncWrite + Send + 'static,
{
    let (mut host_rx, mut host_tx) = tokio::io::split(host);
    let (mut link_rx, mut link_tx) = tokio::io::split(link);
    let (mut from_host, mut from_link) = ([0u8; 256], [0u8; 256]);
    let mut hung = false;
    loop {
        tokio::select! {
            read = host_rx.read(&mut from_host) => match read {
                Ok(0) | Err(_) => return,
                Ok(n) if !hung => {
                    let bytes = from_host.get(..n).unwrap_or_default();
                    if link_tx.write_all(bytes).await.is_err() {
                        return;
                    }
                }
                Ok(_) => {}
            },
            read = link_rx.read(&mut from_link) => match read {
                Ok(0) | Err(_) => return,
                Ok(n) if !hung => {
                    let bytes = from_link.get(..n).unwrap_or_default();
                    if host_tx.write_all(bytes).await.is_err() {
                        return;
                    }
                }
                Ok(_) => {}
            },
            order = orders.recv() => match order {
                Some(Order::Write(bytes)) => {
                    if host_tx.write_all(&bytes).await.is_err() {
                        return;
                    }
                }
                Some(Order::Hang) => hung = true,
                None => return,
            },
        }
    }
}
