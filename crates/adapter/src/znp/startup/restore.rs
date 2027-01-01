//! Restore of the network from `coordinator_backup.json`, and the backup itself.

use std::path::{Path, PathBuf};
use std::time::Duration;

use anyhow::{Context, Result};
use protocol::types::Ieee;
use zigbee_znp::client::Znp;
use zigbee_znp::ids::product;

use super::nv::{self, Nib, item};
use super::tables::{DeviceTables, ex_table, legacy_table};
use crate::backup::{
    BackupDevice, CoordinatorBackup, StackBackup, channels_from_mask, mask_from_channels,
};

use super::*;

impl Manager<'_> {
    /// herdsman `beginRestore`: commission a random provisioning network, write the backup to
    /// NV, reset and start.
    pub(super) async fn begin_restore(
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

    /// herdsman `AdapterBackup.restoreBackup`: the network, then the devices and their link
    /// keys in tables as large as the adapter's.
    pub(super) async fn restore_nv(&mut self, backup: &CoordinatorBackup) -> Result<()> {
        let channels = if backup.channel_mask.is_empty() {
            vec![backup.channel]
        } else {
            backup.channel_mask.clone()
        };
        let raw = nv::read(self.znp, item::NIB)
            .await?
            .context("Cannot restore - missing NIB")?;
        let mut nib = Nib::parse(raw)?;
        let alignment = nib.alignment();
        let current = DeviceTables::read(self.znp, self.product, alignment).await?;
        let seed = match &backup.stack {
            StackBackup::Zstack { tclk_seed, .. } => tclk_seed.as_ref(),
            _ => None,
        };
        let tables = DeviceTables::restored(&current, &backup.devices, seed, self.product)?;
        nib.set_pan_id(backup.pan_id);
        nib.set_channel_list(mask_from_channels(&channels));
        nib.set_logical_channel(channels[0]);
        nib.set_extended_pan_id(backup.extended_pan_id);
        nib.set_security_level(backup.security_level);
        nib.set_nwk_update_id(backup.nwk_update_id);
        nv::write(self.znp, item::NIB, nib.raw()).await?;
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
        let capacity = u16::try_from(table.len().max(1)).unwrap_or(u16::MAX);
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
        tables.write(self.znp, self.product, alignment).await?;
        let mut ieee = backup.coordinator_ieee;
        ieee.reverse();
        nv::write(self.znp, item::EXTADDR, &ieee).await
    }
}

/// The network security material table (frame counters): extended table on Z-Stack 3.x.0,
/// legacy items on 3.0.x. `(index, raw entry)` of every existing entry.
pub(super) async fn sec_material_table(znp: &Znp, product: u8) -> Result<Vec<(u16, Vec<u8>)>> {
    let entries = if product == product::ZSTACK_3X0 {
        ex_table(znp, nv::ex::NWK_SEC_MATERIAL_TABLE, "security material").await?
    } else {
        let start = item::LEGACY_NWK_SEC_MATERIAL_TABLE_START;
        legacy_table(znp, start, nv::LEGACY_SEC_MATERIAL_TABLE_SIZE).await?
    };
    Ok((0..=u16::MAX).zip(entries).collect())
}

pub(super) async fn write_sec_material(
    znp: &Znp,
    product: u8,
    index: u16,
    entry: &[u8],
) -> Result<()> {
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

/// herdsman `AdapterBackup.createBackup`. `in_database` are the devices of `database.db`: a
/// device with a link key that the old backup at `backup_path` has and the adapter lost (a
/// Z-Stack bug) is kept.
pub async fn create_backup(
    znp: &Znp,
    product: u8,
    in_database: &[Ieee],
    backup_path: &Path,
) -> Result<CoordinatorBackup> {
    let ieee = device_info(znp).await?.ieee;
    let (key_seq, network_key) = nv::read(znp, item::NWK_ACTIVE_KEY_INFO)
        .await?
        .as_deref()
        .and_then(nv::parse_key_descriptor)
        .context("Cannot backup - missing active key info")?;
    let nib = nv::read(znp, item::NIB)
        .await?
        .map(Nib::parse)
        .transpose()?
        .context("Cannot backup - adapter not commissioned")?;
    let extended_pan_id = nib.extended_pan_id();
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
    let tables = DeviceTables::read(znp, product, nib.alignment()).await?;
    let mut devices = tables.devices(product, tclk_seed.as_ref());
    match old_backup(backup_path.to_path_buf()).await {
        Ok(old) => carry_over(&mut devices, &old.devices, in_database),
        Err(e) => {
            tracing::debug!("Failed to read old backup, not checking for missing routers: {e:#}");
        }
    }
    Ok(CoordinatorBackup {
        pan_id: nib.pan_id(),
        extended_pan_id,
        channel: nib.logical_channel(),
        channel_mask: channels_from_mask(nib.channel_list()),
        nwk_update_id: nib.nwk_update_id(),
        security_level: nib.security_level(),
        network_key,
        network_key_sequence: key_seq,
        network_key_frame_counter: frame_counter,
        coordinator_ieee: ieee.to_be_bytes(),
        stack: StackBackup::Zstack {
            version: Some(product),
            tclk_seed,
        },
        devices,
    })
}

/// herdsman `getStoredBackup` for the check of [`create_backup`]: an error without a backup.
async fn old_backup(path: PathBuf) -> Result<CoordinatorBackup> {
    let old = tokio::task::spawn_blocking(move || stored::load_backup(&path)).await?;
    old?.context("Old backup doesn't exist")
}

/// herdsman `createBackup`: the devices of the `old` backup that have a link key, are in the
/// database and are missing from `devices` are added back.
fn carry_over(devices: &mut Vec<BackupDevice>, old: &[BackupDevice], in_database: &[Ieee]) {
    let missing: Vec<BackupDevice> = old
        .iter()
        .filter(|d| d.link_key.is_some() && in_database.contains(&d.ieee_addr()))
        .filter(|d| !devices.iter().any(|n| n.ieee == d.ieee))
        .cloned()
        .collect();
    let list: Vec<String> = missing.iter().map(|d| d.ieee_addr().to_string()).collect();
    tracing::debug!(
        "Following devices with link key are missing from new backup but present in old backup and database, adding them back: {}",
        list.join(", ")
    );
    devices.extend(missing);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::backup::LinkKey;

    /// herdsman `createBackup`: only a device with a link key that is in the database comes
    /// back from the old backup, once.
    #[test]
    fn devices_with_a_link_key_are_kept_from_the_old_backup() {
        let device = |last: u8, key: bool| BackupDevice {
            ieee: [0x00, 0x12, 0x4b, 0, 0, 0, 0, last],
            nwk: None,
            is_child: false,
            link_key: key.then_some(LinkKey {
                key: [last; 16],
                rx_counter: 0,
                tx_counter: 0,
            }),
        };
        let mut devices = vec![device(1, true)];
        let old = [
            device(1, true),
            device(2, true),
            device(3, false),
            device(4, true),
        ];
        let in_database: Vec<Ieee> = [1, 2, 3].map(|l| device(l, false).ieee_addr()).to_vec();
        carry_over(&mut devices, &old, &in_database);
        assert_eq!(devices, [device(1, true), device(2, true)]);
    }
}
