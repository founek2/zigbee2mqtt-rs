//! The adapter's byte stream: a serial port, or a TCP connection for network attached adapters
//! and ser2net (`serial.port: tcp://<host>:<port>`, like zigbee2mqtt).

use std::io;
use std::pin::Pin;
use std::task::{Context, Poll};

use anyhow::{Context as _, Result};
use tokio::io::{AsyncRead, AsyncWrite, ReadBuf};
use tokio::net::TcpStream;
use tokio_serial::{FlowControl, SerialPortBuilderExt, SerialStream};

pub enum Port {
    Serial(SerialStream),
    Tcp(TcpStream),
}

/// `host:port` of a `tcp://` port setting.
fn tcp_address(port: &str) -> Option<&str> {
    port.strip_prefix("tcp://").map(|a| a.trim_end_matches('/'))
}

impl Port {
    /// Connects to `tcp://<host>:<port>`, otherwise opens the serial port with `baudrate` and
    /// `flow` control (both ignored for TCP).
    pub async fn open(port: &str, baudrate: u32, flow: FlowControl) -> Result<Self> {
        if let Some(address) = tcp_address(port) {
            let stream = TcpStream::connect(address)
                .await
                .with_context(|| format!("connecting to {port}"))?;
            // frames are small and latency sensitive (ASH / ZNP acknowledgements)
            stream.set_nodelay(true)?;
            return Ok(Self::Tcp(stream));
        }
        let serial = tokio_serial::new(port, baudrate)
            .flow_control(flow)
            .open_native_async()
            .with_context(|| format!("opening serial port {port}"))?;
        Ok(Self::Serial(serial))
    }
}

impl AsyncRead for Port {
    fn poll_read(
        self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &mut ReadBuf<'_>,
    ) -> Poll<io::Result<()>> {
        match self.get_mut() {
            Self::Serial(s) => Pin::new(s).poll_read(cx, buf),
            Self::Tcp(s) => Pin::new(s).poll_read(cx, buf),
        }
    }
}

impl AsyncWrite for Port {
    fn poll_write(
        self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &[u8],
    ) -> Poll<io::Result<usize>> {
        match self.get_mut() {
            Self::Serial(s) => Pin::new(s).poll_write(cx, buf),
            Self::Tcp(s) => Pin::new(s).poll_write(cx, buf),
        }
    }

    fn poll_flush(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        match self.get_mut() {
            Self::Serial(s) => Pin::new(s).poll_flush(cx),
            Self::Tcp(s) => Pin::new(s).poll_flush(cx),
        }
    }

    fn poll_shutdown(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        match self.get_mut() {
            Self::Serial(s) => Pin::new(s).poll_shutdown(cx),
            Self::Tcp(s) => Pin::new(s).poll_shutdown(cx),
        }
    }
}

#[cfg(test)]
mod tests {
    use tokio::io::{AsyncReadExt, AsyncWriteExt};

    use super::*;

    #[test]
    fn tcp_addresses() {
        assert_eq!(
            tcp_address("tcp://192.168.1.10:6638"),
            Some("192.168.1.10:6638")
        );
        assert_eq!(
            tcp_address("tcp://slzb-06.local:6638/"),
            Some("slzb-06.local:6638")
        );
        assert_eq!(tcp_address("/dev/ttyUSB0"), None);
    }

    #[tokio::test]
    async fn tcp_port_carries_bytes_both_ways() {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        let echo = tokio::spawn(async move {
            let (mut s, _) = listener.accept().await.unwrap();
            let mut buf = [0; 4];
            s.read_exact(&mut buf).await.unwrap();
            s.write_all(&buf).await.unwrap();
        });
        let mut port = Port::open(&format!("tcp://{address}"), 115_200, FlowControl::None)
            .await
            .unwrap();
        assert!(matches!(port, Port::Tcp(_)));
        port.write_all(&[0x1a, 0xc0, 0x38, 0xbc]).await.unwrap();
        let mut buf = [0; 4];
        port.read_exact(&mut buf).await.unwrap();
        assert_eq!(buf, [0x1a, 0xc0, 0x38, 0xbc]);
        echo.await.unwrap();
    }

    #[tokio::test]
    async fn unreachable_tcp_port_is_an_error() {
        let address = {
            let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
            l.local_addr().unwrap()
        };
        let err = Port::open(&format!("tcp://{address}"), 115_200, FlowControl::None)
            .await
            .err()
            .unwrap();
        assert!(err.to_string().contains("connecting to tcp://"), "{err}");
    }
}
