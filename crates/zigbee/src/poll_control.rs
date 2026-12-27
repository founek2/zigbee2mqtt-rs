//! Sleeping devices (genPollCtrl): their check-in interval, which is how long requests wait for
//! them (herdsman `pendingRequestTimeout`), and sending those requests when they are heard from.

use std::sync::Arc;

use anyhow::{Result, anyhow};

use super::Zigbee;
use super::request::{POLL_CTRL, ZclRequest, default_response};
use adapter::COORDINATOR_ENDPOINT;
use devices::{Fields, ZclAction, ZclOptions};
use model::database::Change;
use protocol::types::Ieee;
use protocol::zcl::specific::gen_poll_ctrl;
use protocol::zcl::status::FAILURE;
use protocol::zcl::{self, SendPolicy};

impl Zigbee {
    /// herdsman `device.implicitCheckin`: any frame from the device (but genPollCtrl's), its
    /// announce or join sends the requests waiting for it, in the background.
    pub(super) fn implicit_checkin(self: &Arc<Self>, ieee: Ieee) {
        if !self.lock().pending.has_pending(ieee) {
            return;
        }
        let this = self.clone();
        self.tasks
            .spawn(async move { this.send_pending(ieee, false).await });
    }

    /// herdsman `resetPendingRequestTimeout`: requests wait for the device as long as its
    /// stored check-in interval.
    pub(super) fn reset_pending_timeout(&self, ieee: Ieee) {
        let mut inner = self.lock();
        let interval = inner.db.by_ieee(ieee).and_then(|d| d.checkin_interval());
        inner.pending.reset_timeout(ieee, interval);
        let timeout = inner.pending.timeout(ieee);
        tracing::debug!("Request Queue ({ieee}): default expiration timeout set to {timeout}");
    }

    /// The interview's poll control step: each endpoint with genPollCtrl is bound to the
    /// coordinator and its check-in interval read and stored (herdsman's quarter seconds as
    /// seconds). A failure is only logged.
    pub(super) async fn bind_poll_control(self: &Arc<Self>, ieee: Ieee, endpoints: &[u8]) {
        for &endpoint in endpoints {
            tracing::debug!("Interview - Poll control - binding '{ieee}' endpoint '{endpoint}'");
            if let Err(e) = self.poll_control_step(ieee, endpoint).await {
                tracing::debug!("Interview - failed to bind genPollCtrl ({e:#})");
                return;
            }
        }
    }

    async fn poll_control_step(self: &Arc<Self>, ieee: Ieee, endpoint: u8) -> Result<()> {
        let coordinator = self.network.ieee;
        self.bind_endpoint(
            ieee,
            endpoint,
            POLL_CTRL,
            coordinator,
            COORDINATOR_ENDPOINT,
            false,
        )
        .await?;
        self.read_checkin_interval(ieee, endpoint, Change::Structural)
            .await
    }

    /// Reads the device's check-in interval and stores it (herdsman's quarter seconds as
    /// seconds) as a `change` of the record; requests wait that long for the device.
    async fn read_checkin_interval(
        self: &Arc<Self>,
        ieee: Ieee,
        endpoint: u8,
        change: Change,
    ) -> Result<()> {
        let read = ZclAction::read("genPollCtrl", ["checkinInterval"]).endpoint(endpoint);
        let immediate = ZclOptions::send_policy(SendPolicy::Immediate);
        let values = self.execute_zcl(ieee, &read, &immediate).await?;
        // a missing value is herdsman's `undefined / 4`: NaN, stored as null
        let quarters = values.get_f64("checkinInterval").unwrap_or(f64::NAN);
        (self.update_device(ieee, change, |d| {
            d.set_checkin_interval(Some(quarters / 4.0));
        }))
        .ok_or_else(|| anyhow!("device {ieee} not found"))?;
        self.reset_pending_timeout(ieee);
        Ok(())
    }

