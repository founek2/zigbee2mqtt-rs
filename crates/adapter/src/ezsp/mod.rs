//! Coordinator adapter for Silicon Labs EmberZNet NCPs (Sonoff ZBDongle-E), built on `rsezsp`.
//!
//! Startup mirrors zigbee-herdsman's ember adapter (`initEzsp` / `initTrustCenter` /
//! `formNetwork`), including its handling of a network that does not match the configuration:
//! leave it, then restore from `coordinator_backup.json` if that matches the configuration,
//! otherwise form a new network from the configuration ("reset").
//!
//! `rsezsp::Ncp` is a single owner (`&mut self`) API, so after startup it lives in an actor task;
//! the rest of the program talks to it through [`EzspAdapter`].

mod actor;
mod commands;
mod green_power;
mod interpan;
mod send;
mod sent;
mod serial;
mod startup;

use std::path::Path;
use std::sync::atomic::{AtomicU8, Ordering};
use std::time::Duration;

use anyhow::{Context, Result, anyhow};
use rsezsp::Ncp;
use rsezsp::SlStatus;
use rsezsp::ezsp::command::{GetEui64, GetNetworkParameters};
use rsezsp::transport::Transport;
use rsezsp::types::aps::{ApsFrame, ApsOptions};
use tokio::sync::{mpsc, oneshot};

use commands::{check, cmd, wire_to_hex};
pub use serial::StreamTransport;

use super::{
    Adapter, AdapterEvent, BROADCAST_ROUTERS, BROADCAST_RX_ON_WHEN_IDLE, BoxFuture,
    CoordinatorBackup, Delivery, Destination, JoinScope, Multicast, NetworkInfo, StartResult,
    Unicast, ZIGBEE_DIRECT_CLUSTER,
};
use crate::{AdapterResult, InterPanLock, NetworkConfig};
use protocol::types::Ieee;
use protocol::zdo;
/// zigbee-herdsman `DEFAULT_APS_OPTIONS`
const APS_OPTIONS: ApsOptions = ApsOptions(
    ApsOptions::RETRY.0
        | ApsOptions::ENABLE_ROUTE_DISCOVERY.0
        | ApsOptions::ENABLE_ADDRESS_DISCOVERY.0,
);

enum Request {
    /// answered with its delivery, or why the NCP turned it down (see [`send::send_status`])
    Unicast {
        nwk: u16,
        frame: ApsFrame,
        payload: Vec<u8>,
        reply: oneshot::Sender<Result<Result<Delivery, SlStatus>>>,
    },
    Broadcast {
        destination: u16,
        frame: ApsFrame,
        /// herdsman: `ZDO_REQUEST_RADIUS` (0xff) for ZDO, `ZA_MAX_HOPS` for ZCL
        radius: u8,
        payload: Vec<u8>,
        reply: oneshot::Sender<Result<()>>,
    },
    Multicast {
        frame: ApsFrame,
        payload: Vec<u8>,
        reply: oneshot::Sender<Result<()>>,
    },
    PermitJoin {
        seconds: u8,
        /// whether the coordinator opens too (not for joining through one router)
        coordinator: bool,
        reply: oneshot::Sender<Result<()>>,
    },
    AddInstallCode {
        ieee: Ieee,
        key: [u8; 16],
        reply: oneshot::Sender<Result<()>>,
    },
    Backup {
        reply: oneshot::Sender<Result<CoordinatorBackup>>,
    },
    SetRadioPower {
        dbm: i8,
        reply: oneshot::Sender<Result<()>>,
    },
    /// `setLogicalAndRadioChannel`, answered with the NCP's status
    SetChannel {
        channel: u8,
        reply: oneshot::Sender<Result<SlStatus>>,
    },
    /// `sendRawMessage`, answered with the NCP's status
    SendRaw {
        message: Vec<u8>,
        priority: u8,
        reply: oneshot::Sender<Result<SlStatus>>,
    },
}

pub struct EzspAdapter {
    requests: mpsc::Sender<Request>,
    zdo_seq: AtomicU8,
    /// set while the radio is on a Touchlink channel
    inter_pan: InterPanLock,
    pub info: NetworkInfo,
    pub start_result: StartResult,
}

