//! Network management: permit join, install codes, the neighbor and routing tables, asking a
//! device to leave, stopping.

use std::sync::Arc;
use std::time::Duration;

use anyhow::{Context, Result};

use super::green_power::Proxies;
use super::{Changed, CoreResult, Zigbee};
use adapter::JoinScope;
use model::database::DeviceRecord;
use model::util::now_ms;
use protocol::types::{DeviceType, Ieee};
use protocol::{install_code, zdo};

impl Zigbee {
    /// zigbee-herdsman `Controller.stop`: joining is closed and the coordinator backed up
    /// (unless its port is gone), then the core's tasks are cancelled. The application writes
    /// the database afterwards (herdsman's `backup` saves it).
    pub async fn stop(self: &Arc<Self>, adapter_alive: bool) {
        if adapter_alive && self.has_adapter() {
            self.stop_touchlink().await;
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
    /// the whole network, or only through `via` (IEEE address): the coordinator alone, or one
    /// router. `0` closes joining on the whole network.
    pub async fn permit_join(self: &Arc<Self>, seconds: u64, via: Option<Ieee>) -> CoreResult<()> {
        let secs = u8::try_from(seconds.min(254)).expect("clamped");
        let via = match via {
            Some(ieee) if secs > 0 => Some(self.device_snapshot(ieee)?),
            _ => None,
        };
        let router = (via.as_ref())
            .filter(|dev| !dev.is_coordinator())
            .map(|dev| (dev.nwk_addr, self.display_name(dev)));
        // herdsman opens Green Power commissioning through the device given, the coordinator
        // included
        let coordinator = via.as_ref().is_some_and(|dev| dev.is_coordinator());
        let proxies = via.map_or(Proxies::All, |dev| Proxies::One(dev.nwk_addr));
        let via_name = router
            .as_ref()
            .map(|(_, n)| format!(" via {n}"))
            .unwrap_or_default();
        if secs > 0 {
            tracing::info!("Zigbee: allowing new devices to join{via_name}.");
        } else {
            tracing::info!("Zigbee: disabling joining new devices.");
        }
        let link = self.link()?;
        // herdsman closes Green Power commissioning first, and opens it after the network
        if secs == 0 {
            self.green_power_permit_join(0, Proxies::All).await?;
        }
        match router {
            None if coordinator => link.permit_join(secs, JoinScope::Coordinator).await?,
            Some((nwk, _)) => {
                link.permit_join(secs, JoinScope::Router).await?;
                let rsp = self
                    .zdo_request(nwk, zdo::cluster::MGMT_PERMIT_JOIN_REQ, |s| {
                        zdo::mgmt_permit_join_req(s, secs)
                    })
                    .await?;
                zdo::parse_status_rsp(&rsp).context("permit join")?;
            }
            None => link.permit_join(secs, JoinScope::Network).await?,
        }
        if secs > 0 {
            self.green_power_permit_join(secs, proxies).await?;
        }
        let end = (secs > 0).then(|| now_ms() + i64::from(secs) * 1000);
        self.lock().session.permit_join_until(end);
        self.changed(Changed::Info);
        if secs > 0 {
            let this = self.clone();
            self.tasks.spawn(async move {
                tokio::time::sleep(Duration::from_secs(secs.into())).await;
                let expired = this.lock().session.expire_permit_join(now_ms());
                if expired {
                    if let Ok(link) = this.link() {
                        let _ = link.permit_join(0, JoinScope::Network).await;
                    }
                    this.changed(Changed::Info);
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
        let link = self.link()?;
        link.add_install_code(ieee, adjusted_key, false).await?;
        if adjusted == Some(install_code::Adjusted::MissingCrc) {
            link.add_install_code(ieee, key, true).await?;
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

    /// herdsman `Device.removeFromNetwork` without the database part: a Green Power device's
    /// pairing is removed from the proxies, any other device is asked to leave
    /// ([`Self::request_leave`]).
    pub async fn leave_network(&self, dev: &DeviceRecord) -> Result<()> {
        if dev.device_type == DeviceType::GreenPower {
            return self.remove_green_power(dev).await;
        }
        self.request_leave(dev.nwk_addr, dev.ieee_addr).await
    }

    /// Asks a device to leave the network without rejoining (Mgmt_Leave_req) and checks the
    /// status it answers with.
    pub async fn request_leave(&self, nwk: u16, ieee: Ieee) -> Result<()> {
        let rsp = self
            .zdo_request(nwk, zdo::cluster::MGMT_LEAVE_REQ, |s| {
                zdo::mgmt_leave_req(s, ieee, false)
            })
            .await?;
        zdo::parse_status_rsp(&rsp)
    }
}
