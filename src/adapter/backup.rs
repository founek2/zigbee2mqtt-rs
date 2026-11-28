//! `coordinator_backup.json` in the "zigpy/open-coordinator-backup" format, as written by
//! zigbee-herdsman's ember adapter (so zigbee2mqtt and this program can share it).
//!
//! Byte order follows herdsman: `extended_pan_id` and `coordinator_ieee` are the hex of the
//! little endian wire bytes.

use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};
use serde_json::Value as Json;

/// herdsman ignores backups made by older EZSP versions.
const OLDEST_SUPPORTED_EZSP_VERSION: u64 = 12;

/// Network state needed to restore (re-form) the network on an adapter.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CoordinatorBackup {
    pub ezsp_version: u8,
    pub pan_id: u16,
    /// Wire order, same as `advanced.ext_pan_id` in configuration.yaml.
    pub extended_pan_id: [u8; 8],
    pub channel: u8,
    pub channel_mask: Vec<u8>,
    pub nwk_update_id: u8,
    pub network_key: [u8; 16],
    pub network_key_sequence: u8,
    pub network_key_frame_counter: u32,
    pub hashed_tclk: [u8; 16],
    /// Wire order (little endian).
    pub coordinator_ieee: [u8; 8],
}

#[derive(Serialize, Deserialize)]
struct NetworkKey {
    key: String,
    sequence_number: u8,
    frame_counter: u32,
}

#[derive(Serialize, Deserialize)]
struct Unified {
    metadata: Json,
    stack_specific: Json,
    coordinator_ieee: String,
    pan_id: String,
    extended_pan_id: String,
    nwk_update_id: u8,
    security_level: u8,
    channel: u8,
    channel_mask: Vec<u8>,
    network_key: NetworkKey,
    devices: Vec<Json>,
}

fn unhex<const N: usize>(s: &str, what: &str) -> Result<[u8; N]> {
    let v = hex::decode(s).with_context(|| format!("invalid hex in {what}"))?;
    v.try_into()
        .map_err(|_| anyhow::anyhow!("{what} must be {N} bytes"))
}

/// All 802.15.4 channels a mask covers (herdsman `uint32MaskToChannels`).
pub fn channels_from_mask(mask: u32) -> Vec<u8> {
    (11..=26).filter(|c| mask & (1 << c) != 0).collect()
}

impl CoordinatorBackup {
    /// Reads a stored backup. `Ok(None)` when there is none (or it is from an unsupported EZSP version,
    /// in which case it is renamed to `.old` like herdsman does).
    pub fn load(path: &Path) -> Result<Option<Self>> {
        let Ok(text) = std::fs::read_to_string(path) else {
            return Ok(None);
        };
        let json: Json =
            serde_json::from_str(&text).with_context(|| format!("parsing {}", path.display()))?;
        let meta = &json["metadata"];
        if meta["format"] != "zigpy/open-coordinator-backup" {
            bail!("{}: unknown backup format", path.display());
        }
        if meta["version"] != 1 {
            bail!(
                "{}: unsupported open coordinator backup version {}",
                path.display(),
                meta["version"]
            );
        }
        let Some(ezsp_version) = meta["internal"]["ezspVersion"]
            .as_u64()
            .filter(|_| json["stack_specific"].get("ezsp").is_some())
        else {
            bail!("{}: backup is not for an EmberZNet stack", path.display());
        };
        if ezsp_version < OLDEST_SUPPORTED_EZSP_VERSION {
            let old = path.with_extension("json.old");
            std::fs::rename(path, &old)?;
            tracing::warn!(
                "Backup is from an unsupported EZSP version, renamed to {}",
                old.display()
            );
            return Ok(None);
        }
        let u: Unified = serde_json::from_value(json.clone())
            .with_context(|| format!("invalid backup {}", path.display()))?;
        let tclk = json["stack_specific"]["ezsp"]["hashed_tclk"]
            .as_str()
            .unwrap_or_default();
        Ok(Some(Self {
            ezsp_version: u8::try_from(ezsp_version)?,
            pan_id: u16::from_str_radix(&u.pan_id, 16).context("invalid pan_id")?,
            extended_pan_id: unhex(&u.extended_pan_id, "extended_pan_id")?,
            channel: u.channel,
            channel_mask: u.channel_mask,
            nwk_update_id: u.nwk_update_id,
            network_key: unhex(&u.network_key.key, "network_key")?,
            network_key_sequence: u.network_key.sequence_number,
            network_key_frame_counter: u.network_key.frame_counter,
            hashed_tclk: unhex(tclk, "hashed_tclk")?,
            coordinator_ieee: unhex(&u.coordinator_ieee, "coordinator_ieee")?,
        }))
    }

