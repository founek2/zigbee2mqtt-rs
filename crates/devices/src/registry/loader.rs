//! Loading definitions: bundled scripts and directories, compiled lazily per file.

use parking_lot::Mutex;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use anyhow::{Context, Result};

use crate::definition::{Definition, Source};
use crate::registry::index::{IndexEntry, Indexed, ModelIndex, ScriptRef};
use crate::registry::{NO_MODEL_ID, Registry};
use crate::{DeviceStore, script};

/// Device definitions compiled into the binary from `definitions/` (see `build.rs`), and their
/// index as static data.
pub mod bundled {
    use std::borrow::Cow::Borrowed as B;

    use crate::definition::{Fingerprint as F, FingerprintEndpoint as E, IeeePattern, Source};
    use crate::registry::index::{IndexEntry, ScriptRef};
    use protocol::types::DeviceType;

    include!(concat!(env!("OUT_DIR"), "/bundled_devices.rs"));
}

/// `*.rhai` files below `dir` (one folder per brand, any depth), sorted. The vendors' base
/// modules (`<vendor>/base/`) are imported by scripts, not definitions. A link to a script is
/// followed; a link to a directory isn't, so a link loop can't repeat the scripts.
pub fn rhai_files(dir: &Path) -> Result<Vec<PathBuf>> {
    let mut files = vec![];
    let mut dirs = vec![dir.to_path_buf()];
    while let Some(d) = dirs.pop() {
        for entry in std::fs::read_dir(&d).with_context(|| format!("reading {}", d.display()))? {
            let entry = entry?;
            let kind = entry.file_type()?;
            let path = entry.path();
            if kind.is_symlink() && path.is_dir() {
                tracing::debug!("{}: a link to a directory, skipped", path.display());
                continue;
            }
            if kind.is_dir() {
                let base = path.file_name().is_some_and(|n| n == "base")
                    && path.parent().and_then(Path::parent) == Some(dir);
                if !base {
                    dirs.push(path);
                }
            } else if path.extension().is_some_and(|e| e == "rhai") {
                files.push(path);
            }
        }
    }
    files.sort();
    Ok(files)
}

/// Where the scripts of a definition set are read from.
#[derive(Clone, Copy, Debug)]
pub enum Location<'a> {
    /// `*.rhai` files below a directory
    Dir(&'a Path),
    /// the definitions bundled into the binary
    Bundled,
}

/// An owned [`Location`]: a registry keeps its sets to index them again ([`Registry::reload`]).
#[derive(Clone, Debug)]
pub(super) enum LocationBuf {
    Dir(PathBuf),
    Bundled,
}

impl LocationBuf {
    fn of(location: Location) -> Self {
        match location {
            Location::Dir(d) => Self::Dir(d.to_path_buf()),
            Location::Bundled => Self::Bundled,
        }
    }

    pub(super) fn as_location(&self) -> Location<'_> {
        match self {
            Self::Dir(d) => Location::Dir(d),
            Self::Bundled => Location::Bundled,
        }
    }
}

/// Evaluates the script of an index entry; a script file's imports are looked up in its
/// definition directory `root` (its own folder without one).
fn load_script(
    engine: &Arc<rhai::Engine>,
    collector: &script::Collector,
    script: &ScriptRef,
    root: Option<&Path>,
) -> Result<script::Loaded> {
    let name = script.name();
    match script {
        ScriptRef::Bundled(b) => {
            let (path, text) = bundled::BUNDLED
                .get(*b as usize)
                .ok_or_else(|| anyhow::anyhow!("bundled definition {name} not found"))?;
            script::load_source(
                engine,
                collector,
                &name,
                text,
                script::Imports::bundled(path),
            )
        }
        ScriptRef::File(path) => {
            let path = Path::new(path.as_ref());
            let imports = script::Imports::file(root, path);
            script::load_file(engine, collector, path, imports)
        }
    }
}

/// Below this many scripts, indexing runs on the caller's thread with the registry's engine.
const PARALLEL_FROM: usize = 64;

/// Evaluates the `scripts` for the index, in their order. Many are spread over the processor's
/// cores, each thread with an engine of its own (an engine collects the `device(..)` calls of
/// the script it evaluates); the compiled scripts are not kept, only their index entries.
fn index_scripts(
    engine: &Arc<rhai::Engine>,
    collector: &script::Collector,
    store: &Arc<DeviceStore>,
    (root, source): (Option<&Path>, Source),
    scripts: &[ScriptRef],
) -> Vec<Result<Vec<IndexEntry>>> {
    let threads = std::thread::available_parallelism().map_or(1, std::num::NonZero::get);
    if threads == 1 || scripts.len() < PARALLEL_FROM {
        return scripts
            .iter()
            .map(|s| index_script(engine, collector, root, source, s))
            .collect();
    }
    // contiguous parts: the scripts of a vendor share its base modules (cached per engine)
    let part = scripts.len().div_ceil(threads);
    std::thread::scope(|scope| {
        let workers: Vec<_> = scripts
            .chunks(part)
            .map(|scripts| {
                scope.spawn(move || {
                    let (engine, collector, _imports) = script::engine_with_imports(store.clone());
                    let engine = Arc::new(engine);
                    scripts
                        .iter()
                        .map(|s| index_script(&engine, &collector, root, source, s))
                        .collect::<Vec<_>>()
                })
            })
            .collect();
        workers
            .into_iter()
            .flat_map(|w| w.join().unwrap_or_else(|p| std::panic::resume_unwind(p)))
            .collect()
    })
}

