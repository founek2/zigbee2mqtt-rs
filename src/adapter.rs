//! Coordinator adapter for Silicon Labs EmberZNet NCPs (Sonoff ZBDongle-E), built on `rsezsp`.
//!
//! Startup mirrors zigbee-herdsman's ember adapter (`initEzsp` / `initTrustCenter` /
//! `formNetwork`), including its handling of a network that does not match the configuration:
//! leave it, then restore from `coordinator_backup.json` if that matches the configuration,
//! otherwise form a new network from the configuration ("reset").
//!
//! `rsezsp::Ncp` is a single owner (`&mut self`) API, so after startup it lives in an actor task;
//! the rest of the program talks to it through [`Adapter`].

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU8, AtomicU16, Ordering};
use std::time::Duration;

use anyhow::{Context, Result, anyhow, bail};
use rsezsp::ezsp::callback::Callback;
use rsezsp::ezsp::command::{
    AddEndpoint, ClearTransientLinkKeys, ExportKey, FormNetwork, GetEui64, GetNetworkKeyInfo, GetNetworkParameters, ImportTransientKey,
    NetworkInit, PermitJoining, SendBroadcast, SendUnicast, SetConfigurationValue, SetInitialSecurityState, SetManufacturerCode, SetPolicy,
};
use rsezsp::ezsp::{EzspDecode, EzspEncode, Reader, Writer};
use rsezsp::transport::{Transport, TransportError};
use rsezsp::types::aps::{ApsFrame, ApsOptions, UnicastType};
use rsezsp::types::network::{ConfigId, Decision, NetworkInitBitmask, NetworkParameters, PolicyId};
use rsezsp::types::security::{InitialSecurityBitmask, InitialSecurityState, SecurityKey, SecurityKeyType, SecurityManContext, SecurityManFlags};
use rsezsp::{Command, Eui64, EzspError, FrameId, Ncp, NodeId, SlStatus};
use tokio::sync::{mpsc, oneshot};
use tokio_serial::SerialPortBuilderExt;

use crate::backup::{CoordinatorBackup, channels_from_mask};
use crate::config::NetworkSettings;
use crate::zcl::ieee_to_string;

pub const HA_PROFILE: u16 = 0x0104;
pub const COORDINATOR_ENDPOINT: u8 = 1;
const NODE_TYPE_COORDINATOR: u8 = 0x01;
const SILICON_LABS_MANUFACTURER_CODE: u16 = 0x1049;
const BROADCAST_ROUTERS: u16 = 0xfffc;
const BROADCAST_RX_ON_WHEN_IDLE: u16 = 0xfffd;
const ALL_CHANNELS_MASK: u32 = 0x07ff_f800;
const NETWORK_TIMEOUT: Duration = Duration::from_secs(10);
/// zigbee-herdsman `DEFAULT_APS_OPTIONS`
const APS_OPTIONS: ApsOptions =
    ApsOptions(ApsOptions::RETRY.0 | ApsOptions::ENABLE_ROUTE_DISCOVERY.0 | ApsOptions::ENABLE_ADDRESS_DISCOVERY.0);

// EZSP ids not (yet) named by rsezsp, values from zigbee-herdsman / UG100.
mod id {
    pub const CONFIG_SUPPORTED_NETWORKS: u8 = 0x2d;
    pub const CONFIG_TRANSIENT_KEY_TIMEOUT_S: u8 = 0x36;
    pub const DECISION_CHECK_BINDING_MODIFICATIONS: u8 = 0x12;
    pub const DECISION_MESSAGE_TAG_ONLY_IN_CALLBACK: u8 = 0x40;
    pub const VALUE_STACK_TOKEN_WRITING: u8 = 7;
    pub const VALUE_EXTENDED_SECURITY_BITMASK: u8 = 10;
    pub const VALUE_CCA_THRESHOLD: u8 = 21;
    pub const VALUE_NWK_FRAME_COUNTER: u8 = 35;
    pub const VALUE_TRANSIENT_DEVICE_TIMEOUT: u8 = 67;
    pub const EXT_SECURITY_JOINER_GLOBAL_LINK_KEY: u16 = 0x0010;
    pub const EXT_SECURITY_NWK_LEAVE_REQUEST_NOT_ALLOWED: u16 = 0x0100;
    pub const CONCENTRATOR_HIGH_RAM: u16 = 0xfff9;
    pub const SOURCE_ROUTE_DISCOVERY_RESCHEDULE: u8 = 2;
    /// EmberStatus (EZSP < 14) and sl_status_t (EZSP >= 14) values.
    pub const NETWORK_UP: [u32; 2] = [0x90, 0x0b13];
    pub const NETWORK_DOWN: [u32; 2] = [0x91, 0x0b14];
    pub const NOT_JOINED: [u32; 2] = [0x93, 0x0b16];
}

