//! herdsman `GreenPower.processCommand` for the commissioning commands, and the controller's
//! `onDeviceJoinedGreenPower` / `onDeviceLeaveGreenPower`.

use std::sync::Arc;

use anyhow::{Context, Result, anyhow};

use super::Proxies;
use crate::{Changed, CoreEvent, Zigbee};
use devices::DeviceEvent;
use model::database::{DeviceRecord, InterviewState};
use protocol::green_power::{
    self, CommunicationMode, Notification, PairingFields, PairingOptions, security_key_type,
    security_level,
};
use protocol::types::DeviceType;
use protocol::zcl::specific::GpdFrame;

impl Zigbee {
    /// 0xe0: the device asks to be commissioned. A device that needs a commissioning reply (it
    /// receives) gets one and an unsecured pairing; any other a pairing with its key. Then it
    /// is created. Unlike herdsman, a device `passlist` / `blocklist` rejects is ignored.
    pub(super) async fn commission(
        self: &Arc<Self>,
        n: &Notification,
        broadcast: bool,
        log: &str,
    ) -> Result<()> {
        let frame = n.commission().context("no commissioning frame")?;
        let source_id = n.src_id.context("no source ID")?;
        let ieee = green_power::ieee_of(source_id);
        tracing::info!("[COMMISSIONING] {log}");
        if n.options & 0x200 != 0 {
            tracing::warn!("[COMMISSIONING] {log} Security processing marked as failed");
        }
        if !self.host().accepts_joining(ieee) {
            tracing::info!("Green Power device '{ieee}' rejected by handler, ignoring it");
            return Ok(());
        }
        let receives = frame.options & 0x2 != 0;
        let options = PairingOptions {
            app_id: 0,
            add_sink: true,
            remove_gpd: false,
            communication_mode: CommunicationMode::GroupcastToDgroupId,
            gpd_fixed: frame.options & 0x40 != 0,
            gpd_mac_seq_num_capabilities: frame.options & 0x1 != 0,
            security_level: security_level::NO,
            security_key_type: security_key_type::NO_KEY,
            gpd_security_frame_counter_present: false,
            gpd_security_key_present: false,
            assigned_alias_present: false,
            groupcast_radius_present: false,
        };
        let fields = PairingFields {
            source_id,
            device_id: Some(frame.device_id),
            ..PairingFields::default()
        };
        if receives {
            tracing::debug!(
                "[COMMISSIONING] {log} GPD has receiving capabilities in operational mode (RxOnCapability)"
            );
            // encryption is disabled for devices that receive, as in herdsman
            let reply = GpdFrame::CommissioningReply {
                options: 0,
                pan_id: 0,
                security_key: [0; 16],
                key_mic: 0,
                frame_counter: 0,
            };
            self.send_response(n, self.operational_channel(), reply)
                .await?;
            self.send_pairing(options, fields, n.gpp_nwk_addr).await?;
        } else {
            // the communication mode of the frame that came
            let communication_mode = if broadcast {
                CommunicationMode::GroupcastToPrecommissionedGroupId
            } else {
                CommunicationMode::LightweightUnicast
            };
            let options = PairingOptions {
                communication_mode,
                security_level: security_level::FULL,
                security_key_type: security_key_type::PRECONFIGURED_INDIVIDUAL_GPD_KEY,
                gpd_security_frame_counter_present: true,
                gpd_security_key_present: true,
                ..options
            };
            let fields = PairingFields {
                frame_counter: Some(frame.outgoing_counter),
                gpd_key: Some(green_power::encrypt_security_key(source_id, &frame.key())),
                ..fields
            };
            self.send_pairing(options, fields, n.gpp_nwk_addr).await?;
        }
        self.green_power_joined(source_id, frame.device_id, frame.key().to_vec());
        Ok(())
    }

    /// 0xe1: the device leaves: a pairing removing it, then it is forgotten.
    pub(super) async fn decommission(self: &Arc<Self>, n: &Notification, log: &str) -> Result<()> {
        tracing::debug!("[DECOMMISSIONING] {log}");
        let source_id = n.src_id.context("no source ID")?;
        let options = PairingOptions {
            app_id: 0,
            add_sink: false,
            remove_gpd: true,
            communication_mode: CommunicationMode::GroupcastToDgroupId,
            gpd_fixed: false,
            gpd_mac_seq_num_capabilities: false,
            security_level: security_level::NO,
            security_key_type: security_key_type::NO_KEY,
            gpd_security_frame_counter_present: false,
            gpd_security_key_present: false,
            assigned_alias_present: false,
            groupcast_radius_present: false,
        };
        let fields = PairingFields {
            source_id,
            ..PairingFields::default()
        };
        self.send_pairing(options, fields, n.gpp_nwk_addr).await?;
        let ieee = green_power::ieee_of(source_id);
        tracing::debug!("Green power device '{source_id}' left");
        self.on_device_left(ieee);
        Ok(())
    }

