//! Coordinator adapter for Texas Instruments Z-Stack 3 (CC2652P / CC2652R / CC1352P / CC2531
//! with Z-Stack 3.0.x), built on `zigbee-znp`.
//!
//! Startup mirrors zigbee-herdsman's zstack adapter (see [`startup`]); afterwards ZCL frames go
//! out as `AF_DATA_REQUEST`, ZDO frames as `ZDO_SEND_DATA`, and incoming traffic arrives as
//! `AF_INCOMING_MSG`, raw `ZDO_MSG_CB_INCOMING` frames and join / leave / announce indications.

mod nv;
mod startup;

use std::path::Path;
use std::sync::atomic::{AtomicU8, Ordering};
use std::time::Duration;

use crate::adapter::port::Port;
use anyhow::{Context, Result, bail};
use tokio::io::{AsyncRead, AsyncWrite};
use tokio::sync::mpsc;
use zigbee_znp::client::{ClientConfig, Znp, ZnpEvent};
use zigbee_znp::ids::{addr_mode, product};
use zigbee_znp::{Indication, Request};

use super::{
    Adapter, AdapterEvent, BROADCAST_ROUTERS, BoxFuture, CoordinatorBackup, HA_PROFILE, JoinScope,
    NetworkInfo, StartResult,
};
use crate::config::NetworkSettings;
use crate::protocol::zdo;
use crate::types::Ieee;

/// `AF_DEFAULT_RADIUS` (`DEF_NWK_RADIUS`)
const DEFAULT_RADIUS: u8 = 30;
/// Payloads up to this size fit `AF_DATA_REQUEST`, longer ones use the extended request.
const MAX_AF_DATA: usize = 128;

/// A started Z-Stack coordinator.
pub struct ZnpAdapter {
    znp: Znp,
    product: u8,
    trans_id: AtomicU8,
    info: NetworkInfo,
    start_result: StartResult,
}

/// How to talk to the NCP while starting.
#[derive(Debug, Clone)]
pub struct StartOptions {
    pub client: ClientConfig,
    /// Poll interval while waiting for the NIB to settle after commissioning (herdsman: 3 s).
    pub nib_settle_delay: Duration,
}

impl Default for StartOptions {
    fn default() -> Self {
        Self {
            client: ClientConfig::default(),
            nib_settle_delay: Duration::from_secs(3),
        }
    }
}

impl ZnpAdapter {
    /// Opens the port (serial or `tcp://`) and brings the network up the way zigbee-herdsman
    /// does.
    pub async fn start(
        port: &str,
        baudrate: u32,
        rtscts: bool,
        network: NetworkSettings,
        backup_path: &Path,
    ) -> Result<(Self, mpsc::Receiver<AdapterEvent>)> {
        let flow = if rtscts {
            tokio_serial::FlowControl::Hardware
        } else {
            tokio_serial::FlowControl::None
        };
        let io = Port::open(port, baudrate, flow).await?;
        Self::start_with(io, port, StartOptions::default(), network, backup_path).await
    }

