//! The definition index (model ids, fingerprints, white labels) and its on-disk cache.

use std::borrow::Cow;
use std::path::Path;

use anyhow::Result;
use serde::{Deserialize, Serialize};

use crate::database::DeviceRecord;
use crate::devices::definition::{Definition, Fingerprint, Source, WhiteLabel};
use crate::devices::registry::loader::bundled;

/// Index-entry prefix of bundled scripts (`bundled:<path below devices/>`).
pub(super) const BUNDLED_PREFIX: &str = "bundled:";

/// The script file of an index entry.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum ScriptRef {
    /// Position in [`bundled::BUNDLED`] (no copy of the name is kept).
    Bundled(u32),
    /// Path of a script file.
    File(Box<str>),
}

impl ScriptRef {
    /// The name of the script in logs and in the cache (`bundled:<path>` or the file path).
    pub fn name(&self) -> Cow<'static, str> {
        match self {
            Self::Bundled(i) => bundled::BUNDLED
                .get(*i as usize)
                .map_or(Cow::Borrowed("bundled:?"), |(n, _)| {
                    Cow::Owned(format!("{BUNDLED_PREFIX}{n}"))
                }),
            Self::File(path) => Cow::Owned(path.to_string()),
        }
    }
}

/// What the registry keeps in memory of every definition without compiling its script: enough
/// to find the definition of a device (herdsman's model index + fingerprints + white labels).
/// Vendor and description (only needed by the docs) are in [`EntryDetails`].
#[derive(Clone, Debug, PartialEq)]
pub struct IndexEntry {
    pub script: ScriptRef,
    pub source: Source,
    /// Position of the `device(...)` call in the script.
    pub position: u32,
    pub model: Box<str>,
    pub zigbee_model: Box<[Box<str>]>,
    pub fingerprint: Box<[Fingerprint]>,
    /// White labels with fingerprints (the others never replace the definition's names).
    pub white_label: Box<[WhiteLabel]>,
}

/// Vendor and description of an index entry, kept by registries loaded with details
/// ([`super::Registry::load_dirs_with_details`], the device list in `docs/devices.md`).
#[derive(Clone, Debug, PartialEq)]
pub struct EntryDetails {
    pub vendor: Box<str>,
    pub description: Box<str>,
}

impl IndexEntry {
    /// herdsman's fallback after the fingerprints: a zigbee model equal to the modelID, or to
    /// its normalized form (`normalizeModelID`: cut at a NUL, trimmed). Case sensitive, unlike
    /// the candidate lookup.
    pub(super) fn matches_zigbee_model(&self, model_id: &str) -> bool {
        let normalized = model_id.split('\0').next().unwrap_or_default().trim();
        self.zigbee_model
            .iter()
            .any(|z| &**z == model_id || &**z == normalized)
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

/// A definition as the on-disk cache stores it (everything the index and the details need).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub(super) struct CachedEntry {
    pub(super) model: String,
    pub(super) vendor: String,
    #[serde(default)]
    pub(super) description: String,
    #[serde(default)]
    pub(super) zigbee_model: Vec<String>,
    #[serde(default)]
    pub(super) fingerprint: Vec<Fingerprint>,
    #[serde(default)]
    pub(super) white_label: Vec<WhiteLabel>,
}

impl CachedEntry {
    pub(super) fn from_definition(d: &Definition) -> Self {
        Self {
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

    /// The in-memory entry (`position`: of the definition in its script) and its details.
    pub(super) fn into_entry(
        self,
        script: ScriptRef,
        source: Source,
        position: u32,
    ) -> (IndexEntry, EntryDetails) {
        let entry = IndexEntry {
            script,
            source,
            position,
            model: self.model.into_boxed_str(),
            zigbee_model: self
                .zigbee_model
                .into_iter()
                .map(String::into_boxed_str)
                .collect(),
            fingerprint: self.fingerprint.into_boxed_slice(),
            white_label: self.white_label.into_boxed_slice(),
        };
        let details = EntryDetails {
            vendor: self.vendor.into_boxed_str(),
            description: self.description.into_boxed_str(),
        };
        (entry, details)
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
    /// Base module files the script imported from its directory
    #[serde(default)]
    pub(super) imports: Vec<crate::devices::script::ImportStamp>,
    pub(super) definitions: Vec<CachedEntry>,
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

pub(crate) fn file_stamp(path: &Path) -> Result<(u64, u128)> {
    let m = std::fs::metadata(path)?;
    let ns = m
        .modified()?
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos());
    Ok((m.len(), ns))
}
