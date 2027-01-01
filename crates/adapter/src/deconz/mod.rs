//! Coordinator adapter for dresden elektronik's deCONZ firmware (ConBee, ConBee II, ConBee III,
//! RaspBee, RaspBee II), on the frames and messages of `zigbee-deconz`.
//!
//! It mirrors zigbee-herdsman's deconz adapter: the driver (`driver`) talks to the firmware one
//! frame at a time and polls its device state for received frames and delivery confirms;
//! startup (`startup`) checks the stack's parameters against the configuration and rewrites
//! them when they differ; frames go out as `APS_DATA_REQUEST`s, resolved by their confirm.
//! Unlike herdsman, a lost port isn't reopened by the adapter: it is
//! [`AdapterEvent::Disconnected`], and the application restarts.

mod driver;
mod incoming;
mod startup;

use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU8, Ordering};
use std::time::Duration;

use anyhow::{Context, Result};
use tokio::io::{AsyncRead, AsyncWrite};
use tokio::sync::mpsc;
use zigbee_deconz::ids::{param, platform};
use zigbee_deconz::{Address, ApsRequest};

use crate::port::Port;
use crate::{
    Adapter, AdapterEvent, AdapterResult, BROADCAST_ROUTERS, BoxFuture, CoordinatorBackup,
    Delivery, Destination, JoinScope, Multicast, NetworkConfig, NetworkInfo, StackBackup,
    StartResult, Unicast, ZIGBEE_DIRECT_CLUSTER,
};
use driver::{Driver, Incoming};
use protocol::install_code::aes128_mmo_hash;
use protocol::pace::Pace;
use protocol::types::Ieee;
use protocol::zdo;
use startup::{DEFAULT_RADIUS, MAX_SEND_TIMEOUT, Params};

/// herdsman `start`: the driver must have read (and, if needed, rewritten) the configuration
/// within 20 s.
const START_TIMEOUT: Duration = Duration::from_secs(20);
/// How long the network may take to come up after the parameters were written.
const CONNECT_TIMEOUT: Duration = Duration::from_secs(10);
/// The time a unicast's confirm may take (herdsman passes zigbee2mqtt's request timeout,
/// 10 s by default).
const UNICAST_TIMEOUT: Duration = Duration::from_secs(10);
/// APS transmit option: APS encryption (herdsman: the Zigbee Direct cluster)
const TX_SECURITY: u8 = 0x01;

/// A started deCONZ coordinator.
pub struct DeconzAdapter {
    driver: Driver,
    /// herdsman `nextTransactionID`: APS request IDs and the adapter's own ZDO sequence numbers
    transaction: AtomicU8,
    join_permitted: Arc<AtomicBool>,
    params: Params,
    info: NetworkInfo,
    start_result: StartResult,
}

