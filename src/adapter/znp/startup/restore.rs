//! Restore of the network from `coordinator_backup.json`, and the backup itself.

use std::time::Duration;

use anyhow::{Context, Result, bail};
use zigbee_znp::client::Znp;
use zigbee_znp::ids::product;

use super::nv::{self, Nib, item};
use crate::adapter::backup::{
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

    /// herdsman `AdapterBackup.restoreBackup` (network part; per-device link keys are not
    /// part of this program's backups).
    pub(super) async fn restore_nv(&mut self, backup: &CoordinatorBackup) -> Result<()> {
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
        let mut ieee = backup.coordinator_ieee;
        ieee.reverse();
        nv::write(self.znp, item::EXTADDR, &ieee).await
    }
}

/// The network security material table (frame counters): extended table on Z-Stack 3.x.0,
/// legacy items on 3.0.x. `(index, raw entry)` of every existing entry.
pub(super) async fn sec_material_table(znp: &Znp, product: u8) -> Result<Vec<(u16, Vec<u8>)>> {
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

/// herdsman `createBackup` `devices`: the address manager entries of associated or secured
/// devices (extended table on Z-Stack 3.x.0, one item otherwise).
async fn address_manager_devices(znp: &Znp, product: u8) -> Result<Vec<BackupDevice>> {
    let alignment = match nv::read(znp, item::NIB).await? {
        Some(raw) => Nib::parse(raw)?.alignment(),
        None => nv::Alignment::Unaligned,
    };
    let mut entries: Vec<Vec<u8>> = vec![];
    if product == product::ZSTACK_3X0 {
        for sub in 0..=u16::MAX {
            match znp
                .nv_ex_read(nv::ex::SYSID_ZSTACK, nv::ex::ADDRMGR, sub)
                .await
            {
                Ok(Some(entry)) => entries.push(entry),
                Ok(None) => break,
                Err(e) => return Err(e).context("reading the address manager table"),
            }
        }
    } else if let Some(table) = nv::read(znp, item::ADDRMGR).await? {
        entries.extend(
            table
                .chunks_exact(nv::addr_mgr_entry_len(alignment))
                .map(<[u8]>::to_vec),
        );
    }
    Ok(entries
        .iter()
        .filter_map(|e| nv::parse_addr_mgr_entry(e, alignment))
        .filter(|(user, _, _)| user & (nv::ADDRMGR_USER_ASSOC | nv::ADDRMGR_USER_SECURITY) != 0)
        .map(|(user, nwk, ieee)| BackupDevice {
            ieee,
            nwk: Some(nwk),
            is_child: user & nv::ADDRMGR_USER_ASSOC != 0,
        })
        .collect())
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
        devices: address_manager_devices(znp, product).await?,
    })
}
