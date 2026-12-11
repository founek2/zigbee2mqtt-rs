//! IAS zone enrollment: the coordinator writes itself as the zone's CIE address and sends an
//! enroll response (zigbee-herdsman's interview and its answer to a `zoneEnrollReq`;
//! herdsman-converters' configure check `ensureLumiIasEnrollment` is
//! `devices::Action::EnsureIasEnrollment`, lowered in `devices`).

use std::sync::Arc;

use anyhow::{Context, Result};
use serde_json::json;

use super::Zigbee;
use super::request::ZclRequest;
use devices::{ZclAction, ZclOptions};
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
};

/// ssIasZone `enrollRsp` ([`ss_ias_zone::EnrollRsp::accept`]), not waiting for an answer.
pub(super) fn enroll_response(nwk: u16, endpoint: u8) -> ZclRequest {
    ZclRequest::command(nwk, endpoint, &ss_ias_zone::EnrollRsp::accept()).wait(false)
}

impl Zigbee {
    /// Writes the coordinator as CIE address of the zone on `endpoint` and enrolls it.
    pub(super) async fn enroll_ias_zone(self: &Arc<Self>, ieee: Ieee, endpoint: u8) -> Result<()> {
        let write = ZclAction::write(
            "ssIasZone",
            vec![("iasCieAddr".into(), None, json!(self.network.ieee))],
        )
        .endpoint(endpoint);
        self.execute_zcl(ieee, &write, &IMMEDIATE)
            .await
            .context("IAS CIE address")?;
        let nwk = self.device_snapshot(ieee)?.nwk_addr;
        let enroll = enroll_response(nwk, endpoint).send_policy(IMMEDIATE.send_policy);
        self.zcl_request(enroll).await.context("IAS enroll")?;
        Ok(())
    }
}