impl EzspAdapter {
    /// Connects to the NCP and brings the network up the way zigbee-herdsman does.
    pub async fn start(
        port: &str,
        baudrate: u32,
        rtscts: bool,
        network: NetworkConfig,
        backup_path: &Path,
    ) -> Result<(Self, mpsc::Receiver<AdapterEvent>)> {
        let transport = StreamTransport::open(port, baudrate, rtscts).await?;
        Self::start_with(transport, port, network, backup_path).await
    }

    /// [`EzspAdapter::start`] over any transport (the tests use a simulated NCP).
    pub async fn start_with<T: Transport + 'static>(
        transport: T,
        port: &str,
        network: NetworkConfig,
        backup_path: &Path,
    ) -> Result<(Self, mpsc::Receiver<AdapterEvent>)> {
        let mut ncp = tokio::time::timeout(Duration::from_secs(20), Ncp::connect(transport))
            .await
            .map_err(|_| anyhow!("timeout connecting to the adapter on {port}"))?
            .map_err(|e| anyhow!("connecting to the adapter on {port}: {e}"))?;
        let sv = ncp.stack_version();
        let firmware = format!(
            "EmberZNet {}.{}.{} (EZSP {})",
            sv >> 12,
            (sv >> 8) & 0xf,
            (sv >> 4) & 0xf,
            ncp.version()
        );
        tracing::info!("Connected to adapter: {firmware}");

        let mut pending = vec![];
        let groups = startup::init_ezsp(&mut ncp).await?;
        let start_result =
            startup::init_trust_center(&mut ncp, &network, backup_path, &mut pending).await?;
        startup::init_concentrator(&mut ncp).await;

        let params = cmd(&mut ncp, GetNetworkParameters, "get network parameters").await?;
        check(params.status, "get network parameters")?;
        let eui64 = cmd(&mut ncp, GetEui64, "get EUI64").await?.eui64;
        let mut info = NetworkInfo {
            pan_id: params.parameters.pan_id,
            extended_pan_id: wire_to_hex(params.parameters.extended_pan_id),
            channel: params.parameters.radio_channel,
            ieee: Ieee(eui64.raw()),
            firmware,
            coordinator_type: "EmberZNet",
        };
        tracing::info!(
            "Adapter started ({start_result:?}): PAN {:#06x}, channel {}, coordinator {}",
            info.pan_id,
            info.channel,
            info.ieee
        );

        let (events_tx, events_rx) = mpsc::channel(256);
        let (requests_tx, requests_rx) = mpsc::channel(64);
        for cb in pending {
            actor::forward(cb, &events_tx).await;
        }
        tokio::spawn(actor::actor(ncp, groups, requests_rx, events_tx));

        let adapter = Self {
            requests: requests_tx,
            zdo_seq: AtomicU8::new(1),
            inter_pan: InterPanLock::default(),
            info: info.clone(),
            start_result,
        };
        // zigbee-herdsman controller: change the channel when the resumed network uses another one
        if start_result == StartResult::Resumed && info.channel != network.channel {
            tracing::info!(
                "Configured channel '{}' does not match adapter channel '{}', changing channel",
                network.channel,
                info.channel
            );
            adapter
                .change_channel(network.channel, params.parameters.nwk_update_id)
                .await?;
            info.channel = network.channel;
        }
        Ok((Self { info, ..adapter }, events_rx))
    }

    pub fn next_zdo_seq(&self) -> u8 {
        self.zdo_seq.fetch_add(1, Ordering::Relaxed)
    }

    async fn request<T>(
        &self,
        make: impl FnOnce(oneshot::Sender<Result<T>>) -> Request,
    ) -> Result<T> {
        let (tx, rx) = oneshot::channel();
        self.requests
            .send(make(tx))
            .await
            .map_err(|_| anyhow!("adapter stopped"))?;
        rx.await.map_err(|_| anyhow!("adapter stopped"))?
    }

    fn frame(profile: u16, cluster: u16, src_ep: u8, dst_ep: u8, options: ApsOptions) -> ApsFrame {
        ApsFrame {
            profile_id: profile,
            cluster_id: cluster,
            source_endpoint: src_ep,
            destination_endpoint: dst_ep,
            options,
            group_id: 0,
            sequence: 0,
        }
    }

    /// zigbee-herdsman `sendZclFrameToEndpoint` (up to the response wait) and `sendZdo`: a ZCL
    /// frame is sent again while the NCP is busy or the network is down, without APS retries
    /// when it asks for no response; a ZDO frame is sent once.
    pub async fn send_unicast(&self, f: Unicast<'_>) -> Result<Delivery> {
        self.inter_pan.check(interpan::LOCKED)?;
        let Unicast { nwk, payload, .. } = f;
        let mut options = APS_OPTIONS;
        if f.profile != zdo::PROFILE && !f.expects_response {
            options = ApsOptions(options.0 & !ApsOptions::RETRY.0);
        }
        if f.cluster == ZIGBEE_DIRECT_CLUSTER {
            options = ApsOptions(options.0 | ApsOptions::ENCRYPTION.0);
        }
        let frame = Self::frame(
            f.profile,
            f.cluster,
            f.src_endpoint,
            f.dst_endpoint,
            options,
        );
        let send = || {
            self.request(|reply| Request::Unicast {
                nwk,
                frame,
                payload: payload.to_vec(),
                reply,
            })
        };
        if f.profile == zdo::PROFILE {
            return match send().await? {
                Ok(delivery) => Ok(delivery),
                Err(status) => Err(anyhow!("send unicast failed with {status}")),
            }
            .with_context(|| format!("ZDO {:#06x} to {nwk:#06x} failed", f.cluster));
        }
        send::with_retries(nwk, f.disable_recovery, send).await
    }

    /// zigbee-herdsman `sendZclFrameToGroup` (destination endpoint 0xff) and `sendZclFrameToAll`
    /// (the APS frame's group is the broadcast address, as herdsman sets it), default APS options.
    pub async fn send_multicast(&self, m: Multicast<'_>) -> Result<()> {
        self.inter_pan.check(interpan::LOCKED)?;
        let payload = m.payload.to_vec();
        match m.destination {
            Destination::Group(group) => {
                let mut frame =
                    Self::frame(m.profile, m.cluster, m.src_endpoint, 0xff, APS_OPTIONS);
                frame.group_id = group;
                self.request(|reply| Request::Multicast {
                    frame,
                    payload,
                    reply,
                })
                .await
                .with_context(|| format!("multicast to group {group} failed"))?;
            }
            Destination::Broadcast { address, endpoint } => {
                let mut frame =
                    Self::frame(m.profile, m.cluster, m.src_endpoint, endpoint, APS_OPTIONS);
                frame.group_id = address;
                self.request(|reply| Request::Broadcast {
                    destination: address,
                    frame,
                    radius: actor::ZA_MAX_HOPS,
                    payload,
                    reply,
                })
                .await
                .with_context(|| format!("[ZCL BROADCAST destination={address}] failed"))?;
            }
        }
        // the delivery isn't confirmed: give the frame time to settle in the network
        tokio::time::sleep(send::MULTICAST_HOLD).await;
        Ok(())
    }

    pub async fn send_zdo_broadcast(
        &self,
        destination: u16,
        cluster: u16,
        payload: &[u8],
    ) -> Result<()> {
        let frame = Self::frame(0, cluster, 0, 0, ApsOptions::NONE);
        self.request(|reply| Request::Broadcast {
            destination,
            frame,
            radius: actor::ZDO_REQUEST_RADIUS,
            payload: payload.to_vec(),
            reply,
        })
        .await
    }

    /// zigbee-herdsman `permitJoin`: transient well-known key + join policy, then (for the
    /// coordinator or the whole network) permit joining on the coordinator, and for the whole
    /// network on all routers too.
    pub async fn permit_join(&self, seconds: u8, scope: JoinScope) -> Result<()> {
        self.inter_pan.check(interpan::LOCKED)?;
        let coordinator = scope != JoinScope::Router;
        self.request(|reply| Request::PermitJoin {
            seconds,
            coordinator,
            reply,
        })
        .await?;
        if scope != JoinScope::Network {
            return Ok(());
        }
        let payload = zdo::mgmt_permit_join_req(self.next_zdo_seq(), seconds);
        if let Err(e) = self
            .send_zdo_broadcast(
                BROADCAST_ROUTERS,
                zdo::cluster::MGMT_PERMIT_JOIN_REQ,
                &payload,
            )
            .await
        {
            tracing::warn!("Failed to broadcast permit join to routers: {e}");
        }
        Ok(())
    }

    pub async fn backup(&self) -> Result<CoordinatorBackup> {
        self.request(|reply| Request::Backup { reply }).await
    }

    /// zigbee-herdsman `changeChannel`: Mgmt_NWK_Update_req broadcast, then wait for it to apply.
    pub async fn change_channel(&self, channel: u8, nwk_update_id: u8) -> Result<()> {
        let payload =
            zdo::mgmt_nwk_update_req(self.next_zdo_seq(), channel, nwk_update_id.wrapping_add(1));
        self.send_zdo_broadcast(
            BROADCAST_RX_ON_WHEN_IDLE,
            zdo::cluster::MGMT_NWK_UPDATE_REQ,
            &payload,
        )
        .await?;
        tokio::time::sleep(Duration::from_secs(12)).await;
        Ok(())
    }
}