/// How the network was brought up (zigbee-herdsman `start` result).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StartResult {
    /// The network stored on the adapter matches the configuration.
    Resumed,
    /// The network was re-formed from `coordinator_backup.json`.
    Restored,
    /// A new network was formed from the configuration; joined devices must be paired again.
    Reset,
}

#[derive(Debug, Clone)]
pub enum AdapterEvent {
    Message { sender: u16, profile: u16, cluster: u16, src_endpoint: u8, lqi: u8, data: Vec<u8> },
    DeviceJoined { nwk: u16, ieee: String },
    DeviceLeft { ieee: String },
    NetworkDown,
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct NetworkInfo {
    pub pan_id: u16,
    pub extended_pan_id: String,
    pub channel: u8,
    pub ieee: String,
    pub firmware: String,
}

// --- transport ----------------------------------------------------------------------------------

/// Serial transport with the flow control the Dongle-E firmware uses (software XON/XOFF by default).
pub struct SerialPort {
    stream: tokio_serial::SerialStream,
    buffer: Vec<u8>,
}

impl SerialPort {
    pub fn open(path: &str, baudrate: u32, rtscts: bool) -> Result<Self> {
        let flow = if rtscts { tokio_serial::FlowControl::Hardware } else { tokio_serial::FlowControl::Software };
        let stream = tokio_serial::new(path, baudrate)
            .flow_control(flow)
            .open_native_async()
            .with_context(|| format!("opening serial port {path}"))?;
        Ok(Self { stream, buffer: vec![0; 1024] })
    }
}

impl Transport for SerialPort {
    async fn write(&mut self, data: &[u8]) -> Result<(), TransportError> {
        use tokio::io::AsyncWriteExt;
        let io = |operation: &'static str| move |e: std::io::Error| TransportError::Io { operation, reason: e.to_string() };
        self.stream.write_all(data).await.map_err(io("write"))?;
        self.stream.flush().await.map_err(io("flush"))
    }

