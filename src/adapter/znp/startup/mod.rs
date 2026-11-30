//! Network startup, commissioning, backup and restore — port of zigbee-herdsman's Z-Stack
//! `ZnpAdapterManager` and `AdapterBackup` (Z-Stack 3.0.x and 3.x.0).
//!
//! The strategy decision follows herdsman (see [`determine_strategy`]): resume when the NV
//! network matches the configuration, restore from `coordinator_backup.json` when that matches
//! the configuration, otherwise commission a new network ("reset"). An adapter whose network
//! matches the backup but not the configuration is an error, as in herdsman.
//!
//! The strategy decision is in `strategy.rs`, commissioning in `commission.rs`, restore and
//! backup in `restore.rs`.

mod commission;
mod restore;
mod strategy;

use std::path::Path;
use std::time::Duration;

use anyhow::{Context, Result, bail};
use tokio::sync::mpsc;
use zigbee_znp::client::{Znp, ZnpEvent};
use zigbee_znp::ids::{addr_mode, state, status};
use zigbee_znp::{Indication, Request};

use super::nv::{self, Nib, item};
use crate::adapter::backup::CoordinatorBackup;
use crate::adapter::{BROADCAST_RX_ON_WHEN_IDLE, StartResult};
use crate::config::NetworkSettings;

pub use restore::create_backup;
pub use strategy::{AdapterState, NetworkOptions, Strategy, determine_strategy};

/// zigbee-herdsman's `hasConfigured` value.
const CONFIGURED: u8 = 0x55;

/// Z-Stack logical type of a coordinator.
const LOGICAL_TYPE_COORDINATOR: u8 = 0x00;

/// AF_REGISTER: endpoint already registered.
const STATUS_ALREADY_REGISTERED: u8 = 0xb8;

/// `(endpoint, profile, device id, input clusters, output clusters)`
type Endpoint = (u8, u16, u16, &'static [u16], &'static [u16]);

/// The endpoints zigbee-herdsman registers on a Z-Stack coordinator.
const ENDPOINTS: &[Endpoint] = &[
    (1, 0x0104, 0x0005, &[], &[]),
    (2, 0x0101, 0x0005, &[], &[]),
    (3, 0x0104, 0x0005, &[], &[]),
    (4, 0x0107, 0x0005, &[], &[]),
    (5, 0x0108, 0x0005, &[], &[]),
    (6, 0x0109, 0x0005, &[], &[]),
    (8, 0x0104, 0x0005, &[], &[]),
    (10, 0x0104, 0x0005, &[], &[]),
    // IAS: ssIasAce + genTime in, ssIasZone + ssIasWd out
    (11, 0x0104, 0x0400, &[0x0501, 0x000a], &[0x0500, 0x0502]),
    // TERNCY
    (0x6e, 0x0104, 0x0005, &[], &[]),
    (12, 0xc05e, 0x0005, &[], &[]),
    // OTA server
    (13, 0x0104, 0x0005, &[0x0019], &[]),
    // Insta / Jung / Gira OTA fallback
    (47, 0x0104, 0x0005, &[], &[]),
    // Shelly
    (239, 0xc001, 0x0005, &[], &[]),
    // Green Power
    (242, 0xa1e0, 0x0005, &[], &[]),
];

/// The registered endpoint sending frames of `profile`: `requested` when it has that profile,
/// otherwise the first endpoint registered with it (zigbee-herdsman `selectSourceEndpoint`).
pub(super) fn source_endpoint(requested: u8, profile: u16) -> Result<u8> {
    let profile_of = |ep: u8| ENDPOINTS.iter().find(|e| e.0 == ep).map(|e| e.1);
    if profile_of(requested) == Some(profile) {
        return Ok(requested);
    }
    ENDPOINTS
        .iter()
        .find(|e| e.1 == profile)
        .map(|e| e.0)
        .ok_or_else(|| {
            anyhow::anyhow!("Profile ID {profile:#06x} is not supported by this adapter")
        })
}

/// `ZDO_EXT_NWK_INFO`: `(pan id, extended pan id in configuration order, channel, device state)`.
pub async fn ext_nwk_info(znp: &Znp) -> Result<(u16, [u8; 8], u8, u8)> {
    let r = znp
        .request(Request::ZdoExtNwkInfo)
        .await
        .context("reading network info")?;
    if r.len() < 24 {
        bail!("short ZDO_EXT_NWK_INFO response");
    }
    let pan = u16::from_le_bytes([r[3], r[4]]);
    let mut epid: [u8; 8] = r[7..15].try_into().expect("8 bytes");
    epid.reverse();
    Ok((pan, epid, r[23], r[2]))
}

