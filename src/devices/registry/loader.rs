//! Loading definitions: bundled scripts and directories, compiled lazily per file.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use anyhow::{Context, Result};

use crate::devices::definition::{Definition, Source};
use crate::devices::registry::Registry;
use crate::devices::registry::index::{CachedFile, IndexCache, IndexEntry, build_id, file_stamp};
use crate::devices::{DeviceStore, script};

/// Device definitions compiled into the binary from `devices/` (see `build.rs`).
pub mod bundled {
    include!(concat!(env!("OUT_DIR"), "/bundled_devices.rs"));
}

/// `*.rhai` files below `dir` (one folder per brand, any depth), sorted.
pub fn rhai_files(dir: &Path) -> Result<Vec<PathBuf>> {
    let mut files = vec![];
    let mut dirs = vec![dir.to_path_buf()];
    while let Some(d) = dirs.pop() {
        for entry in std::fs::read_dir(&d).with_context(|| format!("reading {}", d.display()))? {
            let path = entry?.path();
            if path.is_dir() {
                dirs.push(path);
            } else if path.extension().is_some_and(|e| e == "rhai") {
                files.push(path);
            }
        }
    }
    files.sort();
    Ok(files)
}

/// Index-entry prefix of bundled scripts (`bundled:<path below devices/>`).
const BUNDLED_PREFIX: &str = "bundled:";

/// Where the scripts of a definition set are read from.
#[derive(Clone, Copy, Debug)]
pub enum Location<'a> {
    /// `*.rhai` files below a directory
    Dir(&'a Path),
    /// the definitions bundled into the binary
    Bundled,
}

impl Registry {
    /// Indexes every `*.rhai` file below `dir` without keeping the compiled scripts.
    #[cfg(test)]
    pub fn load_dir(dir: &Path) -> Result<Self> {
        Self::load_dirs(&[(Location::Dir(dir), Source::Native)], None)
    }

