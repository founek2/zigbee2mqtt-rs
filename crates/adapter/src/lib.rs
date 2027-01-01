//! Coordinator adapters of zigbee2mqtt-rs: Silicon Labs EmberZNet (EZSP), Texas Instruments
//! Z-Stack (ZNP) and dresden elektronik deCONZ.
//!
//! <div class="warning">
//!
//! This crate is internal to [zigbee2mqtt-rs](https://github.com/founek2/zigbee2mqtt-rs) and
//! is published only as a part of it. Its API can have breaking changes in any release, and its
//! versions don't follow semantic versioning. Don't depend on it directly.
//!
//! </div>
//!
//! # Role in zigbee2mqtt-rs
//!
//! zigbee2mqtt-rs is built in layers, each a crate that depends only on the ones before it:
//! `protocol` → `model` → `adapter` → `devices` → `zigbee` → `app` → `api` → `transport`.
//!
//! [`Adapter`] is everything the rest of the program needs from a coordinator: send frames, open
//! the network for joining and back the network up. Each coordinator family implements it and
//! brings its network up (resume, form or restore it) the way zigbee-herdsman's adapter for that
//! family does:
//!
//! * [`ezsp`]: Silicon Labs EmberZNet NCPs (e.g. Sonoff ZBDongle-E), `serial.adapter: ember`.
//! * [`znp`]: Texas Instruments Z-Stack 3 (CC2652P / CC2652R / CC1352P, e.g. Sonoff ZBDongle-P),
//!   `serial.adapter: zstack`.
//! * [`deconz`]: dresden elektronik ConBee / RaspBee (I, II, III), `serial.adapter: deconz`.
//!
//! [`start`] opens the port ([`port`]: a serial device or a `tcp://` connection) and starts the
//! adapter `serial.adapter` names. Incoming traffic arrives as [`AdapterEvent`]s on the channel it
//! returns; a lost port is one [`AdapterEvent::Disconnected`]. [`backup`] reads and writes
//! `coordinator_backup.json` (zigpy's open coordinator backup format), shared with zigbee2mqtt.
//!
//! An adapter knows nothing about devices or zigbee2mqtt's names, and it doesn't queue: the
//! Zigbee core above (the `zigbee` crate) orders and limits what is sent, as zigbee-herdsman's
//! adapter queue does.

pub mod backup;
pub mod deconz;
mod delivery;
mod error;
pub mod ezsp;
mod green_power;
pub mod port;
pub mod znp;

#[cfg(any(test, feature = "test-support"))]
pub mod test_support;

use std::future::Future;
use std::path::Path;
use std::pin::Pin;
use std::sync::atomic::{AtomicBool, Ordering};

use tokio::sync::mpsc;

pub use backup::{CoordinatorBackup, StackBackup, backup_path};
pub use delivery::Delivery;
pub use error::{AdapterError, AdapterResult};

use protocol::pace::Pace;
use protocol::types::Ieee;

pub const HA_PROFILE: u16 = 0x0104;
pub const COORDINATOR_ENDPOINT: u8 = 1;
pub const BROADCAST_ROUTERS: u16 = 0xfffc;
pub const BROADCAST_RX_ON_WHEN_IDLE: u16 = 0xfffd;
/// The profile of inter-PAN (Touchlink) frames, zigbee-herdsman `TOUCHLINK_PROFILE_ID`.
pub const TOUCHLINK_PROFILE: u16 = 0xc05e;
/// The touchlink cluster: the inter-PAN frames herdsman passes on (also Signify's
/// `manuSpecificPhilipsPairing`, the same ID with its manufacturer code).
pub const TOUCHLINK_CLUSTER: u16 = 0x1000;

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

