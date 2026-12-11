//! Green Power: the frames proxies (and the coordinator) forward from Green Power devices, as
//! zigbee-herdsman's controller and its `GreenPower` handle them, and the sink's commands to the
//! proxies (pairing, commissioning mode, response).

mod commission;

use std::sync::Arc;

use anyhow::Result;
use serde_json::Value as Json;

use super::Zigbee;
use super::cluster_commands::parse_cluster_command;
use super::incoming::Source;
use super::request::ZclRequest;
use adapter::Destination;
use model::database::DeviceRecord;
use protocol::green_power::{self, Notification, gpd_command};
use protocol::types::Ieee;
use protocol::zcl::specific::{ClusterCommand, GpdFrame};
use protocol::zcl::{Clusters, Frame};

/// herdsman `BroadcastAddress.RX_ON_WHEN_IDLE`, where `sendZclFrameToAll` sends the sink's
/// commands.
const RX_ON_WHEN_IDLE: u16 = 0xfffd;

/// Where a command of the sink goes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Proxies {
    /// Every proxy (herdsman `sendZclFrameToAll` to `RX_ON_WHEN_IDLE`).
    All,
    /// One proxy (or the coordinator, or a Green Power device's own address) by network
    /// address.
    One(u16),
}

impl Zigbee {
    /// herdsman `onZclPayload` of a cluster specific greenPower frame: the device is the one of
    /// the frame's source ID (a frame without a GPD command, from a proxy, is the sender's),
    /// the frame is decrypted with the device's key, and the commissioning commands are handled
    /// before the converters get the frame.
    pub(super) fn handle_green_power(self: &Arc<Self>, from: Source, frame: Frame, data: &[u8]) {
        let Some(notification) = notification_of(&frame) else {
            return tracing::debug!("Failed to parse frame green power frame, ignoring it");
        };
        if notification.command_id.is_none() {
            // a proxy's answer (a commissioning mode response, ..)
            let Some(dev) = self.device_by_nwk(from.nwk) else {
                let nwk = from.nwk;
                return tracing::debug!("Data is from unknown device with address '{nwk}'");
            };
            return self.deliver_zcl(&dev, from, green_power::CLUSTER, &frame, data);
        }
        let Some(source_id) = notification.src_id else {
            return tracing::debug!(
                "Data is from unsupported green power device with IEEE addressing, skipping..."
            );
        };
        let ieee = green_power::ieee_of(source_id);
        let key = self.device(ieee).and_then(|d| d.gp_security_key.clone());
        let Some((frame, notification)) = decrypt(&frame, notification, data, key.as_deref())
        else {
            // herdsman passes the frame on as it came, without handling its command
            return self.deliver_green_power(ieee, from, &frame, data);
        };
        let log = log_prefix(&notification);
        let command = notification.command_id.unwrap_or_default();
        match command {
            gpd_command::COMMISSIONING
            | gpd_command::DECOMMISSIONING
            | gpd_command::CHANNEL_REQUEST => {
                let (this, data) = (self.clone(), data.to_vec());
                self.tasks.spawn(async move {
                    let handled = match command {
                        gpd_command::COMMISSIONING => {
                            this.commission(&notification, from.broadcast, &log).await
                        }
                        gpd_command::DECOMMISSIONING => {
                            this.decommission(&notification, &log).await
                        }
                        _ => this.answer_channel_request(&notification, &log).await,
                    };
                    if let Err(e) = handled {
                        tracing::error!("Green Power {log}: {e:#}");
                    }
                    this.deliver_green_power(ieee, from, &frame, &data);
                });
                return;
            }
            gpd_command::SUCCESS => tracing::debug!("[SUCCESS] {log}"),
            gpd_command::APPLICATION_DESCRIPTION => tracing::debug!("[APP_DESCRIPTION] {log}"),
            0xa0..=0xa5 => {}
            _ => tracing::debug!("[UNHANDLED_CMD/PASSTHROUGH] command={command:#x} {log}"),
        }
        self.deliver_green_power(ieee, from, &frame, data);
    }

    /// The frame for the converters, if the device of the source ID is known (herdsman reads it
    /// again: the commissioning may just have created it).
    fn deliver_green_power(self: &Arc<Self>, ieee: Ieee, from: Source, frame: &Frame, data: &[u8]) {
        let Some(dev) = self.device(ieee) else {
            return tracing::debug!(
                "Data is from unknown green power device with address '{ieee}', skipping..."
            );
        };
        self.deliver_zcl(&dev, from, green_power::CLUSTER, frame, data);
    }

