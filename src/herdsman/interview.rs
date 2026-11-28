//! Device lifecycle: interview, configure and polls.

use std::sync::Arc;
use std::time::Duration;

use anyhow::{Context, Result, anyhow, bail};
use serde_json::{Value as Json, json};

use super::incoming::{IAS_ZONE, IAS_ZONE_ID};
use super::request::ZclRequest;
use super::{Controller, ControllerEvent, InterviewStatus};
use crate::database::{DeviceRecord, EndpointRecord, interview};
use crate::devices::{Action, Definition, ZclAction};
use crate::protocol::zdo;

fn power_source(v: u64) -> &'static str {
    match v & 0x7f {
        1 => "Mains (single phase)",
        2 => "Mains (3 phase)",
        3 => "Battery",
        4 => "DC Source",
        5 => "Emergency mains constantly powered",
        6 => "Emergency mains and transfer switch",
        _ => "Unknown",
    }
}

impl Controller {
    pub async fn interview(self: &Arc<Self>, ieee: &str) {
        let name = {
            let mut inner = self.lock();
            if !inner.interviewing.insert(ieee.to_string()) {
                return;
            }
            if let Some(d) = inner.db.by_ieee_mut(ieee) {
                d.interview_state = Some(interview::IN_PROGRESS.into());
            }
            inner.config.friendly_name(ieee)
        };
        tracing::info!("Starting interview of '{name}'");
        self.emit(ControllerEvent::Interview {
            ieee: ieee.to_string(),
            status: InterviewStatus::Started,
        });
        self.emit(ControllerEvent::DevicesChanged);

        let result = match self.do_interview(ieee).await {
            Err(e) if self.interview_quirks(ieee) => {
                tracing::debug!("Interview of '{name}' completed because of quirks ('{e:#}')");
                Ok(())
            }
            other => other,
        };
        let definition = {
            let mut inner = self.lock();
            inner.interviewing.remove(ieee);
            let Some(d) = inner.db.by_ieee_mut(ieee) else {
                return;
            };
            d.interview_completed = result.is_ok();
            d.interview_state = Some(
                if result.is_ok() {
                    interview::SUCCESSFUL
                } else {
                    interview::FAILED
                }
                .into(),
            );
            let def = self.definition_for(d);
            if let Some(t) = def.as_ref().and_then(|def| def.device_type.clone()) {
                d.device_type = t;
            }
            def
        };
        self.persist();
        match result {
            Ok(()) => {
                tracing::info!(
                    "Successfully interviewed '{name}', device has {}",
                    definition.as_ref().map_or(
                        "no definition (not supported)".into(),
                        |d| format!("model '{}'", d.model)
                    )
                );
                self.emit(ControllerEvent::Interview {
                    ieee: ieee.to_string(),
                    status: InterviewStatus::Successful,
                });
                self.emit(ControllerEvent::DevicesChanged);
                if let Some(def) = definition {
                    self.configure(ieee, &def).await;
                    self.start_polls(ieee, &def);
                }
            }
            Err(e) => {
                tracing::error!("Failed to interview '{name}': {e:#}");
                self.emit(ControllerEvent::Interview {
                    ieee: ieee.to_string(),
                    status: InterviewStatus::Failed,
                });
                self.emit(ControllerEvent::DevicesChanged);
            }
        }
    }

    /// zigbee-herdsman `interviewQuirks`: Tuya and Xiaomi/Aqara end devices often fail parts of
    /// the interview but work once their modelID (reported by the device itself) is known.
    fn interview_quirks(&self, ieee: &str) -> bool {
        self.update_device(ieee, |d| {
            let basic = |a: &str| {
                d.endpoints
                    .values()
                    .find_map(|e| e.cached_attribute("genBasic", a))
                    .and_then(Json::as_str)
                    .map(String::from)
            };
            if d.model_id.is_none() {
                d.model_id = basic("modelId");
            }
            if d.manuf_name.is_none() {
                d.manuf_name = basic("manufacturerName");
            }
            let model = d.model_id.clone().unwrap_or_default();
            let manuf = d.manuf_name.clone().unwrap_or_default();
            let re_ts = model.starts_with("TS") && model[2..].chars().all(|c| c.is_ascii_digit());
            let re_tz = (manuf.starts_with("_TZ") && manuf[3..].contains('_'))
                || manuf.starts_with("_TYZB01_");
            if manuf == "HOBEIAN" || (d.model_id.is_some() && re_ts && re_tz) {
                d.power_source.get_or_insert_with(|| "Battery".into());
                true
            } else if model.starts_with("lumi.") && model.len() > 5 {
                if d.device_type == "Unknown" {
                    d.device_type = "EndDevice".into();
                }
                d.manuf_id.get_or_insert(4151);
                d.manuf_name.get_or_insert_with(|| "LUMI".into());
                d.power_source.get_or_insert_with(|| "Battery".into());
                true
            } else {
                [
                    "3RWS18BZ",
                    "MULTI-MECI--EA01",
                    "MOT003",
                    "C-ZB-SEDC",
                    "C-ZB-SEMO",
                    "CS-T9C-A0-BG",
                    "SNZB-01",
                ]
                .contains(&model.as_str())
            }
        })
        .unwrap_or(false)
    }

