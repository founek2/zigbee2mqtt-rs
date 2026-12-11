//! Coordinator adapters.
//!
//! [`Adapter`] is what the rest of the program needs from a coordinator: send frames, open the
//! network for joining and back the network up. Each coordinator family implements it and
//! brings its network up the way zigbee-herdsman's adapter for that family does:
//!
//! * [`ezsp`]: Silicon Labs EmberZNet NCPs (Sonoff ZBDongle-E), `serial.adapter: ember`.
//! * [`znp`]: Texas Instruments Z-Stack 3 (CC2652P / CC2652R / CC1352P, e.g. Sonoff ZBDongle-P),
//!   `serial.adapter: zstack`.
//!
//! Incoming traffic arrives as [`AdapterEvent`]s on the channel returned by [`start`].

pub mod backup;
mod error;
pub mod ezsp;
pub mod port;
pub mod znp;

#[cfg(any(test, feature = "test-support"))]
pub mod test_support;

use std::future::Future;
use std::path::Path;
use std::pin::Pin;

use tokio::sync::mpsc;

pub use backup::{CoordinatorBackup, StackBackup, backup_path};
pub use error::{AdapterError, AdapterResult};

use protocol::types::Ieee;

pub const HA_PROFILE: u16 = 0x0104;
pub const COORDINATOR_ENDPOINT: u8 = 1;
pub const BROADCAST_ROUTERS: u16 = 0xfffc;
pub const BROADCAST_RX_ON_WHEN_IDLE: u16 = 0xfffd;

/// A boxed future, so [`Adapter`] can be used as a trait object.
pub type BoxFuture<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;

/// A family's work (`anyhow` inside the crate) as an [`Adapter`] method's future.
pub(crate) fn boxed<'a, T>(
    work: impl Future<Output = anyhow::Result<T>> + Send + 'a,
) -> BoxFuture<'a, AdapterResult<T>> {
    Box::pin(async move { Ok(work.await?) })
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

/// Something the coordinator received or noticed.
#[derive(Debug, Clone)]
pub enum AdapterEvent {
    /// An APS frame; profile 0 is ZDO (`data` starts with the ZDO sequence number).
    Message {
        sender: u16,
        profile: u16,
        cluster: u16,
        src_endpoint: u8,
        lqi: u8,
        /// The APS group the frame was sent to, 0 for none (herdsman `msg.groupID`).
        group: u16,
        /// Sent as a broadcast (herdsman `wasBroadcast`: EZSP's broadcast message types, Z-Stack's
        /// `wasbroadcast`); no default response is sent to it.
        broadcast: bool,
        data: Vec<u8>,
    },
    DeviceJoined {
        nwk: u16,
        ieee: Ieee,
    },
    DeviceLeft {
        ieee: Ieee,
    },
    /// The coordinator's stack reports the network down; the port still works.
    NetworkDown,
    /// The port is gone (serial device unplugged, TCP connection closed): nothing more will
    /// arrive and every request fails. The adapter sends it once and stops.
    Disconnected {
        reason: String,
    },
}

/// The running network, as published in `bridge/info`.
#[derive(Debug, Clone, serde::Serialize)]
pub struct NetworkInfo {
    pub pan_id: u16,
    pub extended_pan_id: String,
    pub channel: u8,
    pub ieee: Ieee,
    pub firmware: String,
    /// `bridge/info` `coordinator.type`, as zigbee-herdsman names it (`EmberZNet`, `zStack3x0`).
    pub coordinator_type: &'static str,
}

/// An APS frame to one device (zigbee-herdsman `sendZclFrameToEndpoint` / `sendZdo`).
#[derive(Debug, Clone, Copy)]
pub struct Unicast<'a> {
    pub nwk: u16,
    /// 0 for a ZDO frame, whose first byte is the ZDO sequence number
    pub profile: u16,
    pub cluster: u16,
    pub src_endpoint: u8,
    pub dst_endpoint: u8,
    pub payload: &'a [u8],
    /// The frame asks for a response (a cluster specific one or the default response).
    /// EmberZNet sends a frame that doesn't without APS retries.
    pub expects_response: bool,
    /// herdsman `disableRecovery`: one attempt, no recovery of a failed delivery or of a
    /// missing response.
    pub disable_recovery: bool,
}

