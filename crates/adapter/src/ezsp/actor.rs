//! The task owning the NCP after startup: serves [`super::EzspAdapter`] requests and turns EZSP
//! callbacks into [`AdapterEvent`]s.

use std::sync::atomic::{AtomicU16, Ordering};
use std::time::Duration;

use anyhow::{Context, Result, bail};
use rsezsp::ezsp::callback::Callback;
use rsezsp::ezsp::command::{
    ClearTransientLinkKeys, GetEui64, GetNetworkKeyInfo, GetNetworkParameters, ImportTransientKey,
    PermitJoining, SendBroadcast, SendMulticast, SendUnicast, SetRadioPower,
};
use rsezsp::transport::Transport;
use rsezsp::types::aps::UnicastType;
use rsezsp::types::network::DeviceUpdate;
use rsezsp::types::security::{SecurityKey, SecurityKeyType, SecurityManFlags};
use rsezsp::{Eui64, EzspError, Ncp, NodeId};
use tokio::sync::mpsc;

use super::Request;
use super::commands::{check, cmd, export_key};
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

pub(super) async fn actor<T: Transport + 'static>(
    mut ncp: Ncp<T>,
    mut requests: mpsc::Receiver<Request>,
    events: mpsc::Sender<AdapterEvent>,
) {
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
                    if disconnected(&e, &events).await {
                        return;
                    }
                    tokio::time::sleep(Duration::from_secs(1)).await;
                    continue;
                }
            },
        };
        if let Some(request) = request {
            handle(&mut ncp, request).await;
        }
        // callbacks that arrived while a command waited for its response
        for cb in ncp.take_callbacks() {
            forward(cb, &events).await;
        }
        // processes (and acknowledges) what `wait_readable` read, without waiting for more
        match ncp.poll(Duration::ZERO).await {
            Ok(callbacks) => {
                for cb in callbacks {
                    forward(cb, &events).await;
                }
            }
            Err(e) => {
                if disconnected(&e, &events).await {
                    return;
                }
                tokio::time::sleep(Duration::from_secs(1)).await;
            }
        }
    }
}