/// `UTIL_GET_DEVICE_INFO`: `(IEEE address, device state)`.
pub async fn device_info(znp: &Znp) -> Result<(u64, u8)> {
    let r = znp
        .request(Request::UtilGetDeviceInfo)
        .await
        .context("reading device info")?;
    if r.len() < 13 {
        bail!("short UTIL_GET_DEVICE_INFO response");
    }
    Ok((
        u64::from_le_bytes(r[1..9].try_into().expect("8 bytes")),
        r[12],
    ))
}

/// The startup sequence; keeps indications that are not part of it for the event loop.
pub struct Manager<'a> {
    pub znp: &'a Znp,
    pub events: &'a mut mpsc::UnboundedReceiver<ZnpEvent>,
    /// indications received during startup, forwarded once the adapter runs
    pub pending: Vec<Indication>,
    pub product: u8,
    /// Poll interval while waiting for the NIB to settle after commissioning.
    pub nib_settle_delay: Duration,
}

/// zigbee-herdsman `changeChannel` (Mgmt_NWK_Update_req to every router, scan duration 0xfe).
pub async fn change_channel(znp: &Znp, channel: u8) -> Result<()> {
    znp.request_ok(Request::ZdoMgmtNwkUpdate {
        destination: BROADCAST_RX_ON_WHEN_IDLE,
        addr_mode: addr_mode::BROADCAST,
        channel_mask: 1 << channel,
        scan_duration: 0xfe,
        scan_count: 0,
        manager: 0,
    })
    .await
    .context("changing channel")?;
    Ok(())
}

