//! Commissioning of a new network.

use std::time::Duration;

use anyhow::{Context, Result, bail};
use zigbee_znp::ids::{commissioning, state};
use zigbee_znp::{Indication, Request};

use super::nv::{self, Nib, item};

use super::strategy::reversed;
use super::*;

impl Manager<'_> {
    /// herdsman `updateCommissioningNvItems`.
    pub(super) async fn update_commissioning_nv(&mut self, options: &NetworkOptions) -> Result<()> {
        tracing::debug!("setting network commissioning parameters");
        let epid = reversed(options.extended_pan_id);
        nv::update(self.znp, item::STARTUP_OPTION, &[0x00]).await?;
        nv::update(self.znp, item::LOGICAL_TYPE, &[LOGICAL_TYPE_COORDINATOR]).await?;
        nv::update(self.znp, item::ZDO_DIRECT_CB, &[0x01]).await?;
        nv::update(
            self.znp,
            item::CHANLIST,
            &options.channel_mask.to_le_bytes(),
        )
        .await?;
        nv::update(self.znp, item::PANID, &options.pan_id.to_le_bytes()).await?;
        nv::update(self.znp, item::EXTENDED_PAN_ID, &epid).await?;
        nv::update(self.znp, item::APS_USE_EXT_PANID, &epid).await?;
        // networkKeyDistribute: false
        nv::update(self.znp, item::PRECFGKEYS_ENABLE, &[0x00]).await?;
        nv::update(self.znp, item::PRECFGKEY, &options.network_key).await
    }

    pub(super) async fn write_configured_flag(&mut self) -> Result<()> {
        tracing::debug!("writing configuration flag to adapter NV memory");
        nv::write(self.znp, item::HAS_CONFIGURED_ZSTACK3, &[CONFIGURED]).await
    }

    /// herdsman `beginCommissioning`: forms a new network with BDB commissioning.
    pub(super) async fn begin_commissioning(
        &mut self,
        options: &NetworkOptions,
        fail_on_collision: bool,
        write_configured: bool,
    ) -> Result<()> {
        if options.pan_id == 0xffff {
            bail!("network commissioning failed - cannot use pan id 65535");
        }
        nv::delete(self.znp, item::NIB).await?;
        self.clear().await?;
        self.update_commissioning_nv(options).await?;
        tracing::debug!("beginning network commissioning");
        self.znp
            .request_ok(Request::BdbSetChannel {
                primary: true,
                channel_mask: options.channel_mask,
            })
            .await
            .context("setting the primary channel")?;
        self.znp
            .request_ok(Request::BdbSetChannel {
                primary: false,
                channel_mask: 0,
            })
            .await
            .context("setting the secondary channel")?;
        self.drain()?;
        self.znp
            .request_ok(Request::BdbStartCommissioning {
                mode: commissioning::FORMATION,
            })
            .await
            .context("starting commissioning")?;
        self.wait_for("network formation", Duration::from_secs(100), |i| matches!(i, Indication::StateChange { state: state::ZB_COORD }))
            .await
            .context("network commissioning timed out - most likely network with the same panId or extendedPanId already exists nearby")?;

        // wait for the NIB to settle (takes a different time on different platforms)
        tracing::debug!("waiting for NIB to settle");
        let mut settled = false;
        for _ in 0..10 {
            tokio::time::sleep(self.nib_settle_delay).await;
            settled = match nv::read(self.znp, item::NIB)
                .await?
                .map(Nib::parse)
                .transpose()?
            {
                Some(nib) => nib.pan_id() != 0xffff && nib.logical_channel() != 0,
                // no NIB item (simulators): the running network tells the same
                None => {
                    let (pan, _, channel, _) = ext_nwk_info(self.znp).await?;
                    pan != 0xffff && channel != 0
                }
            };
            if settled {
                break;
            }
        }
        if !settled {
            bail!("network commissioning failed - timed out waiting for nib to settle");
        }
        let (pan, ..) = ext_nwk_info(self.znp).await?;
        if pan != options.pan_id && fail_on_collision {
            bail!(
                "network commissioning failed - panId collision detected (expected={}, actual={pan})",
                options.pan_id
            );
        }
        tracing::debug!("network commissioned");
        if write_configured {
            self.write_configured_flag().await?;
        }
        Ok(())
    }
}
