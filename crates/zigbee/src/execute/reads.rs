//! herdsman `Device.ping`.

use std::sync::Arc;

use crate::{CoreResult, Zigbee};
use devices::{ZclAction, ZclOptions};
use protocol::types::Ieee;
use protocol::zcl::SendPolicy;

impl Zigbee {
    /// herdsman `Device.ping(disableRecovery)`: reads genBasic `zclVersion` from the endpoint
    /// with genBasic (else the first one), `sendPolicy: "immediate"`.
    pub async fn ping(self: &Arc<Self>, ieee: Ieee, disable_recovery: bool) -> CoreResult<()> {
        let dev = self.device_snapshot(ieee)?;
        let endpoint = dev
            .endpoint_with_input_cluster(0x0000)
            .or_else(|| dev.first_endpoint());
        let read = ZclAction::read("genBasic", ["zclVersion"]).endpoint(endpoint);
        let options = ZclOptions {
            disable_recovery,
            ..ZclOptions::send_policy(SendPolicy::Immediate)
        };
        self.execute_zcl(ieee, &read, &options).await?;
        Ok(())
    }
}