    async fn do_interview(self: &Arc<Self>, ieee: &str) -> Result<()> {
        let nwk = self.device_snapshot(ieee)?.nwk_addr;
        let mut last_err = None;
        let mut node = None;
        for _ in 0..3 {
            match self
                .zdo_request(nwk, zdo::cluster::NODE_DESCRIPTOR_REQ, |s| {
                    zdo::node_descriptor_req(s, nwk)
                })
                .await
            {
                Ok(rsp) => {
                    node = Some(zdo::parse_node_descriptor_rsp(&rsp)?);
                    break;
                }
                Err(e) => last_err = Some(e),
            }
        }
        let node = node.ok_or_else(|| last_err.unwrap_or_else(|| anyhow!("node descriptor")))?;
        if node.manufacturer_code == 4619 && node.device_type() == "EndDevice" {
            // zigbee-herdsman: give Tuya end devices some time to pair, otherwise they leave
            tracing::debug!("Interview - detected Tuya end device, waiting 10 seconds...");
            tokio::time::sleep(Duration::from_secs(10)).await;
        }
        let eps = zdo::parse_active_ep_rsp(
            &self
                .zdo_request(nwk, zdo::cluster::ACTIVE_EP_REQ, |s| {
                    zdo::active_ep_req(s, nwk)
                })
                .await?,
        )?;
        let mut endpoints = vec![];
        for ep in &eps {
            let rsp = self
                .zdo_request(nwk, zdo::cluster::SIMPLE_DESCRIPTOR_REQ, |s| {
                    zdo::simple_descriptor_req(s, nwk, *ep)
                })
                .await?;
            endpoints.push(zdo::parse_simple_descriptor_rsp(&rsp)?);
        }
        self.update_device(ieee, |d| {
            d.device_type = node.device_type().into();
            d.manuf_id = Some(node.manufacturer_code);
            d.ep_list.clone_from(&eps);
            for sd in &endpoints {
                let ep = d.endpoint_mut(sd.endpoint);
                *ep = EndpointRecord {
                    prof_id: Some(sd.profile_id),
                    ep_id: sd.endpoint,
                    dev_id: Some(sd.device_id),
                    in_cluster_list: sd.input_clusters.clone(),
                    out_cluster_list: sd.output_clusters.clone(),
                    ..std::mem::take(ep)
                };
            }
        })
        .ok_or_else(|| anyhow!("device removed during interview"))?;

        // Basic cluster
        let basic_ep = endpoints
            .iter()
            .find(|e| e.input_clusters.contains(&0x0000))
            .or(endpoints.first())
            .map_or(1, |e| e.endpoint);
        for attrs in [
            &["manufacturerName", "modelId", "powerSource"][..],
            &[
                "zclVersion",
                "appVersion",
                "stackVersion",
                "hwVersion",
                "dateCode",
                "swBuildId",
            ][..],
        ] {
            let action = Action::Zcl(ZclAction::Read {
                endpoint: Some(basic_ep),
                cluster: "genBasic".into(),
                attributes: attrs.iter().map(|a| (*a).to_string()).collect(),
                manufacturer_code: None,
            });
            if let Err(e) = self.execute(ieee, &action).await {
                tracing::debug!("{ieee}: reading {attrs:?} failed: {e}");
            }
        }
        let has_model = self
            .update_device(ieee, |d| {
                let cache = d.endpoint(basic_ep).cloned().unwrap_or_default();
                let get = |a: &str| cache.cached_attribute("genBasic", a).cloned();
                d.model_id = get("modelId").and_then(|v| v.as_str().map(String::from));
                d.manuf_name = get("manufacturerName").and_then(|v| v.as_str().map(String::from));
                d.power_source = get("powerSource")
                    .and_then(|v| v.as_u64())
                    .map(|v| power_source(v).to_string());
                d.zcl_version = get("zclVersion").and_then(|v| v.as_u64());
                d.app_version = get("appVersion").and_then(|v| v.as_u64());
                d.stack_version = get("stackVersion").and_then(|v| v.as_u64());
                d.hw_version = get("hwVersion").and_then(|v| v.as_u64());
                d.date_code = get("dateCode").and_then(|v| v.as_str().map(String::from));
                d.sw_build_id = get("swBuildId").and_then(|v| v.as_str().map(String::from));
                d.model_id.is_some()
            })
            .ok_or_else(|| anyhow!("device removed during interview"))?;
        if !has_model {
            bail!("device did not report its modelId");
        }

        // IAS zone enrollment
        if let Some(ep) = endpoints
            .iter()
            .find(|e| e.input_clusters.contains(&IAS_ZONE))
            .map(|e| e.endpoint)
        {
            let write = Action::Zcl(ZclAction::Write {
                endpoint: Some(ep),
                cluster: "ssIasZone".into(),
                attributes: vec![("iasCieAddr".into(), None, json!(self.network.ieee))],
                manufacturer_code: None,
                disable_response: false,
            });
            self.execute(ieee, &write)
                .await
                .context("IAS CIE address")?;
            let enroll =
                ZclRequest::specific(nwk, ep, IAS_ZONE, 0x00, vec![0x00, IAS_ZONE_ID]).wait(false);
            self.zcl_request(enroll).await.context("IAS enroll")?;
        }
        Ok(())
    }