/// The index entries of a script, from evaluating it.
fn index_script(
    engine: &Arc<rhai::Engine>,
    collector: &script::Collector,
    root: Option<&Path>,
    source: Source,
    script: &ScriptRef,
) -> Result<Vec<IndexEntry>> {
    let loaded = load_script(engine, collector, script, root)?;
    (loaded.definitions.iter().enumerate())
        .map(|(position, d)| {
            let position = u32::try_from(position)?;
            Ok(IndexEntry::of_definition(
                d,
                script.clone(),
                source,
                position,
            ))
        })
        .collect()
}

/// The index of the bundled scripts the build read from their text (`build.rs`), borrowed (a
/// copy only for a source other than the one the build wrote).
fn bundled_index(source: Source) -> Vec<Indexed> {
    let entry = |e: &&'static IndexEntry| {
        if e.source == source {
            Indexed::Static(e)
        } else {
            Indexed::Owned(Box::new(IndexEntry {
                source,
                ..(*e).clone()
            }))
        }
    };
    bundled::BUNDLED_INDEX.iter().map(entry).collect()
}

/// The model index of `entries`: `(lower case modelID, entry from first)`.
fn models_of(entries: &[Indexed], first: u32) -> Result<Vec<(Box<str>, u32)>> {
    let mut models = vec![];
    for (i, e) in entries.iter().enumerate() {
        let i = first + u32::try_from(i).context("too many definitions")?;
        let zigbee_models = e.zigbee_model.iter().map(AsRef::as_ref);
        // herdsman's indexer files a fingerprint without a modelID under "null"
        let fingerprints =
            (e.fingerprint.iter()).map(|f| f.model_id.as_deref().unwrap_or(NO_MODEL_ID));
        for m in zigbee_models.chain(fingerprints) {
            models.push((m.to_lowercase().into(), i));
        }
    }
    Ok(models)
}

/// The scripts of a definition set, and where they are, for the log.
fn scripts(location: Location) -> Result<(Vec<ScriptRef>, String)> {
    match location {
        Location::Dir(dir) => {
            let files = rhai_files(dir)?.into_iter();
            let files = files.map(|p| ScriptRef::File(p.to_string_lossy().into()));
            Ok((files.collect(), dir.display().to_string()))
        }
        Location::Bundled => {
            let count =
                u32::try_from(bundled::BUNDLED.len()).context("too many bundled scripts")?;
            Ok((
                (0..count).map(ScriptRef::Bundled).collect(),
                BUNDLED_WHERE.into(),
            ))
        }
    }
}

const BUNDLED_WHERE: &str = "the binary (bundled)";

/// How the bundled scripts are indexed; a directory's are always evaluated (`--devices` while
/// porting, the user's external definitions), so an error in a script shows when it loads.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Indexing {
    /// From their text, read by the build (`registry::literal`)
    Text,
    /// Every script evaluated, to compare with the index read from the text
    #[cfg(test)]
    Evaluated,
}

/// zigbee2mqtt's handling of an external converter that doesn't load: logged, renamed to
/// `<file>.invalid` so it is not tried again, and the others load.
fn set_aside_invalid(script: &ScriptRef, error: &anyhow::Error) {
    let ScriptRef::File(path) = script else {
        return;
    };
    let invalid = format!("{path}.invalid");
    match std::fs::rename(path.as_ref(), &invalid) {
        Ok(()) => tracing::error!(
            "Invalid external device definition '{path}' was ignored and renamed to '{invalid}' \
             ({error:#})"
        ),
        Err(e) => tracing::error!(
            "Invalid external device definition '{path}' was ignored ({error:#}); renaming it \
             failed: {e}"
        ),
    }
}

/// How to write a device definition (the guide on the documentation site).
const GUIDE: &str = "https://founek2.github.io/zigbee2mqtt-rs/device-support/support-new-devices";

/// zigbee2mqtt's external converters are JavaScript: say why they are not loaded.
fn warn_javascript(dir: &Path) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for path in entries.filter_map(|e| e.ok().map(|e| e.path())) {
        if path
            .extension()
            .is_some_and(|e| e == "js" || e == "mjs" || e == "cjs")
        {
            tracing::warn!(
                "Ignoring '{}': zigbee2mqtt-rs device definitions are Rhai scripts (*.rhai), see \
                 {GUIDE}",
                path.display()
            );
        }
    }
}

impl Registry {
    /// Indexes every `*.rhai` file below `dir` without keeping the compiled scripts.
    #[cfg(test)]
    pub fn load_dir(dir: &Path) -> Result<Self> {
        Self::load_dirs(&[(Location::Dir(dir), Source::Native)])
    }

