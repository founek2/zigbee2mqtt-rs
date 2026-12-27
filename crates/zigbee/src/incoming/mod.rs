//! Incoming adapter events: ZDO / ZCL messages, joins and leaves.

mod hooks;

use std::sync::Arc;
use std::time::Instant;

use serde_json::json;
use tokio::sync::mpsc;

use super::cluster_commands::parse_cluster_command;
use super::ias::enroll_response;
use super::interview::apply_gen_basic;
use super::request::{InterPanReply, POLL_CTRL, ZclReply, default_response};
use super::{Changed, CoreEvent, OtaFrame, Zigbee};
use adapter::AdapterEvent;
use devices::MessageType;
use devices::{Action, Definition, DeviceEvent, Payload, PayloadExt, ZclMessage};
use model::database::{Change, DeviceRecord, InterviewState};
use model::util::now_ms;
use protocol::types::{DeviceType, EntityId, Ieee};
use protocol::zcl::{self, Clusters, Frame, cmd, status};
use protocol::{green_power, ota, zdo};

pub(super) const IAS_ZONE: u16 = 0x0500;

/// The last global command of herdsman's `Foundation` table (discover attributes extended
/// response); it has all of them from 0.
const LAST_GLOBAL_COMMAND: u8 = 0x16;

/// Where a ZCL frame came from.
#[derive(Clone, Copy)]
pub(super) struct Source {
    pub nwk: u16,
    pub endpoint: u8,
    pub lqi: u8,
    /// APS group, 0 for none
    pub group: u16,
    /// herdsman `wasBroadcast`
    pub broadcast: bool,
}

impl Zigbee {
    pub fn spawn_event_loop(self: &Arc<Self>, mut events: mpsc::Receiver<AdapterEvent>) {
        let this = self.clone();
        self.tasks.spawn(async move {
            while let Some(event) = events.recv().await {
                this.handle_event(event);
            }
            tracing::error!("Adapter event stream ended");
        });
    }

