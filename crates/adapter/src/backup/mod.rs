//! `coordinator_backup.json` in the "zigpy/open-coordinator-backup" format, as written by
//! zigbee-herdsman's adapters (so zigbee2mqtt and this program can share it).
//!
//! The network part is common; `stack_specific` / `metadata.internal` carry what one stack needs
//! to restore: `ezsp.hashed_tclk` + `ezspVersion` (EmberZNet), `zstack.tclk_seed` + `znpVersion`
//! (Z-Stack). Byte order follows herdsman: `extended_pan_id` is in configuration order,
//! `coordinator_ieee` as the adapter wrote it (EmberZNet: little endian wire bytes, Z-Stack: big
//! endian).

use std::path::{Path, PathBuf};

use anyhow::{Context, Result, anyhow, bail};
use serde::{Deserialize, Serialize};
use serde_json::Value as Json;

use model::util::FileWrite;
use protocol::js;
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
    /// The devices the coordinator knows (herdsman `backup.devices`): the Z-Stack address
    /// manager table with the link keys of the security tables; empty for EmberZNet, like
    /// herdsman (app key requests off).
    pub devices: Vec<BackupDevice>,
}

/// A device of a coordinator backup.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BackupDevice {
    /// Big-endian (as written in the backup)
    pub ieee: [u8; 8],
    pub nwk: Option<u16>,
    pub is_child: bool,
    /// The device's own APS link key, when the coordinator keeps one (a Zigbee 3.0 device).
    pub link_key: Option<LinkKey>,
}

/// A device's APS link key and its frame counters (herdsman `linkKey`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LinkKey {
    pub key: [u8; 16],
    pub rx_counter: u32,
    pub tx_counter: u32,
}

/// `link_key` of a backup device (herdsman `toUnifiedBackup`).
#[derive(Serialize, Deserialize)]
struct UnifiedLinkKey {
    key: String,
    rx_counter: u32,
    tx_counter: u32,
}

impl BackupDevice {
    /// The IEEE address as zigbee2mqtt writes it (`0x...`)
    pub fn ieee_addr(&self) -> Ieee {
        Ieee(u64::from_be_bytes(self.ieee))
    }

    /// herdsman `toUnifiedBackup` device entry (`link_key` left out without one)
    fn unified(&self) -> Json {
        let mut device = serde_json::json!({
            "nwk_address": self.nwk.map(|n| format!("{n:x}")),
            "ieee_address": hex::encode(self.ieee),
            "is_child": self.is_child,
        });
        if let Some(k) = &self.link_key {
            device["link_key"] = serde_json::json!(UnifiedLinkKey {
                key: hex::encode(k.key),
                rx_counter: k.rx_counter,
                tx_counter: k.tx_counter,
            });
        }
        device
    }

    /// herdsman `fromUnifiedBackup` device entry
    fn from_unified(d: &Json) -> Option<Self> {
        let link_key = match d.get("link_key").filter(|k| js::truthy(k)) {
            Some(k) => Some(Self::link_key(k)?),
            None => None,
        };
        Some(Self {
            ieee: hex::decode(d["ieee_address"].as_str()?)
                .ok()?
                .try_into()
                .ok()?,
            nwk: d["nwk_address"]
                .as_str()
                .and_then(|n| u16::from_str_radix(n, 16).ok()),
            is_child: d["is_child"].as_bool().unwrap_or(true),
            link_key,
        })
    }