    async fn read(&mut self) -> Result<Vec<u8>, TransportError> {
        use tokio::io::AsyncReadExt;
        match self.stream.read(&mut self.buffer).await {
            Ok(0) => Err(TransportError::Closed),
            Ok(n) => Ok(self.buffer[..n].to_vec()),
            Err(e) => Err(TransportError::Io { operation: "read", reason: e.to_string() }),
        }
    }
}

// --- commands rsezsp does not provide ----------------------------------------------------------

/// Response consisting of a single status (EmberStatus below EZSP 14, sl_status_t from 14).
#[derive(Debug)]
pub struct StatusResponse {
    pub status: SlStatus,
}

impl EzspDecode for StatusResponse {
    fn decode(input: &mut Reader<'_>) -> Result<Self, EzspError> {
        Ok(Self { status: SlStatus::decode(input)? })
    }
}

/// `leaveNetwork` (0x0020); EZSP 14 added an options byte.
struct LeaveNetwork;
impl EzspEncode for LeaveNetwork {
    fn encode(&self, out: &mut Writer) -> Result<(), EzspError> {
        if out.version().has_wide_status() {
            out.u8(0);
        }
        Ok(())
    }
}
impl Command for LeaveNetwork {
    type Response = StatusResponse;
    const ID: FrameId = FrameId(0x0020);
}

/// `setValue` (0x00AB)
struct SetValue {
    id: u8,
    value: Vec<u8>,
}
impl EzspEncode for SetValue {
    fn encode(&self, out: &mut Writer) -> Result<(), EzspError> {
        out.u8(self.id);
        out.length_prefixed(&self.value)
    }
}
impl Command for SetValue {
    type Response = StatusResponse;
    const ID: FrameId = FrameId(0x00ab);
}

/// `clearKeyTable` (0x00B1)
struct ClearKeyTable;
impl EzspEncode for ClearKeyTable {
    fn encode(&self, _out: &mut Writer) -> Result<(), EzspError> {
        Ok(())
    }
}
impl Command for ClearKeyTable {
    type Response = StatusResponse;
    const ID: FrameId = FrameId(0x00b1);
}

/// `setConcentrator` (0x0010)
struct SetConcentrator {
    concentrator_type: u16,
    min_time: u16,
    max_time: u16,
    route_error_threshold: u8,
    delivery_failure_threshold: u8,
    max_hops: u8,
}
impl EzspEncode for SetConcentrator {
    fn encode(&self, out: &mut Writer) -> Result<(), EzspError> {
        out.u8(1); // on
        out.u16(self.concentrator_type);
        out.u16(self.min_time);
        out.u16(self.max_time);
        out.u8(self.route_error_threshold);
        out.u8(self.delivery_failure_threshold);
        out.u8(self.max_hops);
        Ok(())
    }
}
impl Command for SetConcentrator {
    type Response = StatusResponse;
    const ID: FrameId = FrameId(0x0010);
}

/// `setSourceRouteDiscoveryMode` (0x005A), returns the time until the next MTORR in ms.
struct SetSourceRouteDiscoveryMode(u8);
pub struct RemainingTime(pub u32);
impl EzspDecode for RemainingTime {
    fn decode(input: &mut Reader<'_>) -> Result<Self, EzspError> {
        Ok(Self(input.u32()?))
    }
}
impl EzspEncode for SetSourceRouteDiscoveryMode {
    fn encode(&self, out: &mut Writer) -> Result<(), EzspError> {
        out.u8(self.0);
        Ok(())
    }
}
impl Command for SetSourceRouteDiscoveryMode {
    type Response = RemainingTime;
    const ID: FrameId = FrameId(0x005a);
}

// --- helpers ------------------------------------------------------------------------------------

fn check(status: SlStatus, what: &str) -> Result<()> {
    if status.is_ok() { Ok(()) } else { bail!("{what} failed with {status}") }
}

fn is(status: SlStatus, values: [u32; 2]) -> bool {
    values.contains(&status.0)
}

async fn cmd<T: Transport, C: Command>(ncp: &mut Ncp<T>, command: C, what: &str) -> Result<C::Response> {
    ncp.command(command).await.map_err(|e| anyhow!("{what}: {e}"))
}

async fn set_value<T: Transport>(ncp: &mut Ncp<T>, id: u8, value: Vec<u8>, what: &str) -> Result<()> {
    check(cmd(ncp, SetValue { id, value }, what).await?.status, what)
}

/// herdsman `emberSetEzspValue`: the status is only logged (EZSP v13 firmware rejects some values,
/// e.g. `STACK_TOKEN_WRITING` with EzspStatus 0x70 on EmberZNet 7.4.1).
async fn try_set_value<T: Transport>(ncp: &mut Ncp<T>, id: u8, value: Vec<u8>, what: &str) -> Result<()> {
    let status = cmd(ncp, SetValue { id, value }, what).await?.status;
    if !status.is_ok() {
        tracing::debug!("{what}: status {status}");
    }
    Ok(())
}

/// Polls callbacks until `wanted` stack status arrives; other callbacks are kept for later.
async fn wait_stack_status<T: Transport>(ncp: &mut Ncp<T>, wanted: [u32; 2], pending: &mut Vec<Callback>, what: &str) -> Result<()> {
    let deadline = tokio::time::Instant::now() + NETWORK_TIMEOUT;
    while tokio::time::Instant::now() < deadline {
        for cb in ncp.poll(Duration::from_millis(250)).await.map_err(|e| anyhow!("{what}: {e}"))? {
            match cb {
                Callback::StackStatus { status } if is(status, wanted) => return Ok(()),
                Callback::StackStatus { status } => tracing::debug!("{what}: stack status {status}"),
                other => pending.push(other),
            }
        }
    }
    bail!("{what}: timeout waiting for stack status")
}

fn wire_to_hex(wire: [u8; 8]) -> String {
    ieee_to_string(u64::from_le_bytes(wire))
}

/// Path of the coordinator backup (zigbee2mqtt `coordinator_backup.json`).
pub fn backup_path(data_dir: &Path) -> PathBuf {
    data_dir.join("coordinator_backup.json")
}

// --- adapter ------------------------------------------------------------------------------------

enum Request {
    Unicast { nwk: u16, frame: ApsFrame, payload: Vec<u8>, reply: oneshot::Sender<Result<()>> },
    Broadcast { destination: u16, frame: ApsFrame, payload: Vec<u8>, reply: oneshot::Sender<Result<()>> },
    PermitJoin { seconds: u8, reply: oneshot::Sender<Result<()>> },
    Backup { reply: oneshot::Sender<Result<CoordinatorBackup>> },
}

pub struct Adapter {
    requests: mpsc::Sender<Request>,
    zdo_seq: AtomicU8,
    pub info: NetworkInfo,
    pub start_result: StartResult,
}

impl Adapter {
    /// Connects to the NCP and brings the network up the way zigbee-herdsman does.
    pub async fn start(
        port: &str,
        baudrate: u32,
        rtscts: bool,
        network: NetworkSettings,
        backup_path: &Path,
    ) -> Result<(Self, mpsc::Receiver<AdapterEvent>)> {
        let transport = SerialPort::open(port, baudrate, rtscts)?;
        Self::start_with(transport, port, network, backup_path).await
    }

