//! Reads with checks or batching, and reporting scaled by cached divisors.

use std::sync::Arc;

use anyhow::{Result, anyhow, bail};
use serde_json::{Value as Json, json};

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

    /// [`devices::Action::ExpectRead`]: the read must answer `attribute` = `value`.
    pub(super) async fn expect_read(
        self: &Arc<Self>,
        ieee: Ieee,
        action: &ZclAction,
        attribute: &str,
        value: &Json,
        error: &str,
    ) -> Result<()> {
        let values = self
            .execute_zcl(ieee, action, &ZclOptions::default())
            .await?;
        if values.get(attribute) != Some(value) {
            bail!("{error}");
        }
        Ok(())
    }

    /// [`devices::Action::ReadResult`]: logs the values read, publishes them as
    /// `state_property`.
    pub(super) async fn read_result(
        self: &Arc<Self>,
        ieee: Ieee,
        action: &ZclAction,
        state_property: Option<&str>,
    ) -> Result<()> {
        let values = self
            .execute_zcl(ieee, action, &ZclOptions::default())
            .await?;
        let (cluster, _) = action.target();
        tracing::info!(
            "Read result of '{cluster}': {}",
            Json::Object(values.clone())
        );
        if let Some(property) = state_property {
            let state = devices::Payload::from_iter([(property.to_string(), Json::Object(values))]);
            self.host()
                .publish_state(protocol::types::EntityId::Device(ieee), state);
        }
        Ok(())
    }

    /// [`devices::Action::ScaledReporting`]: the reportable change scaled by the cached
    /// divisor / multiplier attributes of the cluster.
    pub(super) async fn scaled_reporting(
        self: &Arc<Self>,
        ieee: Ieee,
        divisor: &str,
        multiplier: &str,
        action: &ZclAction,
    ) -> Result<()> {
        let ZclAction::ConfigureReporting {
            endpoint,
            cluster,
            attribute,
            min,
            max,
            change,
        } = action
        else {
            bail!("scaled reporting needs a configure reporting action");
        };
        let dev = self.device_snapshot(ieee)?;
        let cached = |attr: &str| {
            dev.endpoints
                .values()
                .filter(|e| endpoint.is_none_or(|ep| e.ep_id == ep))
                .find_map(|e| e.cached_attribute(cluster, attr))
                .and_then(Json::as_f64)
                .ok_or_else(|| anyhow!("{cluster}/{attr} unknown, read it first"))
        };
        let change = scaled_change(change, cached(divisor)?, cached(multiplier)?);
        let scaled = ZclAction::ConfigureReporting {
            endpoint: *endpoint,
            cluster: cluster.clone(),
            attribute: attribute.clone(),
            min: *min,
            max: *max,
            change,
        };
        self.execute_zcl(ieee, &scaled, &ZclOptions::default())
            .await
            .map(drop)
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

#[expect(
    clippy::cast_possible_truncation,
    reason = "the reportable change is sent as an integer of the attribute type"
)]
fn scaled_change(change: &Json, divisor: f64, multiplier: f64) -> Json {
    match change.as_f64() {
        Some(c) if multiplier != 0.0 => json!((c * divisor / multiplier).trunc() as i64),
        _ => change.clone(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reporting_change_is_scaled_by_divisor_and_multiplier() {
        // 5 W with acPowerDivisor 10 / multiplier 1 -> 50 raw units
        assert_eq!(scaled_change(&json!(5.0), 10.0, 1.0), json!(50));
        // 0.1 kWh with divisor 1000 -> 100
        assert_eq!(scaled_change(&json!(0.1), 1000.0, 1.0), json!(100));
        // 0.05 A with divisor 1 -> truncated to 0
        assert_eq!(scaled_change(&json!(0.05), 1.0, 1.0), json!(0));
        assert_eq!(scaled_change(&json!(5), 10.0, 0.0), json!(5));
    }
}
