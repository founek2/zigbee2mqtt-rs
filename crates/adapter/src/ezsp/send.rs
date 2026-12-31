//! zigbee-herdsman ember `sendZclFrameToEndpoint`'s send attempts: a frame the NCP turned down
//! because it is busy or the network is down is sent again after a pause.

use std::future::Future;
use std::time::Duration;

use anyhow::{Result, bail};
use rsezsp::ash::AshError;
use rsezsp::{EzspError, SlStatus};

/// herdsman `QUEUE_MAX_SEND_ATTEMPTS`
const MAX_SEND_ATTEMPTS: u32 = 3;
/// herdsman `QUEUE_BUSY_DEFER_MSEC`
const BUSY_DEFER: Duration = Duration::from_millis(500);
/// herdsman `QUEUE_NETWORK_DOWN_DEFER_MSEC`
const NETWORK_DOWN_DEFER: Duration = Duration::from_millis(1500);
/// herdsman `sendZclFrameToGroup`: a group frame keeps its place in the queue this long
/// (`QUEUE_BUSY_DEFER_MSEC`), as its delivery isn't confirmed.
pub(super) const MULTICAST_HOLD: Duration = BUSY_DEFER;

/// What a send came back with, as herdsman sees it: the EZSP errors `NO_TX_SPACE` (here a full
/// ASH send window) and `NOT_CONNECTED` count as `BUSY` and `NETWORK_DOWN`, any other error as
/// `FAIL`.
pub(super) fn send_status(sent: Result<SlStatus, EzspError>) -> SlStatus {
    match sent {
        Ok(status) => status,
        Err(EzspError::Ash(AshError::WindowFull { .. })) => SlStatus::BUSY,
        Err(EzspError::Ash(AshError::NotConnected)) => SlStatus::NETWORK_DOWN,
        Err(e) => {
            tracing::debug!("Send failed: {e}");
            SlStatus::FAIL
        }
    }
}

/// How long to wait before the next attempt after `status`; `None`: give up.
fn defer(status: SlStatus) -> Option<Duration> {
    if status.is_busy() || status.is_max_message_limit_reached() {
        Some(BUSY_DEFER)
    } else if status.is_network_down() {
        Some(NETWORK_DOWN_DEFER)
    } else {
        None
    }
}

/// Sends a ZCL frame to `nwk` with `send` (which returns the status of a frame the NCP turned
/// down), up to three times while the NCP is busy or the network is down; once with
/// `disable_recovery`.
pub(super) async fn with_retries<T, F: Future<Output = Result<Result<T, SlStatus>>>>(
    nwk: u16,
    disable_recovery: bool,
    mut send: impl FnMut() -> F,
) -> Result<T> {
    let mut attempt = 1;
    loop {
        let status = match send().await? {
            Ok(sent) => return Ok(sent),
            Err(status) => status,
        };
        let wait = defer(status).filter(|_| !disable_recovery && attempt < MAX_SEND_ATTEMPTS);
        let Some(wait) = wait else {
            bail!("~x~> [ZCL to={nwk:#06x}] Failed to send request with status={status}.");
        };
        tokio::time::sleep(wait).await;
        tracing::debug!(
            "~x~> [ZCL to={nwk:#06x}] Failed to send request attempt {attempt}/{MAX_SEND_ATTEMPTS} with status={status}."
        );
        attempt += 1;
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use parking_lot::Mutex;
    use tokio::time::Instant;

    use super::*;

    /// Sends answered with `statuses` in turn; returns the result and when (ms) each attempt
    /// went out.
    async fn send(statuses: &[SlStatus], disable_recovery: bool) -> (Result<()>, Vec<u128>) {
        let start = Instant::now();
        let attempts = Arc::new(Mutex::new(vec![]));
        let mut next = statuses.iter().copied();
        let result = with_retries(0x1234, disable_recovery, || {
            attempts.lock().push(start.elapsed().as_millis());
            let status = next.next().expect("an attempt too many");
            let sent = if status.is_ok() { Ok(()) } else { Err(status) };
            async move { Ok(sent) }
        })
        .await;
        let attempts = attempts.lock().clone();
        (result, attempts)
    }

    #[tokio::test(start_paused = true)]
    async fn a_busy_ncp_gets_the_frame_again_after_500ms() {
        let (r, attempts) = send(&[SlStatus::BUSY, SlStatus::OK], false).await;
        r.unwrap();
        assert_eq!(attempts, [0, 500]);
        // below EZSP 14 the NCP answers with the narrow EmberStatus
        let (r, attempts) = send(&[SlStatus(0x72), SlStatus(0xa1), SlStatus::OK], false).await;
        r.unwrap();
        assert_eq!(attempts, [0, 500, 1000]);
    }

    #[tokio::test(start_paused = true)]
    async fn a_network_down_waits_1500ms() {
        let (r, attempts) = send(&[SlStatus::NETWORK_DOWN, SlStatus::OK], false).await;
        r.unwrap();
        assert_eq!(attempts, [0, 1500]);
    }

    #[tokio::test(start_paused = true)]
    async fn three_attempts_at_most() {
        let (r, attempts) = send(&[SlStatus::BUSY; 3], false).await;
        let e = r.unwrap_err().to_string();
        assert_eq!(attempts, [0, 500, 1000]);
        assert_eq!(
            e,
            "~x~> [ZCL to=0x1234] Failed to send request with status=BUSY (0x0004)."
        );
    }

    #[tokio::test(start_paused = true)]
    async fn other_statuses_and_disable_recovery_give_up_at_once() {
        let (r, attempts) = send(&[SlStatus::ZIGBEE_DELIVERY_FAILED], false).await;
        assert!(r.is_err());
        assert_eq!(attempts, [0]);
        let (r, attempts) = send(&[SlStatus::BUSY], true).await;
        assert!(r.is_err());
        assert_eq!(attempts, [0]);
    }

    /// herdsman counts `NO_TX_SPACE` as BUSY and `NOT_CONNECTED` as NETWORK_DOWN.
    #[test]
    fn ezsp_errors_map_to_statuses() {
        let full = EzspError::Ash(AshError::WindowFull {
            outstanding: 5,
            limit: 5,
        });
        assert_eq!(send_status(Err(full)), SlStatus::BUSY);
        assert_eq!(
            send_status(Err(EzspError::Ash(AshError::NotConnected))),
            SlStatus::NETWORK_DOWN
        );
        assert_eq!(
            send_status(Err(EzspError::Ash(AshError::Timeout))),
            SlStatus::FAIL
        );
        assert_eq!(send_status(Ok(SlStatus(0x66))), SlStatus(0x66));
    }
}
