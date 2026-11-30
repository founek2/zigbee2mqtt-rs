//! Incoming adapter events: ZDO / ZCL messages, joins and leaves.

use std::sync::Arc;

use serde_json::json;
use tokio::sync::mpsc;

use super::request::ZclRequest;
use super::{Controller, ControllerEvent, OtaFrame};
use crate::adapter::{AdapterEvent, COORDINATOR_ENDPOINT, HA_PROFILE};
use crate::database::{DeviceRecord, InterviewState};
use crate::devices::MessageType;
use crate::devices::{Definition, Meta, Payload, ZclMessage};
use crate::protocol::zcl::{self, Frame, cmd};
use crate::protocol::{ota, zdo};
use crate::types::DeviceType;
use crate::util::now_ms;

pub(super) const IAS_ZONE: u16 = 0x0500;
pub(super) const IAS_ZONE_ID: u8 = 23;
const TUYA: u16 = 0xef00;

/// Where a ZCL frame came from.
#[derive(Clone, Copy)]
struct Source {
    nwk: u16,
    endpoint: u8,
    lqi: u8,
    /// APS group, 0 for none
    group: u16,
}

impl Controller {
    pub fn spawn_event_loop(self: &Arc<Self>, mut events: mpsc::Receiver<AdapterEvent>) {
        let this = self.clone();
        tokio::spawn(async move {
            while let Some(event) = events.recv().await {
                this.handle_event(event);
            }
            tracing::error!("Adapter event stream ended");
        });
    }

    fn handle_event(self: &Arc<Self>, event: AdapterEvent) {
        match event {
            AdapterEvent::Message {
                sender,
                profile,
                cluster,
                src_endpoint,
                data,
                lqi,
                group,
                ..
            } => {
                if profile == zdo::PROFILE {
                    self.handle_zdo(sender, cluster, data);
                } else {
                    let from = Source {
                        nwk: sender,
                        endpoint: src_endpoint,
                        lqi,
                        group,
                    };
                    self.handle_zcl(from, cluster, &data);
                }
            }
            AdapterEvent::DeviceJoined { nwk, ieee } => {
                self.on_device_joined(nwk, &ieee.to_string(), false);
            }
            AdapterEvent::DeviceLeft { ieee } => self.on_device_left(&ieee.to_string()),
            AdapterEvent::NetworkDown => tracing::error!("Adapter reports network down"),
        }
    }

    fn handle_zdo(self: &Arc<Self>, sender: u16, cluster: u16, data: Vec<u8>) {
        if cluster == zdo::cluster::DEVICE_ANNOUNCE {
            match zdo::parse_device_announce(&data) {
                Ok(a) => self.on_device_joined(a.nwk, &a.ieee.to_string(), true),
                Err(e) => tracing::debug!("Bad device announce: {e}"),
            }
            return;
        }
        self.requests.resolve_zdo(sender, cluster, data);
    }