    /// [`Adapter::start`] over any transport (the tests use a simulated NCP).
    pub async fn start_with<T: Transport + 'static>(
        transport: T,
        port: &str,
        network: NetworkSettings,
        backup_path: &Path,
    ) -> Result<(Self, mpsc::Receiver<AdapterEvent>)> {
        let mut ncp = tokio::time::timeout(Duration::from_secs(20), Ncp::connect(transport))
            .await
            .map_err(|_| anyhow!("timeout connecting to the adapter on {port}"))?
            .map_err(|e| anyhow!("connecting to the adapter on {port}: {e}"))?;
        let sv = ncp.stack_version();
        let firmware = format!("EmberZNet {}.{}.{} (EZSP {})", sv >> 12, (sv >> 8) & 0xf, (sv >> 4) & 0xf, ncp.version());
        tracing::info!("Connected to adapter: {firmware}");

        let mut pending = vec![];
        init_ezsp(&mut ncp).await?;
        let start_result = init_trust_center(&mut ncp, &network, backup_path, &mut pending).await?;
        init_concentrator(&mut ncp).await;

        let params = cmd(&mut ncp, GetNetworkParameters, "get network parameters").await?;
        check(params.status, "get network parameters")?;
        let eui64 = cmd(&mut ncp, GetEui64, "get EUI64").await?.eui64;
        let mut info = NetworkInfo {
            pan_id: params.parameters.pan_id,
            extended_pan_id: wire_to_hex(params.parameters.extended_pan_id),
            channel: params.parameters.radio_channel,
            ieee: ieee_to_string(eui64.raw()),
            firmware,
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
            forward(cb, &events_tx).await;
        }
        tokio::spawn(actor(ncp, requests_rx, events_tx));

        let adapter = Self { requests: requests_tx, zdo_seq: AtomicU8::new(1), info: info.clone(), start_result };
        // zigbee-herdsman controller: change the channel when the resumed network uses another one
        if start_result == StartResult::Resumed && info.channel != network.channel {
            tracing::info!("Configured channel '{}' does not match adapter channel '{}', changing channel", network.channel, info.channel);
            adapter.change_channel(network.channel, params.parameters.nwk_update_id).await?;
            info.channel = network.channel;
        }
        Ok((Self { info, ..adapter }, events_rx))
    }

    pub fn next_zdo_seq(&self) -> u8 {
        self.zdo_seq.fetch_add(1, Ordering::Relaxed)
    }

    async fn request<T>(&self, make: impl FnOnce(oneshot::Sender<Result<T>>) -> Request) -> Result<T> {
        let (tx, rx) = oneshot::channel();
        self.requests.send(make(tx)).await.map_err(|_| anyhow!("adapter stopped"))?;
        rx.await.map_err(|_| anyhow!("adapter stopped"))?
    }

    fn frame(profile: u16, cluster: u16, src_ep: u8, dst_ep: u8, options: ApsOptions) -> ApsFrame {
        ApsFrame { profile_id: profile, cluster_id: cluster, source_endpoint: src_ep, destination_endpoint: dst_ep, options, group_id: 0, sequence: 0 }
    }

    pub async fn send_unicast(&self, nwk: u16, profile: u16, cluster: u16, src_ep: u8, dst_ep: u8, payload: &[u8]) -> Result<()> {
        let frame = Self::frame(profile, cluster, src_ep, dst_ep, APS_OPTIONS);
        self.request(|reply| Request::Unicast { nwk, frame, payload: payload.to_vec(), reply })
            .await
            .with_context(|| format!("unicast to {nwk:#06x} failed"))
    }

    pub async fn send_zdo_broadcast(&self, destination: u16, cluster: u16, payload: &[u8]) -> Result<()> {
        let frame = Self::frame(0, cluster, 0, 0, ApsOptions::NONE);
        self.request(|reply| Request::Broadcast { destination, frame, payload: payload.to_vec(), reply }).await
    }

    /// zigbee-herdsman `permitJoin`: transient well-known key + join policy, then permit joining
    /// on the coordinator and all routers.
    pub async fn permit_join(&self, seconds: u8) -> Result<()> {
        self.request(|reply| Request::PermitJoin { seconds, reply }).await?;
        let payload = crate::zdo::mgmt_permit_join_req(self.next_zdo_seq(), seconds);
        if let Err(e) = self.send_zdo_broadcast(BROADCAST_ROUTERS, crate::zdo::cluster::MGMT_PERMIT_JOIN_REQ, &payload).await {
            tracing::warn!("Failed to broadcast permit join to routers: {e}");
        }
        Ok(())
    }