    /// herdsman `Device.onZclData` for a genPollCtrl `checkin` (`h`) from `endpoint`: with
    /// requests waiting or the check-in interval unknown, the device is asked to poll fast, the
    /// interval read, the requests sent (`bulk` ones too), and fast polling stopped; else it is
    /// told not to. A failure is logged and answered with a FAILURE default response.
    pub(super) async fn check_in(self: &Arc<Self>, ieee: Ieee, endpoint: u8, h: zcl::Header) {
        let Ok(dev) = self.device_snapshot(ieee) else {
            return;
        };
        let read_interval = dev.checkin_interval().is_none();
        let fast = read_interval || self.lock().pending.has_pending(ieee);
        let answer = if fast { "accepting" } else { "declining" };
        tracing::debug!("check-in from {ieee}: {answer} fast-poll");
        let rsp = gen_poll_ctrl::CheckinRsp {
            start_fast_polling: fast,
            fast_poll_timeout: 0,
        };
        let rsp = (ZclRequest::command(dev.nwk_addr, endpoint, &rsp))
            .wait(false)
            .reply(false, Some(h.seq))
            .send_policy(Some(SendPolicy::Immediate));
        let answered = self.zcl_request(rsp).await;
        let started = fast && answered.is_ok();
        let handled = match answered {
            Ok(_) if started && read_interval => {
                (self.read_checkin_interval(ieee, endpoint, Change::Volatile)).await
            }
            Ok(_) => Ok(()),
            Err(e) => Err(e),
        };
        if started && handled.is_ok() {
            self.send_pending(ieee, true).await;
        }
        if let Err(e) = &handled {
            tracing::error!("Handling of poll check-in from {ieee} failed ({e:#})");
        }
        if started {
            // fast polling drains the battery: it must end
            tracing::debug!("check-in from {ieee}: stopping fast-poll");
            let stop = ZclRequest::command(dev.nwk_addr, endpoint, &gen_poll_ctrl::FastPollStop)
                .send_policy(Some(SendPolicy::Immediate));
            if let Err(e) = self.zcl_request(stop).await {
                tracing::error!("Failed to stop fast poll for {ieee} ({e:#})");
            }
        }
        let skip = (self.definition_for(&dev)).is_some_and(|d| d.skip_default_response);
        if handled.is_err() && !skip {
            let f = default_response(h.command, FAILURE, h.seq, !h.server_to_client, None);
            if let Err(e) = self.send_frame(dev.nwk_addr, endpoint, POLL_CTRL, &f).await {
                tracing::debug!("Default response to {ieee} failed ({e:#})");
            }
        }
    }

