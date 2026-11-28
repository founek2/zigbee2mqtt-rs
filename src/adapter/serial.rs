//! Serial transport for the NCP.

use anyhow::{Context, Result};
use rsezsp::transport::{Transport, TransportError};
use tokio_serial::SerialPortBuilderExt;

/// Serial transport with the flow control the Dongle-E firmware uses (software XON/XOFF by default).
pub struct SerialPort {
    stream: tokio_serial::SerialStream,
    buffer: Vec<u8>,
}

impl SerialPort {
    pub fn open(path: &str, baudrate: u32, rtscts: bool) -> Result<Self> {
        let flow = if rtscts {
            tokio_serial::FlowControl::Hardware
        } else {
            tokio_serial::FlowControl::Software
        };
        let stream = tokio_serial::new(path, baudrate)
            .flow_control(flow)
            .open_native_async()
            .with_context(|| format!("opening serial port {path}"))?;
        Ok(Self {
            stream,
            buffer: vec![0; 1024],
        })
    }
}

impl Transport for SerialPort {
    async fn write(&mut self, data: &[u8]) -> Result<(), TransportError> {
        use tokio::io::AsyncWriteExt;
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
        use tokio::io::AsyncReadExt;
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