    pub async fn backup(&self) -> Result<CoordinatorBackup> {
        self.request(|reply| Request::Backup { reply }).await
    }

    /// zigbee-herdsman `changeChannel`: Mgmt_NWK_Update_req broadcast, then wait for it to apply.
    pub async fn change_channel(&self, channel: u8, nwk_update_id: u8) -> Result<()> {
        let payload = crate::zdo::mgmt_nwk_update_req(self.next_zdo_seq(), channel, nwk_update_id.wrapping_add(1));
        self.send_zdo_broadcast(BROADCAST_RX_ON_WHEN_IDLE, crate::zdo::cluster::MGMT_NWK_UPDATE_REQ, &payload).await?;
        tokio::time::sleep(Duration::from_secs(12)).await;
        Ok(())
    }
}

// --- startup (zigbee-herdsman ember adapter) ----------------------------------------------------

/// `initEzsp` (the part before the trust center).
async fn init_ezsp<T: Transport>(ncp: &mut Ncp<T>) -> Result<()> {
    for (config_id, value) in [
        (ConfigId::TRUST_CENTER_ADDRESS_CACHE_SIZE, 2),
        (ConfigId::INDIRECT_TRANSMISSION_TIMEOUT, 7680),
        (ConfigId::MAX_HOPS, 30),
        (ConfigId(id::CONFIG_SUPPORTED_NETWORKS), 1),
    ] {
        set_config(ncp, config_id, value).await;
    }
    set_policy(ncp, PolicyId::BINDING_MODIFICATION, Decision(id::DECISION_CHECK_BINDING_MODIFICATIONS)).await?;
    set_policy(ncp, PolicyId::MESSAGE_CONTENTS_IN_CALLBACK, Decision(id::DECISION_MESSAGE_TAG_ONLY_IN_CALLBACK)).await?;
    try_set_value(ncp, id::VALUE_TRANSIENT_DEVICE_TIMEOUT, 10_000u16.to_le_bytes().to_vec(), "set transient device timeout").await?;
    cmd(ncp, SetManufacturerCode { code: SILICON_LABS_MANUFACTURER_CODE }, "set manufacturer code").await?;
    for (config_id, value) in [
        (ConfigId::STACK_PROFILE, 2),
        (ConfigId::SECURITY_LEVEL, 5),
        (ConfigId::MAX_END_DEVICE_CHILDREN, 32),
        (ConfigId::END_DEVICE_POLL_TIMEOUT, 8),
        (ConfigId(id::CONFIG_TRANSIENT_KEY_TIMEOUT_S), 300),
    ] {
        set_config(ncp, config_id, value).await;
    }
    try_set_value(ncp, id::VALUE_CCA_THRESHOLD, vec![0], "set CCA threshold").await?;

    // herdsman FIXED_ENDPOINTS[0] (the Green Power endpoint is not registered by the PoC)
    let added = cmd(
        ncp,
        AddEndpoint {
            endpoint: COORDINATOR_ENDPOINT,
            profile_id: HA_PROFILE,
            device_id: 0x65,
            app_flags: 1,
            input_clusters: vec![0x0000, 0x0003, 0x0006, 0x0008, 0x000a, 0x0019, 0x0300],
            output_clusters: vec![
                0x0000, 0x0003, 0x0004, 0x0005, 0x0006, 0x0008, 0x0020, 0x0300, 0x0400, 0x0402, 0x0405, 0x0406, 0x0500, 0x0702, 0x0b01, 0x0b03,
                0x0b04, 0x1000,
            ],
        },
        "add endpoint",
    )
    .await?;
    if !added.status.is_ok() {
        // already registered (e.g. after a host restart without an NCP reset)
        tracing::debug!("add endpoint: {}", added.status);
    }
    Ok(())
}

async fn set_config<T: Transport>(ncp: &mut Ncp<T>, config_id: ConfigId, value: u16) {
    match ncp.command(SetConfigurationValue { config_id, value }).await {
        Ok(r) if r.status.is_ok() => {}
        Ok(r) => tracing::debug!("NCP rejected config {:#04x}={value}: {}", config_id.0, r.status),
        Err(e) => tracing::warn!("set config {:#04x} failed: {e}", config_id.0),
    }
}

async fn set_policy<T: Transport>(ncp: &mut Ncp<T>, policy_id: PolicyId, decision: Decision) -> Result<()> {
    check(cmd(ncp, SetPolicy { policy_id, decision }, "set policy").await?.status, &format!("set policy {:#04x}", policy_id.0))
}