impl DeconzAdapter {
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
        Self::start_with(io, port, network, pace, backup_path).await
    }

    /// [`DeconzAdapter::start`] over any byte stream (the tests use a simulator).
    pub async fn start_with<T>(
        io: T,
        port: &str,
        network: NetworkConfig,
        pace: Pace,
        backup_path: &Path,
    ) -> Result<(Self, mpsc::Receiver<AdapterEvent>)>
    where
        T: AsyncRead + AsyncWrite + Send + 'static,
    {
        // herdsman `getStoredBackup`: any open coordinator backup
        let backup = CoordinatorBackup::load(backup_path)?;
        let (driver, incoming) = Driver::spawn(io, pace);
        let join_permitted = Arc::new(AtomicBool::new(false));
        let (events_tx, events_rx) = mpsc::channel(256);
        tokio::spawn(event_loop(incoming, events_tx, join_permitted.clone()));

        let transaction = AtomicU8::new(0);
        let started = tokio::time::timeout(START_TIMEOUT, async {
            let firmware = driver.version().await?;
            let mut params = startup::read_params(&driver).await?;
            let validity = startup::validity(&params, &network, backup.as_ref());
            let restored = if validity.valid {
                tracing::debug!("Zigbee configuration valid");
                false
            } else {
                tracing::debug!("Reconfigure Zigbee network to match configuration");
                let seq = next_transaction(&transaction);
                startup::reconfigure(
                    &driver,
                    &mut params,
                    &network,
                    backup.as_ref(),
                    validity,
                    seq,
                )
                .await?
            };
            anyhow::Ok((firmware, params, restored))
        })
        .await;
        let (firmware, params, restored) = started
            .map_err(|_| anyhow::anyhow!("failed to start adapter connection to firmware"))?
            .with_context(|| format!("starting the deCONZ adapter on {port}"))?;
        startup::wait_connected(&driver, CONNECT_TIMEOUT, pace).await?;

        let (coordinator_type, revision) = version(firmware)?;
        tracing::info!("Connected to adapter: {coordinator_type} {revision}");
        let start_result = if restored {
            StartResult::Restored
        } else {
            StartResult::Resumed
        };
        let info = NetworkInfo {
            pan_id: params.pan_id,
            extended_pan_id: format!("0x{:016x}", params.ext_pan_id),
            channel: params.channel,
            ieee: Ieee(params.mac),
            firmware: revision,
            coordinator_type,
        };
        tracing::info!(
            "Adapter started ({start_result:?}): PAN {:#06x}, channel {}, coordinator {}",
            info.pan_id,
            info.channel,
            info.ieee
        );
        Ok((
            Self {
                driver,
                transaction,
                join_permitted,
                params,
                info,
                start_result,
            },
            events_rx,
        ))
    }

    fn next_transaction(&self) -> u8 {
        next_transaction(&self.transaction)
    }

    /// herdsman `sendZdo` / `sendZclFrameToEndpoint`, up to the confirm.
    async fn unicast(&self, frame: Unicast<'_>) -> Result<()> {
        let zdo = frame.profile == zdo::PROFILE;
        let mut tx_options = 0;
        if !zdo && frame.cluster == ZIGBEE_DIRECT_CLUSTER {
            tx_options |= TX_SECURITY;
        }
        let request = ApsRequest {
            request_id: self.next_transaction(),
            destination: Address::Nwk(frame.nwk),
            destination_endpoint: Some(if zdo { 0 } else { frame.dst_endpoint }),
            profile: frame.profile,
            cluster: frame.cluster,
            source_endpoint: if zdo { 0 } else { frame.src_endpoint },
            asdu: frame.payload.to_vec(),
            tx_options,
            radius: DEFAULT_RADIUS,
        };
        // the ZDO sequence number, or the ZCL transaction sequence number (after the
        // manufacturer code of a manufacturer specific frame)
        let seq_at = match frame.payload.first() {
            _ if zdo => 0,
            Some(control) if control & 0x04 != 0 => 3,
            _ => 1,
        };
        let seq = frame.payload.get(seq_at).copied().unwrap_or(0);
        self.driver
            .aps(request, UNICAST_TIMEOUT)
            .await
            .with_context(|| {
                let what = if zdo {
                    "ZDO request seq:"
                } else {
                    "ZCL request"
                };
                format!("failed to send {what} ({seq})")
            })
    }

    /// herdsman `sendZclFrameToGroup` / `sendZclFrameToAll`: unlimited radius.
    async fn multicast(&self, frame: Multicast<'_>) -> Result<()> {
        let (destination, destination_endpoint) = match frame.destination {
            Destination::Group(group) => (Address::Group(group), None),
            Destination::Broadcast { address, endpoint } => (Address::Nwk(address), Some(endpoint)),
        };
        let request = ApsRequest {
            request_id: self.next_transaction(),
            destination,
            destination_endpoint,
            profile: frame.profile,
            cluster: frame.cluster,
            source_endpoint: frame.src_endpoint,
            asdu: frame.payload.to_vec(),
            tx_options: 0,
            radius: 0,
        };
        self.driver.aps(request, MAX_SEND_TIMEOUT).await
    }

    /// herdsman `permitJoin` without a router: the coordinator's `STK_PERMIT_JOIN`, then
    /// Mgmt_Permit_Joining_req (trust center significance 1) to every router.
    async fn permit(&self, seconds: u8, scope: JoinScope) -> Result<()> {
        self.driver.write(param::PERMIT_JOIN, &[seconds]).await?;
        tracing::debug!("Permit joining on coordinator for {seconds} sec.");
        if scope == JoinScope::Coordinator {
            return Ok(());
        }
        let seq = self.next_transaction();
        let request = ApsRequest {
            request_id: seq,
            destination: Address::Nwk(BROADCAST_ROUTERS),
            destination_endpoint: Some(0),
            profile: zdo::PROFILE,
            cluster: zdo::cluster::MGMT_PERMIT_JOIN_REQ,
            source_endpoint: 0,
            asdu: vec![seq, seconds, 1],
            tx_options: 0,
            radius: DEFAULT_RADIUS,
        };
        self.driver
            .aps(request, UNICAST_TIMEOUT)
            .await
            .with_context(|| format!("failed to send ZDO request seq: ({seq})"))
    }

    /// herdsman `backup`: the parameters read at start, the frame counter read now (herdsman
    /// keeps the one read at start).
    async fn create_backup(&self) -> Result<CoordinatorBackup> {
        let p = &self.params;
        let frame_counter = match self.driver.read(param::NWK_FRAME_COUNTER, &[]).await? {
            Some(v) if v.len() >= 4 => u32::from_le_bytes([v[0], v[1], v[2], v[3]]),
            _ => p.frame_counter,
        };
        Ok(CoordinatorBackup {
            pan_id: p.pan_id,
            extended_pan_id: p.ext_pan_id.to_be_bytes(),
            channel: p.channel,
            channel_mask: vec![p.channel],
            nwk_update_id: p.nwk_update_id,
            // AES-CCM-32
            security_level: 5,
            network_key: p.network_key,
            network_key_sequence: 0,
            network_key_frame_counter: frame_counter,
            coordinator_ieee: p.mac.to_be_bytes(),
            stack: StackBackup::Other,
            devices: vec![],
        })
    }
}