/// Where a [`Multicast`] goes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Destination {
    /// A group, destination endpoint 0xff (zigbee-herdsman `sendZclFrameToGroup`).
    Group(u16),
    /// A broadcast address (0xfffd: every device with its receiver on when idle) and the
    /// destination endpoint (zigbee-herdsman `sendZclFrameToAll`).
    Broadcast { address: u16, endpoint: u8 },
}

/// An APS frame to many devices, which nobody answers.
#[derive(Debug, Clone, Copy)]
pub struct Multicast<'a> {
    pub destination: Destination,
    pub profile: u16,
    pub cluster: u16,
    pub src_endpoint: u8,
    pub payload: &'a [u8],
}

/// zigbee-herdsman `Zcl.Clusters.zigbeeDirectConfiguration`: its frames are sent with APS
/// encryption.
pub const ZIGBEE_DIRECT_CLUSTER: u16 = 0x003d;

/// Where [`Adapter::permit_join`] opens joining.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JoinScope {
    /// The coordinator and every router.
    Network,
    /// One router: the adapter only prepares the trust center for the joining device
    /// (EmberZNet: the transient key and join policy), the controller then sends that router
    /// its Mgmt_Permit_Joining_req.
    Router,
}

/// A started coordinator.
pub trait Adapter: Send + Sync {
    /// The network it runs.
    fn info(&self) -> &NetworkInfo;

    /// How the network was brought up.
    fn start_result(&self) -> StartResult;

    /// Sends an APS frame to one device, with the family's retries and recovery of a failed
    /// delivery (zigbee-herdsman's `sendZclFrameToEndpoint` / `sendZdo` up to the response
    /// wait). Resolves when the coordinator accepted the frame (EmberZNet) or confirmed its
    /// delivery (Z-Stack).
    fn send_unicast<'a>(&'a self, frame: Unicast<'a>) -> BoxFuture<'a, AdapterResult<()>>;

    /// The device didn't answer `frame` in time: recovers (Z-Stack: rewrites the association
    /// table entry, discovers the route) and returns whether the frame should be sent again
    /// and its response waited for once more. Not called with `disable_recovery`.
    fn recover_unanswered<'a>(&'a self, _frame: Unicast<'a>) -> BoxFuture<'a, AdapterResult<bool>> {
        Box::pin(async { Ok(false) })
    }

    /// Sends an APS frame to a group or a broadcast address. Resolves when the coordinator
    /// accepted the frame, after a pause that lets it settle in the network (herdsman holds
    /// its place in the queue meanwhile).
    fn send_multicast<'a>(&'a self, _frame: Multicast<'a>) -> BoxFuture<'a, AdapterResult<()>> {
        Box::pin(async { Err(AdapterError::Unsupported("group messages are".into())) })
    }

    /// Opens (seconds > 0) or closes joining (zigbee-herdsman `permitJoin(seconds,
    /// networkAddress)`), see [`JoinScope`].
    fn permit_join(&self, seconds: u8, scope: JoinScope) -> BoxFuture<'_, AdapterResult<()>>;

    /// zigbee-herdsman `addInstallCode`: the device `ieee` may join with the link key derived
    /// from its install code `key` (CRC included), or with `key` itself when `hashed`.
    fn add_install_code(
        &self,
        ieee: Ieee,
        key: Vec<u8>,
        hashed: bool,
    ) -> BoxFuture<'_, AdapterResult<()>>;

    /// Reads the network state for `coordinator_backup.json`.
    fn backup(&self) -> BoxFuture<'_, AdapterResult<CoordinatorBackup>>;

    /// Requests running at once without `advanced.adapter_concurrent` (zigbee-herdsman's
    /// adapter queue default: 16 on EmberZNet). The core's request queue reads it.
    fn default_concurrent(&self) -> u8 {
        16
    }

    /// Sets the transmit power (dBm) of the running network (`advanced.transmit_power`).
    fn set_transmit_power(&self, _dbm: i8) -> BoxFuture<'_, AdapterResult<()>> {
        Box::pin(async {
            Err(AdapterError::Unsupported(
                "setting the transmit power is".into(),
            ))
        })
    }
}

/// Coordinator family (`serial.adapter`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AdapterKind {
    /// EmberZNet (EZSP 13+)
    Ember,
    /// Z-Stack 3 (ZNP)
    Zstack,
}

