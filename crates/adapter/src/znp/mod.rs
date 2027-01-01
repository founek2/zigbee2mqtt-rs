//! Coordinator adapter for Texas Instruments Z-Stack 3 (CC2652P / CC2652R / CC1352P / CC2531
//! with Z-Stack 3.0.x), built on `zigbee-znp`.
//!
//! Startup mirrors zigbee-herdsman's zstack adapter (see `startup`); afterwards ZCL frames go
//! out as `AF_DATA_REQUEST`, confirmed and sent again on failure (see `send`), ZDO frames as
//! `ZDO_SEND_DATA`, and incoming traffic arrives as `AF_INCOMING_MSG`, raw
//! `ZDO_MSG_CB_INCOMING` frames and join / leave / announce indications.

mod interpan;
mod nv;
mod send;
mod startup;
mod status;

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU8};
use std::time::Duration;

use crate::port::Port;
use anyhow::{Context, Result};
use tokio::io::{AsyncRead, AsyncWrite};
use tokio::sync::mpsc;
use zigbee_znp::client::{ClientConfig, Znp, ZnpEvent};
use zigbee_znp::ids::{addr_mode, product};

use send::Confirms;
use zigbee_znp::{Indication, Request};

use super::{
    Adapter, AdapterEvent, BROADCAST_ROUTERS, BoxFuture, CoordinatorBackup, Delivery, HA_PROFILE,
    JoinScope, Multicast, NetworkInfo, StartResult, Unicast,
};
use crate::{AdapterResult, InterPanLock, NetworkConfig};
use protocol::pace::Pace;
use protocol::types::Ieee;
use protocol::zdo;

/// `AF_DEFAULT_RADIUS` (`DEF_NWK_RADIUS`)
const DEFAULT_RADIUS: u8 = 30;
/// Payloads up to this size fit `AF_DATA_REQUEST`, longer ones use the extended request.
const MAX_AF_DATA: usize = 128;

