//! Network management: permit join, install codes, the neighbor and routing tables, asking a
//! device to leave, stopping.

use std::sync::Arc;
use std::time::Duration;

use anyhow::{Context, Result};

use super::{ControllerEvent, CoreResult, Zigbee};
use crate::adapter::JoinScope;
use crate::protocol::{install_code, zdo};
use crate::types::Ieee;
use crate::util::now_ms;

impl Zigbee {
    /// zigbee-herdsman `Controller.stop`: joining is closed and the coordinator backed up
    /// (unless its port is gone), then the core's tasks are cancelled. The application writes
    /// the database afterwards (herdsman's `backup` saves it).
    pub async fn stop(self: &Arc<Self>, adapter_alive: bool) {
        if adapter_alive && self.adapter.is_some() {
            if let Err(e) = self.permit_join(0, None).await {
                tracing::error!("Failed to disable join on stop: {e}");
            }
            self.write_coordinator_backup().await;
        }
        (self.tasks)
            .stop("tasks of the Zigbee core", Duration::from_secs(1))
            .await;
    }

    /// zigbee-herdsman `permitJoin(time, device)`: opens joining for `seconds` (at most 254) on
    /// the whole network, or only through the router `via` (IEEE address; the coordinator opens
    /// the whole network, as with herdsman's EmberZNet adapter). `0` closes joining.
    pub async fn permit_join(self: &Arc<Self>, seconds: u64, via: Option<Ieee>) -> CoreResult<()> {
        let secs = u8::try_from(seconds.min(254)).expect("clamped");
        let router = match via {
            Some(ieee) if secs > 0 => {
                let dev = self.device_snapshot(ieee)?;
                (!dev.is_coordinator()).then(|| (dev.nwk_addr, self.display_name(&dev)))
            }
            _ => None,
        };
        let via_name = router
            .as_ref()
            .map(|(_, n)| format!(" via {n}"))
            .unwrap_or_default();
        if secs > 0 {
            tracing::info!("Zigbee: allowing new devices to join{via_name}.");
        } else {
            tracing::info!("Zigbee: disabling joining new devices.");
        }
        let adapter = self.require_adapter()?;
        match router {
            Some((nwk, _)) => {
                adapter.permit_join(secs, JoinScope::Router).await?;
                let rsp = self
                    .zdo_request(nwk, zdo::cluster::MGMT_PERMIT_JOIN_REQ, |s| {
                        zdo::mgmt_permit_join_req(s, secs)
                    })
                    .await?;
                zdo::parse_status_rsp(&rsp).context("permit join")?;
            }
            None => adapter.permit_join(secs, JoinScope::Network).await?,
        }
        let end = (secs > 0).then(|| now_ms() + i64::from(secs) * 1000);
        self.lock().session.permit_join_until(end);
        self.emit(ControllerEvent::InfoChanged);
        if secs > 0 {
            let this = self.clone();
            self.tasks.spawn(async move {
                tokio::time::sleep(Duration::from_secs(secs.into())).await;
                let expired = this.lock().session.expire_permit_join(now_ms());
                if expired {
                    if let Ok(a) = this.require_adapter() {
                        let _ = a.permit_join(0, JoinScope::Network).await;
                    }
                    this.emit(ControllerEvent::InfoChanged);
                }
            });
        }
        Ok(())
    }

    /// zigbee-herdsman `addInstallCode`: the device of the install code may join with the key
    /// derived from it. A code without CRC may also be an already derived key (old HA 1.2
    /// devices), so that is given as well.
    pub async fn add_install_code(&self, code: &str) -> CoreResult<()> {
        let (ieee, key) = install_code::parse(code)?;
        let (adjusted_key, adjusted) = install_code::check(&key)?;
        if let Some(reason) = adjusted {
            tracing::info!(
                "Install code was adjusted for reason '{}'.",
                reason.as_str()
            );
        }
        tracing::info!("Adding install code for {ieee}.");
        let adapter = self.require_adapter()?;
        adapter.add_install_code(ieee, adjusted_key, false).await?;
        if adjusted == Some(install_code::Adjusted::MissingCrc) {
            adapter.add_install_code(ieee, key, true).await?;
        }
        Ok(())
    }

    /// The neighbor table of a router / the coordinator (Mgmt_Lqi_req, all pages).
    pub async fn lqi_table(&self, nwk: u16) -> CoreResult<Vec<zdo::Neighbor>> {
        let mut all = vec![];
        loop {
            let start = u8::try_from(all.len()).unwrap_or(u8::MAX);
            let rsp = self
                .zdo_request(nwk, zdo::cluster::MGMT_LQI_REQ, |s| {
                    zdo::mgmt_table_req(s, start)
                })
                .await?;
            let (total, page) = zdo::parse_lqi_rsp(&rsp).context("LQI table")?;
            let empty = page.is_empty();
            all.extend(page);
            if empty || all.len() >= usize::from(total) {
                return Ok(all);
            }
        }
    }

    /// The routing table of a router / the coordinator (Mgmt_Rtg_req, all pages).
    pub async fn routing_table(&self, nwk: u16) -> CoreResult<Vec<zdo::Route>> {
        let mut all = vec![];
        loop {
            let start = u8::try_from(all.len()).unwrap_or(u8::MAX);
            let rsp = self
                .zdo_request(nwk, zdo::cluster::MGMT_RTG_REQ, |s| {
                    zdo::mgmt_table_req(s, start)
                })
                .await?;
            let (total, page) = zdo::parse_rtg_rsp(&rsp).context("routing table")?;
            let empty = page.is_empty();
            all.extend(page);
            if empty || all.len() >= usize::from(total) {
                return Ok(all);
            }
        }
    }

    /// Asks a device to leave the network without rejoining (Mgmt_Leave_req) and checks the
    /// status it answers with.
    pub(crate) async fn request_leave(&self, nwk: u16, ieee: Ieee) -> Result<()> {
        let rsp = self
            .zdo_request(nwk, zdo::cluster::MGMT_LEAVE_REQ, |s| {
                zdo::mgmt_leave_req(s, ieee, false)
            })
            .await?;
        zdo::parse_status_rsp(&rsp)
    }
}