impl Manager<'_> {
    /// Moves indications already received out of the way, so a wait only sees new ones
    /// (herdsman registers its waiter before sending the request).
    pub(super) fn drain(&mut self) -> Result<()> {
        while let Ok(event) = self.events.try_recv() {
            match event {
                ZnpEvent::Indication(i) => self.pending.push(i),
                ZnpEvent::Down(why) => bail!("adapter port down: {why}"),
            }
        }
        Ok(())
    }

    pub(super) async fn wait_for(
        &mut self,
        what: &str,
        timeout: Duration,
        mut matches: impl FnMut(&Indication) -> bool,
    ) -> Result<()> {
        let deadline = tokio::time::Instant::now() + timeout;
        loop {
            let event = tokio::time::timeout_at(deadline, self.events.recv())
                .await
                .map_err(|_| anyhow::anyhow!("timeout waiting for {what}"))?;
            match event {
                Some(ZnpEvent::Indication(i)) if matches(&i) => return Ok(()),
                Some(ZnpEvent::Indication(i)) => self.pending.push(i),
                Some(ZnpEvent::Down(why)) => bail!("adapter port down: {why}"),
                None => bail!("adapter stopped"),
            }
        }
    }

    /// herdsman `resetAdapter`: soft reset, wait for the reset indication.
    pub(super) async fn reset(&mut self) -> Result<()> {
        tracing::debug!("adapter reset requested");
        self.drain()?;
        self.znp
            .request(Request::SysReset { soft: true })
            .await
            .context("resetting the adapter")?;
        self.wait_for("adapter reset", Duration::from_secs(30), |i| {
            matches!(i, Indication::Reset { .. })
        })
        .await
    }

    /// herdsman `clearAdapter`: startup option 3 (clear config and state), reset.
    pub(super) async fn clear(&mut self) -> Result<()> {
        tracing::debug!("clearing adapter using startup option 3");
        nv::write(self.znp, item::STARTUP_OPTION, &[0x03]).await?;
        self.reset().await?;
        nv::write(self.znp, item::STARTUP_OPTION, &[0x00]).await
    }

    /// herdsman `beginStartup`: start as coordinator unless already running.
    pub(super) async fn begin_startup(&mut self) -> Result<()> {
        let (_, device_state) = device_info(self.znp).await?;
        if device_state == state::ZB_COORD {
            tracing::debug!("adapter is already running in coordinator mode");
            return Ok(());
        }
        tracing::debug!("starting adapter as coordinator");
        self.drain()?;
        // status SUCCESS or FAILURE (already started / starting) are both fine
        self.znp
            .request(Request::ZdoStartupFromApp { delay: 100 })
            .await
            .context("starting the network")?;
        self.wait_for("coordinator state", Duration::from_secs(60), |i| {
            matches!(
                i,
                Indication::StateChange {
                    state: state::ZB_COORD
                }
            )
        })
        .await?;
        tracing::debug!("adapter successfully started in coordinator mode");
        Ok(())
    }

    /// Registers the coordinator endpoints (an already registered one is fine).
    pub(super) async fn register_endpoints(&mut self) -> Result<()> {
        for (endpoint, profile, device_id, input, output) in ENDPOINTS {
            let rsp = self
                .znp
                .request(Request::AfRegister {
                    endpoint: *endpoint,
                    profile: *profile,
                    device_id: *device_id,
                    version: 0,
                    input_clusters: input.to_vec(),
                    output_clusters: output.to_vec(),
                })
                .await
                .with_context(|| format!("registering endpoint {endpoint}"))?;
            match rsp.first() {
                Some(&status::SUCCESS) | None => {
                    tracing::debug!("registered endpoint '{endpoint}'");
                }
                Some(&STATUS_ALREADY_REGISTERED) => {
                    tracing::debug!("endpoint '{endpoint}' already registered");
                }
                Some(s) => bail!("registering endpoint {endpoint} failed with status {s:#04x}"),
            }
        }
        Ok(())
    }

    /// herdsman `parseConfigNetworkOptions`.
    pub async fn network_options(&self, network: &NetworkSettings) -> Result<NetworkOptions> {
        let mut options = NetworkOptions {
            pan_id: network.pan_id,
            extended_pan_id: network.ext_pan_id,
            channel_mask: 1 << network.channel,
            network_key: network.network_key,
            has_default_extended_pan_id: false,
        };
        if options.extended_pan_id == [0xdd; 8] {
            let (ieee, _) = device_info(self.znp).await?;
            options.extended_pan_id = ieee.to_be_bytes();
            options.has_default_extended_pan_id = true;
        }
        Ok(options)
    }

    pub(super) async fn read_key(&self, id: u16) -> Result<Option<[u8; 16]>> {
        Ok(nv::read(self.znp, id)
            .await?
            .as_deref()
            .and_then(nv::parse_key_descriptor)
            .map(|(_, k)| k))
    }

    /// herdsman `ZnpAdapterManager.start`.
    pub async fn start(
        &mut self,
        network: &NetworkSettings,
        backup_path: &Path,
    ) -> Result<StartResult> {
        let config = self.network_options(network).await?;
        let state = AdapterState {
            configured: nv::read(self.znp, item::HAS_CONFIGURED_ZSTACK3)
                .await?
                .as_deref()
                == Some(&[CONFIGURED]),
            nib: nv::read(self.znp, item::NIB)
                .await?
                .map(Nib::parse)
                .transpose()?,
            active_key: self.read_key(item::NWK_ACTIVE_KEY_INFO).await?,
            alternate_key: self.read_key(item::NWK_ALTERN_KEY_INFO).await?,
        };
        let backup =
            CoordinatorBackup::load(backup_path).context("cannot use coordinator backup")?;
        let strategy = determine_strategy(&config, &state, backup.as_ref())?;
        tracing::debug!("determined startup strategy: {strategy:?}");
        let result = match strategy {
            Strategy::Startup => {
                if let Some(pre) = nv::read(self.znp, item::PRECFGKEY).await?
                    && pre != config.network_key
                {
                    tracing::warn!(
                        "Adapter preconfigured (transport) key does not match configured network key. This is typically harmless on Z-Stack 3.x adapters where only the active key matters."
                    );
                }
                self.begin_startup().await?;
                StartResult::Resumed
            }
            Strategy::RestoreBackup => {
                tracing::info!("Restoring network from coordinator backup");
                let backup = backup.expect("strategy requires a backup");
                self.begin_restore(&backup, &config).await?;
                StartResult::Restored
            }
            Strategy::Commission => {
                tracing::info!("Forming a new network from the configuration");
                self.begin_commissioning(&config, true, true).await?;
                StartResult::Reset
            }
        };
        self.register_endpoints().await?;
        // raw ZDO frames (ZDO_MSG_CB_INCOMING) for every cluster
        self.znp
            .request_ok(Request::ZdoMsgCbRegister { cluster: 0xffff })
            .await
            .context("registering ZDO callbacks")?;
        Ok(result)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn source_endpoint_follows_the_profile() {
        assert_eq!(source_endpoint(1, 0x0104).unwrap(), 1);
        assert_eq!(source_endpoint(1, 0xc001).unwrap(), 239, "Shelly");
        assert_eq!(source_endpoint(1, 0xa1e0).unwrap(), 242, "Green Power");
        assert!(source_endpoint(1, 0x1234).is_err());
    }
}
