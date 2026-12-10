//! The ping read, and reads in batches.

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

    /// [`devices::Action::ReadInBatches`]: four attributes at a time; a failed batch is
    /// read again attribute by attribute, failures are only logged.
    pub(super) async fn read_in_batches(
        self: &Arc<Self>,
        ieee: Ieee,
        endpoint: Option<u8>,
        cluster: &str,
        attributes: &[String],
    ) {
        let read = |attributes: &[String]| {
            ZclAction::read(cluster, attributes.iter().cloned()).endpoint(endpoint)
        };
        for batch in attributes.chunks(4) {
            let ok = self
                .execute_zcl(ieee, &read(batch), &ZclOptions::default())
                .await
                .is_ok_and(|values| values.len() == batch.len());
            if ok {
                continue;
            }
            for single in batch.chunks(1) {
                let r = self
                    .execute_zcl(ieee, &read(single), &ZclOptions::default())
                    .await;
                if !r.as_ref().is_ok_and(|v| v.len() == 1) {
                    let e = r
                        .err()
                        .map_or_else(|| "not read".into(), |e| format!("{e:#}"));
                    tracing::error!(
                        "Failed to read cluster {cluster} attribute {}: {e}",
                        single[0]
                    );
                }
            }
        }
    }
}
