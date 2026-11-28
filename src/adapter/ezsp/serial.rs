//! Byte-stream transport for the NCP: the serial port, or an in-memory pipe to a simulator.

use anyhow::{Context, Result};
use rsezsp::transport::{Transport, TransportError};
use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt};
use tokio_serial::{SerialPortBuilderExt, SerialStream};

/// ASH bytes over any async byte stream.
pub struct StreamTransport<S> {
    stream: S,
    buffer: Vec<u8>,
}

impl<S> StreamTransport<S> {
    pub fn new(stream: S) -> Self {
        Self {
            stream,
            buffer: vec![0; 1024],
        }
    }
}

impl StreamTransport<SerialStream> {
    /// Opens the serial port with the flow control the Dongle-E firmware uses (software XON/XOFF
    /// unless `rtscts`).
    pub fn open_serial(path: &str, baudrate: u32, rtscts: bool) -> Result<Self> {
        let flow = if rtscts {
            tokio_serial::FlowControl::Hardware
        } else {
            tokio_serial::FlowControl::Software
        };
        let stream = tokio_serial::new(path, baudrate)
            .flow_control(flow)
            .open_native_async()
            .with_context(|| format!("opening serial port {path}"))?;
        Ok(Self::new(stream))
    }
}

impl<S: AsyncRead + AsyncWrite + Unpin + Send> Transport for StreamTransport<S> {
    async fn write(&mut self, data: &[u8]) -> Result<(), TransportError> {
        let io = |operation: &'static str| {
            move |e: std::io::Error| TransportError::Io {
                operation,
                reason: e.to_string(),
            }
        };
        self.stream.write_all(data).await.map_err(io("write"))?;
        self.stream.flush().await.map_err(io("flush"))
    }

    async fn read(&mut self) -> Result<Vec<u8>, TransportError> {
        match self.stream.read(&mut self.buffer).await {
            Ok(0) => Err(TransportError::Closed),
            Ok(n) => Ok(self.buffer[..n].to_vec()),
            Err(e) => Err(TransportError::Io {
                operation: "read",
                reason: e.to_string(),
            }),
        }
    }
}