    /// [`ZnpAdapter::start`] over any byte stream (the tests use a simulator).
    pub async fn start_with<T>(
        io: T,
        port: &str,
        options: StartOptions,
        network: NetworkSettings,
        backup_path: &Path,
    ) -> Result<(Self, mpsc::Receiver<AdapterEvent>)>
    where
        T: AsyncRead + AsyncWrite + Send + 'static,
    {
        let (znp, mut znp_events) =
            tokio::time::timeout(Duration::from_secs(30), Znp::start(io, options.client))
                .await
                .map_err(|_| anyhow::anyhow!("timeout connecting to the adapter on {port}"))?
                .map_err(|e| anyhow::anyhow!("connecting to the adapter on {port}: {e}"))?;
        let version = znp.version();
        // zigbee-herdsman `getCoordinatorVersion` type
        let (stack, coordinator_type) = match version.product {
            product::ZSTACK_3X0 => ("Z-Stack 3.x.0", "zStack3x0"),
            product::ZSTACK_30X => ("Z-Stack 3.0.x", "zStack30x"),
            _ => ("Z-Stack", "zStack12"),
        };
        let firmware = format!("{stack} {}", version.firmware());
        tracing::info!("Connected to adapter: {firmware}");

        let mut manager = startup::Manager {
            znp: &znp,
            events: &mut znp_events,
            pending: vec![],
            product: version.product,
            nib_settle_delay: options.nib_settle_delay,
        };
        let start_result = manager.start(&network, backup_path).await?;
        let pending = std::mem::take(&mut manager.pending);

        let (pan_id, extended_pan_id, mut channel, _) = startup::ext_nwk_info(&znp).await?;
        let (ieee, _) = startup::device_info(&znp).await?;
        // zigbee-herdsman controller: change the channel when the resumed network uses another one
        if start_result == StartResult::Resumed && channel != network.channel {
            tracing::info!(
                "Configured channel '{}' does not match adapter channel '{channel}', changing channel",
                network.channel
            );
            startup::change_channel(&znp, network.channel).await?;
            tokio::time::sleep(Duration::from_secs(12)).await;
            channel = network.channel;
        }
        let info = NetworkInfo {
            pan_id,
            extended_pan_id: Ieee(u64::from_be_bytes(extended_pan_id)).to_string(),
            channel,
            ieee: Ieee(ieee).to_string(),
            firmware,
            coordinator_type,
        };
        tracing::info!(
            "Adapter started ({start_result:?}): PAN {:#06x}, channel {}, coordinator {}",
            info.pan_id,
            info.channel,
            info.ieee
        );

        let (events_tx, events_rx) = mpsc::channel(256);
        for indication in pending {
            forward(indication, &events_tx).await;
        }
        tokio::spawn(event_loop(znp_events, events_tx));
        Ok((
            Self {
                znp,
                product: version.product,
                trans_id: AtomicU8::new(1),
                info,
                start_result,
            },
            events_rx,
        ))
    }

    fn next_trans_id(&self) -> u8 {
        self.trans_id.fetch_add(1, Ordering::Relaxed)
    }

    async fn unicast(
        &self,
        nwk: u16,
        profile: u16,
        cluster: u16,
        src_endpoint: u8,
        dst_endpoint: u8,
        payload: &[u8],
    ) -> Result<()> {
        if profile == zdo::PROFILE {
            let Some((&tsn, data)) = payload.split_first() else {
                bail!("empty ZDO frame")
            };
            self.znp
                .request_ok(Request::ZdoSendData {
                    destination: nwk,
                    tsn,
                    cluster,
                    data: data.to_vec(),
                })
                .await
                .with_context(|| format!("ZDO {cluster:#06x} to {nwk:#06x} failed"))?;
            return Ok(());
        }
        // AF_DATA_REQUEST has no profile: the frame carries the profile of the registered source
        // endpoint (zigbee-herdsman `selectSourceEndpoint`)
        let src_endpoint = startup::source_endpoint(src_endpoint, profile)?;
        let request = if payload.len() <= MAX_AF_DATA {
            Request::AfDataRequest {
                destination: nwk,
                destination_endpoint: dst_endpoint,
                source_endpoint: src_endpoint,
                cluster,
                trans_id: self.next_trans_id(),
                options: 0,
                radius: DEFAULT_RADIUS,
                data: payload.to_vec(),
            }
        } else {
            Request::AfDataRequestExt {
                addr_mode: addr_mode::SHORT,
                destination: u64::from(nwk),
                destination_endpoint: dst_endpoint,
                destination_pan: 0,
                source_endpoint: src_endpoint,
                cluster,
                trans_id: self.next_trans_id(),
                options: 0,
                radius: DEFAULT_RADIUS,
                data: payload.to_vec(),
            }
        };
        self.znp
            .request_ok(request)
            .await
            .with_context(|| format!("unicast to {nwk:#06x} failed"))?;
        Ok(())
    }

