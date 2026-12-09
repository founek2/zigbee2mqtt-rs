//! `coordinator_backup.json` in the "zigpy/open-coordinator-backup" format, as written by
//! zigbee-herdsman's adapters (so zigbee2mqtt and this program can share it).
//!
//! The network part is common; `stack_specific` / `metadata.internal` carry what one stack needs
//! to restore: `ezsp.hashed_tclk` + `ezspVersion` (EmberZNet), `zstack.tclk_seed` + `znpVersion`
//! (Z-Stack). Byte order follows herdsman: `extended_pan_id` is in configuration order,
//! `coordinator_ieee` as the adapter wrote it (EmberZNet: little endian wire bytes, Z-Stack: big
//! endian).

use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};
use serde_json::Value as Json;

use model::util::FileWrite;
use protocol::types::Ieee;

/// herdsman's ember adapter ignores backups made by older EZSP versions.
const OLDEST_SUPPORTED_EZSP_VERSION: u8 = 12;

/// What only one coordinator stack needs to restore its network.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StackBackup {
    /// EmberZNet: EZSP protocol version and the hashed trust center link key.
    Ezsp { version: u8, hashed_tclk: [u8; 16] },
    /// Z-Stack: product (`znpVersion`) and the trust center link key seed.
    Zstack {
        version: Option<u8>,
        tclk_seed: Option<[u8; 16]>,
    },
    /// Written by another stack.
    Other,
}

/// Network state needed to restore (re-form) the network on an adapter.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CoordinatorBackup {
    pub pan_id: u16,
    /// Same order as `advanced.ext_pan_id` in configuration.yaml.
    pub extended_pan_id: [u8; 8],
    pub channel: u8,
    pub channel_mask: Vec<u8>,
    pub nwk_update_id: u8,
    pub security_level: u8,
    pub network_key: [u8; 16],
    pub network_key_sequence: u8,
    pub network_key_frame_counter: u32,
    /// As the adapter wrote it (see the module documentation).
    pub coordinator_ieee: [u8; 8],
    pub stack: StackBackup,
    /// The devices the coordinator knows (herdsman `backup.devices`, without link keys): the
    /// Z-Stack address manager table; empty for EmberZNet, like herdsman (app key requests off).
    pub devices: Vec<BackupDevice>,
}

/// A device of a coordinator backup.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BackupDevice {
    /// Big-endian (as written in the backup)
    pub ieee: [u8; 8],
    pub nwk: Option<u16>,
    pub is_child: bool,
}

impl BackupDevice {
    /// The IEEE address as zigbee2mqtt writes it (`0x...`)
    pub fn ieee_addr(&self) -> Ieee {
        Ieee(u64::from_be_bytes(self.ieee))
    }

    /// herdsman `toUnifiedBackup` device entry
    fn unified(&self) -> Json {
        serde_json::json!({
            "nwk_address": self.nwk.map(|n| format!("{n:x}")),
            "ieee_address": hex::encode(self.ieee),
            "is_child": self.is_child,
        })
    }

    /// herdsman `fromUnifiedBackup` device entry (link keys are not kept)
    fn from_unified(d: &Json) -> Option<Self> {
        Some(Self {
            ieee: hex::decode(d["ieee_address"].as_str()?)
                .ok()?
                .try_into()
                .ok()?,
            nwk: d["nwk_address"]
                .as_str()
                .and_then(|n| u16::from_str_radix(n, 16).ok()),
            is_child: d["is_child"].as_bool().unwrap_or(true),
        })
    }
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
    #[serde(default = "default_security_level")]
    security_level: u8,
    channel: u8,
    channel_mask: Vec<u8>,
    network_key: NetworkKey,
    #[serde(default)]
    devices: Vec<Json>,
}

