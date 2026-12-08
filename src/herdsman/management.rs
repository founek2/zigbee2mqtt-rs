//! Network and device management requested through the bridge API.

use std::sync::Arc;
use std::time::Duration;

use anyhow::{Context, Result};
use serde_json::{Map, Value as Json};

use super::{Controller, ControllerEvent};
use crate::adapter::JoinScope;
use crate::protocol::{install_code, zdo};
use crate::types::Ieee;
use crate::util::now_ms;

/// How [`Controller::remove_device`] removes a device.
#[derive(Debug, Clone, Copy, Default)]
pub struct RemoveDevice {
    /// Forget it without asking it to leave.
    pub force: bool,
    /// Add it to `blocklist`.
    pub block: bool,
    /// Keep its settings in `configuration.yaml`.
    pub keep_config: bool,
}

impl Controller {
    /// zigbee-herdsman `permitJoin(time, device)`: opens joining for `seconds` (at most 254) on
    /// the whole network, or only through the router `via` (IEEE address; the coordinator opens
    /// the whole network, as with herdsman's EmberZNet adapter). `0` closes joining.
    pub async fn permit_join(self: &Arc<Self>, seconds: u64, via: Option<&str>) -> Result<()> {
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
        self.lock().permit_join_end = end;
        self.emit(ControllerEvent::InfoChanged);
        if secs > 0 {
            let this = self.clone();
            tokio::spawn(async move {
                tokio::time::sleep(Duration::from_secs(secs.into())).await;
                let expired = {
                    let mut inner = this.lock();
                    let expired = inner.permit_join_end.is_some_and(|e| e <= now_ms());
                    if expired {
                        inner.permit_join_end = None;
                    }
                    expired
                };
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
    pub async fn add_install_code(&self, code: &str) -> Result<()> {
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
    pub async fn lqi_table(&self, nwk: u16) -> Result<Vec<zdo::Neighbor>> {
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
    pub async fn routing_table(&self, nwk: u16) -> Result<Vec<zdo::Route>> {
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
    pub(super) async fn request_leave(&self, nwk: u16, ieee: Ieee) -> Result<()> {
        let rsp = self
            .zdo_request(nwk, zdo::cluster::MGMT_LEAVE_REQ, |s| {
                zdo::mgmt_leave_req(s, ieee, false)
            })
            .await?;
        zdo::parse_status_rsp(&rsp)
    }

    /// zigbee2mqtt `device/remove`: blocks the device (`block`), asks it to leave (unless
    /// `force`), then forgets it, and its settings unless `keep_config`.
    pub async fn remove_device(&self, ieee: &str, how: RemoveDevice) -> Result<()> {
        let dev = self.device_snapshot(ieee)?;
        if how.block {
            self.lock().config.block_device(ieee)?;
        }
        if !how.force {
            let device = dev.ieee()?;
            self.request_leave(dev.nwk_addr, device).await.context(
                "device did not confirm leaving the network (use force to remove anyway)",
            )?;
        }
        let friendly_name = {
            let mut inner = self.lock();
            let name = inner.config.friendly_name(ieee);
            self.forget_device(&mut inner, ieee);
            if !how.keep_config {
                inner.config.remove_device(ieee)?;
            }
            name
        };
        self.emit(ControllerEvent::DeviceRemoved {
            ieee: ieee.to_string(),
            friendly_name,
        });
        self.emit(ControllerEvent::DevicesChanged);
        // the settings in `bridge/info` (`devices`, `blocklist`) changed
        self.emit(ControllerEvent::InfoChanged);
        Ok(())
    }

    /// Changes the friendly name, returns the old one.
    pub fn rename_device(
        &self,
        ieee: &str,
        to: &str,
        homeassistant_rename: bool,
    ) -> Result<String> {
        let from = {
            let mut inner = self.lock();
            let from = inner.config.friendly_name(ieee);
            inner.config.rename_device(ieee, to)?;
            from
        };
        self.emit(ControllerEvent::DeviceRenamed {
            ieee: ieee.to_string(),
            from: from.clone(),
            homeassistant_rename,
        });
        self.emit(ControllerEvent::DevicesChanged);
        // republish the state under the new name
        self.publish_state(ieee, Map::new());
        Ok(from)
    }

    /// `bridge/request/options`: changes the settings in configuration.yaml. Returns the changed
    /// settings (dotted paths); changes of settings outside `live` (a path, or a section whose
    /// settings are all live) mark a restart as required.
    pub fn apply_options(&self, options: &Map<String, Json>, live: &[&str]) -> Result<Vec<String>> {
        let is_live = |path: &str| {
            live.iter()
                .any(|l| path == *l || path.strip_prefix(l).is_some_and(|r| r.starts_with('.')))
        };
        let changed = {
            let mut inner = self.lock();
            let changed = inner.config.apply_options(options)?;
            if changed.iter().any(|c| !is_live(c)) {
                inner.restart_required = true;
            }
            changed
        };
        self.emit(ControllerEvent::InfoChanged);
        if changed.iter().any(|c| c.starts_with("devices")) {
            self.emit(ControllerEvent::DevicesChanged);
        }
        Ok(changed)
    }

    /// Changes device options in configuration.yaml, returns the options `(before, after)`.
    pub fn set_device_options(
        &self,
        ieee: &str,
        options: &Map<String, Json>,
    ) -> Result<(Json, Json)> {
        let changed = {
            let mut inner = self.lock();
            let from = Json::Object(inner.config.device(ieee).options);
            inner.config.set_device_options(ieee, options)?;
            (from, Json::Object(inner.config.device(ieee).options))
        };
        self.emit(ControllerEvent::InfoChanged);
        self.emit(ControllerEvent::DevicesChanged);
        Ok(changed)
    }
}
