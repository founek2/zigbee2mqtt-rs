//! Incoming adapter events: ZDO / ZCL messages, joins and leaves.

use std::sync::Arc;

use serde_json::json;
use tokio::sync::mpsc;

use super::cluster_commands::parse_cluster_command;
use super::ias::enroll_response;
use super::request::ZclReply;
use super::{Controller, ControllerEvent, OtaFrame};
use crate::adapter::{AdapterEvent, COORDINATOR_ENDPOINT, HA_PROFILE};
use crate::database::{DeviceRecord, InterviewState};
use crate::devices::MessageType;
use crate::devices::{Action, Definition, DeviceEvent, Meta, Payload, PayloadExt, ZclMessage};
use crate::protocol::zcl::{self, Frame, cmd};
use crate::protocol::{ota, zdo};
use crate::types::DeviceType;
use crate::util::now_ms;

pub(super) const IAS_ZONE: u16 = 0x0500;
pub(super) const IAS_ZONE_ID: u8 = 23;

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
            AdapterEvent::Disconnected { reason } => {
                tracing::error!("Adapter disconnected: {reason}");
                self.emit(ControllerEvent::AdapterDisconnected { reason });
            }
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
        self.requests.resolve_zcl(&ZclReply {
            frame: frame.clone(),
            nwk: sender,
            cluster,
            endpoint,
            lqi,
            group,
        });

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
        let skip_default_response = def.as_deref().is_some_and(|d| d.skip_default_response);
        if !h.disable_default_response
            && !skip_default_response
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
                if let Err(e) = this.zcl_request(enroll_response(sender, endpoint)).await {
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
        self.configure_when_seen(&ieee);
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
        let meta = Meta::new(&def, &dev, self.registry.store(), &options, &state);
        let mut payload = self.registry.convert_from_zigbee(&def, &msg, &meta);
        let (before, responses): (Vec<Action>, Vec<Action>) = self
            .registry
            .respond(&def, &msg, &meta)
            .into_iter()
            .partition(|a| matches!(a, Action::PublishBefore(_)));
        for a in before {
            // the same `publish` as from timers
            if let Action::PublishBefore(p) = a {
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
        payload.set("linkquality", json!(msg.linkquality));
        self.publish_state(ieee, payload);
    }

    /// The definition's `onEvent` actions for `event` (e.g. a Tuya `dataQuery` on
    /// `deviceAnnounce`), like zigbee2mqtt's onEvent extension: nothing for a disabled device;
    /// failures are logged like herdsman's `.catch`.
    pub(super) fn run_on_event(self: &Arc<Self>, ieee: &str, event: DeviceEvent) {
        if self.device_settings(ieee).disabled == Some(true) {
            return;
        }
        let Some(dev) = self.device_snapshot(ieee).ok() else {
            return;
        };
        let Some(def) = self.definition_for(&dev) else {
            return;
        };
        let actions: Vec<Action> = def
            .on_event
            .iter()
            .filter(|h| h.events.contains(&event))
            .flat_map(|h| h.actions.iter().cloned())
            .collect();
        if actions.is_empty() {
            return;
        }
        let (this, ieee) = (self.clone(), ieee.to_string());
        tokio::spawn(async move {
            for a in &actions {
                if let Err(e) = this.execute(&ieee, a).await {
                    tracing::error!("Failed to run {event:?} step of '{ieee}': {e:#}");
                }
            }
        });
    }

    fn on_device_joined(self: &Arc<Self>, nwk: u16, ieee: &str, announce: bool) {
        if self.read(|v| v.db.by_ieee(ieee).is_none()) && !self.accept_joining(nwk, ieee) {
            return;
        }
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
            tracing::debug!("Device '{name}' announced itself");
        }
        if is_new {
            self.run_on_event(ieee, DeviceEvent::Joined);
        } else if announce {
            self.run_on_event(ieee, DeviceEvent::Announce);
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

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use serde_json::json;

    use crate::adapter::NetworkInfo;
    use crate::config::Config;
    use crate::database::Database;
    use crate::devices::{MessageType, Payload, Registry, ZclMessage};
    use crate::herdsman::{Controller, ControllerEvent};

    /// A Nous E8 smoke sensor (Tuya TS0601)
    const IEEE: &str = "0xc4d8c8fffe121215";

    fn controller() -> Arc<Controller> {
        let dir = std::env::temp_dir().join(format!("z2m-rs-incoming-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("configuration.yaml"), "homeassistant: false\n").unwrap();
        let record = json!({
            "id": 2, "type": "EndDevice", "ieeeAddr": IEEE, "nwkAddr": 59453,
            "manufName": "_TZE284_0zaf1cr8", "modelId": "TS0601", "epList": [1],
            "endpoints": {}, "interviewCompleted": true, "meta": {}
        });
        std::fs::write(dir.join("database.db"), record.to_string()).unwrap();
        let network = NetworkInfo {
            pan_id: 0x1a62,
            extended_pan_id: "0xdddddddddddddddd".into(),
            channel: 11,
            ieee: "0x00124b0011223344".into(),
            firmware: "test".into(),
            coordinator_type: "zStack3x0",
        };
        let registry = Registry::bundled_for_tests();
        let config = Config::load(&dir.join("configuration.yaml")).unwrap();
        let db = Database::load(&dir.join("database.db")).unwrap();
        Arc::new(Controller::new(None, network, registry, config, db, &dir))
    }

    /// The genBasic heartbeat the E8 sends every ~4 hours: no converter handles it.
    fn heartbeat(linkquality: u8) -> ZclMessage {
        ZclMessage {
            cluster: "genBasic".into(),
            msg_type: MessageType::AttributeReport,
            endpoint: 1,
            data: Payload::from_iter([
                ("appVersion".to_string(), json!(67)),
                ("65506".to_string(), json!(31)),
                ("65508".to_string(), json!(0)),
            ]),
            linkquality,
            tsn: 1,
            raw: vec![],
            group_id: 0,
        }
    }

    #[tokio::test]
    async fn message_without_converted_payload_still_records_linkquality() {
        let c = controller();
        let mut events = c.subscribe();
        c.process_message(IEEE, heartbeat(216));
        assert_eq!(c.state(IEEE)["linkquality"], 216);
        let published = std::iter::from_fn(|| events.try_recv().ok()).find_map(|e| match e {
            ControllerEvent::StateChanged { ieee, state } if ieee == IEEE => Some(state),
            _ => None,
        });
        assert_eq!(published.unwrap()["linkquality"], 216);
        // a later message updates it
        c.process_message(IEEE, heartbeat(120));
        assert_eq!(c.state(IEEE)["linkquality"], 120);
    }
}