impl Adapter for EzspAdapter {
    fn info(&self) -> &NetworkInfo {
        &self.info
    }

    fn start_result(&self) -> StartResult {
        self.start_result
    }

    fn send_unicast<'a>(&'a self, frame: Unicast<'a>) -> BoxFuture<'a, AdapterResult<Delivery>> {
        crate::boxed(EzspAdapter::send_unicast(self, frame))
    }

    fn send_multicast<'a>(&'a self, frame: Multicast<'a>) -> BoxFuture<'a, AdapterResult<()>> {
        crate::boxed(EzspAdapter::send_multicast(self, frame))
    }

    fn permit_join(&self, seconds: u8, scope: JoinScope) -> BoxFuture<'_, AdapterResult<()>> {
        crate::boxed(EzspAdapter::permit_join(self, seconds, scope))
    }

    /// The key goes into the transient key table (`ezspImportTransientKey`), hashed from the
    /// install code unless it already is.
    fn add_install_code(
        &self,
        ieee: Ieee,
        key: Vec<u8>,
        hashed: bool,
    ) -> BoxFuture<'_, AdapterResult<()>> {
        crate::boxed(async move {
            let key: [u8; 16] = if hashed {
                key.try_into()
                    .map_err(|k: Vec<u8>| anyhow!("a link key has 16 bytes, got {}", k.len()))?
            } else {
                protocol::install_code::aes128_mmo_hash(&key)
            };
            self.request(|reply| Request::AddInstallCode { ieee, key, reply })
                .await
        })
    }

    fn backup(&self, _: Vec<Ieee>) -> BoxFuture<'_, AdapterResult<CoordinatorBackup>> {
        crate::boxed(EzspAdapter::backup(self))
    }

    fn set_transmit_power(&self, dbm: i8) -> BoxFuture<'_, AdapterResult<()>> {
        crate::boxed(self.request(move |reply| Request::SetRadioPower { dbm, reply }))
    }

    fn set_channel_inter_pan(&self, channel: u8) -> BoxFuture<'_, AdapterResult<()>> {
        crate::boxed(EzspAdapter::set_channel_inter_pan(self, channel))
    }

    fn restore_channel_inter_pan(&self) -> BoxFuture<'_, AdapterResult<()>> {
        crate::boxed(EzspAdapter::restore_channel_inter_pan(self))
    }

    fn send_inter_pan_unicast<'a>(
        &'a self,
        to: Ieee,
        cluster: u16,
        zcl: &'a [u8],
    ) -> BoxFuture<'a, AdapterResult<()>> {
        crate::boxed(EzspAdapter::send_inter_pan_unicast(self, to, cluster, zcl))
    }

    fn send_inter_pan_broadcast<'a>(
        &'a self,
        cluster: u16,
        zcl: &'a [u8],
    ) -> BoxFuture<'a, AdapterResult<()>> {
        crate::boxed(EzspAdapter::send_inter_pan_broadcast(self, cluster, zcl))
    }
}

#[cfg(test)]
mod sim_tests;