    /// zigbee-herdsman `sendZclFrameToGroup`: AF_DATA_REQUEST_EXT with group addressing.
    async fn multicast(
        &self,
        group: u16,
        profile: u16,
        cluster: u16,
        src_endpoint: u8,
        payload: &[u8],
    ) -> Result<()> {
        let src_endpoint = startup::source_endpoint(src_endpoint, profile)?;
        self.znp
            .request_ok(Request::AfDataRequestExt {
                addr_mode: addr_mode::GROUP,
                destination: u64::from(group),
                destination_endpoint: 0xff,
                destination_pan: 0,
                source_endpoint: src_endpoint,
                cluster,
                trans_id: self.next_trans_id(),
                options: 0,
                radius: DEFAULT_RADIUS,
                data: payload.to_vec(),
            })
            .await
            .with_context(|| format!("multicast to group {group} failed"))?;
        Ok(())
    }

    /// zigbee-herdsman `permitJoin`: Mgmt_Permit_Joining_req broadcast to every router (the
    /// coordinator included), trust center significance 1.
    async fn permit(&self, seconds: u8) -> Result<()> {
        self.znp
            .request_ok(Request::ZdoMgmtPermitJoin {
                addr_mode: addr_mode::BROADCAST,
                destination: BROADCAST_ROUTERS,
                duration: seconds,
                tc_significance: 1,
            })
            .await
            .context("permit join")?;
        Ok(())
    }
}

impl Adapter for ZnpAdapter {
    fn info(&self) -> &NetworkInfo {
        &self.info
    }

    /// zigbee-herdsman `ZStackAdapter`: 16 on Z-Stack 3.x.0, 2 on older versions.
    fn default_concurrent(&self) -> u8 {
        if self.product == product::ZSTACK_3X0 {
            16
        } else {
            2
        }
    }

    fn start_result(&self) -> StartResult {
        self.start_result
    }

    fn send_unicast<'a>(
        &'a self,
        nwk: u16,
        profile: u16,
        cluster: u16,
        src_endpoint: u8,
        dst_endpoint: u8,
        payload: &'a [u8],
    ) -> BoxFuture<'a, Result<()>> {
        Box::pin(self.unicast(nwk, profile, cluster, src_endpoint, dst_endpoint, payload))
    }

    fn send_multicast<'a>(
        &'a self,
        group: u16,
        profile: u16,
        cluster: u16,
        src_endpoint: u8,
        payload: &'a [u8],
    ) -> BoxFuture<'a, Result<()>> {
        Box::pin(self.multicast(group, profile, cluster, src_endpoint, payload))
    }

    /// For one router there is nothing to prepare: the controller asks the router.
    fn permit_join(&self, seconds: u8, scope: JoinScope) -> BoxFuture<'_, Result<()>> {
        Box::pin(async move {
            match scope {
                JoinScope::Network => self.permit(seconds).await,
                JoinScope::Router => Ok(()),
            }
        })
    }

    /// herdsman z-stack `addInstallCode`: `APP_CNF_BDB_ADD_INSTALLCODE`, format 1 (install code
    /// with CRC) or 2 (derived key).
    fn add_install_code(
        &self,
        ieee: Ieee,
        key: Vec<u8>,
        hashed: bool,
    ) -> BoxFuture<'_, Result<()>> {
        Box::pin(async move {
            self.znp
                .request_ok(Request::BdbAddInstallCode {
                    format: if hashed { 2 } else { 1 },
                    ieee: zigbee_primitives::Ieee(ieee.0),
                    code: key,
                })
                .await
                .context("add install code")?;
            Ok(())
        })
    }

    fn backup(&self) -> BoxFuture<'_, Result<CoordinatorBackup>> {
        Box::pin(startup::create_backup(&self.znp, self.product))
    }

    /// herdsman z-stack `start`: the transmit power (herdsman sends `SYS_STACK_TUNE` operation 0,
    /// which sets the same power as `SYS_SET_TX_POWER`).
    fn set_transmit_power(&self, dbm: i8) -> BoxFuture<'_, Result<()>> {
        Box::pin(async move {
            self.znp
                .request(Request::SetTxPower { dbm })
                .await
                .context("set transmit power")?;
            Ok(())
        })
    }
}