    /// Indexes `dirs` by evaluating every script, to compare with the index read from the text.
    #[cfg(test)]
    pub(crate) fn load_evaluated(dirs: &[(Location, Source)]) -> Result<Self> {
        Self::load(dirs, Arc::default(), Indexing::Evaluated)
    }

    /// Indexes several definition sets (directories or the bundled scripts; an external
    /// directory may be missing). Earlier sets win when definitions match the same device
    /// (external before native, like zigbee-herdsman's external definitions). The bundled
    /// scripts are indexed from their text by the build, a directory's by evaluating them;
    /// the compiled scripts are not kept.
    pub fn load_dirs(dirs: &[(Location, Source)]) -> Result<Self> {
        Self::load(dirs, Arc::default(), Indexing::Text)
    }

    /// Indexes `dirs`; the converters' `store` is a new one, or the one of the registry this one
    /// replaces.
    pub(super) fn load(
        dirs: &[(Location, Source)],
        store: Arc<DeviceStore>,
        indexing: Indexing,
    ) -> Result<Self> {
        let (engine, collector, import_cache) = script::engine_with_imports(store.clone());
        let engine = Arc::new(engine);
        let mut index: Vec<Indexed> = vec![];
        let mut by_model = ModelIndex::default();
        for (location, source) in dirs {
            let (location, source) = (*location, *source);
            let before = index.len();
            let root = match location {
                Location::Dir(dir) => Some(dir),
                Location::Bundled => None,
            };
            if let Some(dir) = root.filter(|_| source == Source::External) {
                // external definitions are optional: a missing directory just means there are none
                if !dir.exists() {
                    tracing::info!(
                        "No external device definitions ({} does not exist)",
                        dir.display()
                    );
                    continue;
                }
                warn_javascript(dir);
            }
            let first = u32::try_from(before).context("too many definitions")?;
            if matches!(location, Location::Bundled) && indexing == Indexing::Text {
                index.extend(bundled_index(source));
                by_model.push_bundled(first);
                tracing::info!(
                    "Indexed {} {} device definition(s) from {} script(s) in {BUNDLED_WHERE}",
                    index.len() - before,
                    source.as_str(),
                    bundled::BUNDLED.len(),
                );
                continue;
            }
            // a directory's scripts are evaluated, so an error in one shows when it loads
            let (scripts, what) = scripts(location)?;
            let evaluated = index_scripts(&engine, &collector, &store, (root, source), &scripts);
            let count = scripts.len();
            for (script, entries) in scripts.iter().zip(evaluated) {
                match entries {
                    Ok(entries) => {
                        index.extend(entries.into_iter().map(Box::new).map(Indexed::Owned));
                    }
                    Err(e) if source == Source::External => set_aside_invalid(script, &e),
                    Err(e) => return Err(e),
                }
            }
            by_model.push(models_of(&index[before..], first)?);
            tracing::info!(
                "Indexed {} {} device definition(s) from {count} script(s) in {what}",
                index.len() - before,
                source.as_str()
            );
        }
        // Evaluating scripts imported their base modules, but only the devices in use are
        // compiled again: drop the modules instead of keeping all of them for the whole run.
        import_cache.clear();
        let sets = dirs
            .iter()
            .map(|(location, source)| (LocationBuf::of(*location), *source))
            .collect();
        Ok(Self {
            engine,
            store,
            collector,
            sets,
            index,
            by_model,
            loaded: Mutex::default(),
            white_labels: Mutex::default(),
            generated: Mutex::default(),
        })
    }

    /// Number of compiled script files (lazy loading).
    pub fn loaded_files(&self) -> usize {
        self.loaded.lock().values().filter(|f| f.is_some()).count()
    }

    /// Compiles the script of index entry `i` (once) and returns its definition.
    pub(crate) fn definition(&self, i: usize) -> Option<Arc<Definition>> {
        let entry = &self.index[i];
        let mut loaded = self.loaded.lock();
        let file = loaded.entry(entry.script.clone()).or_insert_with(|| {
            let name = entry.script.name();
            let root = match &entry.script {
                ScriptRef::Bundled(_) => None,
                ScriptRef::File(path) => {
                    let path = Path::new(path.as_ref());
                    self.dirs().find(|d| path.starts_with(d))
                }
            };
            let loaded = load_script(&self.engine, &self.collector, &entry.script, root);
            match loaded.map(|l| l.definitions) {
                Ok(defs) => {
                    tracing::info!(
                        "Loaded {} {} device definition(s) from {name}",
                        defs.len(),
                        entry.source.as_str(),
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
                    tracing::error!("Failed to load device definitions from {name}: {e:#}");
                    None
                }
            }
        });
        let def = file.as_ref()?.get(entry.position as usize).cloned();
        if def.as_ref().is_some_and(|d| *d.model != *entry.model) {
            tracing::warn!(
                "{} changed since it was indexed, restart to re-index",
                entry.script.name()
            );
        }
        def
    }
}