    /// Fails the requests still waiting for sleeping devices (when stopping: they would keep
    /// the requests in flight that wait for them).
    pub fn reject_pending_requests(&self) {
        self.lock().pending.reject_all();
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use serde_json::{Value as Json, json};

    use crate::Zigbee;
    use crate::request::{ZclReply, ZclRequest};
    use crate::test_support::{Sleepy, TestHost, test_core, test_core_on};
    use devices::{Action, DeviceField};
    use protocol::types::Ieee;
    use protocol::zcl::{self, Frame, cmd};

    const SENSOR: Ieee = Ieee(0x0015_8d00_0aaa_bbbb);
    const NWK: u16 = 0x1234;

    /// A sleeping sensor with genPollCtrl on endpoint 1 (`checkinInterval` among `fields`),
    /// awake, behind a coordinator that keeps what it delivers.
    fn sensor(fields: Json) -> (Arc<Zigbee>, Arc<TestHost>, Sleepy) {
        let mut record = json!({
            "id": 2, "type": "EndDevice", "ieeeAddr": SENSOR, "nwkAddr": NWK,
            "epList": [1], "interviewCompleted": true, "meta": {},
            "endpoints": {"1": {"epId": 1, "inClusterList": [0, 32], "outClusterList": []}}
        });
        (record.as_object_mut().unwrap()).extend(fields.as_object().unwrap().clone());
        let sleepy = Sleepy::default();
        let (c, host) = test_core_on("check-in", &[record], Some(sleepy.link()));
        sleepy.wake(true);
        (c, host, sleepy)
    }

    /// The check-in: genPollCtrl `checkin`, sequence number 5, default response enabled.
    fn check_in() -> zcl::Header {
        zcl::Header {
            cluster_specific: true,
            reserved_frame_type: false,
            reserved_bits: 0,
            manufacturer_code: None,
            server_to_client: true,
            disable_default_response: false,
            seq: 5,
            command: 0x00,
        }
    }

    /// herdsman's answer: `checkinRsp {startFastPolling, fastPollTimeout: 0}` with the check-in's
    /// sequence number (cluster specific, client to server, no default response).
    fn checkin_rsp(fast: bool) -> Vec<u8> {
        vec![0x11, 5, 0x00, u8::from(fast), 0x00, 0x00]
    }

    /// `fastPollStop`, waiting for the default response (any sequence number).
    fn is_fast_poll_stop(frame: &[u8]) -> bool {
        frame[0] == 0x01 && frame[2] == 0x01 && frame.len() == 3
    }

    async fn settle() {
        for _ in 0..20 {
            tokio::task::yield_now().await;
        }
    }

    /// Requests waiting: fast polling, the requests, then `fastPollStop`; no default response.
    #[tokio::test(start_paused = true)]
    async fn a_check_in_gets_what_waits_between_fast_poll_and_its_stop() {
        let (c, _host, sleepy) = sensor(json!({"checkinInterval": 3600}));
        sleepy.wake(false);
        let write = vec![0x01, 0x40, 0x21, 0x0a, 0x00];
        let write = ZclRequest::global(NWK, 1, 0x0006, cmd::WRITE, write).wait(false);
        let request = tokio::spawn({
            let c = c.clone();
            async move { c.zcl_exchange(write).await }
        });
        settle().await;
        sleepy.wake(true);
        c.check_in(SENSOR, 1, check_in()).await;
        let delivered = sleepy.take_delivered();
        assert_eq!(delivered.len(), 3, "{delivered:x?}");
        assert_eq!(delivered[0], checkin_rsp(true));
        assert_eq!(
            delivered[1][2..],
            [cmd::WRITE, 0x01, 0x40, 0x21, 0x0a, 0x00]
        );
        assert!(is_fast_poll_stop(&delivered[2]));
        assert!(matches!(request.await.unwrap(), Ok(None)));
    }

    /// Nothing waiting and the interval known: the device is told not to poll fast.
    #[tokio::test(start_paused = true)]
    async fn a_check_in_without_requests_declines_fast_polling() {
        let (c, _host, sleepy) = sensor(json!({"checkinInterval": 3600}));
        c.check_in(SENSOR, 1, check_in()).await;
        assert_eq!(sleepy.take_delivered(), [checkin_rsp(false)]);
    }

    /// The interval unknown: read during fast polling (14400 quarter seconds are 3600 s), and
    /// requests wait that long.
    #[tokio::test(start_paused = true)]
    async fn a_check_in_reads_an_unknown_interval() {
        let (c, _host, sleepy) = sensor(json!({}));
        let task = tokio::spawn({
            let c = c.clone();
            async move { c.check_in(SENSOR, 1, check_in()).await }
        });
        settle().await;
        let delivered = sleepy.take_delivered();
        assert_eq!(delivered[0], checkin_rsp(true));
        // read attributes genPollCtrl `checkinInterval`
        assert_eq!(delivered[1][2..], [cmd::READ, 0x00, 0x00]);
        let mut payload = vec![0x00, 0x00, 0x00, 0x23];
        payload.extend(14_400u32.to_le_bytes());
        let header = zcl::Header {
            cluster_specific: false,
            reserved_frame_type: false,
            reserved_bits: 0,
            manufacturer_code: None,
            server_to_client: true,
            disable_default_response: true,
            seq: delivered[1][1],
            command: cmd::READ_RSP,
        };
        let frame = Frame { header, payload };
        let reply = ZclReply {
            frame,
            nwk: NWK,
            cluster: 0x0020,
            endpoint: 1,
            lqi: 100,
            group: 0,
        };
        assert!(c.requests.resolve_zcl(&reply));
        task.await.unwrap();
        assert_eq!(c.device(SENSOR).unwrap().checkin_interval(), Some(3600.0));
        assert_eq!(c.lock().pending.timeout(SENSOR), 3_600_000);
        let delivered = sleepy.take_delivered();
        assert_eq!(delivered.len(), 1);
        assert!(is_fast_poll_stop(&delivered[0]));
    }

    /// A failed check-in still stops fast polling, and is answered with a FAILURE default
    /// response (client to server, no default response asked for).
    #[tokio::test(start_paused = true)]
    async fn a_failed_check_in_gets_a_failure_default_response() {
        let (c, _host, sleepy) = sensor(json!({}));
        c.check_in(SENSOR, 1, check_in()).await;
        let delivered = sleepy.take_delivered();
        assert_eq!(delivered.len(), 4, "{delivered:x?}");
        assert_eq!(delivered[0], checkin_rsp(true));
        assert_eq!(delivered[1][2], cmd::READ);
        assert!(is_fast_poll_stop(&delivered[2]));
        assert_eq!(delivered[3], [0x10, 5, cmd::DEFAULT_RSP, 0x00, 0x01]);
        assert_eq!(c.device(SENSOR).unwrap().checkin_interval(), None);
    }

    /// herdsman-converters' `m.quirkCheckinInterval(3600)` sets `device.checkinInterval`, whose
    /// setter resets `pendingRequestTimeout`.
    #[tokio::test]
    async fn the_checkin_interval_quirk_sets_the_timeout() {
        let ieee = Ieee(0x0015_8d00_0123_4567);
        let record = json!({
            "id": 2, "type": "EndDevice", "ieeeAddr": ieee, "nwkAddr": 4660, "epList": [1],
            "endpoints": {}, "interviewCompleted": true, "meta": {}
        });
        let (zigbee, _host) = test_core("checkin-quirk", &[record]);
        assert_eq!(zigbee.lock().pending.timeout(ieee), 0);
        let quirk = Action::set_device_field(DeviceField::CheckinInterval, 3600);
        zigbee.execute(ieee, &quirk).await.unwrap();
        assert_eq!(zigbee.lock().pending.timeout(ieee), 3_600_000);
        let dev = zigbee.device(ieee).unwrap();
        assert_eq!(dev.extra["checkinInterval"], json!(3600));
    }
}