/// `emberSetJoinPolicy`: USE_PRECONFIGURED_KEY when joins are allowed, ALLOW_REJOINS_ONLY otherwise.
async fn set_join_policy<T: Transport>(ncp: &mut Ncp<T>, allow_joins: bool) -> Result<()> {
    let decision = if allow_joins { Decision::ALLOW_JOINS.union(Decision::ALLOW_UNSECURED_REJOINS) } else { Decision::ALLOW_UNSECURED_REJOINS };
    set_policy(ncp, PolicyId::TRUST_CENTER, decision).await
}

async fn export_network_key<T: Transport>(ncp: &mut Ncp<T>) -> Result<[u8; 16]> {
    let r = cmd(ncp, ExportKey { context: SecurityManContext::network_key() }, "export network key").await?;
    check(r.status, "export network key")?;
    Ok(*r.key.expose())
}

/// `initTrustCenter`
async fn init_trust_center<T: Transport>(ncp: &mut Ncp<T>, network: &NetworkSettings, backup_path: &Path, pending: &mut Vec<Callback>) -> Result<StartResult> {
    set_policy(ncp, PolicyId::TC_KEY_REQUEST, Decision::ALLOW_TC_KEY_REQUEST_SAME_KEY).await?;
    set_policy(ncp, PolicyId::APP_KEY_REQUEST, Decision::DENY_APP_KEY_REQUESTS).await?;
    set_join_policy(ncp, true).await?;

    let init = cmd(
        ncp,
        NetworkInit { bitmask: NetworkInitBitmask::PARENT_INFO_IN_TOKEN.union(NetworkInitBitmask::END_DEVICE_REJOIN_ON_REBOOT) },
        "network init",
    )
    .await?;
    tracing::debug!("Network init status: {}", init.status);
    let not_joined = is(init.status, id::NOT_JOINED);
    if !init.status.is_ok() && !not_joined {
        bail!("network init failed with {}", init.status);
    }

    let mut left = false;
    if init.status.is_ok() {
        wait_stack_status(ncp, id::NETWORK_UP, pending, "network init").await?;
        let params = cmd(ncp, GetNetworkParameters, "get network parameters").await?;
        tracing::debug!(
            "Current adapter network: node type {}, PAN {:#06x}, extended PAN {}",
            params.node_type,
            params.parameters.pan_id,
            wire_to_hex(params.parameters.extended_pan_id)
        );
        let matches = params.status.is_ok()
            && params.node_type == NODE_TYPE_COORDINATOR
            && params.parameters.pan_id == network.pan_id
            && params.parameters.extended_pan_id == network.ext_pan_id
            && export_network_key(ncp).await? == network.network_key;
        if !matches {
            tracing::info!("Adapter network does not match config. Leaving network...");
            check(cmd(ncp, LeaveNetwork, "leave network").await?.status, "leave network")?;
            wait_stack_status(ncp, id::NETWORK_DOWN, pending, "leave network").await?;
            tokio::time::sleep(Duration::from_millis(200)).await;
            left = true;
        }
    }

    if !not_joined && !left {
        tracing::info!("Adapter network matches config.");
        return Ok(StartResult::Resumed);
    }
    // like herdsman, an unreadable backup is an error rather than a silent reset
    match CoordinatorBackup::load(backup_path).context("cannot use coordinator backup")? {
        Some(b) if b.matches(network) => {
            tracing::info!("Forming from backup.");
            let form = Form {
                from_backup: true,
                network_key: b.network_key,
                key_sequence: b.network_key_sequence,
                key_frame_counter: b.network_key_frame_counter,
                pan_id: b.pan_id,
                extended_pan_id: b.extended_pan_id,
                channel: b.channel,
                tc_link_key: b.hashed_tclk,
                nwk_update_id: b.nwk_update_id,
            };
            form_network(ncp, form, pending).await?;
            Ok(StartResult::Restored)
        }
        other => {
            tracing::info!("{}", if other.is_some() { "Config does not match backup." } else { "No valid backup found." });
            tracing::warn!("Forming from config: a new network is created, all devices have to be paired again.");
            let form = Form {
                from_backup: false,
                network_key: network.network_key,
                key_sequence: 0,
                key_frame_counter: 0,
                pan_id: network.pan_id,
                extended_pan_id: network.ext_pan_id,
                channel: network.channel,
                tc_link_key: rand::random(),
                nwk_update_id: 0,
            };
            form_network(ncp, form, pending).await?;
            Ok(StartResult::Reset)
        }
    }
}