    /// 0xe3: the device looks for the network's channel: a channel configuration through the
    /// proxy, on the channel the device listens on.
    pub(super) async fn answer_channel_request(&self, n: &Notification, log: &str) -> Result<()> {
        tracing::debug!("[CHANNEL_REQUEST] {log}");
        let request = n.channel_request().context("no channel request frame")?;
        let configuration = GpdFrame::ChannelConfiguration {
            operational_channel: self.operational_channel(),
            basic: true,
        };
        self.send_response(n, request.next_channel, configuration)
            .await
    }

    /// herdsman `channel - 11`: the channel as Green Power frames number it.
    pub(super) fn operational_channel(&self) -> u8 {
        self.network().channel.saturating_sub(11)
    }

    /// A greenPower `response` to every proxy: `frame` for the device, sent by its proxy (the
    /// coordinator without one) on the channel `channel` (from 0 for 11).
    async fn send_response(&self, n: &Notification, channel: u8, frame: GpdFrame) -> Result<()> {
        let source_id = n.src_id.context("no source ID")?;
        let proxy = n.gpp_nwk_addr.unwrap_or(0);
        let response = green_power::response(proxy, channel, source_id, frame);
        self.send_green_power(Proxies::All, &response).await
    }

    /// herdsman `sendPairingCommand`: to every proxy, or in lightweight unicast to the proxy the
    /// frame came through (the coordinator without one), which must be known.
    async fn send_pairing(
        &self,
        options: PairingOptions,
        fields: PairingFields,
        gpp: Option<u16>,
    ) -> Result<()> {
        let encoded = options.encode();
        let pairing = green_power::pairing(encoded, fields, self.network().ieee);
        tracing::debug!(
            "[PAIRING] srcID={} gpp={} options={encoded} (addSink={} commMode={})",
            fields.source_id,
            super::gpp_text(gpp),
            options.add_sink,
            options.communication_mode as u8,
        );
        let to = if options.communication_mode == CommunicationMode::LightweightUnicast {
            let nwk = gpp.unwrap_or(0);
            self.device_by_nwk(nwk)
                .ok_or_else(|| anyhow!("Failed to find green power proxy device"))?;
            Proxies::One(nwk)
        } else {
            Proxies::All
        };
        self.send_green_power(to, &pairing).await
    }

    /// herdsman `onDeviceJoinedGreenPower`: a new device is created, interviewed already (its
    /// model is `GreenPower_<device ID>`), with the key of its commissioning frame.
    fn green_power_joined(self: &Arc<Self>, source_id: u32, device_id: u8, key: Vec<u8>) {
        let ieee = green_power::ieee_of(source_id);
        let created = {
            let mut inner = self.lock();
            let is_new = inner.db.by_ieee(ieee).is_none();
            if is_new {
                tracing::debug!("New green power device '{ieee}' joined");
                let id = inner.db.next_id();
                inner.db.add(DeviceRecord {
                    id,
                    device_type: DeviceType::GreenPower,
                    ieee_addr: ieee,
                    nwk_addr: u16::try_from(source_id & 0xffff).expect("masked"),
                    model_id: Some(format!("GreenPower_{device_id}")),
                    interview_completed: true,
                    interview_state: Some(InterviewState::Successful),
                    gp_security_key: Some(key),
                    ..Default::default()
                });
                inner.session.joined(ieee);
            }
            is_new
        };
        if !created {
            return;
        }
        let host = self.host();
        host.device_joined(ieee);
        let name = host.friendly_name(ieee);
        tracing::info!("Device '{name}' joined");
        self.emit(CoreEvent::DeviceJoined { ieee });
        self.run_on_event(ieee, DeviceEvent::Joined);
        self.changed(Changed::Devices);
        let definition = self.device(ieee).and_then(|d| self.definition_for(&d));
        self.interviewed(ieee, &name, definition);
    }
}
