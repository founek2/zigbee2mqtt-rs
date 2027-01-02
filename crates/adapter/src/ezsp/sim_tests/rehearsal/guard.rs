//! Fail closed before commissioning, restoring, changing channels or setting policies.
//! Only a coordinator that can prove its current state may resume.
use crate::backup::{BackupFamily, read_backup};
use crate::{CoordinatorBackup, NetworkConfig, StackBackup};
use anyhow::{Context, Result, ensure};
use std::path::Path;

pub(super) struct Guard {
    saved: CoordinatorBackup,
    pub(super) ieee: u64,
}

impl Guard {
    pub(super) fn load(path: &Path, ieee: u64, config: &NetworkConfig) -> Result<Self> {
        let raw = read_backup(path)
            .ok()
            .flatten()
            .context("migration requires a readable backup")?;
        let family = BackupFamily::Ember;
        let saved = CoordinatorBackup::unified(&raw, family)
            .ok()
            .context("invalid migration backup")?;
        ensure!(
            raw["devices"]
                .as_array()
                .is_some_and(|v| v.len() == saved.devices.len())
                && raw["security_level"].as_u64() == Some(5)
                && raw["nwk_update_id"].is_u64()
                && raw["metadata"]["version"] == 1
                && raw["stack_specific"]
                    .as_object()
                    .is_some_and(|o| o.len() == 1),
            "incomplete migration backup"
        );
        ensure!(
            matches!(&saved.stack, StackBackup::Ezsp { version: 14, .. }),
            "expected EZSP 14 backup"
        );
        let id = u64::from_le_bytes(saved.coordinator_ieee);
        ensure!(
            id == ieee
                && id != 0
                && id != u64::MAX
                && saved.matches(config)
                && (11..=26).contains(&saved.channel)
                && saved.channel_mask.contains(&saved.channel)
                && saved.pan_id != u16::MAX
                && saved.extended_pan_id != [0; 8]
                && saved.network_key_frame_counter != u32::MAX,
            "migration identity mismatch"
        );
        Ok(Self { saved, ieee })
    }

    pub(super) fn matches(&self, config: &NetworkConfig) -> bool {
        self.saved.matches(config)
    }

    pub(super) fn verify_ember(&self, live: &CoordinatorBackup) -> Result<()> {
        ensure!(
            live.channel_mask == self.saved.channel_mask,
            "Ember channel mask mismatch"
        );
        self.verify(live)
    }

    pub(super) fn verify(&self, live: &CoordinatorBackup) -> Result<()> {
        let b = &self.saved;
        ensure!(
            b.coordinator_ieee == live.coordinator_ieee
                && b.stack == live.stack
                && b.channel == live.channel
                && live.channel_mask.contains(&live.channel)
                && b.pan_id == live.pan_id
                && b.extended_pan_id == live.extended_pan_id
                && b.security_level == live.security_level
                && b.nwk_update_id == live.nwk_update_id
                && b.network_key == live.network_key
                && b.network_key_sequence == live.network_key_sequence
                && b.devices.len() == live.devices.len()
                && live.network_key_frame_counter >= b.network_key_frame_counter
                && live.network_key_frame_counter != u32::MAX,
            "live radio does not match migration backup"
        );
        ensure!(
            b.devices.is_empty(),
            "cannot verify populated Ember key table"
        );
        Ok(())
    }
}
