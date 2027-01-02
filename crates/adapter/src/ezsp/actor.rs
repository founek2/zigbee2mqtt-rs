//! The task owning the NCP after startup: serves [`super::EzspAdapter`] requests and turns EZSP
//! callbacks into [`AdapterEvent`]s.

use std::sync::atomic::{AtomicU16, Ordering};
use std::time::Duration;

use anyhow::{Context, Result, bail};
use rsezsp::ezsp::callback::Callback;
use rsezsp::ezsp::command::{
    ClearTransientLinkKeys, GetEui64, GetNetworkKeyInfo, GetNetworkParameters, ImportTransientKey,
    PermitJoining, SendBroadcast, SendMulticast, SendRawMessage, SendUnicast,
    SetLogicalAndRadioChannel, SetMulticastTableEntry, SetRadioPower,
};
use rsezsp::transport::Transport;
use rsezsp::types::aps::UnicastType;
use rsezsp::types::network::{DeviceUpdate, JoinDecision};
use rsezsp::types::security::{SecurityKey, SecurityKeyType, SecurityManFlags};
use rsezsp::{Eui64, EzspError, Ncp, NodeId};
use tokio::sync::mpsc;

use super::Request;
use super::commands::{check, cmd, export_key};
use super::send::send_status;
use super::sent::{Report, Sent};
use super::startup::{export_network_key, set_join_policy};
use crate::AdapterEvent;
use crate::backup::{CoordinatorBackup, channels_from_mask};
use protocol::types::Ieee;

/// zigbee-herdsman `ezsp.ts` `ZA_MAX_HOPS`.
pub(super) const ZA_MAX_HOPS: u8 = 12;
/// `EmberIncomingMessageType.BROADCAST_LOOPBACK`
const BROADCAST_LOOPBACK: u8 = 5;
/// zigbee-herdsman `ZDO_REQUEST_RADIUS`
pub(super) const ZDO_REQUEST_RADIUS: u8 = 0xff;

/// `groups`: the NCP's multicast table as startup left it.
pub(super) async fn actor<T: Transport + 'static>(
    mut ncp: Ncp<T>,
    groups: Vec<u16>,
    mut requests: mpsc::Receiver<Request>,
    events: mpsc::Sender<AdapterEvent>,
) {
    let mut sent = Sent::new(groups);
    loop {
        // Sleeps until there is a request or the NCP sent something. Only
        // `recv` and `wait_readable` are raced: both are cancel safe, while
        // `handle` and `poll` (which write to the NCP) run outside the select.
        let request = tokio::select! {
            biased;
            request = requests.recv() => match request {
                Some(request) => Some(request),
                None => return,
            },
            ready = ncp.wait_readable() => match ready {
                Ok(()) => None,
                Err(e) => {
                    tracing::error!("Adapter error: {e}");
                    None
                }
            },
        };
        if let Some(request) = request {
            handle(&mut ncp, &mut sent, request).await;
        }
        // callbacks that arrived while a command waited for its response
        take_callbacks(&mut ncp, &mut sent, &events).await;
        // processes (and acknowledges) what `wait_readable` read, without waiting for more
        match ncp.poll(Duration::ZERO).await {
            Ok(callbacks) => {
                for cb in callbacks {
                    callback(&mut ncp, &mut sent, cb, &events).await;
                }
                // those that arrived while one of them was dealt with
                take_callbacks(&mut ncp, &mut sent, &events).await;
            }
            Err(e) if ncp.fault().is_none() => tracing::error!("Adapter error: {e}"),
            Err(_) => {}
        }
        if let Some(fault) = ncp.fault() {
            return disconnected(fault, &events).await;
        }
    }
}

/// Deals with the callbacks received while commands waited for their responses.
async fn take_callbacks<T: Transport>(
    ncp: &mut Ncp<T>,
    sent: &mut Sent,
    events: &mpsc::Sender<AdapterEvent>,
) {
    loop {
        let callbacks = ncp.take_callbacks();
        if callbacks.is_empty() {
            return;
        }
        for cb in callbacks {
            callback(ncp, sent, cb, events).await;
        }
    }
}