/// herdsman `nextTransactionID`: 1 to 255
fn next_transaction(counter: &AtomicU8) -> u8 {
    loop {
        let t = counter.fetch_add(1, Ordering::Relaxed).wrapping_add(1);
        if t != 0 {
            return t;
        }
    }
}

/// herdsman `getCoordinatorVersion`: the type `bridge/info` shows and the revision
/// (`0x26780700`).
fn version(firmware: u32) -> Result<(&'static str, String)> {
    if firmware == 0 {
        anyhow::bail!("Failed to query coordinator firmware version");
    }
    let [_, platform_id, ..] = firmware.to_le_bytes();
    let coordinator_type = match platform_id {
        platform::AVR => "ConBee/RaspBee",
        platform::ARM => "ConBee2/RaspBee2",
        platform::EFR32 => "ConBee3",
        _ => "Unknown",
    };
    Ok((coordinator_type, format!("0x{firmware:08x}")))
}

impl Adapter for DeconzAdapter {
    fn info(&self) -> &NetworkInfo {
        &self.info
    }

    fn start_result(&self) -> StartResult {
        self.start_result
    }

    /// herdsman's deCONZ adapter has no queue: the firmware's free slots limit what is sent.
    fn default_concurrent(&self) -> u8 {
        u8::MAX
    }

    fn send_unicast<'a>(&'a self, frame: Unicast<'a>) -> BoxFuture<'a, AdapterResult<Delivery>> {
        crate::boxed(async move {
            self.unicast(frame).await?;
            Ok(Delivery::default())
        })
    }

    fn send_multicast<'a>(&'a self, frame: Multicast<'a>) -> BoxFuture<'a, AdapterResult<()>> {
        crate::boxed(self.multicast(frame))
    }

    /// For one router the controller asks the router; joins are reported while either is
    /// open (herdsman `joinPermitted`, set when the request was sent; here already before it,
    /// so an announce that comes before the confirm is a join too).
    fn permit_join(&self, seconds: u8, scope: JoinScope) -> BoxFuture<'_, AdapterResult<()>> {
        crate::boxed(async move {
            if seconds != 0 {
                self.join_permitted.store(true, Ordering::Relaxed);
            }
            if scope != JoinScope::Router {
                self.permit(seconds, scope).await?;
            }
            self.join_permitted.store(seconds != 0, Ordering::Relaxed);
            Ok(())
        })
    }

    /// herdsman deconz `addInstallCode`: `STK_LINK_KEY` with the device's IEEE address and the
    /// key derived from the install code.
    fn add_install_code(
        &self,
        ieee: Ieee,
        key: Vec<u8>,
        hashed: bool,
    ) -> BoxFuture<'_, AdapterResult<()>> {
        crate::boxed(async move {
            let key: Vec<u8> = if hashed {
                key
            } else {
                aes128_mmo_hash(&key).to_vec()
            };
            let mut value = ieee.0.to_le_bytes().to_vec();
            value.extend_from_slice(key.get(..16).context("install code key too short")?);
            self.driver.write(param::LINK_KEY, &value).await
        })
    }

    fn backup(&self, _: Vec<Ieee>) -> BoxFuture<'_, AdapterResult<CoordinatorBackup>> {
        crate::boxed(self.create_backup())
    }
}

async fn event_loop(
    mut incoming: mpsc::Receiver<Incoming>,
    events: mpsc::Sender<AdapterEvent>,
    join_permitted: Arc<AtomicBool>,
) {
    let mut green_power = incoming::GreenPower::default();
    while let Some(frame) = incoming.recv().await {
        let out = match frame {
            Incoming::Aps(ind) => {
                incoming::indication(*ind, join_permitted.load(Ordering::Relaxed))
            }
            Incoming::GreenPower { seq, payload } => {
                green_power.indication(seq, &payload).into_iter().collect()
            }
            Incoming::Down(reason) => {
                let _ = events.send(AdapterEvent::Disconnected { reason }).await;
                return;
            }
        };
        for event in out {
            let _ = events.send(event).await;
        }
    }
}

#[cfg(test)]
mod sim_tests;
