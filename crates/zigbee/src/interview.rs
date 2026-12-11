//! Device lifecycle: interview, configure and polls.

use std::sync::Arc;
use std::time::Duration;

use anyhow::{Result, anyhow, bail};
use serde_json::Value as Json;

use super::incoming::IAS_ZONE;
use super::request::POLL_CTRL;
use super::{Changed, ConfigureTrigger, CoreEvent, InterviewStatus, Zigbee};
use devices::{Definition, DeviceEvent, Fields, Payload, ZclAction, ZclOptions};
use model::database::{Change, DeviceRecord, EndpointRecord, InterviewState};
use protocol::types::{DeviceType, EntityId, Ieee};
use protocol::zcl::SendPolicy;
use protocol::zdo;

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

/// herdsman `updateGenBasic(result)`: the genBasic attributes the interview `read` replace the
/// device's; one the device didn't return keeps its value (e.g. a Tuya `swBuildId` decoded from
/// `appVersion` by the configure), whatever the endpoint's attribute cache holds.
fn apply_gen_basic(d: &mut DeviceRecord, read: &Payload) {
    let text = |slot: &mut Option<String>, a: &str| {
        if let Some(v) = read.get_str(a) {
            *slot = Some(v.to_string());
        }
    };
    let number = |slot: &mut Option<u64>, a: &str| {
        if let Some(v) = read.get_u64(a) {
            *slot = Some(v);
        }
    };
    text(&mut d.model_id, "modelId");
    text(&mut d.manuf_name, "manufacturerName");
    if let Some(v) = read.get_u64("powerSource") {
        d.power_source = Some(power_source(v).to_string());
    }
    number(&mut d.zcl_version, "zclVersion");
    number(&mut d.app_version, "appVersion");
    number(&mut d.stack_version, "stackVersion");
    number(&mut d.hw_version, "hwVersion");
    text(&mut d.date_code, "dateCode");
    text(&mut d.sw_build_id, "swBuildId");
}

impl Zigbee {
    pub async fn interview(self: &Arc<Self>, ieee: Ieee) {
        {
            let mut inner = self.lock();
            if !inner.session.start_interview(ieee) {
                return;
            }
            inner.db.update(ieee, Change::Structural, |d| {
                d.interview_state = Some(InterviewState::InProgress);
            });
        }
        let name = self.host().friendly_name(ieee);
        tracing::info!("Starting interview of '{name}'");
        self.emit(CoreEvent::Interview {
            ieee,
            status: InterviewStatus::Started,
        });
        self.run_on_event(ieee, DeviceEvent::Interview);
        self.changed(Changed::Devices);

        let result = match self.do_interview(ieee).await {
            Err(e) if self.interview_quirks(ieee) => {
                tracing::debug!("Interview of '{name}' completed because of quirks ('{e:#}')");
                Ok(())
            }
            other => other,
        };
        let definition = {
            let mut inner = self.lock();
            inner.session.end_interview(ieee);
            let definition = inner.db.update(ieee, Change::Structural, |d| {
                d.interview_completed = result.is_ok();
                d.interview_state = Some(if result.is_ok() {
                    InterviewState::Successful
                } else {
                    InterviewState::Failed
                });
                let def = self.definition_for(d);
                if let Some(t) = def.as_ref().and_then(|def| def.device_type) {
                    d.device_type = t;
                }
                def
            });
            let Some(definition) = definition else {
                return;
            };
            definition
        };
        match result {
            Ok(()) => self.interviewed(ieee, &name, definition),
            Err(e) => {
                tracing::error!("Failed to interview '{name}': {e:#}");
                self.emit(CoreEvent::Interview {
                    ieee,
                    status: InterviewStatus::Failed,
                });
                self.run_on_event(ieee, DeviceEvent::Interview);
                self.changed(Changed::Devices);
            }
        }
    }

