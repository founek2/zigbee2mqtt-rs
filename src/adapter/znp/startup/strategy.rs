//! The startup strategy: resume, restore from the backup or commission ([`determine_strategy`]).

use anyhow::{Result, bail};

use super::nv::Nib;
use crate::adapter::backup::{CoordinatorBackup, channels_from_mask, mask_from_channels};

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

pub(super) fn reversed(v: [u8; 8]) -> [u8; 8] {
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::adapter::backup::StackBackup;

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
            devices: vec![],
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