struct Form {
    from_backup: bool,
    network_key: [u8; 16],
    key_sequence: u8,
    key_frame_counter: u32,
    pan_id: u16,
    extended_pan_id: [u8; 8],
    channel: u8,
    tc_link_key: [u8; 16],
    nwk_update_id: u8,
}

/// `formNetwork`
async fn form_network<T: Transport>(ncp: &mut Ncp<T>, f: Form, pending: &mut Vec<Callback>) -> Result<()> {
    let mut bitmask = InitialSecurityBitmask::TRUST_CENTER_GLOBAL_LINK_KEY.0
        | InitialSecurityBitmask::HAVE_PRECONFIGURED_KEY.0
        | InitialSecurityBitmask::HAVE_NETWORK_KEY.0
        | InitialSecurityBitmask::TRUST_CENTER_USES_HASHED_LINK_KEY.0
        | InitialSecurityBitmask::REQUIRE_ENCRYPTED_KEY.0;
    if f.from_backup {
        bitmask |= InitialSecurityBitmask::NO_FRAME_COUNTER_RESET.0;
        set_value(ncp, id::VALUE_NWK_FRAME_COUNTER, f.key_frame_counter.to_le_bytes().to_vec(), "set NWK frame counter").await?;
    }
    let state = InitialSecurityState {
        bitmask: InitialSecurityBitmask(bitmask),
        preconfigured_key: SecurityKey::new(f.tc_link_key),
        network_key: SecurityKey::new(f.network_key),
        network_key_sequence_number: f.key_sequence,
        preconfigured_trust_center_eui64: Eui64::new(0),
    };
    check(cmd(ncp, SetInitialSecurityState { state }, "set initial security state").await?.status, "set initial security state")?;
    let extended = id::EXT_SECURITY_JOINER_GLOBAL_LINK_KEY | id::EXT_SECURITY_NWK_LEAVE_REQUEST_NOT_ALLOWED;
    set_value(ncp, id::VALUE_EXTENDED_SECURITY_BITMASK, extended.to_le_bytes().to_vec(), "set extended security bitmask").await?;
    if !f.from_backup {
        let r = cmd(ncp, ClearKeyTable, "clear key table").await?;
        if !r.status.is_ok() {
            tracing::error!("Failed to clear key table: {}", r.status);
        }
    }
    let parameters = NetworkParameters {
        extended_pan_id: f.extended_pan_id,
        pan_id: f.pan_id,
        radio_tx_power: 5,
        radio_channel: f.channel,
        join_method: 0, // MAC association
        nwk_manager_id: 0x0000,
        nwk_update_id: f.nwk_update_id,
        channels: ALL_CHANNELS_MASK,
    };
    check(cmd(ncp, FormNetwork { parameters }, "form network").await?.status, "form network")?;
    wait_stack_status(ncp, id::NETWORK_UP, pending, "form network").await?;
    try_set_value(ncp, id::VALUE_STACK_TOKEN_WRITING, vec![1], "start writing stack tokens").await?;
    tracing::info!("Network formed: PAN {:#06x}, channel {}", f.pan_id, f.channel);
    Ok(())
}

/// `initNCPConcentrator`
async fn init_concentrator<T: Transport>(ncp: &mut Ncp<T>) {
    let c = SetConcentrator {
        concentrator_type: id::CONCENTRATOR_HIGH_RAM,
        min_time: 5,
        max_time: 60,
        route_error_threshold: 3,
        delivery_failure_threshold: 1,
        max_hops: 0,
    };
    match ncp.command(c).await {
        Ok(r) if r.status.is_ok() => {}
        Ok(r) => tracing::error!("Failed to set concentrator: {}", r.status),
        Err(e) => tracing::error!("Failed to set concentrator: {e}"),
    }
    match ncp.command(SetSourceRouteDiscoveryMode(id::SOURCE_ROUTE_DISCOVERY_RESCHEDULE)).await {
        Ok(RemainingTime(ms)) => tracing::debug!("Concentrator started, next many-to-one route request in {ms} ms"),
        Err(e) => tracing::warn!("Failed to set source route discovery mode: {e}"),
    }
}

// --- actor --------------------------------------------------------------------------------------