    /// Indexes several definition sets (directories or the bundled scripts; an external
    /// directory may be missing). Earlier sets win when definitions match the same device
    /// (external before native, like zigbee-herdsman's external definitions). Scripts unchanged
    /// since they were written to `cache` are not evaluated at all.
    pub fn load_dirs(dirs: &[(Location, Source)], cache: Option<&Path>) -> Result<Self> {
        let store = Arc::new(DeviceStore::default());
        let (engine, collector) = script::engine(store.clone());
        let engine = Arc::new(engine);
        let build = build_id();
        let old: IndexCache = cache
            .and_then(|c| std::fs::read(c).ok())
            .and_then(|b| serde_json::from_slice::<IndexCache>(&b).ok())
            .filter(|c| c.build == build)
            .unwrap_or_default();
        let (mut index, mut cached_files, mut from_cache) = (vec![], vec![], 0);
        for (location, source) in dirs {
            // (index key, size, modification time, script text for bundled ones)
            let mut scripts: Vec<(String, u64, u128, Option<&'static str>)> = vec![];
            let what = match location {
                Location::Dir(dir) => {
                    // external definitions are optional: a missing directory just means there are none
                    if *source == Source::External && !dir.exists() {
                        tracing::info!(
                            "No external device definitions ({} does not exist)",
                            dir.display()
                        );
                        continue;
                    }
                    for path in rhai_files(dir)? {
                        let (size, modified_ns) = file_stamp(&path)?;
                        scripts.push((
                            path.to_string_lossy().into_owned(),
                            size,
                            modified_ns,
                            None,
                        ));
                    }
                    dir.display().to_string()
                }
                Location::Bundled => {
                    for (name, text) in bundled::BUNDLED {
                        // the build id of the cache covers changes of bundled scripts
                        scripts.push((
                            format!("{BUNDLED_PREFIX}{name}"),
                            text.len() as u64,
                            0,
                            Some(*text),
                        ));
                    }
                    "the binary (bundled)".to_string()
                }
            };
            let before = index.len();
            let count = scripts.len();
            for (name, size, modified_ns, text) in scripts {
                let cached = old
                    .files
                    .iter()
                    .find(|f| f.name == name && f.size == size && f.modified_ns == modified_ns);
                let entries: Vec<IndexEntry> = match cached {
                    Some(f) => {
                        from_cache += 1;
                        f.definitions
                            .iter()
                            .cloned()
                            .map(|e| IndexEntry {
                                source: *source,
                                ..e
                            })
                            .collect()
                    }
                    None => {
                        let defs = match text {
                            Some(text) => script::load_source(&engine, &collector, &name, text)?,
                            None => script::load_file(&engine, &collector, Path::new(&name))?,
                        };
                        defs.iter()
                            .enumerate()
                            .map(|(i, d)| IndexEntry::from_definition(&name, *source, i, d))
                            .collect()
                    }
                };
                cached_files.push(CachedFile {
                    name,
                    size,
                    modified_ns,
                    definitions: entries.clone(),
                });
                index.extend(entries);
            }
            tracing::info!(
                "Indexed {} {} device definition(s) from {count} script(s) in {what}",
                index.len() - before,
                source.as_str()
            );
        }
        if let Some(cache) = cache
            && (from_cache != cached_files.len() || old.files.len() != cached_files.len())
        {
            let new = IndexCache {
                build,
                files: cached_files,
            };
            let tmp = cache.with_extension("json.tmp");
            if let Err(e) = serde_json::to_vec(&new)
                .map_err(anyhow::Error::from)
                .and_then(|b| Ok(std::fs::write(&tmp, b)?))
                .and_then(|()| Ok(std::fs::rename(&tmp, cache)?))
            {
                tracing::warn!("Could not write {}: {e:#}", cache.display());
            }
        }
        let mut by_model: HashMap<String, Vec<usize>> = HashMap::new();
        for (i, e) in index.iter().enumerate() {
            let models = e
                .zigbee_model
                .iter()
                .chain(e.fingerprint.iter().filter_map(|f| f.model_id.as_ref()));
            for m in models {
                let list = by_model.entry(m.to_lowercase()).or_default();
                if !list.contains(&i) {
                    list.push(i);
                }
            }
        }
        Ok(Self {
            engine,
            store,
            collector,
            index,
            by_model,
            loaded: Mutex::default(),
            white_labels: Mutex::default(),
            generated: Mutex::default(),
        })
    }

    /// Number of compiled script files (lazy loading).
    pub fn loaded_files(&self) -> usize {
        self.loaded
            .lock()
            .expect("poisoned")
            .values()
            .filter(|f| f.is_some())
            .count()
    }

    /// Compiles the script of index entry `i` (once) and returns its definition.
    pub(in crate::devices) fn definition(&self, i: usize) -> Option<Arc<Definition>> {
        let entry = &self.index[i];
        let mut loaded = self.loaded.lock().expect("poisoned");
        let file = loaded.entry(entry.file.clone()).or_insert_with(|| {
            let loaded = match entry.file.strip_prefix(BUNDLED_PREFIX) {
                Some(name) => match bundled::BUNDLED.iter().find(|(n, _)| *n == name) {
                    Some((_, text)) => {
                        script::load_source(&self.engine, &self.collector, &entry.file, text)
                    }
                    None => Err(anyhow::anyhow!("bundled definition {name} not found")),
                },
                None => script::load_file(&self.engine, &self.collector, Path::new(&entry.file)),
            };
            match loaded {
                Ok(defs) => {
                    tracing::info!(
                        "Loaded {} {} device definition(s) from {}",
                        defs.len(),
                        entry.source.as_str(),
                        entry.file
                    );
                    Some(Arc::new(
                        defs.into_iter()
                            .map(|d| {
                                Arc::new(Definition {
                                    source: entry.source,
                                    ..d
                                })
                            })
                            .collect(),
                    ))
                }
                Err(e) => {
                    tracing::error!(
                        "Failed to load device definitions from {}: {e:#}",
                        entry.file
                    );
                    None
                }
            }
        });
        let def = file.as_ref()?.get(entry.position).cloned();
        if def.as_ref().is_some_and(|d| d.model != entry.model) {
            tracing::warn!(
                "{} changed since it was indexed, restart to re-index",
                entry.file
            );
        }
        def
    }
}
