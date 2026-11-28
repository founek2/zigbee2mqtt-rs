//! Network startup, commissioning, backup and restore — port of zigbee-herdsman's Z-Stack
//! `ZnpAdapterManager` and `AdapterBackup` (Z-Stack 3.0.x and 3.x.0).
//!
//! The strategy decision follows herdsman (see [`determine_strategy`]): resume when the NV
//! network matches the configuration, restore from `coordinator_backup.json` when that matches
//! the configuration, otherwise commission a new network ("reset"). An adapter whose network
//! matches the backup but not the configuration is an error, as in herdsman.

use std::path::Path;
use std::time::Duration;

use anyhow::{Context, Result, bail};
use tokio::sync::mpsc;
use zigbee_znp::client::{Znp, ZnpEvent};
use zigbee_znp::ids::{addr_mode, commissioning, product, state, status};
use zigbee_znp::{Indication, Request};

use super::nv::{self, Nib, item};
use crate::adapter::backup::{
    CoordinatorBackup, StackBackup, channels_from_mask, mask_from_channels,
};
use crate::adapter::{BROADCAST_RX_ON_WHEN_IDLE, StartResult};
use crate::config::NetworkSettings;

/// zigbee-herdsman's `hasConfigured` value.
const CONFIGURED: u8 = 0x55;
/// Z-Stack logical type of a coordinator.
const LOGICAL_TYPE_COORDINATOR: u8 = 0x00;
/// AF_REGISTER: endpoint already registered.
const STATUS_ALREADY_REGISTERED: u8 = 0xb8;
#[cfg(not(test))]
const NIB_SETTLE_DELAY: Duration = Duration::from_secs(3);
#[cfg(test)]
const NIB_SETTLE_DELAY: Duration = Duration::from_millis(50);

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

/// Network options in herdsman's form (`Models.NetworkOptions`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NetworkOptions {
    pub pan_id: u16,
    pub extended_pan_id: [u8; 8],
    pub channel_mask: u32,
    pub network_key: [u8; 16],
    /// `ext_pan_id: [0xdd, ..]` in the configuration: the adapter's IEEE address is used
    pub has_default_extended_pan_id: bool,
}

/// What [`determine_strategy`] decided.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Strategy {
    Startup,
    RestoreBackup,
    Commission,
}

/// The adapter state the strategy is decided on.
#[derive(Debug, Clone, Default)]
pub struct AdapterState {
    pub configured: bool,
    pub nib: Option<Nib>,
    pub active_key: Option<[u8; 16]>,
    pub alternate_key: Option<[u8; 16]>,
}

fn reversed(v: [u8; 8]) -> [u8; 8] {
    let mut r = v;
    r.reverse();
    r
}

/// herdsman `compareNetworkOptions(config, backup, lenientExtendedPanIdMatching: true)`.
fn config_matches_backup(config: &NetworkOptions, backup: &CoordinatorBackup) -> bool {
    let backup_mask = mask_from_channels(&backup.channel_mask);
    config.pan_id == backup.pan_id
        && (config.extended_pan_id == backup.extended_pan_id
            || config.has_default_extended_pan_id
            || config.extended_pan_id == reversed(backup.extended_pan_id))
        && config.network_key == backup.network_key
        && config.channel_mask == backup_mask
}