    /// A `link_key` that can't be read leaves the device out, as one without an address is:
    /// restored without its key, the device could no longer talk to the coordinator.
    fn link_key(k: &Json) -> Option<LinkKey> {
        let k: UnifiedLinkKey = serde_json::from_value(k.clone()).ok()?;
        Some(LinkKey {
            key: hex::decode(&k.key).ok()?.try_into().ok()?,
            rx_counter: k.rx_counter,
            tx_counter: k.tx_counter,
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

/// Whose texts a backup error has: zigbee-herdsman's adapters each word them their own way.
#[derive(Clone, Copy)]
pub(crate) enum BackupFamily {
    Ember,
    Zstack,
    Deconz,
}

impl BackupFamily {
    fn unknown_format(self) -> &'static str {
        match self {
            Self::Zstack => "Unknown backup format",
            Self::Ember | Self::Deconz => "[BACKUP] Unknown backup format.",
        }
    }

    fn unsupported_version(self, version: &Json) -> String {
        let version = js::string(version);
        match self {
            Self::Zstack => {
                format!("Unsupported open coordinator backup version (version={version})")
            }
            Self::Ember | Self::Deconz => {
                format!("[BACKUP] Unsupported open coordinator backup version (version={version}).")
            }
        }
    }
}

/// herdsman `readBackup`: `None` only when there is no file. A file that can't be read (its
/// owner changed with the container) or isn't JSON stops the start: taken as no backup, a
/// network that doesn't match the configuration would be formed anew.
pub(crate) fn read_backup(path: &Path) -> Result<Option<Json>> {
    let corrupted = |e: &dyn std::fmt::Display| {
        anyhow!(
            "[BACKUP] Coordinator backup is corrupted. This can happen due to filesystem \
             corruption. To re-create the backup, delete '{}' and start again. ({e})",
            path.display()
        )
    };
    let text = match std::fs::read_to_string(path) {
        Ok(text) => text,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(corrupted(&e)),
    };
    serde_json::from_str(&text)
        .map(Some)
        .map_err(|e| corrupted(&e))
}

/// herdsman `getStoredBackup`'s check of the open coordinator backup format: `false` for
/// another format, an error for another version of it.
fn is_unified(json: &Json, family: BackupFamily) -> Result<bool> {
    let meta = &json["metadata"];
    let unified = json.get("metadata").is_some()
        && meta["format"] == "zigpy/open-coordinator-backup"
        && js::truthy(&meta["version"]);
    if unified && meta["version"] != 1 {
        bail!(family.unsupported_version(&meta["version"]));
    }
    Ok(unified)
}

impl CoordinatorBackup {
    /// herdsman deCONZ `getStoredBackup`: an open coordinator backup of any stack. `Ok(None)`
    /// when there is none.
    pub fn load(path: &Path) -> Result<Option<Self>> {
        let Some(json) = read_backup(path)? else {
            return Ok(None);
        };
        Self::unified(&json, BackupFamily::Deconz).map(Some)
    }

    /// An open coordinator backup, worded as `family`'s adapter words a file of another format.
    pub(crate) fn unified(json: &Json, family: BackupFamily) -> Result<Self> {
        if !is_unified(json, family)? {
            bail!(family.unknown_format());
        }
        Self::from_unified(json)
    }

    /// herdsman `fromUnifiedBackup`.
    fn from_unified(json: &Json) -> Result<Self> {
        let u: Unified = serde_json::from_value(json.clone()).context("invalid backup")?;
        let internal = &json["metadata"]["internal"];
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
        Ok(Self {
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
        })
    }

    /// herdsman ember `getStoredBackup`, read at every start: only EmberZNet backups, with
    /// their hashed trust center link key; another stack's stops the start, and one of an EZSP
    /// version before 12 is renamed to `.old` and ignored.
    pub fn load_ezsp(path: &Path) -> Result<Option<(Self, [u8; 16])>> {
        const NOT_EMBER: &str = "[BACKUP] Current backup file is not for EmberZNet stack.";
        let Some(json) = read_backup(path)? else {
            return Ok(None);
        };
        if !is_unified(&json, BackupFamily::Ember)? {
            bail!(BackupFamily::Ember.unknown_format());
        }
        let version = &json["metadata"]["internal"]["ezspVersion"];
        if !js::truthy(&json["stack_specific"]["ezsp"]) || !js::truthy(version) {
            bail!(NOT_EMBER);
        }
        if js::number(version) < f64::from(OLDEST_SUPPORTED_EZSP_VERSION) {
            std::fs::rename(path, path.with_extension("json.old"))?;
            tracing::warn!(
                "[BACKUP] Current backup file is from an unsupported EZSP version. Renaming and ignoring."
            );
            return Ok(None);
        }
        let backup = Self::from_unified(&json)?;
        let StackBackup::Ezsp { hashed_tclk, .. } = backup.stack else {
            bail!(NOT_EMBER);
        };
        Ok(Some((backup, hashed_tclk)))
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
                "source": format!("zigbee2mqtt-rs@{}", model::VERSION),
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
    pub fn matches(&self, network: &crate::NetworkConfig) -> bool {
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
mod tests;