/// Something the coordinator received or noticed. Non-exhaustive: a new event is a compatible
/// change, which a `match` outside this crate ignores with a wildcard arm.
#[derive(Debug, Clone)]
#[non_exhaustive]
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
    /// An inter-PAN frame of the Touchlink profile ([`TOUCHLINK_PROFILE`]), from a device that
    /// needn't be in the network: it is known by its IEEE address only.
    InterPan {
        source: Ieee,
        cluster: u16,
        lqi: u8,
        data: Vec<u8>,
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

/// Where [`Adapter::permit_join`] opens joining (zigbee-herdsman's `networkAddress`: undefined,
/// 0, or a router's).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JoinScope {
    /// The coordinator and every router (a Mgmt_Permit_Joining_req broadcast).
    Network,
    /// The coordinator alone: nothing is broadcast.
    Coordinator,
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

    /// Whether the coordinator has `endpoint`, so that a device may be bound to it.
    fn has_endpoint(&self, endpoint: u8) -> bool {
        matches!(
            endpoint,
            COORDINATOR_ENDPOINT | protocol::green_power::ENDPOINT
        )
    }

    /// Sends an APS frame to one device, with the family's retries and recovery of a failed
    /// delivery (zigbee-herdsman's `sendZclFrameToEndpoint` / `sendZdo` up to the response
    /// wait). Resolves when the coordinator accepted the frame (EmberZNet, which may report a
    /// failed [`Delivery`] later) or confirmed its delivery (Z-Stack).
    fn send_unicast<'a>(&'a self, frame: Unicast<'a>) -> BoxFuture<'a, AdapterResult<Delivery>>;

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

    /// Reads the network state for `coordinator_backup.json`. `in_database` are the devices of
    /// `database.db` (herdsman `getDeviceIeeeAddresses`): Z-Stack keeps those of the old backup
    /// that have a link key and that the adapter lost.
    fn backup(&self, in_database: Vec<Ieee>) -> BoxFuture<'_, AdapterResult<CoordinatorBackup>>;

    /// Requests running at once without `advanced.adapter_concurrent` (zigbee-herdsman's
    /// adapter queue default: 16 on EmberZNet). The core's request queue reads it.
    fn default_concurrent(&self) -> u8 {
        16
    }

    /// zigbee-herdsman `setChannelInterPAN`: moves the radio to `channel` for inter-PAN frames
    /// (Touchlink). Until [`Self::restore_channel_inter_pan`], the other frames and permit join
    /// are refused (herdsman's `interpanLock`).
    fn set_channel_inter_pan(&self, _channel: u8) -> BoxFuture<'_, AdapterResult<()>> {
        inter_pan_unsupported()
    }

    /// zigbee-herdsman `restoreChannelInterPAN`: back to the network's channel, after the pause
    /// the stack needs.
    fn restore_channel_inter_pan(&self) -> BoxFuture<'_, AdapterResult<()>> {
        inter_pan_unsupported()
    }

    /// zigbee-herdsman `sendZclFrameInterPANToIeeeAddr`: an inter-PAN ZCL frame to one device.
    fn send_inter_pan_unicast<'a>(
        &'a self,
        _to: Ieee,
        _cluster: u16,
        _zcl: &'a [u8],
    ) -> BoxFuture<'a, AdapterResult<()>> {
        inter_pan_unsupported()
    }

    /// zigbee-herdsman `sendZclFrameInterPANBroadcast` without the wait for the response,
    /// which the caller does (the answers arrive as [`AdapterEvent::InterPan`]).
    fn send_inter_pan_broadcast<'a>(
        &'a self,
        _cluster: u16,
        _zcl: &'a [u8],
    ) -> BoxFuture<'a, AdapterResult<()>> {
        inter_pan_unsupported()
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

/// herdsman's text of an adapter without inter-PAN (deCONZ).
fn inter_pan_unsupported<'a>() -> BoxFuture<'a, AdapterResult<()>> {
    Box::pin(async { Err(AdapterError::Other(anyhow::anyhow!("not supported"))) })
}

/// Where an inter-PAN frame goes.
#[derive(Debug, Clone, Copy)]
pub(crate) enum InterPanTo {
    Device(Ieee),
    /// herdsman's broadcast (`BroadcastAddress.SLEEPY` on EmberZNet, 0xffff on Z-Stack)
    Everyone,
}

/// zigbee-herdsman's `interpanLock`: set while the radio is on a Touchlink channel, when
/// frames to the network and permit join are refused with the family's `text`.
#[derive(Debug, Default)]
pub(crate) struct InterPanLock(AtomicBool);

impl InterPanLock {
    pub(crate) fn set(&self, locked: bool) {
        self.0.store(locked, Ordering::Relaxed);
    }

    /// herdsman `checkInterpanLock`.
    pub(crate) fn check(&self, text: &'static str) -> anyhow::Result<()> {
        if self.0.load(Ordering::Relaxed) {
            anyhow::bail!(text);
        }
        Ok(())
    }
}

/// Coordinator family (`serial.adapter`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AdapterKind {
    /// EmberZNet (EZSP 13+)
    Ember,
    /// Z-Stack 3 (ZNP)
    Zstack,
    /// deCONZ (ConBee, RaspBee)
    Deconz,
}

impl AdapterKind {
    /// From `serial.adapter`; without one, EmberZNet (this program's original adapter).
    pub fn from_setting(setting: Option<&str>) -> anyhow::Result<Self> {
        Ok(match setting {
            None | Some("ember") => Self::Ember,
            Some("zstack") => Self::Zstack,
            Some("deconz") => Self::Deconz,
            Some(other) => anyhow::bail!(
                "serial.adapter '{other}' is not supported, use 'ember' (EmberZNet, e.g. Sonoff ZBDongle-E), 'zstack' (Z-Stack, e.g. Sonoff ZBDongle-P / CC2652P) or 'deconz' (ConBee / RaspBee)"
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
    /// How long the adapters' fixed pauses and polling intervals take
    pub pace: Pace,
}

/// Opens the serial port and brings the network up with the adapter `serial.adapter` names,
/// then applies `options`.
pub async fn start(
    serial: &SerialConfig,
    network: NetworkConfig,
    options: AdapterOptions,
    backup_path: &Path,
) -> AdapterResult<(Box<dyn Adapter>, mpsc::Receiver<AdapterEvent>)> {
    let (adapter, events) = start_family(serial, network, options.pace, backup_path).await?;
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
    pace: Pace,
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
                znp::ZnpAdapter::start(port, baudrate, rtscts, network, pace, backup_path).await?;
            Ok((Box::new(adapter), events))
        }
        AdapterKind::Deconz => {
            let (adapter, events) =
                deconz::DeconzAdapter::start(port, baudrate, rtscts, network, pace, backup_path)
                    .await?;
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
        assert_eq!(
            AdapterKind::from_setting(Some("deconz")).unwrap(),
            AdapterKind::Deconz
        );
        assert!(AdapterKind::from_setting(Some("zigate")).is_err());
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

zigbee2mqtt_rs_derive::log_modules!();
