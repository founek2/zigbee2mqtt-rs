//! IAS zone enrollment: the coordinator writes itself as the zone's CIE address and sends an
//! enroll response (zigbee-herdsman's interview, and herdsman-converters' configure check
//! `ensureLumiIasEnrollment`).

use std::sync::Arc;
use std::time::Duration;

use anyhow::{Context, Result, bail};
use serde_json::{Map, Value as Json, json};

use super::Zigbee;
use super::incoming::IAS_ZONE_ID;
use super::request::ZclRequest;
use devices::{Fields, ZclAction, ZclOptions};
use protocol::types::Ieee;
use protocol::zcl::SendPolicy;
use protocol::zcl::specific::ss_ias_zone;

/// herdsman's IAS enrollment (interview and herdsman-converters' `ensureLumiIasEnrollment`)
/// sends with `sendPolicy: "immediate"`.
const IMMEDIATE: ZclOptions = ZclOptions {
    profile: None,
    send_policy: Some(SendPolicy::Immediate),
    disable_recovery: false,
};

/// ssIasZone `enrollRsp` (success, zone ID [`IAS_ZONE_ID`]), not waiting for an answer.
pub(super) fn enroll_response(nwk: u16, endpoint: u8) -> ZclRequest {
    let enroll = ss_ias_zone::EnrollRsp {
        enrollrspcode: 0,
        zoneid: IAS_ZONE_ID,
    };
    ZclRequest::command(nwk, endpoint, &enroll).wait(false)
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

    /// [`devices::Action::EnsureIasEnrollment`]: nothing when the zone is enrolled with
    /// the coordinator, else enrolls it and checks the result after 500 ms.
    pub(super) async fn ensure_ias_enrollment(
        self: &Arc<Self>,
        ieee: Ieee,
        endpoint: u8,
    ) -> Result<()> {
        if self.ias_enrolled(&self.read_ias_state(ieee, endpoint).await?) {
            return Ok(());
        }
        self.enroll_ias_zone(ieee, endpoint).await?;
        tokio::time::sleep(Duration::from_millis(500)).await;
        let state = self.read_ias_state(ieee, endpoint).await?;
        if !self.ias_enrolled(&state) {
            bail!(
                "IAS enrollment failed; expected zoneState=1 and iasCieAddr={}, got {}",
                self.network.ieee,
                Json::Object(state)
            );
        }
        Ok(())
    }

    async fn read_ias_state(
        self: &Arc<Self>,
        ieee: Ieee,
        endpoint: u8,
    ) -> Result<Map<String, Json>> {
        let read = ZclAction::read("ssIasZone", ["zoneState", "iasCieAddr"]).endpoint(endpoint);
        self.execute_zcl(ieee, &read, &IMMEDIATE).await
    }

    fn ias_enrolled(&self, state: &Map<String, Json>) -> bool {
        state.get_u64("zoneState") == Some(1)
            && state
                .get_str("iasCieAddr")
                .is_some_and(|a| a.parse::<Ieee>() == Ok(self.network.ieee))
    }
}