/// Reports an NCP error. A lost port (`Transport`, `NotConnected`) is final: it sends
/// [`AdapterEvent::Disconnected`] and returns true, so the actor stops. Other errors (ASH
/// framing, timeouts) may pass, the actor goes on.
async fn disconnected(e: &EzspError, events: &mpsc::Sender<AdapterEvent>) -> bool {
    if matches!(e, EzspError::Transport { .. } | EzspError::NotConnected) {
        let reason = e.to_string();
        let _ = events.send(AdapterEvent::Disconnected { reason }).await;
        return true;
    }
    tracing::error!("Adapter error: {e}");
    let _ = events.send(AdapterEvent::NetworkDown).await;
    false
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
            let sent = ncp.command(send).await.map(|r| r.status);
            let _ = reply.send(Ok(super::send::send_status(sent)));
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

#[cfg(test)]
mod tests {
    use parking_lot::Mutex;
    use std::sync::Arc;
    use std::sync::atomic::AtomicUsize;

    use rsezsp::ash::{AshFrame, encode};
    use rsezsp::transport::TransportError;

    use super::*;

    /// Reads from a channel the test feeds; counts reads and records writes.
    struct ChannelTransport {
        incoming: mpsc::UnboundedReceiver<Vec<u8>>,
        reads: Arc<AtomicUsize>,
        written: Arc<Mutex<Vec<u8>>>,
    }

    impl Transport for ChannelTransport {
        async fn write(&mut self, data: &[u8]) -> Result<(), TransportError> {
            self.written.lock().extend_from_slice(data);
            Ok(())
        }

        async fn read(&mut self) -> Result<Vec<u8>, TransportError> {
            self.reads.fetch_add(1, Ordering::Relaxed);
            self.incoming.recv().await.ok_or(TransportError::Closed)
        }
    }

    fn ash_data(frame_num: u8, ack_num: u8, ezsp: Vec<u8>) -> Vec<u8> {
        encode(&AshFrame::Data {
            frame_num,
            ack_num,
            retransmit: false,
            payload: ezsp,
        })
        .unwrap()
    }

    struct Running {
        to_ncp: mpsc::UnboundedSender<Vec<u8>>,
        events: mpsc::Receiver<AdapterEvent>,
        reads: Arc<AtomicUsize>,
        written: Arc<Mutex<Vec<u8>>>,
        _requests: mpsc::Sender<Request>,
    }

    /// An actor on an NCP that went through reset and EZSP v13 negotiation.
    async fn running() -> Running {
        let (to_ncp, incoming) = mpsc::unbounded_channel();
        let rstack = AshFrame::RstAck {
            version: 2,
            reset_code: 0x0b,
        };
        to_ncp.send(encode(&rstack).unwrap()).unwrap();
        to_ncp
            .send(ash_data(0, 1, vec![0, 0x80, 0x00, 0x0d, 0x02, 0x40, 0x74]))
            .unwrap();
        let version = vec![1, 0x80, 0x01, 0x00, 0x00, 0x0d, 0x02, 0x40, 0x74];
        to_ncp.send(ash_data(1, 2, version)).unwrap();
        let (reads, written) = (Arc::default(), Arc::default());
        let transport = ChannelTransport {
            incoming,
            reads: Arc::clone(&reads),
            written: Arc::clone(&written),
        };
        let ncp = Ncp::connect(transport).await.unwrap();
        let (requests_tx, requests_rx) = mpsc::channel(8);
        let (events_tx, events) = mpsc::channel(8);
        tokio::spawn(actor(ncp, requests_rx, events_tx));
        Running {
            to_ncp,
            events,
            reads,
            written,
            _requests: requests_tx,
        }
    }

    #[tokio::test]
    async fn an_idle_actor_does_not_wake_up() {
        let r = running().await;
        tokio::time::sleep(Duration::from_millis(50)).await;
        let before = r.reads.load(Ordering::Relaxed);
        // a 20 ms poll loop would read ~10 times here
        tokio::time::sleep(Duration::from_millis(200)).await;
        let idle_reads = r.reads.load(Ordering::Relaxed) - before;
        assert!(idle_reads <= 1, "{idle_reads} reads while idle");
    }

    #[tokio::test]
    async fn a_callback_wakes_the_idle_actor_and_is_acknowledged() {
        let mut r = running().await;
        tokio::time::sleep(Duration::from_millis(50)).await;
        let before = r.written.lock().len();
        // stackStatusHandler(EMBER_NETWORK_DOWN)
        r.to_ncp
            .send(ash_data(2, 2, vec![0x40, 0x90, 0x01, 0x19, 0x00, 0x91]))
            .unwrap();
        let event = tokio::time::timeout(Duration::from_secs(1), r.events.recv())
            .await
            .expect("forwarded")
            .expect("open");
        assert!(matches!(event, AdapterEvent::NetworkDown), "{event:?}");
        assert!(
            r.written.lock().len() > before,
            "the frame must be acknowledged"
        );
    }

    #[tokio::test]
    async fn a_closed_port_is_reported_once_and_stops_the_actor() {
        let Running {
            to_ncp,
            mut events,
            _requests,
            ..
        } = running().await;
        tokio::time::sleep(Duration::from_millis(50)).await;
        // the serial device / TCP connection goes away
        drop(to_ncp);
        let event = tokio::time::timeout(Duration::from_secs(1), events.recv())
            .await
            .expect("reported")
            .expect("open");
        assert!(
            matches!(&event, AdapterEvent::Disconnected { reason } if reason.contains("closed")),
            "{event:?}"
        );
        let after = tokio::time::timeout(Duration::from_secs(2), events.recv())
            .await
            .expect("the actor stopped");
        assert!(after.is_none(), "nothing after the disconnect: {after:?}");
    }
}
