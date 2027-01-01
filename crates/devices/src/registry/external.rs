//! The user's own definitions (zigbee2mqtt's external converters, `bridge/request/converter/*`):
//! the scripts of the external directory, saving and removing one, and the registry indexed
//! again afterwards (zigbee2mqtt's `resolveDevicesDefinitions(true)`: every device looks its
//! definition up in the new registry).

use std::path::{Component, Path, PathBuf};

use anyhow::Context;
use serde::Serialize;

use super::loader::{Indexing, LocationBuf, rhai_files};
use super::{Registry, ScriptRef};
use crate::definition::Source;
use crate::script;
use model::util::FileWrite;

/// A script of the external directory, as `bridge/converters` lists it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ExternalFile {
    /// The path below the external directory, with `/` (`my_plug.rhai`, `acme/plug.rhai`)
    pub name: String,
    pub code: String,
}

/// Why an external script can't be saved or removed.
#[derive(Debug, thiserror::Error)]
pub enum ExternalError {
    /// The registry has no external directory (`advanced.enable_external_js: false`).
    #[error("external definitions are disabled")]
    Disabled,
    /// The name doesn't end with `.rhai`.
    #[error("'{0}' is not a Rhai script (*.rhai)")]
    NotRhai(String),
    /// The name leaves the external directory (`..`, an absolute path) or is empty.
    #[error("'{0}' is not a path below the external definitions directory")]
    InvalidName(String),
    /// The script doesn't load (syntax, unknown function, bad argument).
    #[error("{0:#}")]
    InvalidCode(anyhow::Error),
    /// No such script.
    #[error("{} doesn't exist", .0.display())]
    NotFound(PathBuf),
    /// Writing, removing or indexing failed.
    #[error("{0:#}")]
    Io(anyhow::Error),
}

#[cfg(any(test, feature = "test-support"))]
impl Registry {
    /// The external definitions of `external` (which may be missing) before the bundled ones,
    /// as zigbee2mqtt-rs runs.
    pub fn bundled_with_external_for_tests(external: &Path) -> Self {
        let sets = [
            (super::Location::Dir(external), Source::External),
            (super::Location::Bundled, Source::Native),
        ];
        Self::load_dirs(&sets).expect("device definitions load")
    }
}

impl Registry {
    /// The definition directories (where their scripts' imports are looked up).
    pub(super) fn dirs(&self) -> impl Iterator<Item = &Path> {
        self.sets.iter().filter_map(|(l, _)| match l {
            LocationBuf::Dir(d) => Some(d.as_path()),
            LocationBuf::Bundled => None,
        })
    }

    /// The directory of the user's own definitions, if the registry has one.
    pub fn external_dir(&self) -> Option<&Path> {
        self.sets.iter().find_map(|(l, s)| match (l, s) {
            (LocationBuf::Dir(d), Source::External) => Some(d.as_path()),
            _ => None,
        })
    }

    /// The scripts of the external directory, sorted by name (none when it is missing).
    pub fn external_files(&self) -> Vec<ExternalFile> {
        let Some(dir) = self.external_dir() else {
            return vec![];
        };
        if !dir.exists() {
            return vec![];
        }
        let files = rhai_files(dir).unwrap_or_else(|e| {
            tracing::warn!("Could not list {}: {e:#}", dir.display());
            vec![]
        });
        files
            .into_iter()
            .filter_map(|path| {
                let code = std::fs::read_to_string(&path)
                    .map_err(|e| tracing::warn!("Could not read {}: {e}", path.display()))
                    .ok()?;
                Some(ExternalFile {
                    name: external_name(dir, &path),
                    code,
                })
            })
            .collect()
    }

    /// Indexes the same definition sets again, keeping the converters' store and the compiled
    /// bundled scripts (which can't have changed).
    pub fn reload(&self) -> anyhow::Result<Registry> {
        let sets: Vec<_> = self
            .sets
            .iter()
            .map(|(l, s)| (l.as_location(), *s))
            .collect();
        let new = Self::load(&sets, self.store.clone(), Indexing::Text)?;
        {
            let mut carried = new.loaded.lock();
            for (script, file) in self.loaded.lock().iter() {
                if matches!(script, ScriptRef::Bundled(_)) && file.is_some() {
                    carried.insert(script.clone(), file.clone());
                }
            }
        }
        Ok(new)
    }

    /// Writes `code` as the external script `name` when it loads, and returns the registry
    /// indexed again (zigbee2mqtt `converter/save`). A script that doesn't load is not written.
    pub fn save_external(&self, name: &str, code: &str) -> Result<Registry, ExternalError> {
        let (dir, path) = self.external_path(name)?;
        let engine = script::engine_with_imports(self.store.clone());
        let (engine, collector) = (std::sync::Arc::new(engine.0), engine.1);
        let imports = script::Imports::file(Some(dir), &path);
        let loaded = script::load_source(&engine, &collector, name, code, imports)
            .map_err(ExternalError::InvalidCode)?;
        // a base module (`<vendor>/base/<name>.rhai`) holds functions the definitions import
        let base = Path::new(name).parent().and_then(Path::file_name) == Some("base".as_ref());
        if loaded.definitions.is_empty() && !base {
            return Err(ExternalError::InvalidCode(anyhow::anyhow!(
                "{name}: defines no device (no `device(#{{ .. }})` call)"
            )));
        }
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)
                .with_context(|| format!("creating {}", parent.display()))
                .map_err(ExternalError::Io)?;
        }
        FileWrite::new(path.clone(), code.as_bytes().to_vec())
            .write()
            .with_context(|| format!("writing {}", path.display()))
            .map_err(ExternalError::Io)?;
        tracing::info!("{name} loaded. Contents written to '{}'.", path.display());
        self.reload().map_err(ExternalError::Io)
    }

    /// Removes the external script `name` and returns the registry indexed again (zigbee2mqtt
    /// `converter/remove`).
    pub fn remove_external(&self, name: &str) -> Result<Registry, ExternalError> {
        let (_, path) = self.external_path(name)?;
        if !path.is_file() {
            return Err(ExternalError::NotFound(path));
        }
        std::fs::remove_file(&path)
            .with_context(|| format!("removing {}", path.display()))
            .map_err(ExternalError::Io)?;
        tracing::info!("{name} ({}) removed.", path.display());
        self.reload().map_err(ExternalError::Io)
    }

    /// The external directory and the path of script `name` in it.
    fn external_path(&self, name: &str) -> Result<(&Path, PathBuf), ExternalError> {
        let dir = self.external_dir().ok_or(ExternalError::Disabled)?;
        let relative = Path::new(name);
        let below = relative.components().count() > 0
            && relative
                .components()
                .all(|c| matches!(c, Component::Normal(_)));
        if !below {
            return Err(ExternalError::InvalidName(name.into()));
        }
        if relative.extension().is_none_or(|e| e != "rhai") {
            return Err(ExternalError::NotRhai(name.into()));
        }
        Ok((dir, dir.join(relative)))
    }
}

/// The name of an external script: its path below `dir`, with `/`.
fn external_name(dir: &Path, path: &Path) -> String {
    let relative = path.strip_prefix(dir).unwrap_or(path);
    let parts: Vec<_> = relative
        .components()
        .map(|c| c.as_os_str().to_string_lossy())
        .collect();
    parts.join("/")
}
