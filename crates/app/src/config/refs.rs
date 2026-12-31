//! zigbee2mqtt's `!secret`-style value references (`mqtt.password: '!secret password'` reads
//! `password` from `secret.yaml` in the data directory): reading the referenced files, resolving
//! the references, and writing a changed value back to its file (zigbee2mqtt `settings.ts`
//! `read` / `write`).

use std::collections::btree_map::Entry;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use serde_json::{Map, Value as Json};

use super::env::{EnvVars, var_name};
use super::{Config, ConfigError, ConfigResult, FileOp};
use model::util::FileWrite;

impl Config {
    /// The file a setting given as a `!file key` reference points to (relative to the data
    /// directory), with the key.
    pub(super) fn value_ref(&self, section: &str, key: &str) -> Option<(PathBuf, String)> {
        let text = self.raw.get(section)?.get(key)?.as_str()?;
        let (file, key) = parse_value_ref(text)?;
        Some((data_dir(&self.path).join(file), key))
    }

    /// zigbee2mqtt `write()` for the settings that can be references: takes out of `options`
    /// (a `bridge/request/options` payload) each plain value of a setting that
    /// `configuration.yaml` gives as a reference, and sets it in the referenced file instead, so
    /// the reference stays. The paths of the values that changed (one equal to the referenced
    /// value changes nothing). A new reference, and `null`, replace the reference.
    pub(super) fn set_referenced(
        &mut self,
        options: &mut Map<String, Json>,
    ) -> Result<Vec<String>> {
        let mut changed = vec![];
        for (section, key) in VALUE_REFS {
            let Some(Json::Object(given)) = options.get_mut(section) else {
                continue;
            };
            let plain = given.get(key).is_some_and(|v| match v {
                Json::Null => false,
                Json::String(text) => parse_value_ref(text).is_none(),
                _ => true,
            });
            let Some((path, ref_key)) = self.value_ref(section, key).filter(|_| plain) else {
                continue;
            };
            let value = given.remove(key).unwrap_or_default();
            if given.is_empty() {
                options.remove(section);
            }
            if self.refs.set(&path, &ref_key, serde_yaml::to_value(value)?) {
                changed.push(format!("{section}.{key}"));
            }
        }
        Ok(changed)
    }
}

/// The setting value references zigbee2mqtt resolves (`'!secret network_key'` reads
/// `network_key` from `secret.yaml` in the data directory).
pub(super) const VALUE_REFS: [(&str, &str); 5] = [
    ("mqtt", "user"),
    ("mqtt", "password"),
    ("mqtt", "server"),
    ("advanced", "network_key"),
    ("frontend", "auth_token"),
];

/// zigbee2mqtt `parseValueRef`: `/!(.*) (.*)/` (unanchored, greedy), `.yaml` appended to a file
/// name without a YAML extension.
fn parse_value_ref(text: &str) -> Option<(String, String)> {
    let rest = &text[text.find('!')? + 1..];
    let (file, key) = rest.rsplit_once(' ')?;
    let file = if file.ends_with(".yaml") || file.ends_with(".yml") {
        file.to_string()
    } else {
        format!("{file}.yaml")
    };
    Some((file, key.to_string()))
}

fn data_dir(config: &Path) -> &Path {
    config.parent().unwrap_or(Path::new("."))
}

/// The YAML files that `!secret`-style references point to, by path. They are read when the
/// configuration is loaded, and before a change that names a new one
/// ([`Config::unread_refs`]), so deriving the settings under the application's lock never reads
/// a file.
#[derive(Default, Clone)]
pub(super) struct RefFiles {
    docs: BTreeMap<PathBuf, serde_yaml::Value>,
    /// changed by `bridge/request/options`, to be written
    dirty: BTreeSet<PathBuf>,
    /// given to the last [`RefFiles::take_dirty`], marked dirty again when writing failed
    taken: BTreeSet<PathBuf>,
}

