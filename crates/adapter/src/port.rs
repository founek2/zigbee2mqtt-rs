//! The adapter's byte stream: a serial port, or a TCP connection for network attached adapters
//! and ser2net (`serial.port: tcp://<host>:<port>`, like zigbee2mqtt).

use std::io;
use std::pin::Pin;
use std::task::{Context, Poll};
use std::time::Duration;

use tokio::io::{AsyncRead, AsyncWrite, ReadBuf};
use tokio::net::TcpStream;
use tokio_serial::{FlowControl, SerialPortBuilderExt, SerialStream};

use crate::{AdapterError, AdapterResult};

/// A serial port or a TCP connection, read and written the same way.
pub(crate) enum Port {
    Serial(SerialStream),
    Tcp(TcpStream),
}

/// TCP keepalive: probes after 15 s of silence (herdsman's `setKeepAlive(true, 15000)`), then
/// every 5 s; a dead connection fails after about 30 s instead of the OS default of hours.
fn keepalive() -> socket2::TcpKeepalive {
    socket2::TcpKeepalive::new()
        .with_time(Duration::from_secs(15))
        .with_interval(Duration::from_secs(5))
        .with_retries(3)
}

/// How long connecting to a `tcp://` port may take. herdsman has no limit of its own, so the
/// OS's applies, about two minutes for a host that doesn't answer.
const CONNECT_TIMEOUT: Duration = Duration::from_secs(10);

/// How long data written to a `tcp://` port may stay unacknowledged before the connection
/// counts as lost (`TCP_USER_TIMEOUT`). Without it an adapter that loses power or network
/// while the host is writing is noticed only after the kernel's retransmissions, about 15
/// minutes; keepalive only covers a connection that is quiet.
#[cfg(any(target_os = "linux", target_os = "android", target_os = "fuchsia"))]
const USER_TIMEOUT: Duration = Duration::from_secs(20);

/// `connect`, or `TimedOut` after `timeout`.
async fn within<T>(
    timeout: Duration,
    connect: impl Future<Output = io::Result<T>>,
) -> io::Result<T> {
    match tokio::time::timeout(timeout, connect).await {
        Ok(connected) => connected,
        Err(_) => Err(io::Error::new(
            io::ErrorKind::TimedOut,
            format!("no connection within {} s", timeout.as_secs()),
        )),
    }
}

/// `host:port` of a `tcp://` port setting.
fn tcp_address(port: &str) -> Option<&str> {
    port.strip_prefix("tcp://").map(|a| a.trim_end_matches('/'))
}

/// [`AdapterError::Port`]
fn port_error(
    what: &'static str,
    port: &str,
    source: impl std::error::Error + Send + Sync + 'static,
) -> AdapterError {
    AdapterError::Port {
        what,
        port: port.to_owned(),
        source: Box::new(source),
    }
}

impl Port {
    /// Connects to `tcp://<host>:<port>`, otherwise opens the serial port with `baudrate` and
    /// `flow` control (both ignored for TCP).
    pub(crate) async fn open(port: &str, baudrate: u32, flow: FlowControl) -> AdapterResult<Self> {
        if let Some(address) = tcp_address(port) {
            let stream = within(CONNECT_TIMEOUT, TcpStream::connect(address))
                .await
                .map_err(|e| port_error("connecting to", port, e))?;
            // frames are small and latency sensitive (ASH / ZNP acknowledgements)
            stream.set_nodelay(true).map_err(anyhow::Error::from)?;
            // notice an adapter that lost power or network without closing the connection
            let socket = socket2::SockRef::from(&stream);
            socket
                .set_tcp_keepalive(&keepalive())
                .map_err(anyhow::Error::from)?;
            // and one that is gone while the host writes to it
            #[cfg(any(target_os = "linux", target_os = "android", target_os = "fuchsia"))]
            socket
                .set_tcp_user_timeout(Some(USER_TIMEOUT))
                .map_err(anyhow::Error::from)?;
            return Ok(Self::Tcp(stream));
        }
        let serial = tokio_serial::new(port, baudrate)
            .flow_control(flow)
            .open_native_async()
            .map_err(|e| port_error("opening serial port", port, e))?;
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

    /// A serial port has nothing to flush: a write hands its bytes to the kernel. tokio-serial's
    /// flush is `tcdrain`, a blocking call that waits until the bytes are on the wire (12 to
    /// 22 ms per frame at 115200 baud, for ever when flow control stops the output), on the
    /// runtime's only thread.
    fn poll_flush(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        match self.get_mut() {
            Self::Serial(_) => Poll::Ready(Ok(())),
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
        let Port::Tcp(stream) = &port else {
            panic!("a TCP port");
        };
        let socket = socket2::SockRef::from(stream);
        assert!(socket.keepalive().unwrap());
        #[cfg(target_os = "linux")]
        assert_eq!(socket.tcp_user_timeout().unwrap(), Some(USER_TIMEOUT));
        port.write_all(&[0x1a, 0xc0, 0x38, 0xbc]).await.unwrap();
        let mut buf = [0; 4];
        port.read_exact(&mut buf).await.unwrap();
        assert_eq!(buf, [0x1a, 0xc0, 0x38, 0xbc]);
        echo.await.unwrap();
    }

    #[tokio::test(start_paused = true)]
    async fn a_connection_that_doesnt_come_gives_up() {
        let start = tokio::time::Instant::now();
        let never = within(CONNECT_TIMEOUT, std::future::pending::<io::Result<()>>());
        let err = never.await.unwrap_err();
        assert_eq!(start.elapsed(), Duration::from_secs(10));
        assert_eq!(err.kind(), io::ErrorKind::TimedOut);
        assert_eq!(err.to_string(), "no connection within 10 s");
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
        assert!(matches!(err, AdapterError::Port { .. }), "{err:?}");
    }
}