    fn handle_zcl(self: &Arc<Self>, from: Source, cluster: u16, data: &[u8]) {
        let Source {
            nwk: sender,
            endpoint,
            lqi,
            group,
        } = from;
        let frame = match Frame::parse(data) {
            Ok(f) => f,
            Err(e) => return tracing::debug!("Invalid ZCL frame from {sender:#06x}: {e}"),
        };
        self.requests.resolve_zcl(sender, &frame);

        let Some(dev) = self.device_by_nwk(sender) else {
            return tracing::debug!("ZCL message from unknown device {sender:#06x}");
        };
        let ieee = dev.ieee_addr.clone();
        let def = self.definition_for(&dev);
        let clusters = def.as_deref().map(Definition::clusters).unwrap_or_default();
        let h = frame.header.clone();
        let manuf = h.manufacturer_code;
        let cluster_name = clusters.cluster_name(cluster);
        // a read request of the device: answered like zigbee-herdsman does
        if !h.cluster_specific && h.command == cmd::READ && !h.server_to_client {
            let custom = def.as_deref().and_then(|d| d.time_response);
            self.answer_read_request(sender, endpoint, cluster, &frame, custom);
            return;
        }
        let (msg_type, msg_data): (MessageType, Payload) = if h.cluster_specific {
            match parse_cluster_command(cluster, &h, &frame.payload) {
                Some((name, data)) => (MessageType::Command(name), data),
                // zigbee-herdsman cannot parse the frame: a `raw` message, converters read the
                // frame itself (`ZclMessage::frame`)
                None => (MessageType::Raw, Payload::new()),
            }
        } else {
            match h.command {
                cmd::REPORT => (
                    MessageType::AttributeReport,
                    clusters.named_data(cluster, manuf, zcl::parse_report(&frame.payload)),
                ),
                cmd::READ_RSP => (
                    MessageType::ReadResponse,
                    clusters.named_data(
                        cluster,
                        manuf,
                        zcl::parse_read_response(&frame.payload)
                            .into_iter()
                            .filter_map(|(id, r)| r.ok().map(|v| (id, v))),
                    ),
                ),
                _ => return,
            }
        };

        // OTA requests are answered with their response commands by the OTA service
        // (zigbee-herdsman sends no default response for commands that have a response)
        let ota_request = h.cluster_specific && !h.server_to_client && cluster == ota::CLUSTER;
        if ota_request {
            let frame = OtaFrame {
                endpoint,
                tsn: h.seq,
                command: h.command,
                payload: frame.payload.clone(),
            };
            self.emit(ControllerEvent::OtaCommand {
                ieee: ieee.clone(),
                frame,
            });
        }

        let ias_enroll_request = h.cluster_specific && cluster == IAS_ZONE && h.command == 0x01;
        // default response, as zigbee-herdsman does; the enroll response below acknowledges an
        // enroll request
        if !h.disable_default_response
            && msg_type != MessageType::Raw
            && (h.cluster_specific || h.command == cmd::REPORT)
            && !(ota_request && ota::cmd::has_response(h.command))
            && !ias_enroll_request
        {
            let this = self.clone();
            tokio::spawn(async move {
                let f = Frame {
                    header: zcl::Header {
                        cluster_specific: false,
                        manufacturer_code: h.manufacturer_code,
                        server_to_client: !h.server_to_client,
                        disable_default_response: true,
                        seq: h.seq,
                        command: cmd::DEFAULT_RSP,
                    },
                    payload: vec![h.command, 0x00],
                };
                if let Ok(a) = this.require_adapter() {
                    let _ = a
                        .send_unicast(
                            sender,
                            HA_PROFILE,
                            cluster,
                            COORDINATOR_ENDPOINT,
                            endpoint,
                            &f.encode(),
                        )
                        .await;
                }
            });
        }

        // IAS zone enroll request -> enroll response
        if ias_enroll_request {
            let this = self.clone();
            tokio::spawn(async move {
                let req =
                    ZclRequest::specific(sender, endpoint, IAS_ZONE, 0x00, vec![0x00, IAS_ZONE_ID])
                        .wait(false);
                if let Err(e) = this.zcl_request(req).await {
                    tracing::warn!("IAS enroll response failed: {e}");
                }
            });
        }

        let msg = ZclMessage {
            cluster: cluster_name,
            msg_type,
            endpoint,
            data: msg_data,
            linkquality: lqi,
            tsn: h.seq,
            raw: data.to_vec(),
            group_id: group,
        };
        self.process_message(&ieee, msg);
        self.emit(ControllerEvent::DeviceSeen { ieee });
    }

    fn device_by_nwk(&self, nwk: u16) -> Option<DeviceRecord> {
        self.lock().db.by_nwk(nwk).cloned()
    }

