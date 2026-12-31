//! herdsman Z-Stack `AdapterBackup.getStoredBackup`: `coordinator_backup.json` in the open
//! coordinator backup format, or in the format of zigbee-herdsman before 0.14 (`adapterType`,
//! the adapter's NV items), converted as `BackupUtils.fromLegacyBackup` does.

use std::path::Path;

use anyhow::{Context, Result, bail};
use serde_json::Value as Json;

use super::super::nv::{self, Nib};
use crate::backup::{
    BackupFamily, CoordinatorBackup, StackBackup, channels_from_mask, read_backup,
};
use protocol::js;

/// The stored backup, `None` when there is none.
pub(super) fn load_backup(path: &Path) -> Result<Option<CoordinatorBackup>> {
    let Some(json) = read_backup(path)? else {
        return Ok(None);
    };
    if json.get("adapterType").is_some() {
        return from_legacy(&json).map(Some);
    }
    CoordinatorBackup::unified(&json, BackupFamily::Zstack).map(Some)
}

/// herdsman `fromLegacyBackup`: the network of the NV items, without devices.
fn from_legacy(json: &Json) -> Result<CoordinatorBackup> {
    let data = &json["data"];
    let present = |name: &str| js::truthy(&data[name]);
    for (names, what) in [
        (&["ZCD_NV_NIB"][..], "NIB"),
        (&["ZCD_NV_NWK_ACTIVE_KEY_INFO"], "active key info"),
        (
            &["ZCD_NV_PRECFGKEY_ENABLE"],
            "pre-configured key enable attribute",
        ),
        (
            &[
                "ZCD_NV_EX_NWK_SEC_MATERIAL_TABLE",
                "ZCD_NV_LEGACY_NWK_SEC_MATERIAL_TABLE_START",
            ],
            "network security material table",
        ),
        (&["ZCD_NV_EXTADDR"], "adapter IEEE address NV entry"),
    ] {
        if !names.iter().any(|n| present(n)) {
            bail!("Backup corrupted - missing {what}");
        }
    }
    let value = |name: &str| -> Result<Vec<u8>> {
        serde_json::from_value(data[name]["value"].clone())
            .with_context(|| format!("Backup corrupted - invalid {name}"))
    };
    let mut coordinator_ieee: [u8; 8] = value("ZCD_NV_EXTADDR")?
        .get(..8)
        .and_then(|b| b.try_into().ok())
        .context("Backup corrupted - invalid ZCD_NV_EXTADDR")?;
    coordinator_ieee.reverse();
    let nib = Nib::parse(value("ZCD_NV_NIB")?)?;
    let (network_key_sequence, network_key) =
        nv::parse_key_descriptor(&value("ZCD_NV_NWK_ACTIVE_KEY_INFO")?)
            .context("Backup corrupted - invalid ZCD_NV_NWK_ACTIVE_KEY_INFO")?;
    let material = if present("ZCD_NV_EX_NWK_SEC_MATERIAL_TABLE") {
        "ZCD_NV_EX_NWK_SEC_MATERIAL_TABLE"
    } else {
        "ZCD_NV_LEGACY_NWK_SEC_MATERIAL_TABLE_START"
    };
    let (network_key_frame_counter, _) = nv::parse_sec_material(&value(material)?)
        .with_context(|| format!("Backup corrupted - invalid {material}"))?;
    Ok(CoordinatorBackup {
        pan_id: nib.pan_id(),
        extended_pan_id: nib.extended_pan_id(),
        channel: nib.logical_channel(),
        channel_mask: channels_from_mask(nib.channel_list()),
        nwk_update_id: nib.nwk_update_id(),
        security_level: nib.security_level(),
        network_key,
        network_key_sequence,
        network_key_frame_counter,
        coordinator_ieee,
        stack: StackBackup::Zstack {
            version: None,
            tclk_seed: None,
        },
        devices: vec![],
    })
}

#[cfg(test)]
mod tests;