async fn actor<T: Transport + 'static>(mut ncp: Ncp<T>, mut requests: mpsc::Receiver<Request>, events: mpsc::Sender<AdapterEvent>) {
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
        Request::Unicast { nwk, frame, payload, reply } => {
            let send = SendUnicast { unicast_type: UnicastType::Direct, index_or_destination: nwk, aps_frame: frame, message_tag: next_tag(), message: payload };
            let _ = reply.send(cmd(ncp, send, "send unicast").await.and_then(|r| check(r.status, "send unicast")));
        }
        Request::Broadcast { destination, frame, payload, reply } => {
            let send = SendBroadcast { destination: NodeId(destination), aps_frame: frame, radius: 30, message_tag: next_tag(), message: payload };
            let _ = reply.send(cmd(ncp, send, "send broadcast").await.and_then(|r| check(r.status, "send broadcast")));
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
        let import = ImportTransientKey { eui64: Eui64::WILDCARD, key: SecurityKey::ZIGBEE_ALLIANCE_09, flags: SecurityManFlags::NONE };
        check(cmd(ncp, import, "import transient key").await?.status, "import transient key")?;
        set_join_policy(ncp, true).await?;
    } else {
        cmd(ncp, ClearTransientLinkKeys, "clear transient link keys").await?;
        set_join_policy(ncp, false).await?;
    }
    check(cmd(ncp, PermitJoining { duration: seconds }, "permit joining").await?.status, "permit joining")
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
    let context = SecurityManContext { core_key_type: SecurityKeyType::TC_LINK, ..SecurityManContext::network_key() };
    let tclk = cmd(ncp, ExportKey { context }, "export TC link key").await?;
    check(tclk.status, "export TC link key")?;
    let network_key = export_network_key(ncp).await?;
    Ok(CoordinatorBackup {
        ezsp_version: ncp.version().raw(),
        pan_id: params.parameters.pan_id,
        extended_pan_id: params.parameters.extended_pan_id,
        channel: params.parameters.radio_channel,
        channel_mask: channels_from_mask(params.parameters.channels),
        nwk_update_id: params.parameters.nwk_update_id,
        network_key,
        network_key_sequence: key_info.network_key_sequence_number,
        network_key_frame_counter: key_info.network_key_frame_counter,
        hashed_tclk: *tclk.key.expose(),
        coordinator_ieee: eui64.to_wire(),
    })
}

async fn forward(cb: Callback, events: &mpsc::Sender<AdapterEvent>) {
    let event = match cb {
        Callback::IncomingMessage { aps_frame, last_hop_lqi, sender, payload, .. } => AdapterEvent::Message {
            sender: sender.0,
            profile: aps_frame.profile_id,
            cluster: aps_frame.cluster_id,
            src_endpoint: aps_frame.source_endpoint,
            lqi: last_hop_lqi,
            data: payload,
        },
        Callback::TrustCenterJoin { node_id, eui64, device_update, .. } => {
            let ieee = ieee_to_string(eui64.raw());
            // EmberDeviceUpdate: 0x02 = device left
            if device_update == 0x02 { AdapterEvent::DeviceLeft { ieee } } else { AdapterEvent::DeviceJoined { nwk: node_id.0, ieee } }
        }
        Callback::StackStatus { status } if is(status, id::NETWORK_DOWN) => AdapterEvent::NetworkDown,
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
mod sim_tests;

#[cfg(test)]
mod tests {
    use rsezsp::ProtocolVersion;

    use super::*;

    fn encode<C: EzspEncode>(c: &C, version: u8) -> Vec<u8> {
        let mut w = Writer::new(ProtocolVersion::new(version));
        c.encode(&mut w).unwrap();
        w.into_vec()
    }

    /// Byte layouts as written by zigbee-herdsman's `ezsp.ts`.
    #[test]
    fn custom_command_encodings_match_herdsman() {
        assert_eq!(encode(&LeaveNetwork, 13), Vec::<u8>::new());
        assert_eq!(encode(&LeaveNetwork, 14), vec![0x00]);
        assert_eq!(encode(&SetValue { id: id::VALUE_NWK_FRAME_COUNTER, value: 0x01020304u32.to_le_bytes().to_vec() }, 13), vec![35, 4, 4, 3, 2, 1]);
        let c = SetConcentrator { concentrator_type: 0xfff9, min_time: 5, max_time: 60, route_error_threshold: 3, delivery_failure_threshold: 1, max_hops: 0 };
        assert_eq!(encode(&c, 13), vec![1, 0xf9, 0xff, 5, 0, 60, 0, 3, 1, 0]);
    }

    #[test]
    fn status_width_follows_version() {
        let r = StatusResponse::decode(&mut Reader::new(&[0x93], ProtocolVersion::new(13))).unwrap();
        assert!(is(r.status, id::NOT_JOINED));
        let r = StatusResponse::decode(&mut Reader::new(&[0x16, 0x0b, 0, 0], ProtocolVersion::new(14))).unwrap();
        assert!(is(r.status, id::NOT_JOINED));
    }
}
