//! The task owning the NCP after startup: serves [`super::EzspAdapter`] requests and turns EZSP
//! callbacks into [`AdapterEvent`]s.

use std::sync::atomic::{AtomicU16, Ordering};
use std::time::Duration;

use anyhow::{Result, bail};
use rsezsp::ezsp::callback::Callback;
use rsezsp::ezsp::command::{
    ClearTransientLinkKeys, GetEui64, GetNetworkKeyInfo, GetNetworkParameters, ImportTransientKey,
    PermitJoining, SendBroadcast, SendUnicast,
};
use rsezsp::transport::Transport;
use rsezsp::types::aps::UnicastType;
use rsezsp::types::network::DeviceUpdate;
use rsezsp::types::security::{SecurityKey, SecurityKeyType, SecurityManFlags};
use rsezsp::{Eui64, Ncp, NodeId};
use tokio::sync::mpsc;

use super::Request;
use super::commands::{check, cmd, export_key};
use super::startup::{export_network_key, set_join_policy};
use crate::adapter::AdapterEvent;
use crate::adapter::backup::{CoordinatorBackup, channels_from_mask};
use crate::types::Ieee;

pub(super) async fn actor<T: Transport + 'static>(
    mut ncp: Ncp<T>,
    mut requests: mpsc::Receiver<Request>,
    events: mpsc::Sender<AdapterEvent>,
) {
    loop {
        loop {
            match requests.try_recv() {
                Ok(req) => handle(&mut ncp, req).await,
                Err(mpsc::error::TryRecvError::Empty) => break,
                Err(mpsc::error::TryRecvError::Disconnected) => return,
            }
            for cb in ncp.take_callbacks() {
                forward(cb, &events).await;
            }
        }
        match ncp.poll(Duration::from_millis(20)).await {
            Ok(callbacks) => {
                for cb in callbacks {
                    forward(cb, &events).await;
                }
            }
            Err(e) => {
                tracing::error!("Adapter error: {e}");
                let _ = events.send(AdapterEvent::NetworkDown).await;
                tokio::time::sleep(Duration::from_secs(1)).await;
            }
        }
    }
}

fn next_tag() -> u16 {
    static TAG: AtomicU16 = AtomicU16::new(1);
    TAG.fetch_add(1, Ordering::Relaxed)
}

async fn handle<T: Transport>(ncp: &mut Ncp<T>, req: Request) {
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
            let _ = reply.send(
                cmd(ncp, send, "send unicast")
                    .await
                    .and_then(|r| check(r.status, "send unicast")),
            );
        }
        Request::Broadcast {
            destination,
            frame,
            payload,
            reply,
        } => {
            let send = SendBroadcast {
                destination: NodeId(destination),
                aps_frame: frame,
                radius: 30,
                message_tag: next_tag(),
                message: payload,
            };
            let _ = reply.send(
                cmd(ncp, send, "send broadcast")
                    .await
                    .and_then(|r| check(r.status, "send broadcast")),
            );
        }
        Request::PermitJoin { seconds, reply } => {
            let _ = reply.send(permit_join(ncp, seconds).await);
        }
        Request::Backup { reply } => {
            let _ = reply.send(backup(ncp).await);
        }
    }
}

async fn permit_join<T: Transport>(ncp: &mut Ncp<T>, seconds: u8) -> Result<()> {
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
    check(
        cmd(ncp, PermitJoining { duration: seconds }, "permit joining")
            .await?
            .status,
        "permit joining",
    )
}

/// `backup` (without per-device link keys, as herdsman's `ALLOW_APP_KEY_REQUESTS` is off).
async fn backup<T: Transport>(ncp: &mut Ncp<T>) -> Result<CoordinatorBackup> {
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
        stack: crate::adapter::StackBackup::Ezsp {
            version: ncp.version().raw(),
            hashed_tclk: *tclk.key.expose(),
        },
        // herdsman ember: `ALLOW_APP_KEY_REQUESTS = false`, no link keys, no devices
        devices: vec![],
    })
}

pub(super) async fn forward(cb: Callback, events: &mpsc::Sender<AdapterEvent>) {
    let event = match cb {
        Callback::IncomingMessage {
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
            data: payload,
        },
        Callback::TrustCenterJoin {
            node_id,
            eui64,
            device_update,
            ..
        } => {
            let ieee = Ieee(eui64.raw());
            if device_update == DeviceUpdate::DEVICE_LEFT {
                AdapterEvent::DeviceLeft { ieee }
            } else {
                AdapterEvent::DeviceJoined {
                    nwk: node_id.0,
                    ieee,
                }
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