/// herdsman `ZnpAdapterManager.determineStrategy` (Z-Stack 3).
pub fn determine_strategy(
    config: &NetworkOptions,
    adapter: &AdapterState,
    backup: Option<&CoordinatorBackup>,
) -> Result<Strategy> {
    let nib = adapter.nib.as_ref();
    let config_matches_backup = backup.is_some_and(|b| config_matches_backup(config, b));
    let (Some(nib), true) = (nib, adapter.configured) else {
        tracing::debug!("(stage-1) adapter is not configured / not commissioned");
        if config_matches_backup {
            tracing::debug!("(stage-2) configuration matches backup");
            return Ok(Strategy::RestoreBackup);
        }
        tracing::debug!(
            "(stage-2) {}",
            if backup.is_none() {
                "adapter backup does not exist"
            } else {
                "configuration does not match backup"
            }
        );
        return Ok(Strategy::Commission);
    };
    tracing::debug!("(stage-1) adapter is configured");
    let epid_reversed = config.extended_pan_id == reversed(nib.extended_pan_id());
    // the channel is not compared: a channel change is supported
    let config_matches_adapter = config.pan_id == nib.pan_id()
        && (config.extended_pan_id == nib.extended_pan_id()
            || epid_reversed
            || config.has_default_extended_pan_id)
        && adapter.active_key == Some(config.network_key)
        && adapter.alternate_key == Some(config.network_key);
    if config_matches_adapter {
        if epid_reversed {
            tracing::warn!(
                "Extended PAN ID is reversed (expected={}, actual={})",
                hex::encode(config.extended_pan_id),
                hex::encode(nib.extended_pan_id())
            );
        }
        tracing::debug!("(stage-2) adapter state matches configuration");
        return Ok(Strategy::Startup);
    }
    tracing::debug!("(stage-2) adapter state does not match configuration");
    let Some(backup) = backup else {
        tracing::debug!("(stage-3) configuration-adapter mismatch (no backup)");
        return Ok(Strategy::Commission);
    };
    let backup_matches_adapter = backup.pan_id == nib.pan_id()
        && backup.extended_pan_id == nib.extended_pan_id()
        && mask_from_channels(&backup.channel_mask) == nib.channel_list()
        && adapter.active_key == Some(backup.network_key);
    if backup_matches_adapter {
        tracing::error!("Configuration is not consistent with adapter state/backup!");
        tracing::error!(
            "- PAN ID: configured={}, adapter={}",
            config.pan_id,
            nib.pan_id()
        );
        tracing::error!(
            "- Extended PAN ID: configured={}, adapter={}",
            hex::encode(config.extended_pan_id),
            hex::encode(nib.extended_pan_id())
        );
        tracing::error!(
            "- Channel List: configured={:?}, adapter={:?}",
            channels_from_mask(config.channel_mask),
            channels_from_mask(nib.channel_list())
        );
        tracing::error!("Please update configuration to prevent further issues.");
        tracing::error!(
            "If you wish to re-commission your network, please remove the coordinator backup."
        );
        tracing::error!("Re-commissioning your network will require re-pairing of all devices!");
        bail!(
            "startup failed - configuration-adapter mismatch - see logs above for more information"
        );
    }
    tracing::debug!("(stage-4) adapter state does not match backup");
    if config_matches_backup {
        tracing::debug!("(stage-5) adapter backup matches configuration");
        return Ok(Strategy::RestoreBackup);
    }
    tracing::debug!("(stage-5) adapter backup does not match configuration");
    Ok(Strategy::Commission)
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
}