async fn event_loop(
    mut znp_events: mpsc::UnboundedReceiver<ZnpEvent>,
    events: mpsc::Sender<AdapterEvent>,
) {
    while let Some(event) = znp_events.recv().await {
        match event {
            ZnpEvent::Indication(i) => forward(i, &events).await,
            // the port is down for good: every later request fails
            ZnpEvent::Down(reason) => {
                let _ = events.send(AdapterEvent::Disconnected { reason }).await;
                return;
            }
        }
    }
}

/// Turns a Z-Stack indication into an [`AdapterEvent`] (zigbee-herdsman `onZnpRecieved`).
async fn forward(indication: Indication, events: &mpsc::Sender<AdapterEvent>) {
    let event = match indication {
        Indication::Incoming(m) => {
            if m.source == 0xfffe {
                tracing::debug!(
                    "Ignoring message from IEEE-addressed source {:?}",
                    m.source_ieee
                );
                return;
            }
            AdapterEvent::Message {
                sender: m.source,
                profile: HA_PROFILE,
                cluster: m.cluster,
                src_endpoint: m.source_endpoint,
                lqi: m.lqi,
                group: m.group,
                broadcast: m.broadcast,
                data: m.data,
            }
        }
        // the announce indication carries the addresses (below); skip its raw copy
        Indication::ZdoMessage {
            cluster: zdo::cluster::DEVICE_ANNOUNCE,
            ..
        } => return,
        Indication::ZdoMessage {
            source,
            cluster,
            tsn,
            data,
            ..
        } => {
            let mut frame = vec![tsn];
            frame.extend_from_slice(&data);
            AdapterEvent::Message {
                sender: source,
                profile: zdo::PROFILE,
                cluster,
                src_endpoint: 0,
                lqi: 0,
                group: 0,
                broadcast: false,
                data: frame,
            }
        }
        Indication::DeviceAnnounce {
            nwk,
            ieee,
            capabilities,
            ..
        } => {
            let mut frame = vec![0];
            frame.extend_from_slice(&nwk.to_le_bytes());
            frame.extend_from_slice(&ieee.0.to_le_bytes());
            frame.push(capabilities);
            AdapterEvent::Message {
                sender: nwk,
                profile: zdo::PROFILE,
                cluster: zdo::cluster::DEVICE_ANNOUNCE,
                src_endpoint: 0,
                lqi: 0,
                group: 0,
                broadcast: false,
                data: frame,
            }
        }
        Indication::TcDevice { nwk, ieee, .. } => AdapterEvent::DeviceJoined {
            nwk,
            ieee: Ieee(ieee.0),
        },
        Indication::Leave { ieee, rejoin, .. } => {
            if rejoin {
                tracing::debug!(
                    "Device leave: got leave indication with rejoin=true, nothing to do"
                );
                return;
            }
            AdapterEvent::DeviceLeft { ieee: Ieee(ieee.0) }
        }
        Indication::DataConfirm {
            status, trans_id, ..
        } => {
            if status != 0 {
                tracing::debug!("Data request {trans_id} failed with status {status:#04x}");
            }
            return;
        }
        Indication::StateChange { state } => {
            tracing::debug!("Adapter state changed to {state}");
            return;
        }
        other => {
            tracing::trace!("Ignoring indication {other:?}");
            return;
        }
    };
    let _ = events.send(event).await;
}

#[cfg(test)]
mod sim_tests;
