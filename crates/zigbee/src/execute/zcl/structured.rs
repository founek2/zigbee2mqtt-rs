//! [`ZclAction::WriteStructured`]: herdsman's `endpoint.writeStructured`.

use anyhow::{Result, anyhow};

use super::ZclTarget;
use crate::Zigbee;
use devices::StructuredRecord;
use protocol::zcl::{self, cmd};

impl Zigbee {
    /// Sends the records in one Write Attributes Structured and waits for its response (unless
    /// `disable_response`), which herdsman doesn't check (`TODO: support
    /// writeStructuredResponse`). Attributes are
    /// resolved with the device's custom clusters; the manufacturer code is the one given, else
    /// the cluster's (herdsman's `zclCommand`, which doesn't look at the attributes).
    pub(super) async fn zcl_write_structured(
        &self,
        t: &ZclTarget<'_>,
        records: &[StructuredRecord],
        manufacturer_code: Option<u16>,
        disable_response: bool,
    ) -> Result<()> {
        let clusters = t.clusters();
        let ids = (records.iter())
            .map(|r| {
                (clusters.resolve_attribute(t.cluster, &r.attribute))
                    .map(|(id, ..)| id)
                    .ok_or_else(|| anyhow!("unknown attribute '{}'", r.attribute))
            })
            .collect::<Result<Vec<_>>>()?;
        let encoded: Vec<_> = (ids.iter().zip(records))
            .map(|(id, r)| (*id, r.selector.as_ref(), r.data_type, &r.value))
            .collect();
        let payload = zcl::encode_write_structured(&encoded)?;
        let manufacturer_code = clusters.request_manufacturer(t.cluster, manufacturer_code);
        let req =
            (t.global(cmd::WRITE_STRUCTURED, payload, manufacturer_code)).wait(!disable_response);
        self.zcl_request(req).await?;
        Ok(())
    }
}