impl RefFiles {
    /// Reads the files the references of `raw` and `env` point to (at load, before the runtime
    /// does anything else).
    pub(super) fn load(
        raw: &serde_yaml::Value,
        env: &EnvVars,
        config: &Path,
    ) -> ConfigResult<Self> {
        let mut files = Self::default();
        for (label, path) in referenced_files(raw, Some(env), config) {
            if let Entry::Vacant(entry) = files.docs.entry(path) {
                let path = entry.key();
                let doc = parse_ref_file(&label, path, std::fs::read_to_string(path))?;
                entry.insert(doc);
            }
        }
        Ok(files)
    }

    pub(super) fn extend(&mut self, files: Vec<(PathBuf, serde_yaml::Value)>) {
        self.docs.extend(files);
    }

    /// A file written at startup ([`write_ref`]).
    pub(super) fn insert(&mut self, path: PathBuf, doc: serde_yaml::Value) {
        self.docs.insert(path, doc);
    }

    /// `key` of the read file `path`.
    fn get(&self, path: &Path, key: &str) -> Option<&serde_yaml::Value> {
        self.docs.get(path)?.get(key)
    }

    /// Sets `key` of the read file `path` (zigbee2mqtt `yaml.updateIfChanged`); whether it
    /// changed. The file is written by [`RefFiles::take_dirty`].
    fn set(&mut self, path: &Path, key: &str, value: serde_yaml::Value) -> bool {
        if self.get(path, key) == Some(&value) {
            return false;
        }
        let doc = self.docs.entry(path.to_path_buf()).or_default();
        if !doc.is_mapping() {
            *doc = serde_yaml::Value::Mapping(Default::default());
        }
        if let Some(map) = doc.as_mapping_mut() {
            map.insert(key.into(), value);
        }
        self.dirty.insert(path.to_path_buf());
        true
    }

    /// The changed files to write, and clears their dirty flags.
    pub(super) fn take_dirty(&mut self) -> Result<Vec<FileWrite>> {
        self.taken = std::mem::take(&mut self.dirty);
        let docs = self
            .taken
            .iter()
            .filter_map(|p| Some((p, self.docs.get(p)?)));
        docs.map(|(path, doc)| Ok(FileWrite::new(path.clone(), serde_yaml::to_string(doc)?)))
            .collect()
    }

    /// The files of the last [`RefFiles::take_dirty`] are written again.
    pub(super) fn mark_dirty(&mut self) {
        self.dirty.extend(self.taken.iter().cloned());
    }
}

/// The files the references in `raw` (and in `env`) point to, with the setting or variable
/// naming each.
fn referenced_files(
    raw: &serde_yaml::Value,
    env: Option<&EnvVars>,
    config: &Path,
) -> Vec<(String, PathBuf)> {
    let mut files = vec![];
    for (section, key) in VALUE_REFS {
        let in_raw = raw
            .get(section)
            .and_then(|s| s.get(key))
            .and_then(serde_yaml::Value::as_str)
            .map(|text| (format!("{section}.{key}"), text));
        let var = var_name(&[section, key]);
        let in_env = env
            .and_then(|e| e.get(&var))
            .map(|text| (var.clone(), text));
        for (label, text) in in_raw.into_iter().chain(in_env) {
            if let Some((file, _)) = parse_value_ref(text) {
                files.push((label, data_dir(config).join(file)));
            }
        }
    }
    files
}

fn parse_ref_file(
    label: &str,
    path: &Path,
    text: std::io::Result<String>,
) -> ConfigResult<serde_yaml::Value> {
    let error = |op, source: Box<dyn std::error::Error + Send + Sync>| ConfigError::File {
        op,
        path: path.to_path_buf(),
        label: Some(label.to_owned()),
        source,
    };
    let text = text.map_err(|e| error(FileOp::Read, Box::new(e)))?;
    serde_yaml::from_str(&text).map_err(|e| error(FileOp::Parse, Box::new(e)))
}

