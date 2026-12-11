//! Incoming adapter events: ZDO / ZCL messages, joins and leaves.

use std::sync::Arc;

use serde_json::json;
use tokio::sync::mpsc;

use super::cluster_commands::parse_cluster_command;
use super::ias::enroll_response;
use super::request::{POLL_CTRL, ZclReply, default_response};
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
            AdapterEvent::NetworkDown => tracing::error!("Adapter reports network down"),
            AdapterEvent::Disconnected { reason } => {
                tracing::error!("Adapter disconnected: {reason}");
                self.emit(CoreEvent::AdapterDisconnected { reason });
            }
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
        // a read request of the device: answered like zigbee-herdsman does
        if !h.cluster_specific && h.command == cmd::READ && !h.server_to_client {
            let custom = def.as_deref().and_then(|d| d.time_response);
            self.answer_read_request(sender, endpoint, cluster, frame, custom);
            return;
        }
        let (msg_type, msg_data): (MessageType, Payload) = if h.cluster_specific {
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
                // the device writes attributes of the coordinator (zigbee-herdsman's `write`
                // message; write records are laid out like report records)
                cmd::WRITE => (
                    MessageType::Write,
                    clusters.named_data(cluster, manuf, zcl::parse_report(&frame.payload)),
                ),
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
        if !skip_default_response
            && wants_default_response(
                &clusters,
                &h,
                cluster,
                broadcast,
                msg_type == MessageType::Raw,
            )
        {
            let this = self.clone();
            let (command, seq) = (h.command, h.seq);
            let (direction, manufacturer) = (!h.server_to_client, h.manufacturer_code);
            self.tasks.spawn(async move {
                let f = default_response(command, status::SUCCESS, seq, direction, manufacturer);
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
        let mut payload = self.registry.convert_from_zigbee(&def, &msg, &meta);
        let (before, responses): (Vec<Action>, Vec<Action>) = self
            .registry
            .respond(&def, &msg, &meta)
            .into_iter()
            .partition(|a| matches!(a, Action::PublishBefore(_)));
        for a in before {
            // the same `publish` as from timers
            if let Action::PublishBefore(p) = a {
                host.publish_state(EntityId::Device(ieee), p);
            }
        }
        if !responses.is_empty() {
            let (this, ieee) = (self.clone(), ieee);
            self.tasks.spawn(async move {
                for a in &responses {
                    if let Err(e) = this.execute(ieee, a).await {
                        tracing::error!("Failed to respond to '{ieee}': {e:#}");
                    }
                }
            });
        }
        tracing::debug!(
            "{ieee}: {} {} {} -> {:?}",
            msg.cluster,
            msg.msg_type,
            msg.logged_data(),
            payload
        );
        const IGNORED_CLUSTERS: [&str; 4] = ["genOta", "genTime", "genBasic", "genPollCtrl"];
        let handled = def.converters_of(&msg).next().is_some()
            || IGNORED_CLUSTERS.contains(&msg.cluster.as_str());
        if let Some(elapsed) = host.elapsed(ieee, !payload.is_empty(), handled) {
            payload.set("elapsed", elapsed);
        }
        payload.set("linkquality", json!(msg.linkquality));
        host.publish_state(EntityId::Device(ieee), payload);
    }

    /// The definition's `onEvent` actions for `event` (e.g. a Tuya `dataQuery` on
    /// `deviceAnnounce`), like zigbee2mqtt's onEvent extension: nothing for a disabled device;
    /// failures are logged like herdsman's `.catch`.
    pub(super) fn run_on_event(self: &Arc<Self>, ieee: Ieee, event: DeviceEvent) {
        if self.host().device_options(ieee).disabled() {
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
            .filter(|h| h.events.iter().any(|e| e.fires_on(event)))
            .flat_map(|h| h.actions.iter().cloned())
            .collect();
        if actions.is_empty() {
            return;
        }
        let (this, ieee) = (self.clone(), ieee);
        self.tasks.spawn(async move {
            for a in &actions {
                if let Err(e) = this.execute(ieee, a).await {
                    tracing::error!("Failed to run {event:?} step of '{ieee}': {e:#}");
                }
            }
        });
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
        let (is_new, needs_interview) = {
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
            (is_new, needs)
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
            self.tasks.spawn(async move { this.interview(ieee).await });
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
    raw: bool,
) -> bool {
    if broadcast || h.disable_default_response || raw {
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

#[cfg(test)]
mod tests;
