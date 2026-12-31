//! The receive path of an [`Ncp`]: writing ASH frames, reading and decoding what comes back,
//! the acknowledgement timer, and filing EZSP frames as responses or callbacks.

use std::time::Duration;

use tokio::time::Instant;

use super::{Answer, Ncp, map_transport};
use crate::ash::{self, AshFrame, Decoded, Outbound};
use crate::ezsp::callback::Callback;
use crate::ezsp::correlation::Classified;
use crate::ezsp::error::EzspError;
use crate::ezsp::frame::{self, FrameId, HeaderFormat};
use crate::transport::Transport;

impl<T: Transport> Ncp<T> {
    /// Hands an encoded EZSP frame to ASH and writes it.
    pub(super) async fn send(&mut self, bytes: Vec<u8>) -> Result<(), EzspError> {
        let data = self.ash.send_data(bytes, Instant::now())?;
        self.write_frame(&data).await
    }

    /// Writes what ASH asked for.
    async fn write_outbound(&mut self, outbound: Outbound) -> Result<(), EzspError> {
        match outbound {
            Outbound::Send(frame) => self.write_frame(&frame).await,
            Outbound::Resend(frames) => {
                for frame in &frames {
                    self.write_frame(frame).await?;
                }
                Ok(())
            }
            Outbound::Nothing => Ok(()),
        }
    }

    /// Writes one ASH frame.
    pub(super) async fn write_frame(&mut self, frame: &AshFrame) -> Result<(), EzspError> {
        let bytes = ash::encode(frame)?;
        self.transport
            .write(&bytes)
            .await
            .map_err(|e| map_transport(&e))
    }

    /// Reads and processes frames until `done` or the deadline.
    ///
    /// The acknowledgement timer is kept on the way: when it expires before anything arrives,
    /// the frames still unacknowledged are resent (or, the sixth time, the link fails).
    pub(super) async fn pump_until(
        &mut self,
        timeout: Duration,
        mut done: impl FnMut(&mut Self) -> bool,
    ) -> Result<(), EzspError> {
        let deadline = Instant::now() + timeout;
        loop {
            if done(self) {
                return Ok(());
            }
            if let Some(fault) = self.ash.fault() {
                return Err(fault.clone().into());
            }
            // Bytes already read by `wait_readable` come first, deadline or
            // not: `poll(Duration::ZERO)` is how they get processed.
            if !self.inbox.is_empty() {
                let bytes = std::mem::take(&mut self.inbox);
                self.consume(&bytes).await?;
                continue;
            }
            let now = Instant::now();
            let resend = self.ash.on_ack_timeout(now);
            // a resend, or the sixth expiry, which failed the link: both are looked at again
            if resend != Outbound::Nothing || self.ash.fault().is_some() {
                self.write_outbound(resend).await?;
                continue;
            }
            if now >= deadline {
                // Not an error here: the caller decides what a deadline means,
                // because a reset that times out is retried and a command that
                // times out is reported.
                return Ok(());
            }
            let wake = self
                .ash
                .ack_deadline()
                .map_or(deadline, |ack| ack.min(deadline));
            let read = tokio::time::timeout_at(wake, self.transport.read()).await;
            match read {
                Ok(Ok(bytes)) => self.consume(&bytes).await?,
                Ok(Err(e)) => return Err(map_transport(&e)),
                // the deadline or the acknowledgement timer: both are looked at above
                Err(_) => {}
            }
        }
    }

    /// Feeds bytes through ASH and dispatches whatever comes out.
    pub(super) async fn consume(&mut self, bytes: &[u8]) -> Result<(), EzspError> {
        for decoded in self.decoder.feed(bytes) {
            match decoded {
                Decoded::Frame(frame) => {
                    let (payload, outbound) = self.ash.on_frame(&frame, Instant::now());
                    self.write_outbound(outbound).await?;
                    if let Some(payload) = payload {
                        self.dispatch(&payload);
                    }
                }
                Decoded::Rejected(error) => {
                    tracing::debug!(%error, "rejected ASH frame");
                    let outbound = self.ash.on_decode_failure(&error);
                    self.write_outbound(outbound).await?;
                }
            }
        }
        Ok(())
    }

    /// Classifies one EZSP frame and files it.
    fn dispatch(&mut self, payload: &[u8]) {
        // With nothing pending, anything arriving is a callback, and those
        // are extended once negotiation is done.
        let format = self.pending_format.unwrap_or(HeaderFormat::Extended);

        // Redaction is decided from the *pending command*, not from the parsed
        // frame: the frame has not been parsed yet, and a response that fails
        // to parse would otherwise be logged in full -- which is precisely the
        // case where the bytes get pasted into a bug report.
        if self
            .correlator
            .pending_frame_id()
            .is_some_and(FrameId::carries_key_material)
        {
            tracing::debug!(
                len = payload.len(),
                "received EZSP frame (redacted: answers a command carrying key material)"
            );
        } else {
            tracing::debug!(bytes = ?payload, "received EZSP frame");
        }
        let parsed = frame::parse(payload, format);
        let Ok(parsed) = parsed else {
            tracing::debug!("undecodable EZSP frame");
            return;
        };
        match self.correlator.classify(&parsed) {
            Classified::Response { parameters } => {
                self.response = Some(Answer::Parameters(parameters.to_vec()));
                // Nothing is outstanding now, so a frame arriving next is a
                // callback and must not be parsed as this command's format.
                self.pending_format = None;
            }
            Classified::Rejected { reason } => {
                self.response = Some(Answer::Rejected(reason));
                self.pending_format = None;
            }
            Classified::Callback {
                frame_id,
                parameters,
            } => match Callback::decode(frame_id, parameters, self.version) {
                Ok(callback) => self.callbacks.push(callback),
                Err(error) => {
                    // A callback this build claims to understand but could not
                    // decode. Logged rather than fatal: the connection is fine
                    // and the next frame may be the one that matters.
                    tracing::warn!(%frame_id, %error, "undecodable callback");
                }
            },
            Classified::Stale { frame_id, sequence } => {
                tracing::debug!(%frame_id, sequence, "stale EZSP frame");
            }
        }
    }
}