    /// Caches attributes, runs `fromZigbee` converters and publishes the new state.
    fn process_message(self: &Arc<Self>, ieee: &str, msg: ZclMessage) {
        let (dev, options, state) = {
            let mut inner = self.lock();
            let Some(dev) = inner.db.by_ieee_mut(ieee) else {
                return;
            };
            dev.last_seen = Some(now_ms());
            if msg.msg_type.is_attribute_data() {
                dev.endpoint_mut(msg.endpoint)
                    .cache_attributes(&msg.cluster, &msg.data);
            }
            let dev = dev.clone();
            (
                dev,
                inner.config.device(ieee).options,
                inner.states.get(ieee).cloned().unwrap_or_default(),
            )
        };
        let Some(def) = self.definition_for(&dev) else {
            tracing::debug!(
                "{ieee}: {} {} {:?} (no definition)",
                msg.cluster,
                msg.msg_type,
                msg.data
            );
            return;
        };
        let empty = Payload::new();
        let meta = Meta {
            store: self.registry.store(),
            endpoint_name: None,
            endpoints: &def.endpoints,
            model: &def.model,
            device: &dev,
            options: &options,
            state: &state,
            message: &empty,
        };
        let mut payload = self.registry.convert_from_zigbee(&def, &msg, &meta);
        let (before, responses): (Vec<crate::devices::Action>, Vec<crate::devices::Action>) = self
            .registry
            .respond(&def, &msg, &meta)
            .into_iter()
            .partition(|a| matches!(a, crate::devices::Action::PublishBefore(_)));
        for a in before {
            // the same `publish` as from timers
            if let crate::devices::Action::PublishBefore(p) = a {
                self.publish_state(ieee, p);
            }
        }
        if !responses.is_empty() {
            let (this, ieee) = (self.clone(), ieee.to_string());
            tokio::spawn(async move {
                for a in &responses {
                    if let Err(e) = this.execute(&ieee, a).await {
                        tracing::error!("Failed to respond to '{ieee}': {e:#}");
                    }
                }
            });
        }
        tracing::debug!(
            "{ieee}: {} {} {:?} -> {:?}",
            msg.cluster,
            msg.msg_type,
            msg.data,
            payload
        );
        if payload.is_empty() {
            return;
        }
        payload.insert("linkquality".into(), json!(msg.linkquality));
        self.publish_state(ieee, payload);
    }

    /// The definition's `onEvent` `deviceAnnounce` actions (e.g. a Tuya `dataQuery`); failures
    /// are logged like herdsman's `.catch`.
    fn run_on_device_announce(self: &Arc<Self>, ieee: &str) {
        let Some(dev) = self.device_snapshot(ieee).ok() else {
            return;
        };
        let Some(def) = self.definition_for(&dev) else {
            return;
        };
        if def.on_device_announce.is_empty() {
            return;
        }
        let (this, ieee, actions) = (
            self.clone(),
            ieee.to_string(),
            def.on_device_announce.clone(),
        );
        tokio::spawn(async move {
            for a in &actions {
                if let Err(e) = this.execute(&ieee, a).await {
                    tracing::error!("Failed to run device announce step of '{ieee}': {e:#}");
                }
            }
        });
    }

    fn on_device_joined(self: &Arc<Self>, nwk: u16, ieee: &str, announce: bool) {
        let (is_new, needs_interview, name) = {
            let mut inner = self.lock();
            let is_new = inner.db.by_ieee(ieee).is_none();
            if is_new {
                let id = inner.db.next_id();
                inner.db.add(DeviceRecord {
                    id,
                    device_type: DeviceType::Unknown,
                    ieee_addr: ieee.to_string(),
                    nwk_addr: nwk,
                    interview_state: Some(InterviewState::Pending),
                    last_seen: Some(now_ms()),
                    ..Default::default()
                });
                if let Err(e) = inner.config.ensure_device(ieee) {
                    tracing::error!("Failed to add {ieee} to configuration.yaml: {e}");
                }
                inner.last_joined = Some(ieee.to_string());
            }
            let dev = inner.db.by_ieee_mut(ieee).expect("exists");
            dev.nwk_addr = nwk;
            dev.last_seen = Some(now_ms());
            let needs = !dev.is_interviewed() && !inner.interviewing.contains(ieee);
            (is_new, needs, inner.config.friendly_name(ieee))
        };
        if is_new {
            tracing::info!("Device '{name}' joined");
            self.emit(ControllerEvent::DeviceJoined {
                ieee: ieee.to_string(),
            });
        } else if announce {
            tracing::info!("Device '{name}' announced itself");
        }
        if announce && !is_new {
            self.run_on_device_announce(ieee);
        }
        if announce {
            self.emit(ControllerEvent::DeviceAnnounced {
                ieee: ieee.to_string(),
                joined: is_new,
            });
        }
        self.emit(ControllerEvent::DevicesChanged);
        self.emit(ControllerEvent::DeviceSeen {
            ieee: ieee.to_string(),
        });
        if needs_interview {
            let this = self.clone();
            let ieee = ieee.to_string();
            tokio::spawn(async move { this.interview(&ieee).await });
        }
    }