/// A sent frame's outcome is for [`Sent`], the other callbacks are events.
async fn callback<T: Transport>(
    ncp: &mut Ncp<T>,
    sent: &mut Sent,
    cb: Callback,
    events: &mpsc::Sender<AdapterEvent>,
) {
    let Callback::MessageSent {
        message_type,
        index_or_destination,
        aps_frame,
        status,
        ..
    } = cb
    else {
        return forward(cb, events).await;
    };
    let entry = sent.report(&Report {
        status,
        message_type,
        destination: index_or_destination,
        frame: aps_frame,
    });
    if let Some(entry) = entry {
        register_group(ncp, sent, entry).await;
    }
}

/// herdsman's "workaround for devices using multicast for state update (coordinator
/// passthrough)": the coordinator hears a group once it sent a frame to it.
async fn register_group<T: Transport>(
    ncp: &mut Ncp<T>,
    sent: &mut Sent,
    entry: SetMulticastTableEntry,
) {
    let group = entry.multicast_id;
    let status = send_status(ncp.command(entry).await.map(|r| r.status));
    if status.is_ok() {
        tracing::debug!("Registered multicast table entry: {entry:?}.");
        return;
    }
    sent.not_registered(group);
    tracing::error!("Failed to register group '{group}' in multicast table with status={status}.");
}

/// zigbee-herdsman ember `onNcpNeedsResetAndInit`: the NCP needs a reset (it reset on its own,
/// reported an error, left a command unanswered, or the port is gone), and the adapter reports
/// itself disconnected, once; the actor then stops. Whichever command or poll ran into it, the
/// NCP keeps the fault ([`Ncp::fault`]), so it is seen after each of them.
async fn disconnected(fault: &EzspError, events: &mpsc::Sender<AdapterEvent>) {
    let reason = fault.to_string();
    let _ = events.send(AdapterEvent::Disconnected { reason }).await;
}

fn next_tag() -> u16 {
    static TAG: AtomicU16 = AtomicU16::new(1);
    TAG.fetch_add(1, Ordering::Relaxed)
}

async fn handle<T: Transport>(ncp: &mut Ncp<T>, sent: &mut Sent, req: Request) {
    match req {
        Request::Unicast {
            nwk,
            frame,
            payload,
            reply,
        } => {
            let send = SendUnicast {
                unicast_type: UnicastType::Direct,
                index_or_destination: nwk,
                aps_frame: frame,
                message_tag: next_tag(),
                message: payload,
            };
            // the response is dealt with before the frame's `messageSentHandler`, which waits
            // in the callbacks
            let _ = reply.send(Ok(match ncp.command(send).await {
                Ok(r) if r.status.is_ok() => Ok(sent.track(nwk, &frame, r.aps_sequence)),
                other => Err(send_status(other.map(|r| r.status))),
            }));
        }
        Request::Broadcast {
            destination,
            frame,
            radius,
            payload,
            reply,
        } => {
            // zigbee-herdsman `ezsp.send(BROADCAST, ..)`: no alias
            let send = SendBroadcast {
                alias: NodeId::NULL,
                destination: NodeId(destination),
                nwk_sequence: 0,
                aps_frame: frame,
                radius,
                message_tag: next_tag(),
                message: payload,
            };
            let _ = reply.send(
                cmd(ncp, send, "send broadcast")
                    .await
                    .and_then(|r| check(r.status, "send broadcast")),
            );
        }
        Request::Multicast {
            frame,
            payload,
            reply,
        } => {
            // zigbee-herdsman `ezsp.send(MULTICAST, ..)`: `ZA_MAX_HOPS` hops, and (below EZSP 14)
            // `ZA_MAX_HOPS` through routers that aren't group members
            let send = SendMulticast {
                aps_frame: frame,
                hops: ZA_MAX_HOPS,
                nonmember_radius: ZA_MAX_HOPS,
                // EZSP 14+: herdsman's broadcast address 0, no alias
                broadcast_addr: NodeId(0),
                alias: NodeId::NULL,
                nwk_sequence: 0,
                message_tag: next_tag(),
                message: payload,
            };
            let _ = reply.send(
                cmd(ncp, send, "send multicast")
                    .await
                    .and_then(|r| check(r.status, "send multicast")),
            );
        }
        Request::PermitJoin {
            seconds,
            coordinator,
            reply,
        } => {
            let _ = reply.send(permit_join(ncp, seconds, coordinator).await);
        }
        Request::AddInstallCode { ieee, key, reply } => {
            let _ = reply.send(add_install_code(ncp, ieee, key).await);
        }
        Request::Backup { reply } => {
            let _ = reply.send(backup(ncp).await);
        }
        Request::SetRadioPower { dbm, reply } => {
            let set = SetRadioPower { power: dbm };
            let _ = reply.send(
                cmd(ncp, set, "set radio power")
                    .await
                    .and_then(|r| check(r.status, "set radio power")),
            );
        }
        Request::SetChannel { channel, reply } => {
            let set = SetLogicalAndRadioChannel { channel };
            let set = cmd(ncp, set, "set logical and radio channel").await;
            let _ = reply.send(set.map(|r| r.status));
        }
        Request::SendRaw {
            message,
            priority,
            reply,
        } => {
            // herdsman: clear channel assessment on
            let send = SendRawMessage {
                message,
                priority,
                use_cca: true,
            };
            let sent = cmd(ncp, send, "send raw message").await;
            let _ = reply.send(sent.map(|r| r.status));
        }
    }
}

