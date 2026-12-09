//! Sending through the pending queue: herdsman's `endpoint.sendRequest` and
//! `endpoint.sendPendingRequests`.

use anyhow::{Result, anyhow};
use tokio::sync::oneshot;

use super::{Admitted, Dispatch, Outcome};
use crate::Zigbee;
use crate::request::{ZclReply, ZclRequest};
use model::util::now_ms;
use protocol::types::Ieee;

impl Zigbee {
    /// Sends a ZCL frame and, when `req.wait`, returns the response as it came (herdsman
    /// `endpoint.sendRequest`). To a device with a pending request timeout (a sleeping one), a
    /// request that fails, or one sent with `bulk`, waits in the endpoint's queue until the
    /// device is heard from or it expires.
    pub(crate) async fn zcl_exchange(&self, req: ZclRequest) -> Result<Option<ZclReply>> {
        // a request sent again keeps its sequence number, as herdsman's frame does
        let tsn = req.tsn.unwrap_or_else(|| self.requests.next_zcl_seq());
        let req = ZclRequest {
            tsn: Some(tsn),
            ..req
        };
        let admitted = {
            let mut inner = self.lock();
            match inner.db.by_nwk(req.nwk).map(|d| d.ieee_addr) {
                Some(ieee) => Ok((ieee, inner.pending.admit(ieee, req, now_ms()))),
                None => Err(req),
            }
        };
        let (ieee, admitted) = match admitted {
            Ok(admitted) => admitted,
            Err(req) => return self.zcl_transmit(req).await,
        };
        match admitted.dispatch {
            Dispatch::Send => {
                let r = self.zcl_transmit(admitted.req.clone()).await;
                admitted.settle(r)
            }
            Dispatch::Queue => self.wait_queued(ieee, admitted, None).await,
            Dispatch::SendOrQueue => match self.zcl_transmit(admitted.req.clone()).await {
                Ok(reply) => admitted.settle(Ok(reply)),
                // the device is likely sleeping: sent when it is heard from
                Err(e) => self.wait_queued(ieee, admitted, Some(e)).await,
            },
        }
    }

    /// Queues `admitted` and waits for it to be sent or to expire.
    async fn wait_queued(
        &self,
        ieee: Ieee,
        admitted: Admitted,
        error: Option<anyhow::Error>,
    ) -> Result<Option<ZclReply>> {
        let endpoint = admitted.req.endpoint;
        let rx: oneshot::Receiver<Outcome> = {
            let mut inner = self.lock();
            let size = inner.pending.len(ieee, endpoint);
            match &error {
                Some(e) => tracing::debug!(
                    "Request Queue ({ieee}/{endpoint}): queue request (transaction failed) ({e})"
                ),
                None => {
                    tracing::debug!("Request Queue ({ieee}/{endpoint}): queue request ({size})");
                }
            }
            inner.pending.queue(ieee, admitted, error)
        };
        match rx.await {
            Ok(outcome) => outcome.map_err(anyhow::Error::new),
            Err(_) => Err(anyhow!("Request rejected before first send")),
        }
    }

    /// herdsman `endpoint.sendPendingRequests` of each endpoint of the device: the requests
    /// waiting for it are sent (with `fast_polling`, the `bulk` ones too); those that fail stay
    /// until they expire.
    pub(crate) async fn send_pending(&self, ieee: Ieee, fast_polling: bool) {
        let endpoints = self.lock().pending.endpoints(ieee);
        for endpoint in endpoints {
            self.send_pending_of(ieee, endpoint, fast_polling).await;
        }
    }

    /// herdsman `RequestQueue.send`.
    async fn send_pending_of(&self, ieee: Ieee, endpoint: u8, fast_polling: bool) {
        let ids = (self.lock().pending).start_flush(ieee, endpoint, fast_polling, now_ms());
        let Some(ids) = ids else {
            return;
        };
        let prefix = format!("Request Queue ({ieee}/{endpoint}): ");
        tracing::debug!(
            "{prefix}send pending requests ({}, {fast_polling})",
            ids.len()
        );
        for id in ids {
            // to the device's network address now, as herdsman's request reads it when sent
            let req = {
                let inner = self.lock();
                let nwk = inner.db.by_ieee(ieee).map(|d| d.nwk_addr);
                let req = inner.pending.to_send(ieee, endpoint, id, fast_polling);
                req.map(|r| ZclRequest {
                    nwk: nwk.unwrap_or(r.nwk),
                    ..r
                })
            };
            let Some(req) = req else {
                continue;
            };
            let result = self.zcl_transmit(req).await;
            match &result {
                Ok(_) => tracing::debug!("{prefix}send success"),
                Err(e) => tracing::debug!("{prefix}send failed ({e})"),
            }
            (self.lock().pending).finish(ieee, endpoint, id, result);
        }
        self.lock().pending.end_flush(ieee, endpoint);
    }
}