fn default_security_level() -> u8 {
    5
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

/// The channel mask of a channel list (herdsman `packChannelList`).
pub fn mask_from_channels(channels: &[u8]) -> u32 {
    channels
        .iter()
        .filter(|c| (11..=26).contains(*c))
        .fold(0, |m, c| m | (1 << c))
}

impl CoordinatorBackup {
    /// Reads a stored backup of any stack (herdsman `fromUnifiedBackup`). `Ok(None)` when there
    /// is none.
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
        let u: Unified = serde_json::from_value(json.clone())
            .with_context(|| format!("invalid backup {}", path.display()))?;
        let internal = &meta["internal"];
        let specific = &json["stack_specific"];
        let stack = if let Some(ezsp) = specific.get("ezsp") {
            StackBackup::Ezsp {
                version: internal["ezspVersion"]
                    .as_u64()
                    .map_or(0, |v| v.min(255) as u8),
                hashed_tclk: unhex(
                    ezsp["hashed_tclk"].as_str().unwrap_or_default(),
                    "hashed_tclk",
                )?,
            }
        } else if let Some(zstack) = specific.get("zstack") {
            StackBackup::Zstack {
                version: internal["znpVersion"].as_u64().map(|v| v.min(255) as u8),
                tclk_seed: zstack["tclk_seed"]
                    .as_str()
                    .map(|s| unhex(s, "tclk_seed"))
                    .transpose()?,
            }
        } else {
            StackBackup::Other
        };
        Ok(Some(Self {
            pan_id: u16::from_str_radix(&u.pan_id, 16).context("invalid pan_id")?,
            extended_pan_id: unhex(&u.extended_pan_id, "extended_pan_id")?,
            channel: u.channel,
            channel_mask: u.channel_mask,
            nwk_update_id: u.nwk_update_id,
            security_level: u.security_level,
            network_key: unhex(&u.network_key.key, "network_key")?,
            network_key_sequence: u.network_key.sequence_number,
            network_key_frame_counter: u.network_key.frame_counter,
            coordinator_ieee: unhex(&u.coordinator_ieee, "coordinator_ieee")?,
            stack,
            devices: u
                .devices
                .iter()
                .filter_map(BackupDevice::from_unified)
                .collect(),
        }))
    }

    /// herdsman ember `getStoredBackup`: only EmberZNet backups of EZSP 12+, with their hashed
    /// trust center link key; an older one is renamed to `.old`.
    pub fn load_ezsp(path: &Path) -> Result<Option<(Self, [u8; 16])>> {
        let Some(backup) = Self::load(path)? else {
            return Ok(None);
        };
        match backup.stack {
            StackBackup::Ezsp {
                version,
                hashed_tclk,
            } if version >= OLDEST_SUPPORTED_EZSP_VERSION => Ok(Some((backup, hashed_tclk))),
            StackBackup::Ezsp { .. } => {
                let old = path.with_extension("json.old");
                std::fs::rename(path, &old)?;
                tracing::warn!(
                    "Backup is from an unsupported EZSP version, renamed to {}",
                    old.display()
                );
                Ok(None)
            }
            _ => {
                tracing::warn!("Current backup file is not for EmberZNet stack, ignoring it");
                Ok(None)
            }
        }
    }

    /// The backup as the `coordinator_backup.json` file at `path`.
    pub fn file(&self, path: &Path) -> Result<FileWrite> {
        let date = chrono::Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Millis, true);
        let (internal, specific) = match &self.stack {
            StackBackup::Ezsp {
                version,
                hashed_tclk,
            } => (
                serde_json::json!({ "date": date, "ezspVersion": version }),
                serde_json::json!({ "ezsp": { "hashed_tclk": hex::encode(hashed_tclk) } }),
            ),
            StackBackup::Zstack { version, tclk_seed } => (
                serde_json::json!({ "date": date, "znpVersion": version }),
                serde_json::json!({ "zstack": { "tclk_seed": tclk_seed.map(hex::encode) } }),
            ),
            StackBackup::Other => (serde_json::json!({ "date": date }), serde_json::json!({})),
        };
        let u = Unified {
            metadata: serde_json::json!({
                "format": "zigpy/open-coordinator-backup",
                "version": 1,
                "source": format!("zigbee2mqtt-rs@{}", env!("CARGO_PKG_VERSION")),
                "internal": internal,
            }),
            stack_specific: specific,
            coordinator_ieee: hex::encode(self.coordinator_ieee),
            pan_id: format!("{:x}", self.pan_id),
            extended_pan_id: hex::encode(self.extended_pan_id),
            nwk_update_id: self.nwk_update_id,
            security_level: self.security_level,
            channel: self.channel,
            channel_mask: self.channel_mask.clone(),
            network_key: NetworkKey {
                key: hex::encode(self.network_key),
                sequence_number: self.network_key_sequence,
                frame_counter: self.network_key_frame_counter,
            },
            devices: self.devices.iter().map(BackupDevice::unified).collect(),
        };
        Ok(FileWrite::new(
            path.to_path_buf(),
            serde_json::to_string_pretty(&u)?,
        ))
    }

    /// herdsman ember: the backup is used for restoring only if it matches the configuration.
    pub fn matches(&self, network: &crate::adapter::NetworkConfig) -> bool {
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
        let (b, hashed_tclk) = CoordinatorBackup::load_ezsp(&path).unwrap().unwrap();
        assert_eq!(hashed_tclk[..2], [0x00, 0x11]);
        assert_eq!(
            b.stack,
            StackBackup::Ezsp {
                version: 13,
                hashed_tclk: [
                    0x00, 0x11, 0x22, 0x33, 0x44, 0x55, 0x66, 0x77, 0x88, 0x99, 0xaa, 0xbb, 0xcc,
                    0xdd, 0xee, 0xff
                ]
            }
        );
        assert_eq!(b.pan_id, 0x1a62);
        assert_eq!(b.extended_pan_id, [0xdd; 8]);
        assert_eq!(b.network_key_frame_counter, 12345);
        assert_eq!(b.coordinator_ieee[0], 0xef);
        let network = crate::adapter::NetworkConfig {
            pan_id: 0x1a62,
            ext_pan_id: [0xdd; 8],
            network_key: [1, 3, 5, 7, 9, 11, 13, 15, 0, 2, 4, 6, 8, 10, 12, 13],
            channel: 11,
        };
        assert!(b.matches(&network));
        assert!(!b.matches(&crate::adapter::NetworkConfig {
            channel: 15,
            ..network.clone()
        }));

        b.file(&path).unwrap().write().unwrap();
        assert_eq!(CoordinatorBackup::load(&path).unwrap().unwrap(), b);
        std::fs::remove_dir_all(&dir).ok();
    }

    /// Shape of a backup written by zigbee-herdsman's zstack adapter.
    const HERDSMAN_ZSTACK: &str = r#"{
      "metadata": {"format": "zigpy/open-coordinator-backup", "version": 1, "source": "zigbee-herdsman@11.2.0",
                   "internal": {"date": "2026-11-01T10:00:00.000Z", "znpVersion": 1}},
      "stack_specific": {"zstack": {"tclk_seed": "0f0e0d0c0b0a09080706050403020100"}},
      "coordinator_ieee": "00124b0012345678",
      "pan_id": "1a62",
      "extended_pan_id": "dddddddddddddddd",
      "nwk_update_id": 0,
      "security_level": 5,
      "channel": 11,
      "channel_mask": [11],
      "network_key": {"key": "01030507090b0d0f00020406080a0c0d", "sequence_number": 0, "frame_counter": 4321},
      "devices": [{"nwk_address": "5678", "ieee_address": "00124b0022222222", "is_child": true,
                   "link_key": {"key": "000102030405060708090a0b0c0d0e0f", "rx_counter": 0, "tx_counter": 0}}]
    }"#;

    #[test]
    fn zstack_backup_roundtrips_and_is_ignored_by_ember() {
        let dir = std::env::temp_dir().join(format!("z2m-rs-backup-zstack-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("coordinator_backup.json");
        std::fs::write(&path, HERDSMAN_ZSTACK).unwrap();
        let b = CoordinatorBackup::load(&path).unwrap().unwrap();
        let mut seed = [0u8; 16];
        for (i, s) in seed.iter_mut().enumerate() {
            *s = 15 - u8::try_from(i).unwrap();
        }
        assert_eq!(
            b.stack,
            StackBackup::Zstack {
                version: Some(1),
                tclk_seed: Some(seed)
            }
        );
        assert_eq!(
            b.coordinator_ieee,
            [0x00, 0x12, 0x4b, 0x00, 0x12, 0x34, 0x56, 0x78]
        );
        assert_eq!(b.network_key_frame_counter, 4321);
        // devices without their link keys
        assert_eq!(
            b.devices,
            [BackupDevice {
                ieee: [0x00, 0x12, 0x4b, 0x00, 0x22, 0x22, 0x22, 0x22],
                nwk: Some(0x5678),
                is_child: true,
            }]
        );
        assert_eq!(b.devices[0].ieee_addr().to_string(), "0x00124b0022222222");
        assert!(CoordinatorBackup::load_ezsp(&path).unwrap().is_none());
        b.file(&path).unwrap().write().unwrap();
        assert_eq!(CoordinatorBackup::load(&path).unwrap().unwrap(), b);
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn channel_mask() {
        assert_eq!(mask_from_channels(&[11, 15]), (1 << 11) | (1 << 15));
        assert_eq!(
            channels_from_mask(0x07fff800),
            (11..=26).collect::<Vec<_>>()
        );
        assert_eq!(channels_from_mask(1 << 15), vec![15]);
    }
}
