//! The definition index (model ids, fingerprints, white labels) and its on-disk cache.

use std::path::Path;

use anyhow::Result;
use serde::{Deserialize, Serialize};

use crate::database::DeviceRecord;
use crate::devices::definition::{Definition, Fingerprint, Source, WhiteLabel};

/// What the registry keeps of every definition without compiling its script: enough to find
/// the definition of a device (herdsman's model index + fingerprints + white labels).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct IndexEntry {
    /// Script file path.
    pub file: String,
    #[serde(default)]
    pub source: Source,
    /// Position of the `device(...)` call in the script.
    pub position: usize,
    pub model: String,
    pub vendor: String,
    /// The definition's `description` (the device list in `docs/devices.md`).
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub zigbee_model: Vec<String>,
    #[serde(default)]
    pub fingerprint: Vec<Fingerprint>,
    #[serde(default)]
    pub white_label: Vec<WhiteLabel>,
}

impl IndexEntry {
    pub fn from_definition(file: &str, source: Source, position: usize, d: &Definition) -> Self {
        Self {
            file: file.into(),
            source,
            position,
            model: d.model.clone(),
            vendor: d.vendor.clone(),
            description: d.description.clone(),
            zigbee_model: d.zigbee_model.clone(),
            fingerprint: d.fingerprint.clone(),
            white_label: d
                .white_label
                .iter()
                .filter(|w| !w.fingerprint.is_empty())
                .cloned()
                .collect(),
        }
    }

    pub(super) fn matches_zigbee_model(&self, model_id: &str) -> bool {
        let m = model_id.to_lowercase();
        self.zigbee_model.iter().any(|z| z.to_lowercase() == m)
    }

    /// Highest priority of a matching fingerprint.
    pub(super) fn fingerprint_priority(&self, dev: &DeviceRecord) -> Option<i64> {
        self.fingerprint
            .iter()
            .filter(|f| f.matches(dev))
            .map(|f| f.priority)
            .max()
    }
}

/// On-disk cache of the index (`<data>/device_definitions_index.json`), valid per script file
/// while its size and modification time are unchanged.
#[derive(Serialize, Deserialize, Default)]
pub(super) struct IndexCache {
    pub(super) build: String,
    pub(super) files: Vec<CachedFile>,
}

#[derive(Serialize, Deserialize, Clone)]
pub(super) struct CachedFile {
    pub(super) name: String,
    pub(super) size: u64,
    pub(super) modified_ns: u128,
    pub(super) definitions: Vec<IndexEntry>,
}

/// Identifies this build, so an upgraded binary re-indexes the scripts.
pub(super) fn build_id() -> String {
    let exe = std::env::current_exe()
        .ok()
        .and_then(|p| std::fs::metadata(p).ok())
        .and_then(|m| m.modified().ok());
    let ns = exe
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .map_or(0, |d| d.as_nanos());
    format!("{}-{ns}", env!("CARGO_PKG_VERSION"))
}

pub(super) fn file_stamp(path: &Path) -> Result<(u64, u128)> {
    let m = std::fs::metadata(path)?;
    let ns = m
        .modified()?
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos());
    Ok((m.len(), ns))
}