impl Manager<'_> {
    /// Moves indications already received out of the way, so a wait only sees new ones
    /// (herdsman registers its waiter before sending the request).
    fn drain(&mut self) -> Result<()> {
        while let Ok(event) = self.events.try_recv() {
            match event {
                ZnpEvent::Indication(i) => self.pending.push(i),
                ZnpEvent::Down(why) => bail!("adapter port down: {why}"),
            }
        }
        Ok(())
    }

    async fn wait_for(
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
    async fn reset(&mut self) -> Result<()> {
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
    async fn clear(&mut self) -> Result<()> {
        tracing::debug!("clearing adapter using startup option 3");
        nv::write(self.znp, item::STARTUP_OPTION, &[0x03]).await?;
        self.reset().await?;
        nv::write(self.znp, item::STARTUP_OPTION, &[0x00]).await
    }

    /// herdsman `beginStartup`: start as coordinator unless already running.
    async fn begin_startup(&mut self) -> Result<()> {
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

    /// herdsman `updateCommissioningNvItems`.
    async fn update_commissioning_nv(&mut self, options: &NetworkOptions) -> Result<()> {
        tracing::debug!("setting network commissioning parameters");
        let epid = reversed(options.extended_pan_id);
        nv::update(self.znp, item::STARTUP_OPTION, &[0x00]).await?;
        nv::update(self.znp, item::LOGICAL_TYPE, &[LOGICAL_TYPE_COORDINATOR]).await?;
        nv::update(self.znp, item::ZDO_DIRECT_CB, &[0x01]).await?;
        nv::update(
            self.znp,
            item::CHANLIST,
            &options.channel_mask.to_le_bytes(),
        )
        .await?;
        nv::update(self.znp, item::PANID, &options.pan_id.to_le_bytes()).await?;
        nv::update(self.znp, item::EXTENDED_PAN_ID, &epid).await?;
        nv::update(self.znp, item::APS_USE_EXT_PANID, &epid).await?;
        // networkKeyDistribute: false
        nv::update(self.znp, item::PRECFGKEYS_ENABLE, &[0x00]).await?;
        nv::update(self.znp, item::PRECFGKEY, &options.network_key).await
    }

    async fn write_configured_flag(&mut self) -> Result<()> {
        tracing::debug!("writing configuration flag to adapter NV memory");
        nv::write(self.znp, item::HAS_CONFIGURED_ZSTACK3, &[CONFIGURED]).await
    }

    /// herdsman `beginCommissioning`: forms a new network with BDB commissioning.
    async fn begin_commissioning(
        &mut self,
        options: &NetworkOptions,
        fail_on_collision: bool,
        write_configured: bool,
    ) -> Result<()> {
        if options.pan_id == 0xffff {
            bail!("network commissioning failed - cannot use pan id 65535");
        }
        nv::delete(self.znp, item::NIB).await?;
        self.clear().await?;
        self.update_commissioning_nv(options).await?;
        tracing::debug!("beginning network commissioning");
        self.znp
            .request_ok(Request::BdbSetChannel {
                primary: true,
                channel_mask: options.channel_mask,
            })
            .await
            .context("setting the primary channel")?;
        self.znp
            .request_ok(Request::BdbSetChannel {
                primary: false,
                channel_mask: 0,
            })
            .await
            .context("setting the secondary channel")?;
        self.drain()?;
        self.znp
            .request_ok(Request::BdbStartCommissioning {
                mode: commissioning::FORMATION,
            })
            .await
            .context("starting commissioning")?;
        self.wait_for("network formation", Duration::from_secs(100), |i| matches!(i, Indication::StateChange { state: state::ZB_COORD }))
            .await
            .context("network commissioning timed out - most likely network with the same panId or extendedPanId already exists nearby")?;

        // wait for the NIB to settle (takes a different time on different platforms)
        tracing::debug!("waiting for NIB to settle");
        let mut settled = false;
        for _ in 0..10 {
            tokio::time::sleep(NIB_SETTLE_DELAY).await;
            settled = match nv::read(self.znp, item::NIB)
                .await?
                .map(Nib::parse)
                .transpose()?
            {
                Some(nib) => nib.pan_id() != 0xffff && nib.logical_channel() != 0,
                // no NIB item (simulators): the running network tells the same
                None => {
                    let (pan, _, channel, _) = ext_nwk_info(self.znp).await?;
                    pan != 0xffff && channel != 0
                }
            };
            if settled {
                break;
            }
        }
        if !settled {
            bail!("network commissioning failed - timed out waiting for nib to settle");
        }
        let (pan, ..) = ext_nwk_info(self.znp).await?;
        if pan != options.pan_id && fail_on_collision {
            bail!(
                "network commissioning failed - panId collision detected (expected={}, actual={pan})",
                options.pan_id
            );
        }
        tracing::debug!("network commissioned");
        if write_configured {
            self.write_configured_flag().await?;
        }
        Ok(())
    }

    /// herdsman `beginRestore`: commission a random provisioning network, write the backup to
    /// NV, reset and start.
    async fn begin_restore(
        &mut self,
        backup: &CoordinatorBackup,
        config: &NetworkOptions,
    ) -> Result<()> {
        let provisioning = NetworkOptions {
            pan_id: rand::random_range(1..=65533),
            extended_pan_id: rand::random(),
            channel_mask: 1 << rand::random_range(11..=26u8),
            network_key: rand::random(),
            has_default_extended_pan_id: false,
        };
        tracing::debug!(
            "commissioning random provisioning network (pan id {})",
            provisioning.pan_id
        );
        self.begin_commissioning(&provisioning, false, false)
            .await?;
        self.restore_nv(backup).await?;
        self.update_commissioning_nv(config).await?;
        tracing::debug!("giving adapter some time to settle");
        tokio::time::sleep(Duration::from_secs(1)).await;
        self.reset().await?;
        self.begin_startup().await?;
        self.write_configured_flag().await
    }

    /// herdsman `AdapterBackup.restoreBackup` (network part; per-device link keys are not
    /// part of this program's backups).
    async fn restore_nv(&mut self, backup: &CoordinatorBackup) -> Result<()> {
        let channels = if backup.channel_mask.is_empty() {
            vec![backup.channel]
        } else {
            backup.channel_mask.clone()
        };
        if let Some(raw) = nv::read(self.znp, item::NIB).await? {
            let mut nib = Nib::parse(raw)?;
            nib.set_pan_id(backup.pan_id);
            nib.set_channel_list(mask_from_channels(&channels));
            nib.set_logical_channel(channels[0]);
            nib.set_extended_pan_id(backup.extended_pan_id);
            nib.set_security_level(backup.security_level);
            nib.set_nwk_update_id(backup.nwk_update_id);
            nv::write(self.znp, item::NIB, nib.raw()).await?;
        } else {
            tracing::warn!(
                "Adapter has no NIB, PAN id / channel / extended PAN id are not restored"
            );
        }
        let key = nv::key_descriptor(backup.network_key_sequence, backup.network_key);
        nv::update(self.znp, item::NWK_ACTIVE_KEY_INFO, &key).await?;
        nv::update(self.znp, item::NWK_ALTERN_KEY_INFO, &key).await?;
        if let StackBackup::Zstack {
            tclk_seed: Some(seed),
            ..
        } = &backup.stack
        {
            nv::write(self.znp, item::TCLK_SEED, seed).await?;
        }
        // frame counters: the network's entry first, the generic entry last
        let frame_counter = backup.network_key_frame_counter.saturating_add(2500);
        let table = sec_material_table(self.znp, self.product).await?;
        let capacity = table.len().max(1) as u16;
        for index in 0..capacity {
            let entry = if index == 0 {
                nv::sec_material(frame_counter, backup.extended_pan_id)
            } else if index == capacity - 1 {
                nv::sec_material(frame_counter, [0xff; 8])
            } else {
                vec![0; 12]
            };
            write_sec_material(self.znp, self.product, index, &entry).await?;
        }
        let mut ieee = backup.coordinator_ieee;
        ieee.reverse();
        nv::write(self.znp, item::EXTADDR, &ieee).await
    }

    /// Registers the coordinator endpoints (an already registered one is fine).
    async fn register_endpoints(&mut self) -> Result<()> {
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
                    tracing::debug!("registered endpoint '{endpoint}'")
                }
                Some(&STATUS_ALREADY_REGISTERED) => {
                    tracing::debug!("endpoint '{endpoint}' already registered")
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

    async fn read_key(&self, id: u16) -> Result<Option<[u8; 16]>> {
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

/// The network security material table (frame counters): extended table on Z-Stack 3.x.0,
/// legacy items on 3.0.x. `(index, raw entry)` of every existing entry.
async fn sec_material_table(znp: &Znp, product: u8) -> Result<Vec<(u16, Vec<u8>)>> {
    let mut out = vec![];
    if product == product::ZSTACK_3X0 {
        for sub in 0..=255u16 {
            match znp
                .nv_ex_read(nv::ex::SYSID_ZSTACK, nv::ex::NWK_SEC_MATERIAL_TABLE, sub)
                .await
            {
                Ok(Some(entry)) => out.push((sub, entry)),
                Ok(None) => break,
                Err(e) => return Err(e).context("reading the security material table"),
            }
        }
    } else {
        for i in 0..nv::LEGACY_SEC_MATERIAL_TABLE_SIZE {
            if let Some(entry) =
                nv::read(znp, item::LEGACY_NWK_SEC_MATERIAL_TABLE_START + i).await?
            {
                out.push((i, entry));
            }
        }
    }
    Ok(out)
}

async fn write_sec_material(znp: &Znp, product: u8, index: u16, entry: &[u8]) -> Result<()> {
    if product == product::ZSTACK_3X0 {
        znp.nv_ex_write(
            nv::ex::SYSID_ZSTACK,
            nv::ex::NWK_SEC_MATERIAL_TABLE,
            index,
            entry,
        )
        .await
        .context("writing the security material table")
    } else {
        nv::write(
            znp,
            item::LEGACY_NWK_SEC_MATERIAL_TABLE_START + index,
            entry,
        )
        .await
    }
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

/// herdsman `AdapterBackup.createBackup` (network part).
pub async fn create_backup(znp: &Znp, product: u8) -> Result<CoordinatorBackup> {
    let (ieee, _) = device_info(znp).await?;
    let (key_seq, network_key) = nv::read(znp, item::NWK_ACTIVE_KEY_INFO)
        .await?
        .as_deref()
        .and_then(nv::parse_key_descriptor)
        .context("Cannot backup - missing active key info")?;
    let (pan_id, extended_pan_id, channel, channel_mask, nwk_update_id, security_level) =
        match nv::read(znp, item::NIB)
            .await?
            .map(Nib::parse)
            .transpose()?
        {
            Some(nib) => (
                nib.pan_id(),
                nib.extended_pan_id(),
                nib.logical_channel(),
                channels_from_mask(nib.channel_list()),
                nib.nwk_update_id(),
                nib.security_level(),
            ),
            None => {
                // no NIB item (simulators): the running network
                let (pan, epid, channel, _) = ext_nwk_info(znp).await?;
                if pan == 0xffff {
                    bail!("Cannot backup - adapter not commissioned");
                }
                (pan, epid, channel, vec![channel], 0, 5)
            }
        };
    let tclk_seed = nv::read(znp, item::TCLK_SEED)
        .await?
        .and_then(|s| <[u8; 16]>::try_from(s.as_slice()).ok());
    let table = sec_material_table(znp, product).await?;
    let entries: Vec<(u32, [u8; 8])> = table
        .iter()
        .filter_map(|(_, e)| nv::parse_sec_material(e))
        .collect();
    let frame_counter = entries
        .iter()
        .find(|(_, epid)| *epid == extended_pan_id)
        .or_else(|| entries.iter().find(|(_, epid)| *epid == [0xff; 8]))
        .map_or(1250, |(fc, _)| *fc);
    Ok(CoordinatorBackup {
        pan_id,
        extended_pan_id,
        channel,
        channel_mask,
        nwk_update_id,
        security_level,
        network_key,
        network_key_sequence: key_seq,
        network_key_frame_counter: frame_counter,
        coordinator_ieee: ieee.to_be_bytes(),
        stack: StackBackup::Zstack {
            version: Some(product),
            tclk_seed,
        },
    })
}

#[cfg(test)]
mod tests {
    #[test]
    fn source_endpoint_follows_the_profile() {
        assert_eq!(source_endpoint(1, 0x0104).unwrap(), 1);
        assert_eq!(source_endpoint(1, 0xc001).unwrap(), 239, "Shelly");
        assert_eq!(source_endpoint(1, 0xa1e0).unwrap(), 242, "Green Power");
        assert!(source_endpoint(1, 0x1234).is_err());
    }

    use super::*;

    fn config() -> NetworkOptions {
        NetworkOptions {
            pan_id: 0x1a62,
            extended_pan_id: [1, 2, 3, 4, 5, 6, 7, 8],
            channel_mask: 1 << 11,
            network_key: [7; 16],
            has_default_extended_pan_id: false,
        }
    }

    fn nib(pan: u16, epid: [u8; 8], channel: u8) -> Nib {
        let mut n = Nib::parse(vec![0; 116]).unwrap();
        n.set_pan_id(pan);
        n.set_extended_pan_id(epid);
        n.set_channel_list(1 << channel);
        n.set_logical_channel(channel);
        n
    }

    fn adapter(pan: u16, key: [u8; 16]) -> AdapterState {
        AdapterState {
            configured: true,
            nib: Some(nib(pan, config().extended_pan_id, 11)),
            active_key: Some(key),
            alternate_key: Some(key),
        }
    }

    fn backup(pan: u16, key: [u8; 16]) -> CoordinatorBackup {
        CoordinatorBackup {
            pan_id: pan,
            extended_pan_id: config().extended_pan_id,
            channel: 11,
            channel_mask: vec![11],
            nwk_update_id: 0,
            security_level: 5,
            network_key: key,
            network_key_sequence: 0,
            network_key_frame_counter: 100,
            coordinator_ieee: [0; 8],
            stack: StackBackup::Zstack {
                version: Some(1),
                tclk_seed: None,
            },
        }
    }

    #[test]
    fn strategy_follows_herdsman() {
        let c = config();
        // matching adapter: resume (also with another channel, it is changed later)
        assert_eq!(
            determine_strategy(&c, &adapter(0x1a62, [7; 16]), None).unwrap(),
            Strategy::Startup
        );
        let mut other_channel = adapter(0x1a62, [7; 16]);
        other_channel.nib = Some(nib(0x1a62, c.extended_pan_id, 20));
        assert_eq!(
            determine_strategy(&c, &other_channel, None).unwrap(),
            Strategy::Startup
        );
        // reversed extended pan id (old herdsman releases) is accepted
        let mut rev = adapter(0x1a62, [7; 16]);
        rev.nib = Some(nib(0x1a62, reversed(c.extended_pan_id), 11));
        assert_eq!(
            determine_strategy(&c, &rev, None).unwrap(),
            Strategy::Startup
        );
        // not configured: restore when the backup matches the configuration, else commission
        let fresh = AdapterState::default();
        assert_eq!(
            determine_strategy(&c, &fresh, Some(&backup(0x1a62, [7; 16]))).unwrap(),
            Strategy::RestoreBackup
        );
        assert_eq!(
            determine_strategy(&c, &fresh, Some(&backup(0x1111, [7; 16]))).unwrap(),
            Strategy::Commission
        );
        assert_eq!(
            determine_strategy(&c, &fresh, None).unwrap(),
            Strategy::Commission
        );
        // configured with another network
        let other = adapter(0x4444, [9; 16]);
        assert_eq!(
            determine_strategy(&c, &other, None).unwrap(),
            Strategy::Commission
        );
        assert_eq!(
            determine_strategy(&c, &other, Some(&backup(0x1a62, [7; 16]))).unwrap(),
            Strategy::RestoreBackup
        );
        assert_eq!(
            determine_strategy(&c, &other, Some(&backup(0x5555, [1; 16]))).unwrap(),
            Strategy::Commission
        );
        // adapter matches the backup but not the configuration: refuse to destroy the network
        assert!(determine_strategy(&c, &other, Some(&backup(0x4444, [9; 16]))).is_err());
        // a backup on another channel does not match the configuration (channel lists compared)
        let mut b = backup(0x1a62, [7; 16]);
        b.channel_mask = vec![15];
        assert_eq!(
            determine_strategy(&c, &fresh, Some(&b)).unwrap(),
            Strategy::Commission
        );
    }
}