impl AdapterKind {
    /// From `serial.adapter`; without one, EmberZNet (this program's original adapter).
    pub fn from_setting(setting: Option<&str>) -> anyhow::Result<Self> {
        Ok(match setting {
            None | Some("ember") => Self::Ember,
            Some("zstack") => Self::Zstack,
            Some(other) => anyhow::bail!(
                "serial.adapter '{other}' is not supported, use 'ember' (EmberZNet, e.g. Sonoff ZBDongle-E) or 'zstack' (Z-Stack, e.g. Sonoff ZBDongle-P / CC2652P)"
            ),
        })
    }
}

/// Network parameters (zigbee2mqtt's `advanced.pan_id`, `ext_pan_id`, `network_key` and
/// `channel`), with generated values already filled in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NetworkConfig {
    pub pan_id: u16,
    pub ext_pan_id: [u8; 8],
    pub network_key: [u8; 16],
    pub channel: u8,
}

/// The coordinator's port and family (zigbee2mqtt's `serial`), defaults applied.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SerialConfig {
    /// a serial device or `tcp://host:port`
    pub port: String,
    pub adapter: AdapterKind,
    pub baudrate: u32,
    pub rtscts: bool,
}

/// Coordinator options from `advanced` (zigbee2mqtt passes them to herdsman's `adapter`).
#[derive(Debug, Clone, Copy, Default)]
pub struct AdapterOptions {
    /// `advanced.transmit_power` (dBm), set once the network is up
    pub transmit_power: Option<i8>,
}

/// Opens the serial port and brings the network up with the adapter `serial.adapter` names,
/// then applies `options`.
pub async fn start(
    serial: &SerialConfig,
    network: NetworkConfig,
    options: AdapterOptions,
    backup_path: &Path,
) -> AdapterResult<(Box<dyn Adapter>, mpsc::Receiver<AdapterEvent>)> {
    let (adapter, events) = start_family(serial, network, backup_path).await?;
    if let Some(dbm) = options.transmit_power {
        // herdsman ember soft-fails (z-stack doesn't): log, don't prevent the start
        match adapter.set_transmit_power(dbm).await {
            Ok(()) => tracing::info!("Transmit power set to {dbm} dBm"),
            Err(e) => tracing::error!("Failed to set transmit power to {dbm}: {e:#}"),
        }
    }
    Ok((adapter, events))
}

async fn start_family(
    serial: &SerialConfig,
    network: NetworkConfig,
    backup_path: &Path,
) -> AdapterResult<(Box<dyn Adapter>, mpsc::Receiver<AdapterEvent>)> {
    let (port, baudrate, rtscts) = (serial.port.as_str(), serial.baudrate, serial.rtscts);
    match serial.adapter {
        AdapterKind::Ember => {
            let (adapter, events) =
                ezsp::EzspAdapter::start(port, baudrate, rtscts, network, backup_path).await?;
            Ok((Box::new(adapter), events))
        }
        AdapterKind::Zstack => {
            let (adapter, events) =
                znp::ZnpAdapter::start(port, baudrate, rtscts, network, backup_path).await?;
            Ok((Box::new(adapter), events))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adapter_kind_from_setting() {
        assert_eq!(AdapterKind::from_setting(None).unwrap(), AdapterKind::Ember);
        assert_eq!(
            AdapterKind::from_setting(Some("ember")).unwrap(),
            AdapterKind::Ember
        );
        assert_eq!(
            AdapterKind::from_setting(Some("zstack")).unwrap(),
            AdapterKind::Zstack
        );
        assert!(AdapterKind::from_setting(Some("deconz")).is_err());
    }

    /// A serial port that isn't there is [`AdapterError::Port`] (zigbee2mqtt then logs its start
    /// failure).
    #[tokio::test]
    async fn a_missing_port_is_a_port_error() {
        let serial = SerialConfig {
            port: "/dev/zigbee2mqtt-rs-missing".into(),
            adapter: AdapterKind::Zstack,
            baudrate: 115_200,
            rtscts: false,
        };
        let network = NetworkConfig {
            pan_id: 1,
            ext_pan_id: [0; 8],
            network_key: [0; 16],
            channel: 11,
        };
        let backup = std::env::temp_dir().join("zigbee2mqtt-rs-missing-port-backup.json");
        let Err(e) = start(&serial, network, AdapterOptions::default(), &backup).await else {
            panic!("started without a port");
        };
        let AdapterError::Port { what, port, .. } = &e else {
            panic!("not a port error: {e:?}");
        };
        assert_eq!(
            (*what, port.as_str()),
            ("opening serial port", "/dev/zigbee2mqtt-rs-missing")
        );
    }
}
