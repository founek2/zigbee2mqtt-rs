//! IAS zone enrollment: the coordinator writes itself as the zone's CIE address and sends an
//! enroll response (zigbee-herdsman's interview and its answer to a `zoneEnrollReq`;
//! herdsman-converters' configure check `ensureLumiIasEnrollment` is
//! `devices::Action::EnsureIasEnrollment`, lowered in `devices`).

use std::sync::Arc;
use std::time::Duration;

use anyhow::{Result, bail, ensure};
use serde_json::json;
use tokio::time::sleep;

use super::Zigbee;
use super::request::ZclRequest;
use devices::{Fields, Payload, ZclAction, ZclOptions, ias_enrolled};
use protocol::types::Ieee;
use protocol::zcl::SendPolicy;
use protocol::zcl::specific::ss_ias_zone;

/// herdsman's IAS enrollment (interview and herdsman-converters' `ensureLumiIasEnrollment`)
/// sends with `sendPolicy: "immediate"`.
const IMMEDIATE: ZclOptions = ZclOptions {
    profile: None,
    send_policy: Some(SendPolicy::Immediate),
    disable_recovery: false,
    src_endpoint: None,
    no_manufacturer_code: false,
    timeout_ms: None,
    default_response: false,
    write_undivided: false,
    tsn: None,
    reserved_bits: 0,
    server_to_client: None,
};

/// herdsman's pause before the enroll response, and before each check that follows it.
const ENROLL_PAUSE: Duration = Duration::from_millis(500);

/// ssIasZone `enrollRsp` ([`ss_ias_zone::EnrollRsp::accept`]), not waiting for an answer.
pub(super) fn enroll_response(nwk: u16, endpoint: u8) -> ZclRequest {
    ZclRequest::command(nwk, endpoint, &ss_ias_zone::EnrollRsp::accept()).wait(false)
}

impl Zigbee {
    /// herdsman's interview of a zone: unless it is enrolled with the coordinator already,
    /// writes the coordinator as its CIE address, sends the enroll response (a zone that asks
    /// for it gets one too) and waits until the zone says it is enrolled.
    pub(super) async fn enroll_ias_zone(self: &Arc<Self>, ieee: Ieee, endpoint: u8) -> Result<()> {
        let coordinator = self.network.ieee;
        let before = self.ias_zone(ieee, endpoint).await?;
        if ias_enrolled(&before, coordinator) {
            tracing::debug!("Interview - IAS - already enrolled, skipping enroll");
            return Ok(());
        }
        tracing::debug!("Interview - IAS - enrolling '{ieee}' endpoint '{endpoint}'");
        let cie = vec![("iasCieAddr".into(), None, json!(coordinator))];
        let write = ZclAction::write("ssIasZone", cie).endpoint(endpoint);
        self.execute_zcl(ieee, &write, &IMMEDIATE).await?;
        sleep(self.pace().of(ENROLL_PAUSE)).await;
        let nwk = self.device_snapshot(ieee)?.nwk_addr;
        let enroll = enroll_response(nwk, endpoint).send_policy(IMMEDIATE.send_policy);
        self.zcl_request(enroll).await?;
        for _ in 0..20 {
            sleep(self.pace().of(ENROLL_PAUSE)).await;
            let after = self.ias_zone(ieee, endpoint).await?;
            if after.get_u64("zoneState") == Some(1) {
                return Ok(());
            }
        }
        // herdsman's text, its parentheses included
        bail!("Interview failed because of failed IAS enroll (zoneState didn't change ('{ieee}')")
    }

    async fn ias_zone(self: &Arc<Self>, ieee: Ieee, endpoint: u8) -> Result<Payload> {
        let read = ZclAction::read("ssIasZone", ["iasCieAddr", "zoneState"]).endpoint(endpoint);
        let zone = self.execute_zcl(ieee, &read, &IMMEDIATE).await?;
        // herdsman's read fails when one of the attributes does
        ensure!(zone.contains_key("zoneState"), "no zoneState reported");
        Ok(zone)
    }
}