    pub(super) fn handle_event(self: &Arc<Self>, event: AdapterEvent) {
        match event {
            AdapterEvent::Message {
                sender,
                profile,
                cluster,
                src_endpoint,
                data,
                lqi,
                group,
                broadcast,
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
                        broadcast,
                    };
                    self.handle_zcl(from, cluster, &data);
                }
            }
            AdapterEvent::DeviceJoined { nwk, ieee } => {
                self.on_device_joined(nwk, ieee, false);
            }
            AdapterEvent::DeviceLeft { ieee } => self.on_device_left(ieee),
            AdapterEvent::InterPan {
                source,
                cluster,
                lqi,
                data,
            } => match Frame::parse(&data) {
                // herdsman's waitress takes it; the controller knows no device by it
                Ok(frame) => {
                    let reply = InterPanReply {
                        frame,
                        source,
                        cluster,
                        lqi,
                    };
                    self.requests.resolve_inter_pan(reply);
                }
                Err(e) => tracing::debug!("Invalid inter-PAN ZCL frame from {source}: {e}"),
            },
            AdapterEvent::NetworkDown => tracing::error!("Adapter reports network down"),
            AdapterEvent::Disconnected { reason } => {
                tracing::error!("Adapter disconnected: {reason}");
                self.emit(CoreEvent::AdapterDisconnected { reason });
            }
            // an event of a newer adapter crate
            other => tracing::debug!("Unhandled adapter event {other:?}"),
        }
    }

    fn handle_zdo(self: &Arc<Self>, sender: u16, cluster: u16, data: Vec<u8>) {
        if cluster == zdo::cluster::DEVICE_ANNOUNCE {
            match zdo::parse_device_announce(&data) {
                Ok(a) => self.on_device_joined(a.nwk, a.ieee, true),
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
            ..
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

        // herdsman reads the device of a Green Power frame from it (its source ID)
        if cluster == green_power::CLUSTER && frame.header.cluster_specific {
            return self.handle_green_power(from, frame, data);
        }
        let Some(dev) = self.device_by_nwk(sender) else {
            return tracing::debug!("ZCL message from unknown device {sender:#06x}");
        };
        self.deliver_zcl(&dev, from, cluster, &frame, data);
    }

    /// herdsman `onZclPayload` after the device is known: the message for the converters and
    /// the answers herdsman's `Device.onZclData` sends. `data`: the frame as it came (a
    /// decrypted Green Power frame differs from it).
    pub(super) fn deliver_zcl(
        self: &Arc<Self>,
        dev: &DeviceRecord,
        from: Source,
        cluster: u16,
        frame: &Frame,
        data: &[u8],
    ) {
        let Source {
            nwk: sender,
            endpoint,
            lqi,
            group,
            broadcast,
        } = from;
        let ieee = dev.ieee_addr;
        self.add_endpoint(ieee, endpoint);
        // not for genPollCtrl, whose check-in has its own answer (herdsman `onZclOrRawData`)
        if cluster != POLL_CTRL {
            self.implicit_checkin(ieee);
        }
        let def = self.definition_for(dev);
        let clusters = def.as_deref().map(Definition::clusters).unwrap_or_default();
        let h = frame.header.clone();
        let manuf = h.manufacturer_code;
        let cluster_name = clusters.cluster_name(cluster);
        let malformed = malformed_global(&h, &frame.payload);
        // a read request of the device: answered like zigbee-herdsman does
        if is_global(&h) && h.command == cmd::READ && !h.server_to_client && !malformed {
            self.answer_read_request(sender, endpoint, cluster, frame, def.as_deref());
            return;
        }
        let (msg_type, msg_data): (MessageType, Payload) = if h.reserved_frame_type || malformed {
            // zigbee-herdsman can't parse it (Livolo's frames): a `raw` message
            (MessageType::Raw, Payload::new())
        } else if h.cluster_specific {
            match parse_cluster_command(&clusters, cluster, &h, &frame.payload) {
                Some((name, data)) => (MessageType::Command(name), data),
                // zigbee-herdsman cannot parse the frame: a `raw` message, converters read the
                // frame itself (`ZclMessage::frame`)
                None => (MessageType::Raw, Payload::new()),
            }
        } else {
            match h.command {
                cmd::REPORT => (
                    MessageType::AttributeReport,
                    clusters.named_data(cluster, manuf, zcl::parse_report(&frame.payload), ignored),
                ),
                cmd::READ_RSP => (
                    MessageType::ReadResponse,
                    clusters.named_data(
                        cluster,
                        manuf,
                        zcl::parse_read_response(&frame.payload)
                            .into_iter()
                            .filter_map(|(id, r)| r.ok().map(|v| (id, v))),
                        ignored,
                    ),
                ),
                // the device writes attributes of the coordinator (zigbee-herdsman's `write`
                // message; write records are laid out like report records)
                cmd::WRITE => (
                    MessageType::Write,
                    clusters.named_data(cluster, manuf, zcl::parse_report(&frame.payload), ignored),
                ),
                // a command herdsman doesn't know (the FP400's 0x8A and 0x8B) is `raw` too
                id if id > LAST_GLOBAL_COMMAND => (MessageType::Raw, Payload::new()),
                _ => return,
            }
        };

        // OTA requests are answered with their response commands by the OTA extension
        // (zigbee-herdsman sends no default response for commands that have a response)
        if is_ota_request(&h, cluster) {
            let frame = OtaFrame {
                endpoint,
                tsn: h.seq,
                command: h.command,
                payload: frame.payload.clone(),
            };
            self.emit(CoreEvent::OtaCommand { ieee, frame });
        }

        let ias_enroll_request = is_ias_enroll_request(&h, cluster);
        let check_in = is_check_in(&h, cluster).then(|| h.clone());
        // herdsman's `Device.onZclData` answers nothing for a Green Power device
        let skip_default_response = def.as_deref().is_some_and(|d| d.skip_default_response)
            || dev.device_type == DeviceType::GreenPower;
        let answer = if msg_type == MessageType::Raw {
            unparsed_status(&clusters, &h, cluster, broadcast, malformed)
        } else {
            wants_default_response(&clusters, &h, cluster, broadcast).then_some(status::SUCCESS)
        };
        if let Some(status) = answer.filter(|_| !skip_default_response)
            && (self.lock().session).answer_default_response(ieee, h.seq, Instant::now())
        {
            let this = self.clone();
            let (command, seq) = (h.command, h.seq);
            let (direction, manufacturer) = (!h.server_to_client, h.manufacturer_code);
            self.tasks.spawn(async move {
                let f = default_response(command, status, seq, direction, manufacturer);
                let _ = this.send_frame(sender, endpoint, cluster, &f).await;
            });
        }

        // IAS zone enroll request -> enroll response
        if ias_enroll_request {
            let this = self.clone();
            self.tasks.spawn(async move {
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
        self.process_message(ieee, msg);
        // answered after the converters got it, as herdsman's `onZclData` follows the message
        if let Some(h) = check_in {
            let this = self.clone();
            self.tasks
                .spawn(async move { this.check_in(ieee, endpoint, h).await });
        }
        self.configure_when_seen(ieee);
        self.emit(CoreEvent::DeviceSeen { ieee });
    }

    pub(super) fn device_by_nwk(&self, nwk: u16) -> Option<Arc<DeviceRecord>> {
        self.lock().db.by_nwk(nwk).cloned()
    }

    /// herdsman `createEndpoint` of an endpoint a message came from that the device doesn't
    /// list (a Green Power device's 242 on its first frame), saved.
    fn add_endpoint(&self, ieee: Ieee, endpoint: u8) {
        let mut inner = self.lock();
        if inner
            .db
            .by_ieee(ieee)
            .is_none_or(|d| d.ep_list.contains(&endpoint))
        {
            return;
        }
        tracing::debug!("Data is from unknown endpoint '{endpoint}' of '{ieee}', creating it...");
        inner
            .db
            .update(ieee, Change::Structural, |d| d.add_endpoint(endpoint));
    }

    /// Caches attributes, runs `fromZigbee` converters and publishes the new state.
    fn process_message(self: &Arc<Self>, ieee: Ieee, msg: ZclMessage) {
        let dev = {
            let mut inner = self.lock();
            inner.db.update(ieee, Change::Volatile, |dev| {
                dev.last_seen = Some(now_ms());
                if msg.msg_type.is_attribute_data() {
                    if msg.cluster == "genBasic" {
                        apply_gen_basic(dev, &msg.data);
                    }
                    dev.endpoint_mut(msg.endpoint)
                        .cache_attributes(&msg.cluster, &msg.data);
                }
            });
            let Some(dev) = inner.db.by_ieee(ieee).cloned() else {
                return;
            };
            dev
        };
        let host = self.host();
        let cx = host.converter_context(EntityId::Device(ieee));
        let Some(def) = self.definition_for(&dev) else {
            tracing::debug!(
                "{ieee}: {} {} {} (no definition)",
                msg.cluster,
                msg.msg_type,
                msg.logged_data()
            );
            return;
        };
        let meta = cx.meta(&def, &dev);
        let registry = self.registry();
        let mut payload = registry.convert_from_zigbee(&def, &msg, &meta);
        let (before, responses): (Vec<Action>, Vec<Action>) = registry
            .respond(&def, &msg, &meta)
            .into_iter()
            .partition(|a| matches!(a, Action::PublishBefore(_)));
        for a in before {
            // the same throttled `publish` as the responses and their timers
            if let Action::PublishBefore(p) = a {
                host.publish_received(ieee, p);
            }
        }
        if !responses.is_empty() {
            let (this, ieee) = (self.clone(), ieee);
            self.tasks.spawn(async move {
                for a in &responses {
                    if let Err(e) = this.execute_received(ieee, a).await {
                        tracing::error!("Failed to respond to '{ieee}': {e:#}");
                    }
                }
            });
        }
        tracing::debug!(
            "{ieee}: {} {} {} -> {}",
            msg.cluster,
            msg.msg_type,
            msg.logged_data(),
            protocol::js::stable_stringify(&serde_json::Value::Object(payload.clone()))
        );
        const IGNORED_CLUSTERS: [&str; 4] = ["genOta", "genTime", "genBasic", "genPollCtrl"];
        let handled = def.converters_of(&msg).next().is_some()
            || IGNORED_CLUSTERS.contains(&msg.cluster.as_str());
        if let Some(elapsed) = host.elapsed(ieee, !payload.is_empty(), handled) {
            payload.set("elapsed", elapsed);
        }
        payload.set("linkquality", json!(msg.linkquality));
        host.publish_received(ieee, payload);
    }

    /// Whether a new device (joined or announced) is accepted (zigbee-herdsman `onDeviceJoined`
    /// with zigbee2mqtt's `acceptJoiningDeviceHandler`); a rejected one is asked to leave
    /// without rejoining (in the background) and is not added.
    fn accept_joining(self: &Arc<Self>, nwk: u16, ieee: Ieee) -> bool {
        if self.host().accepts_joining(ieee) {
            return true;
        }
        tracing::debug!("Device '{ieee}' rejected by handler, removing it");
        let this = self.clone();
        self.tasks.spawn(async move {
            if let Err(e) = this.request_leave(nwk, ieee).await {
                tracing::error!("Failed to remove rejected device: {e:#}");
            }
        });
        false
    }

    fn on_device_joined(self: &Arc<Self>, nwk: u16, ieee: Ieee, announce: bool) {
        if self.read(|v| v.db.by_ieee(ieee).is_none()) && !self.accept_joining(nwk, ieee) {
            return;
        }
        let (is_new, moved, needs_interview) = {
            let mut inner = self.lock();
            let is_new = inner.db.by_ieee(ieee).is_none();
            if is_new {
                let id = inner.db.next_id();
                inner.db.add(DeviceRecord {
                    id,
                    device_type: DeviceType::Unknown,
                    ieee_addr: ieee,
                    nwk_addr: nwk,
                    interview_state: Some(InterviewState::Pending),
                    last_seen: Some(now_ms()),
                    ..Default::default()
                });
                inner.session.joined(ieee);
            }
            if is_new || announce {
                inner.session.reset_transient(ieee);
            }
            // herdsman saves a new network address right away, not `lastSeen`
            let moved = inner.db.by_ieee(ieee).is_some_and(|d| d.nwk_addr != nwk);
            let change = if moved {
                Change::Structural
            } else {
                Change::Volatile
            };
            let interviewing = inner.session.is_interviewing(ieee);
            let interviewed = inner.db.update(ieee, change, |dev| {
                dev.nwk_addr = nwk;
                dev.last_seen = Some(now_ms());
                dev.is_interviewed()
            });
            let needs = interviewed == Some(false) && !interviewing;
            (is_new, moved, needs)
        };
        self.implicit_checkin(ieee);
        let host = self.host();
        if is_new {
            host.device_joined(ieee);
        }
        let name = host.friendly_name(ieee);
        if is_new {
            tracing::info!("Device '{name}' joined");
            self.emit(CoreEvent::DeviceJoined { ieee });
        } else if announce {
            tracing::debug!("Device '{name}' announced itself");
        }
        if is_new {
            self.run_on_event(ieee, DeviceEvent::Joined);
        } else if announce {
            if moved {
                self.run_on_event(ieee, DeviceEvent::NetworkAddressChanged);
            }
            self.run_on_event(ieee, DeviceEvent::Announce);
        }
        if announce {
            self.emit(CoreEvent::DeviceAnnounced {
                ieee,
                joined: is_new,
            });
        }
        self.changed(Changed::Devices);
        self.emit(CoreEvent::DeviceSeen { ieee });
        if needs_interview {
            let this = self.clone();
            self.tasks.spawn(async move {
                // logs and announces its failure; one may run already (a join and an announce)
                let _ = this.interview(ieee, false).await;
            });
        }
    }

    pub(super) fn on_device_left(&self, ieee: Ieee) {
        if self.device(ieee).is_none() {
            return;
        }
        let host = self.host();
        let friendly_name = host.friendly_name(ieee);
        // the application forgets it, the core's part included
        host.device_left(ieee);
        tracing::info!("Device '{friendly_name}' left the network");
        self.emit(CoreEvent::DeviceLeft {
            ieee,
            friendly_name,
        });
        self.changed(Changed::Devices);
    }
}

/// A request of the device to the OTA server (answered by the OTA extension).
fn is_ota_request(h: &zcl::Header, cluster: u16) -> bool {
    h.cluster_specific && !h.server_to_client && cluster == ota::CLUSTER
}

/// An IAS zone enroll request (answered with an enroll response).
fn is_ias_enroll_request(h: &zcl::Header, cluster: u16) -> bool {
    h.cluster_specific && cluster == IAS_ZONE && h.command == 0x01
}

/// A genPollCtrl `checkin` of a sleeping device (answered with `checkinRsp`).
fn is_check_in(h: &zcl::Header, cluster: u16) -> bool {
    h.cluster_specific && h.server_to_client && cluster == POLL_CTRL && h.command == 0x00
}

/// Whether zigbee-herdsman answers a frame with a default response (`Device.onZclData`): not a
/// broadcast (`wasBroadcast`), not with `disableDefaultResponse`, and not a command that has its
/// own response (OTA requests, the IAS enroll request, which the enroll response acknowledges,
/// and the poll control check-in). `clusters`: the device's (a command of a custom cluster may
/// have a response).
fn wants_default_response(
    clusters: &Clusters<'_>,
    h: &zcl::Header,
    cluster: u16,
    broadcast: bool,
) -> bool {
    if broadcast || h.disable_default_response {
        return false;
    }
    // herdsman `command.response` (OTA requests, IAS ACE `arm` / `getPanelStatus`, ..)
    let has_response = (h.cluster_specific
        && !h.server_to_client
        && clusters.has_response(cluster, h.manufacturer_code, h.command))
        || is_ias_enroll_request(h, cluster)
        || is_check_in(h, cluster);
    (h.cluster_specific || h.command == cmd::REPORT) && !has_response
}

/// A global (frame type 0) frame.
fn is_global(h: &zcl::Header) -> bool {
    !h.cluster_specific && !h.reserved_frame_type
}

/// A global command whose payload herdsman's `Zcl.Frame.fromBuffer` fails to read (a
/// `RangeError`, not a ZCL status): a read whose attribute list has an odd length (old Livolo
/// switches report their state so).
fn malformed_global(h: &zcl::Header, payload: &[u8]) -> bool {
    is_global(h) && h.command == cmd::READ && !payload.len().is_multiple_of(2)
}

/// The status of the default response to a frame herdsman can't parse (`Device.onZclData`
/// without a frame): a ZCL status error is answered also with `disableDefaultResponse`, which
/// is for a success; a `malformed` frame (another error) is a success. `None` for a broadcast,
/// and for a Green Power frame, which herdsman drops.
fn unparsed_status(
    clusters: &Clusters<'_>,
    h: &zcl::Header,
    cluster: u16,
    broadcast: bool,
    malformed: bool,
) -> Option<u8> {
    let known = h.cluster_specific
        && clusters.has_command(cluster, h.manufacturer_code, h.server_to_client, h.command);
    let status = if malformed {
        if h.disable_default_response {
            return None;
        }
        status::SUCCESS
    } else if known {
        status::INVALID_FIELD
    } else {
        status::UNSUP_COMMAND
    };
    (!broadcast && cluster != green_power::CLUSTER).then_some(status)
}

/// An attribute of an incoming frame herdsman leaves out (`attributeKeyValue`): its value is
/// outside its restrictions.
pub(crate) fn ignored(name: &str, e: &anyhow::Error) {
    tracing::debug!("Ignoring attribute {name} from response: Error: {e:#}");
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod ir_transfer_tests;