/// A started Z-Stack coordinator.
pub struct ZnpAdapter {
    znp: Znp,
    product: u8,
    trans_id: AtomicU8,
    confirms: Confirms,
    /// set while the radio is on a Touchlink channel
    inter_pan: InterPanLock,
    /// herdsman `interpanEndpointRegistered`
    inter_pan_registered: AtomicBool,
    info: NetworkInfo,
    start_result: StartResult,
    /// `coordinator_backup.json`, read again when a backup is made
    backup_path: PathBuf,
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
        network: NetworkConfig,
        pace: Pace,
        backup_path: &Path,
    ) -> Result<(Self, mpsc::Receiver<AdapterEvent>)> {
        let flow = if rtscts {
            tokio_serial::FlowControl::Hardware
        } else {
            tokio_serial::FlowControl::None
        };
        let io = Port::open(port, baudrate, flow).await?;
        let mut options = StartOptions::default();
        options.nib_settle_delay = pace.of(options.nib_settle_delay);
        Self::start_with(io, port, options, network, backup_path).await
    }

    /// [`ZnpAdapter::start`] over any byte stream (the tests use a simulator).
    pub async fn start_with<T>(
        io: T,
        port: &str,
        options: StartOptions,
        network: NetworkConfig,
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

        let mut running = startup::ext_nwk_info(&znp).await?;
        let ieee = startup::device_info(&znp).await?.ieee;
        // zigbee-herdsman controller: change the channel when the resumed network uses another one
        if start_result == StartResult::Resumed && running.channel != network.channel {
            tracing::info!(
                "Configured channel '{}' does not match adapter channel '{}', changing channel",
                network.channel,
                running.channel
            );
            startup::change_channel(&znp, network.channel).await?;
            tokio::time::sleep(Duration::from_secs(12)).await;
            running.channel = network.channel;
        }
        let info = NetworkInfo {
            pan_id: running.pan_id,
            extended_pan_id: Ieee(u64::from_be_bytes(running.extended_pan_id)).to_string(),
            channel: running.channel,
            ieee: Ieee(ieee),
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
        let confirms = Confirms::default();
        for indication in pending {
            forward(indication, &events_tx, &confirms).await;
        }
        tokio::spawn(event_loop(znp_events, events_tx, confirms.clone()));
        Ok((
            Self {
                znp,
                product: version.product,
                trans_id: AtomicU8::new(1),
                confirms,
                inter_pan: InterPanLock::default(),
                inter_pan_registered: AtomicBool::new(false),
                info,
                start_result,
                backup_path: backup_path.to_path_buf(),
            },
            events_rx,
        ))
    }

    /// zigbee-herdsman `permitJoin`: Mgmt_Permit_Joining_req broadcast to every router (the
    /// coordinator included), or to the coordinator alone (0x0000), trust center significance 1.
    async fn permit(&self, seconds: u8, scope: JoinScope) -> Result<()> {
        let (addr_mode, destination) = match scope {
            JoinScope::Coordinator => (addr_mode::SHORT, 0x0000),
            _ => (addr_mode::BROADCAST, BROADCAST_ROUTERS),
        };
        self.znp
            .request_ok(Request::ZdoMgmtPermitJoin {
                addr_mode,
                destination,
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

    fn has_endpoint(&self, endpoint: u8) -> bool {
        startup::has_endpoint(endpoint)
    }

    fn start_result(&self) -> StartResult {
        self.start_result
    }

    fn send_unicast<'a>(&'a self, frame: Unicast<'a>) -> BoxFuture<'a, AdapterResult<Delivery>> {
        crate::boxed(async move {
            self.unicast(frame).await?;
            Ok(Delivery::default())
        })
    }

    fn recover_unanswered<'a>(&'a self, frame: Unicast<'a>) -> BoxFuture<'a, AdapterResult<bool>> {
        crate::boxed(ZnpAdapter::recover_unanswered(self, frame))
    }

    fn send_multicast<'a>(&'a self, frame: Multicast<'a>) -> BoxFuture<'a, AdapterResult<()>> {
        crate::boxed(self.multicast(frame))
    }

    /// For one router there is nothing to prepare: the controller asks the router.
    fn permit_join(&self, seconds: u8, scope: JoinScope) -> BoxFuture<'_, AdapterResult<()>> {
        crate::boxed(async move {
            self.inter_pan.check(interpan::LOCKED)?;
            match scope {
                JoinScope::Network | JoinScope::Coordinator => self.permit(seconds, scope).await,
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
    ) -> BoxFuture<'_, AdapterResult<()>> {
        crate::boxed(async move {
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

    fn backup(&self, in_database: Vec<Ieee>) -> BoxFuture<'_, AdapterResult<CoordinatorBackup>> {
        crate::boxed(async move {
            let (znp, product) = (&self.znp, self.product);
            startup::create_backup(znp, product, &in_database, &self.backup_path).await
        })
    }

    /// herdsman z-stack `start`: the transmit power (herdsman sends `SYS_STACK_TUNE` operation 0,
    /// which sets the same power as `SYS_SET_TX_POWER`).
    fn set_transmit_power(&self, dbm: i8) -> BoxFuture<'_, AdapterResult<()>> {
        crate::boxed(async move {
            self.znp
                .request(Request::SetTxPower { dbm })
                .await
                .context("set transmit power")?;
            Ok(())
        })
    }

    fn set_channel_inter_pan(&self, channel: u8) -> BoxFuture<'_, AdapterResult<()>> {
        crate::boxed(ZnpAdapter::set_channel_inter_pan(self, channel))
    }

    fn restore_channel_inter_pan(&self) -> BoxFuture<'_, AdapterResult<()>> {
        crate::boxed(ZnpAdapter::restore_channel_inter_pan(self))
    }

    fn send_inter_pan_unicast<'a>(
        &'a self,
        to: Ieee,
        cluster: u16,
        zcl: &'a [u8],
    ) -> BoxFuture<'a, AdapterResult<()>> {
        crate::boxed(ZnpAdapter::send_inter_pan_unicast(self, to, cluster, zcl))
    }

    fn send_inter_pan_broadcast<'a>(
        &'a self,
        cluster: u16,
        zcl: &'a [u8],
    ) -> BoxFuture<'a, AdapterResult<()>> {
        crate::boxed(ZnpAdapter::send_inter_pan_broadcast(self, cluster, zcl))
    }
}

async fn event_loop(
    mut znp_events: mpsc::UnboundedReceiver<ZnpEvent>,
    events: mpsc::Sender<AdapterEvent>,
    confirms: Confirms,
) {
    while let Some(event) = znp_events.recv().await {
        match event {
            ZnpEvent::Indication(i) => forward(i, &events, &confirms).await,
            // the port is down for good: every later request fails
            ZnpEvent::Down(reason) => {
                let _ = events.send(AdapterEvent::Disconnected { reason }).await;
                return;
            }
        }
    }
}

/// Turns a Z-Stack indication into an [`AdapterEvent`] (zigbee-herdsman `onZnpRecieved`), or
/// hands a data confirm to the request waiting for it.
async fn forward(indication: Indication, events: &mpsc::Sender<AdapterEvent>, confirms: &Confirms) {
    let event = match indication {
        Indication::Incoming(m) => {
            // an inter-PAN frame (Touchlink): the touchlink cluster from an IEEE address, to
            // the endpoint registered for them with `crate::TOUCHLINK_PROFILE`
            if let Some(source) = m
                .source_ieee
                .filter(|_| m.cluster == crate::TOUCHLINK_CLUSTER)
            {
                let _ = events
                    .send(AdapterEvent::InterPan {
                        source: Ieee(source.0),
                        cluster: m.cluster,
                        lqi: m.lqi,
                        data: m.data,
                    })
                    .await;
                return;
            }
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
            if !confirms.resolve(trans_id, status) {
                tracing::debug!("Data confirm {trans_id} ({status:#04x}) nobody waits for");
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