    /// Sends a greenPower command of the sink (server -> client, from and to endpoint 242, no
    /// default response) to the proxies, as herdsman's `sendZclFrameToAll` or
    /// `sendZclFrameToEndpoint` (which waits for nothing: the commands have no response).
    pub(super) async fn send_green_power<C: ClusterCommand>(
        &self,
        to: Proxies,
        command: &C,
    ) -> Result<()> {
        let nwk = match to {
            Proxies::All => RX_ON_WHEN_IDLE,
            Proxies::One(nwk) => nwk,
        };
        let req = ZclRequest {
            src_endpoint: green_power::ENDPOINT,
            ..ZclRequest::command(nwk, green_power::ENDPOINT, command)
                .profile(green_power::PROFILE)
                .wait(false)
        };
        match to {
            Proxies::All => {
                let destination = Destination::Broadcast {
                    address: RX_ON_WHEN_IDLE,
                    endpoint: green_power::ENDPOINT,
                };
                self.zcl_multicast(destination, &req).await
            }
            Proxies::One(_) => self.zcl_transmit(req).await.map(drop),
        }
    }

    /// [`Action::GreenPowerResponse`]: a greenPower `response` carrying `frame` for the device with `source_id`, through the proxy `temp_master`, on
    /// the network's channel, unicast to the device's endpoint 242 at `nwk` (herdsman
    /// `msg.endpoint.commandResponse(..)` of a converter).
    ///
    /// [`Action::GreenPowerResponse`]: devices::Action::GreenPowerResponse
    pub(super) async fn answer_green_power(
        &self,
        nwk: u16,
        temp_master: u16,
        source_id: u32,
        frame: GpdFrame,
    ) -> Result<()> {
        let channel = self.operational_channel();
        let response = green_power::response(temp_master, channel, source_id, frame);
        self.send_green_power(Proxies::One(nwk), &response).await
    }

    /// herdsman `GreenPower.permitJoin`: proxies enter (`seconds` > 0) or leave commissioning
    /// mode, all of them or the one joining is opened through.
    pub(super) async fn green_power_permit_join(&self, seconds: u8, via: Proxies) -> Result<()> {
        let unicast = matches!(via, Proxies::One(_));
        let mode = green_power::commissioning_mode(seconds.into(), unicast);
        self.send_green_power(via, &mode).await
    }

    /// herdsman `Device.removeFromNetwork` of a Green Power device: a pairing removing it, to
    /// every proxy.
    pub(super) async fn remove_green_power(&self, dev: &DeviceRecord) -> Result<()> {
        let source_id = green_power::source_id_of(dev.ieee_addr).unwrap_or_default();
        let pairing = green_power::remove_pairing(source_id);
        self.send_green_power(Proxies::All, &pairing).await
    }
}

/// The greenPower command of a frame with herdsman's parameter names (the cluster's own table:
/// herdsman doesn't use custom clusters for Green Power).
fn notification_of(frame: &Frame) -> Option<Notification> {
    let header = &frame.header;
    let clusters = Clusters::default();
    let (_, payload) =
        parse_cluster_command(&clusters, green_power::CLUSTER, header, &frame.payload)?;
    Some(serde_json::from_value(Json::Object(payload)).unwrap_or_default())
}

/// herdsman `processCommand`'s decryption: a fully encrypted frame decrypted with the device's
/// `key` and parsed again. `None` when it can't be (no key: herdsman logs it and passes the
/// frame on without handling its command; herdsman catches a failed decryption the same way).
fn decrypt(
    frame: &Frame,
    notification: Notification,
    data: &[u8],
    key: Option<&[u8]>,
) -> Option<(Frame, Notification)> {
    let commissioning = frame.header.command == green_power::COMMISSIONING_NOTIFICATION;
    if !notification.is_encrypted(commissioning) {
        return Some((frame.clone(), notification));
    }
    let Some(key) = key.and_then(|k| <&[u8; 16]>::try_from(k).ok()) else {
        let src = notification.src_id.unwrap_or_default();
        let gpp = gpp_text(notification.gpp_nwk_addr);
        let command = frame.header.command;
        tracing::error!(
            "[FULLENCR] srcID={src} gpp={gpp} commandIdentifier={command} Unknown security key"
        );
        return None;
    };
    let decrypted = notification.decrypted(data, commissioning, key)?;
    let frame = Frame::parse(&decrypted).ok()?;
    let notification = notification_of(&frame)?;
    Some((frame, notification))
}

/// herdsman's `gppNwkAddr ?? "NO"` of its log lines.
fn gpp_text(gpp: Option<u16>) -> String {
    gpp.map_or_else(|| "NO".to_string(), |a| a.to_string())
}

/// herdsman `processCommand`'s `logStr`: the source, and the proxy with its link to the device.
fn log_prefix(n: &Notification) -> String {
    let src = n.src_id.unwrap_or_default();
    let (Some(gpp), Some(link)) = (n.gpp_nwk_addr, n.gpp_gpd_link) else {
        return format!("srcID={src} gpp=NO");
    };
    let rssi = link & 0x3f;
    let quality = ["Poor", "Moderate", "High", "Excellent"][usize::from((link >> 6) & 0x3)];
    format!("srcID={src} gpp={gpp} rssi={rssi} linkQuality={quality}")
}

#[cfg(test)]
mod tests;