    pub fn save(&self, path: &Path) -> Result<()> {
        let u = Unified {
            metadata: serde_json::json!({
                "format": "zigpy/open-coordinator-backup",
                "version": 1,
                "source": format!("zigbee2mqtt-rs@{}", env!("CARGO_PKG_VERSION")),
                "internal": { "date": chrono::Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Millis, true), "ezspVersion": self.ezsp_version },
            }),
            stack_specific: serde_json::json!({ "ezsp": { "hashed_tclk": hex::encode(self.hashed_tclk) } }),
            coordinator_ieee: hex::encode(self.coordinator_ieee),
            pan_id: format!("{:x}", self.pan_id),
            extended_pan_id: hex::encode(self.extended_pan_id),
            nwk_update_id: self.nwk_update_id,
            security_level: 5,
            channel: self.channel,
            channel_mask: self.channel_mask.clone(),
            network_key: NetworkKey {
                key: hex::encode(self.network_key),
                sequence_number: self.network_key_sequence,
                frame_counter: self.network_key_frame_counter,
            },
            devices: vec![],
        };
        let tmp = path.with_extension("json.tmp");
        std::fs::write(&tmp, serde_json::to_string_pretty(&u)?)?;
        std::fs::rename(&tmp, path)?;
        Ok(())
    }

    /// herdsman: the backup is used for restoring only if it matches the configuration.
    pub fn matches(&self, network: &crate::config::NetworkSettings) -> bool {
        self.pan_id == network.pan_id
            && self.extended_pan_id == network.ext_pan_id
            && network.channel == self.channel
            && self.network_key == network.network_key
    }
}

/// Path of the coordinator backup (zigbee2mqtt `coordinator_backup.json`).
pub fn backup_path(data_dir: &Path) -> PathBuf {
    data_dir.join("coordinator_backup.json")
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Shape of a backup written by zigbee-herdsman's ember adapter.
    const HERDSMAN: &str = r#"{
      "metadata": {"format": "zigpy/open-coordinator-backup", "version": 1, "source": "zigbee-herdsman@11.2.0",
                   "internal": {"date": "2026-11-01T10:00:00.000Z", "ezspVersion": 13}},
      "stack_specific": {"ezsp": {"hashed_tclk": "00112233445566778899aabbccddeeff"}},
      "coordinator_ieee": "efcdab8967452301",
      "pan_id": "1a62",
      "extended_pan_id": "dddddddddddddddd",
      "nwk_update_id": 0,
      "security_level": 5,
      "channel": 11,
      "channel_mask": [11],
      "network_key": {"key": "01030507090b0d0f00020406080a0c0d", "sequence_number": 0, "frame_counter": 12345},
      "devices": []
    }"#;

    #[test]
    fn reads_herdsman_backup_and_roundtrips() {
        let dir = std::env::temp_dir().join(format!("z2m-rs-backup-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("coordinator_backup.json");
        std::fs::write(&path, HERDSMAN).unwrap();
        let b = CoordinatorBackup::load(&path).unwrap().unwrap();
        assert_eq!(b.pan_id, 0x1a62);
        assert_eq!(b.extended_pan_id, [0xdd; 8]);
        assert_eq!(b.network_key_frame_counter, 12345);
        assert_eq!(b.coordinator_ieee[0], 0xef);
        let network = crate::config::NetworkSettings {
            pan_id: 0x1a62,
            ext_pan_id: [0xdd; 8],
            network_key: [1, 3, 5, 7, 9, 11, 13, 15, 0, 2, 4, 6, 8, 10, 12, 13],
            channel: 11,
        };
        assert!(b.matches(&network));
        assert!(!b.matches(&crate::config::NetworkSettings {
            channel: 15,
            ..network.clone()
        }));

        b.save(&path).unwrap();
        assert_eq!(CoordinatorBackup::load(&path).unwrap().unwrap(), b);
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn channel_mask() {
        assert_eq!(
            channels_from_mask(0x07fff800),
            (11..=26).collect::<Vec<_>>()
        );
        assert_eq!(channels_from_mask(1 << 15), vec![15]);
    }
}