    /// herdsman's `deviceInterview` event with status `successful` (a Green Power device has it
    /// when it is created) and what zigbee2mqtt does on it: configure, polls.
    pub(super) fn interviewed(
        self: &Arc<Self>,
        ieee: Ieee,
        name: &str,
        definition: Option<Arc<Definition>>,
    ) {
        tracing::info!(
            "Successfully interviewed '{name}', device has {}",
            match definition.as_ref() {
                Some(d) if d.is_supported() => format!("model '{}'", d.model),
                Some(_) => "no definition (not supported), using a generated one".into(),
                None => "no definition (not supported)".into(),
            }
        );
        self.emit(CoreEvent::Interview {
            ieee,
            status: InterviewStatus::Successful,
        });
        self.run_on_event(ieee, DeviceEvent::InterviewSuccessful);
        self.changed(Changed::Devices);
        if let Some(def) = definition {
            // zigbee2mqtt configures on `deviceInterview` without waiting for it
            self.spawn_configure(ieee, ConfigureTrigger::ZigbeeEvent);
            self.start_polls(ieee, &def);
        }
    }

    /// zigbee-herdsman `interviewQuirks`: Tuya and Xiaomi/Aqara end devices often fail parts of
    /// the interview but work once their modelID (reported by the device itself) is known.
    fn interview_quirks(&self, ieee: Ieee) -> bool {
        self.update_device(ieee, Change::Structural, |d| {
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
                if d.device_type == DeviceType::Unknown {
                    d.device_type = DeviceType::EndDevice;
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

    async fn do_interview(self: &Arc<Self>, ieee: Ieee) -> Result<()> {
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
        if node.manufacturer_code == 4619 && node.device_type() == DeviceType::EndDevice {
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
        self.update_device(ieee, Change::Structural, |d| {
            d.device_type = node.device_type();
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
        let mut read = Payload::new();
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
            let action = ZclAction::read("genBasic", attrs.iter().map(|a| (*a).to_string()))
                .endpoint(basic_ep);
            // herdsman's interview reads with `sendPolicy: "immediate"`
            let immediate = ZclOptions::send_policy(SendPolicy::Immediate);
            match self.execute_zcl(ieee, &action, &immediate).await {
                Ok(values) => read.extend(values),
                Err(e) => tracing::debug!("{ieee}: reading {attrs:?} failed: {e}"),
            }
        }
        let has_model = self
            .update_device(ieee, Change::Structural, |d| {
                apply_gen_basic(d, &read);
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
            self.enroll_ias_zone(ieee, ep).await?;
        }

        let poll_control: Vec<u8> = (endpoints.iter())
            .filter(|e| e.input_clusters.contains(&POLL_CTRL))
            .map(|e| e.endpoint)
            .collect();
        self.bind_poll_control(ieee, &poll_control).await;
        Ok(())
    }

    /// herdsman-converters `m.poll()`: (re)starts the device's polls with the interval of its
    /// options now (on `start`, an interview and `deviceOptionsChanged`); a poll already running
    /// is stopped first. A disabled device isn't polled; a poll ends at its first failed step
    /// (herdsman's `poll` function throws).
    pub fn start_polls(self: &Arc<Self>, ieee: Ieee, def: &Definition) {
        let settings = self.host().device_options(ieee);
        let options = settings.options();
        for (i, poll) in def.poll.iter().enumerate() {
            let key = format!("#poll{i}");
            self.timers.cancel(EntityId::Device(ieee), &key);
            let interval = poll.interval(options).filter(|_| !settings.disabled());
            let Some(secs) = interval else {
                tracing::debug!("Not polling {ieee}, poll interval is <= 0 or disabled");
                continue;
            };
            let this = self.clone();
            let poll = poll.clone();
            let task = self.tasks.spawn(async move {
                let mut tick = tokio::time::interval(Duration::from_secs(secs));
                tick.tick().await; // first tick is immediate
                loop {
                    tick.tick().await;
                    if this.device(ieee).is_none() {
                        break;
                    }
                    for a in &poll.actions {
                        if let Err(e) = this.execute(ieee, a).await {
                            tracing::debug!("Poll of {ieee} failed: {e}");
                            break;
                        }
                    }
                }
            });
            self.timers
                .add(EntityId::Device(ieee), &key, task.abort_handle());
        }
    }

    /// Starts polls, the `start` event hooks and pending configures (routers only) for devices loaded from the
    /// database.
    pub fn start_devices(self: &Arc<Self>) {
        let devices = self.devices();
        for d in devices {
            let Some(def) = self.definition_for(&d) else {
                continue;
            };
            self.start_polls(d.ieee_addr, &def);
            self.run_on_event(d.ieee_addr, DeviceEvent::Start);
        }
        self.configure_on_start();
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use devices::PayloadExt;

    /// herdsman-converters `poll`: a restart takes the device's current
    /// `measurement_poll_interval`, `-1` stops it, and so does disabling the device; a second
    /// start replaces the running poll.
    #[tokio::test]
    async fn poll_follows_the_poll_interval_option() {
        // a Nous DZ plug (TS011F `_TZ3000_2iiimqs9`), polled every 60 s by default
        let ieee = Ieee(0xa4c1_3800_0000_0001);
        let record = json!({
            "id": 2, "type": "Router", "ieeeAddr": ieee, "nwkAddr": 0x1234,
            "manufName": "_TZ3000_2iiimqs9", "modelId": "TS011F", "epList": [1],
            "endpoints": {}, "interviewCompleted": true, "meta": {}
        });
        let (z, host) = crate::test_support::test_core("polls", &[record]);
        let polls = || z.timers.pending(EntityId::Device(ieee));
        z.start_devices();
        assert_eq!(polls(), 1);
        z.start_devices();
        assert_eq!(polls(), 1, "the running poll was replaced");
        let def = z.device(ieee).and_then(|d| z.definition_for(&d)).unwrap();
        let options = |v: Json| {
            json!({"measurement_poll_interval": v})
                .as_object()
                .unwrap()
                .clone()
        };
        host.set_options(ieee, options(json!(-1)), false);
        z.start_polls(ieee, &def);
        assert_eq!(polls(), 0, "-1 disables the poll");
        host.set_options(ieee, options(json!(10)), false);
        z.start_polls(ieee, &def);
        assert_eq!(polls(), 1);
        // herdsman: "Not polling .. since poll interval is <= 0 .. or disabled"
        host.set_options(ieee, options(json!(10)), true);
        z.start_polls(ieee, &def);
        assert_eq!(polls(), 0, "a disabled device isn't polled");
    }

    /// herdsman `updateGenBasic` sets only what the read returned: a Tuya TS0001 fingerbot has no
    /// `swBuildId` (its "1.3.3" is decoded from `appVersion` 115 by `tuyaFirmwareId`), so an
    /// interview keeps it.
    #[test]
    fn interview_keeps_gen_basic_values_not_read() {
        let mut d = DeviceRecord {
            sw_build_id: Some("1.3.3".into()),
            date_code: Some("old".into()),
            ..Default::default()
        };
        let mut read = Payload::new();
        read.set("modelId", json!("TS0001"));
        read.set("manufacturerName", json!("_TZ3210_7vgttna6"));
        read.set("powerSource", json!(3));
        read.set("appVersion", json!(115));
        read.set("dateCode", json!(""));
        // an older value in the attribute cache isn't used
        let mut cached = Payload::new();
        cached.set("swBuildId", json!("0122052017"));
        d.endpoint_mut(1).cache_attributes("genBasic", &cached);
        apply_gen_basic(&mut d, &read);
        assert_eq!(d.sw_build_id.as_deref(), Some("1.3.3"));
        assert_eq!(d.date_code.as_deref(), Some(""));
        assert_eq!(d.model_id.as_deref(), Some("TS0001"));
        assert_eq!(d.power_source.as_deref(), Some("Battery"));
        assert_eq!(d.app_version, Some(115));
    }
}