/// herdsman ember `permitJoin`: `preJoining` (transient key, join policy), then, unless only a
/// router opens, permit joining on the coordinator.
async fn permit_join<T: Transport>(ncp: &mut Ncp<T>, seconds: u8, coordinator: bool) -> Result<()> {
    if seconds > 0 {
        let import = ImportTransientKey {
            eui64: Eui64::WILDCARD,
            key: SecurityKey::ZIGBEE_ALLIANCE_09,
            flags: SecurityManFlags::NONE,
        };
        check(
            cmd(ncp, import, "import transient key").await?.status,
            "import transient key",
        )?;
        set_join_policy(ncp, true).await?;
    } else {
        cmd(ncp, ClearTransientLinkKeys, "clear transient link keys").await?;
        set_join_policy(ncp, false).await?;
    }
    if !coordinator {
        return Ok(());
    }
    check(
        cmd(ncp, PermitJoining { duration: seconds }, "permit joining")
            .await?
            .status,
        "permit joining",
    )
}

/// herdsman ember `addInstallCode`: the derived link key in the transient key table.
async fn add_install_code<T: Transport>(ncp: &mut Ncp<T>, ieee: Ieee, key: [u8; 16]) -> Result<()> {
    let import = ImportTransientKey {
        eui64: Eui64::new(ieee.0),
        key: SecurityKey::new(key),
        flags: SecurityManFlags::NONE,
    };
    let status = cmd(ncp, import, "import transient key").await?.status;
    check(status, "import transient key")
        .with_context(|| format!("[ADD INSTALL CODE] Failed for '{ieee}'"))?;
    tracing::debug!("[ADD INSTALL CODE] Success for '{ieee}'.");
    Ok(())
}

/// `backup` (without per-device link keys, as herdsman's `ALLOW_APP_KEY_REQUESTS` is off).
pub(super) async fn backup<T: Transport>(ncp: &mut Ncp<T>) -> Result<CoordinatorBackup> {
    let params = cmd(ncp, GetNetworkParameters, "get network parameters").await?;
    check(params.status, "get network parameters")?;
    let eui64 = cmd(ncp, GetEui64, "get EUI64").await?.eui64;
    let key_info = cmd(ncp, GetNetworkKeyInfo, "get network key info").await?;
    check(key_info.status, "get network key info")?;
    if !key_info.network_key_set {
        bail!("no network key set");
    }
    let tclk = export_key(ncp, SecurityKeyType::TC_LINK, "export TC link key").await?;
    let network_key = export_network_key(ncp).await?;
    Ok(CoordinatorBackup {
        pan_id: params.parameters.pan_id,
        extended_pan_id: params.parameters.extended_pan_id,
        channel: params.parameters.radio_channel,
        channel_mask: channels_from_mask(params.parameters.channels),
        nwk_update_id: params.parameters.nwk_update_id,
        network_key,
        network_key_sequence: key_info.network_key_sequence_number,
        network_key_frame_counter: key_info.network_key_frame_counter,
        security_level: 5,
        coordinator_ieee: eui64.to_wire(),
        stack: crate::StackBackup::Ezsp {
            version: ncp.version().raw(),
            hashed_tclk: *tclk.key.expose(),
        },
        // herdsman ember: `ALLOW_APP_KEY_REQUESTS = false`, no link keys, no devices
        devices: vec![],
    })
}

