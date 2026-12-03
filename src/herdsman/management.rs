//! Network and device management requested through the bridge API.

use std::sync::Arc;
use std::time::Duration;

use anyhow::{Context, Result};
use serde_json::{Map, Value as Json};

use super::{Controller, ControllerEvent};
use crate::protocol::zdo;
use crate::util::now_ms;

impl Controller {
    pub async fn permit_join(self: &Arc<Self>, seconds: u64) -> Result<()> {
        let secs = u8::try_from(seconds.min(254)).expect("clamped");
        self.require_adapter()?.permit_join(secs).await?;
        let end = (secs > 0).then(|| now_ms() + i64::from(secs) * 1000);
        self.lock().permit_join_end = end;
        tracing::info!(
            "{}",
            if secs > 0 {
                format!("Zigbee: allowing new devices to join for {secs}s")
            } else {
                "Zigbee: disabling joining new devices".into()
            }
        );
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
                        let _ = a.permit_join(0).await;
                    }
                    this.emit(ControllerEvent::InfoChanged);
                }
            });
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

    /// Asks the device to leave (unless `force`), then forgets it.
    pub async fn remove_device(&self, ieee: &str, force: bool) -> Result<()> {
        let dev = self.device_snapshot(ieee)?;
        if !force {
            let device = dev.ieee()?;
            self.zdo_request(dev.nwk_addr, zdo::cluster::MGMT_LEAVE_REQ, |s| {
                zdo::mgmt_leave_req(s, device, false)
            })
            .await
            .and_then(|r| zdo::parse_status_rsp(&r))
            .context("device did not confirm leaving the network (use force to remove anyway)")?;
        }
        let friendly_name = {
            let mut inner = self.lock();
            let name = inner.config.friendly_name(ieee);
            self.forget_device(&mut inner, ieee);
            inner.config.remove_device(ieee)?;
            name
        };
        self.emit(ControllerEvent::DeviceRemoved {
            ieee: ieee.to_string(),
            friendly_name,
        });
        self.emit(ControllerEvent::DevicesChanged);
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
    /// settings (dotted paths); changes of settings outside `live` mark a restart as required.
    pub fn apply_options(&self, options: &Map<String, Json>, live: &[&str]) -> Result<Vec<String>> {
        let changed = {
            let mut inner = self.lock();
            let changed = inner.config.apply_options(options)?;
            if changed.iter().any(|c| !live.contains(&c.as_str())) {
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