impl Config {
    /// The referenced files that the references in `options` (a `bridge/request/options`
    /// payload) point to and that weren't read yet: read them with [`read_ref_files`] before
    /// applying the options.
    pub fn unread_refs(&self, options: &Map<String, Json>) -> Vec<(String, PathBuf)> {
        let Ok(options) = serde_yaml::to_value(options) else {
            return vec![];
        };
        referenced_files(&options, None, &self.path)
            .into_iter()
            .filter(|(_, path)| !self.refs.docs.contains_key(path))
            .collect()
    }

    /// Adds files read by [`read_ref_files`].
    pub fn add_ref_files(&mut self, files: Vec<(PathBuf, serde_yaml::Value)>) {
        self.refs.extend(files);
    }
}

/// Reads the files [`Config::unread_refs`] returned, without blocking the runtime.
pub async fn read_ref_files(
    files: Vec<(String, PathBuf)>,
) -> ConfigResult<Vec<(PathBuf, serde_yaml::Value)>> {
    let mut docs = Vec::with_capacity(files.len());
    for (label, path) in files {
        let doc = parse_ref_file(&label, &path, tokio::fs::read_to_string(&path).await)?;
        docs.push((path, doc));
    }
    Ok(docs)
}

/// `raw` with its references resolved from `files` (zigbee2mqtt `read`).
pub(super) fn resolved(
    raw: &serde_yaml::Value,
    config: &Path,
    files: &RefFiles,
) -> Result<serde_yaml::Value> {
    let mut resolved = raw.clone();
    for (section, key) in VALUE_REFS {
        if let Some(value) = resolved.get_mut(section).and_then(|s| s.get_mut(key))
            && let Some(referenced) = value
                .as_str()
                .map(|text| resolve_ref(text, &format!("{section}.{key}"), config, files))
                .transpose()?
                .flatten()
        {
            *value = referenced;
        }
    }
    Ok(resolved)
}

/// The value `text` refers to (`'!secret network_key'`), `None` when it is no reference; `label`
/// names the setting in errors.
pub(super) fn resolve_ref(
    text: &str,
    label: &str,
    config: &Path,
    files: &RefFiles,
) -> Result<Option<serde_yaml::Value>> {
    let Some((file, ref_key)) = parse_value_ref(text) else {
        return Ok(None);
    };
    let path = data_dir(config).join(&file);
    let doc = files
        .docs
        .get(&path)
        .with_context(|| format!("{label}: {} was not read", path.display()))?;
    doc.get(ref_key.as_str()).cloned().map(Some).ok_or_else(|| {
        let message = format!("{label}: no '{ref_key}' in {}", path.display());
        ConfigError::invalid(message).into()
    })
}

/// Writes `key` of a referenced YAML file (zigbee2mqtt `yaml.updateIfChanged`), returns the
/// written document. At startup only: it reads and writes with `std::fs`.
pub(super) fn write_ref(
    file: &Path,
    key: &str,
    value: serde_yaml::Value,
) -> Result<serde_yaml::Value> {
    let mut doc: serde_yaml::Value = match std::fs::read_to_string(file) {
        Ok(text) => {
            serde_yaml::from_str(&text).map_err(|e| ConfigError::file(FileOp::Parse, file, e))?
        }
        Err(_) => serde_yaml::Value::Mapping(Default::default()),
    };
    if doc.is_null() {
        doc = serde_yaml::Value::Mapping(Default::default());
    }
    let map = doc
        .as_mapping_mut()
        .with_context(|| format!("{} is not a YAML mapping", file.display()))?;
    map.insert(key.into(), value);
    FileWrite::new(file.to_path_buf(), serde_yaml::to_string(&doc)?)
        .write()
        .map_err(|e| ConfigError::file(FileOp::Write, file, e))?;
    Ok(doc)
}

#[cfg(test)]
mod tests;