    fn on_device_left(&self, ieee: &str) {
        let friendly_name = {
            let mut inner = self.lock();
            if inner.db.by_ieee(ieee).is_none() {
                return;
            }
            self.forget_device(&mut inner, ieee);
            inner.config.friendly_name(ieee)
        };
        tracing::info!("Device '{friendly_name}' left the network");
        self.emit(ControllerEvent::DeviceLeft {
            ieee: ieee.to_string(),
            friendly_name,
        });
        self.emit(ControllerEvent::DevicesChanged);
    }
}

/// Decodes the cluster specific commands the supported devices send.
fn parse_cluster_command(
    cluster: u16,
    h: &zcl::Header,
    payload: &[u8],
) -> Option<(String, Payload)> {
    let mut r = zcl::Reader::new(payload);
    let mut data = Payload::new();
    let name = match (cluster, h.server_to_client, h.command) {
        (IAS_ZONE, true, 0x00) => {
            data.insert("zonestatus".into(), json!(r.u16().unwrap_or_default()));
            data.insert("extendedstatus".into(), json!(r.u8().unwrap_or_default()));
            data.insert("zoneID".into(), json!(r.u8().unwrap_or_default()));
            data.insert("delay".into(), json!(r.u16().unwrap_or_default()));
            "statusChangeNotification".to_string()
        }
        (IAS_ZONE, true, 0x01) => {
            data.insert("zonetype".into(), json!(r.u16().unwrap_or_default()));
            data.insert("manucode".into(), json!(r.u16().unwrap_or_default()));
            "enrollReq".to_string()
        }
        // manuSpecificTuya (commands sent by the device are herdsman `commandsResponse`)
        (TUYA, true, id @ (0x01 | 0x02 | 0x06)) => {
            data = crate::devices::tuya::parse_datapoints(payload);
            match id {
                0x01 => "dataResponse",
                0x02 => "dataReport",
                _ => "activeStatusReport",
            }
            .into()
        }
        // hvacThermostat getWeeklyScheduleRsp: numoftrans, dayofweek, mode (bit 0 heat, bit 1
        // cool), transitions of transitionTime (+ heatSetpoint, + coolSetpoint)
        (0x0201, true, 0x00) => {
            let count = r.u8().unwrap_or_default();
            let dayofweek = r.u8().unwrap_or_default();
            let mode = r.u8().unwrap_or_default();
            let mut transitions = vec![];
            for _ in 0..count {
                let mut t = serde_json::Map::new();
                t.insert("transitionTime".into(), json!(r.u16().unwrap_or_default()));
                if mode & 1 != 0 {
                    t.insert("heatSetpoint".into(), json!(r.i16().unwrap_or_default()));
                }
                if mode & 2 != 0 {
                    t.insert("coolSetpoint".into(), json!(r.i16().unwrap_or_default()));
                }
                transitions.push(serde_json::Value::Object(t));
            }
            data.insert("numoftrans".into(), json!(count));
            data.insert("dayofweek".into(), json!(dayofweek));
            data.insert("mode".into(), json!(mode));
            data.insert("transitions".into(), serde_json::Value::Array(transitions));
            "getWeeklyScheduleRsp".into()
        }
        (TUYA, true, 0x11) => {
            data.insert("seq".into(), json!(r.u16().unwrap_or_default()));
            data.insert("version".into(), json!(r.u8().unwrap_or_default()));
            "mcuVersionResponse".into()
        }
        (TUYA, true, 0x24) => "mcuSyncTime".into(),
        (TUYA, true, 0x25) => "mcuGatewayConnectionStatus".into(),
        (0x0006, false, 0x00) => "off".into(),
        (0x0006, false, 0x01) => "on".into(),
        (0x0006, false, 0x02) => "toggle".into(),
        // Tuya genOnOff extension (`tuya.clusters.addTuyaGenOnOffCluster`): button events
        (0x0006, false, 0xfd) => {
            data.insert(
                "value".into(),
                json!(payload.first().copied().unwrap_or_default()),
            );
            data.insert("data".into(), json!(payload.get(1..).unwrap_or_default()));
            "tuyaAction".into()
        }
        // closuresWindowCovering
        (0x0102, false, 0x00) => "upOpen".into(),
        (0x0102, false, 0x01) => "downClose".into(),
        (0x0102, false, 0x02) => "stop".into(),
        // genScenes (zigbee-herdsman field names)
        (0x0005, false, id @ 0x02..=0x05) => {
            data.insert("groupid".into(), json!(r.u16().unwrap_or_default()));
            if id != 0x03 || payload.len() > 2 {
                data.insert("sceneid".into(), json!(r.u8().unwrap_or_default()));
            }
            if id == 0x05
                && let Some(t) = r.u16()
            {
                data.insert("transtime".into(), json!(t));
            }
            match id {
                0x05 => "recall",
                0x04 => "store",
                0x02 => "remove",
                _ => "removeAll",
            }
            .into()
        }
        // genLevelCtrl
        (0x0008, false, id @ 0x00..=0x07) => {
            match id & 0x03 {
                0x00 => {
                    data.insert("level".into(), json!(r.u8().unwrap_or_default()));
                    data.insert("transtime".into(), json!(r.u16().unwrap_or_default()));
                }
                0x01 => {
                    data.insert("movemode".into(), json!(r.u8().unwrap_or_default()));
                    data.insert("rate".into(), json!(r.u8().unwrap_or_default()));
                }
                0x02 => {
                    data.insert("stepmode".into(), json!(r.u8().unwrap_or_default()));
                    data.insert("stepsize".into(), json!(r.u8().unwrap_or_default()));
                    data.insert("transtime".into(), json!(r.u16().unwrap_or_default()));
                }
                _ => {}
            }
            if let (Some(mask), Some(over)) = (r.u8(), r.u8()) {
                data.insert("optionsMask".into(), json!(mask));
                data.insert("optionsOverride".into(), json!(over));
            }
            let base = ["moveToLevel", "move", "step", "stop"][usize::from(id & 0x03)];
            if id >= 0x04 {
                format!("{base}WithOnOff")
            } else {
                base.to_string()
            }
        }
        // unknown to zigbee-herdsman: delivered as a `raw` message
        _ => return None,
    };
    Some((name, data))
}