pub(super) async fn forward(cb: Callback, events: &mpsc::Sender<AdapterEvent>) {
    let event = match cb {
        // herdsman drops its own Green Power broadcasts coming back (`BROADCAST_LOOPBACK`)
        Callback::IncomingMessage {
            message_type: BROADCAST_LOOPBACK,
            aps_frame,
            ..
        } if aps_frame.profile_id == protocol::green_power::PROFILE => return,
        Callback::IncomingMessage {
            message_type,
            aps_frame,
            last_hop_lqi,
            sender,
            payload,
            ..
        } => AdapterEvent::Message {
            sender: sender.0,
            profile: aps_frame.profile_id,
            cluster: aps_frame.cluster_id,
            src_endpoint: aps_frame.source_endpoint,
            lqi: last_hop_lqi,
            group: aps_frame.group_id,
            // EmberIncomingMessageType BROADCAST (4) / BROADCAST_LOOPBACK (5)
            broadcast: matches!(message_type, 4 | BROADCAST_LOOPBACK),
            data: payload,
        },
        Callback::GpepIncomingMessage {
            sequence_number,
            address,
            security_level,
            key_type,
            bidirectional_info,
            frame_counter,
            command_id,
            payload,
            last_hop_lqi,
            ..
        } => {
            let frame = super::green_power::GpdFrame {
                sequence_number,
                address,
                security_level,
                key_type,
                bidirectional_info,
                frame_counter,
                command_id,
                payload,
                lqi: last_hop_lqi,
            };
            match super::green_power::incoming(frame) {
                Some(event) => event,
                None => return,
            }
        }
        Callback::MacFilterMatchMessage {
            last_hop_lqi,
            payload,
            ..
        } => match super::interpan::incoming(&payload, last_hop_lqi) {
            Some(event) => event,
            None => return,
        },
        Callback::TrustCenterJoin {
            node_id,
            eui64,
            device_update,
            decision,
            parent_node_id,
        } => {
            let join = TrustCenterJoin {
                nwk: node_id.0,
                ieee: Ieee(eui64.raw()),
                device_update,
                decision,
                parent: parent_node_id.0,
            };
            match join.event() {
                Some(event) => event,
                None => return,
            }
        }
        Callback::StackStatus { status } if status.is_network_down() => AdapterEvent::NetworkDown,
        Callback::StackStatus { status } => {
            tracing::debug!("Stack status: {status}");
            return;
        }
        other => {
            tracing::trace!("Unhandled EZSP callback: {other:?}");
            return;
        }
    };
    let _ = events.send(event).await;
}

/// A `trustCenterJoinHandler`.
struct TrustCenterJoin {
    nwk: u16,
    ieee: Ieee,
    device_update: DeviceUpdate,
    decision: JoinDecision,
    parent: u16,
}

impl TrustCenterJoin {
    /// herdsman `onTrustCenterJoin`: a device that left, or one that joined unless the trust
    /// center denied it (which is only logged).
    fn event(&self) -> Option<AdapterEvent> {
        let ieee = self.ieee;
        if self.device_update == DeviceUpdate::DEVICE_LEFT {
            return Some(AdapterEvent::DeviceLeft { ieee });
        }
        if self.decision == JoinDecision::DENY_JOIN {
            tracing::warn!("{}", self.denied());
            return None;
        }
        Some(AdapterEvent::DeviceJoined {
            nwk: self.nwk,
            ieee,
        })
    }

    /// herdsman's warning for a denied join (the node ids in decimal).
    fn denied(&self) -> String {
        let TrustCenterJoin {
            nwk, ieee, parent, ..
        } = self;
        format!("[TRUST CENTER] Device {nwk}:{ieee} was denied joining via {parent}.")
    }
}

#[cfg(test)]
mod tests;