    /// Runs the definition's configure steps (zigbee2mqtt `configure` extension).
    pub async fn configure(self: &Arc<Self>, ieee: &str, def: &Definition) {
        if def.configure.is_empty() {
            return;
        }
        let name = self.friendly_name(ieee);
        tracing::info!("Configuring '{name}'");
        let mut failed = 0;
        for action in &def.configure {
            if let Err(e) = self.execute(ieee, action).await {
                failed += 1;
                tracing::warn!("Configure step of '{name}' failed: {e:#}");
            }
        }
        self.update_device(ieee, |d| d.meta.insert("configured".into(), json!(1)));
        if failed == 0 {
            tracing::info!("Successfully configured '{name}'");
        } else {
            tracing::warn!("Configured '{name}' with {failed} failed step(s)");
        }
        self.emit(ControllerEvent::DevicesChanged);
    }

    /// herdsman `m.poll()`; the interval option is read when the polls start.
    pub fn start_polls(self: &Arc<Self>, ieee: &str, def: &Definition) {
        let options = self.device_settings(ieee).options;
        for poll in &def.poll {
            let Some(secs) = poll.interval(&options) else {
                tracing::debug!("Not polling {ieee}, poll interval is <= 0");
                continue;
            };
            let this = self.clone();
            let ieee = ieee.to_string();
            let poll = poll.clone();
            tokio::spawn(async move {
                let mut tick = tokio::time::interval(Duration::from_secs(secs));
                tick.tick().await; // first tick is immediate
                loop {
                    tick.tick().await;
                    if this.device(&ieee).is_none() {
                        break;
                    }
                    for a in &poll.actions {
                        if let Err(e) = this.execute(&ieee, a).await {
                            tracing::debug!("Poll of {ieee} failed: {e}");
                        }
                    }
                }
            });
        }
    }

    /// Starts polls and pending configures for devices loaded from the database.
    pub fn start_devices(self: &Arc<Self>) {
        let devices: Vec<DeviceRecord> = self.devices();
        for d in devices {
            let Some(def) = self.definition_for(&d) else {
                continue;
            };
            self.start_polls(&d.ieee_addr, &def);
            if !d.meta.contains_key("configured") && self.adapter.is_some() {
                let this = self.clone();
                tokio::spawn(async move { this.configure(&d.ieee_addr, &def).await });
            }
        }
    }
}