#[cfg(test)]
mod tests {
    use serde_json::Value as Json;

    use super::*;

    fn header(command: u8) -> zcl::Header {
        zcl::Header {
            cluster_specific: true,
            manufacturer_code: None,
            server_to_client: false,
            disable_default_response: false,
            seq: 7,
            command,
        }
    }

    #[test]
    fn scene_and_level_commands_use_herdsman_names() {
        let (name, data) =
            parse_cluster_command(0x0005, &header(0x05), &[0x01, 0x00, 0x0b]).unwrap();
        assert_eq!(
            (name.as_str(), Json::Object(data)),
            ("recall", json!({"groupid": 1, "sceneid": 11}))
        );
        let (name, data) =
            parse_cluster_command(0x0008, &header(0x06), &[0x01, 0x1e, 0x05, 0x00]).unwrap();
        assert_eq!(
            (name.as_str(), Json::Object(data)),
            (
                "stepWithOnOff",
                json!({"stepmode": 1, "stepsize": 30, "transtime": 5})
            )
        );
        let (name, data) =
            parse_cluster_command(0x0008, &header(0x01), &[0x00, 0x32, 0x00, 0x00]).unwrap();
        assert_eq!(
            (name.as_str(), Json::Object(data)),
            (
                "move",
                json!({"movemode": 0, "rate": 50, "optionsMask": 0, "optionsOverride": 0})
            )
        );
        assert_eq!(
            parse_cluster_command(0x0008, &header(0x03), &[]).unwrap().0,
            "stop"
        );
    }
}
