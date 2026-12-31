//! zigbee2mqtt's settings migration (`util/settingsMigration.ts`): a `configuration.yaml` of an
//! older version (none for 1.x, then 2, 3, 4) is brought to version 5 at start, one version at
//! a time, before the settings are read. Each step copies the file to
//! `configuration_backup_v<n>.yaml` and writes what it changed to `migration-<n>-to-<n+1>.log`;
//! the migrated document is written back once at the end.

use std::path::{Path, PathBuf};

use serde_yaml::{Mapping, Value};

use model::util::FileWrite;
use protocol::js;

use super::{ConfigError, ConfigResult, FileOp, read_raw};

mod rules;
mod steps;
#[cfg(test)]
mod tests;

/// zigbee2mqtt `settings.CURRENT_VERSION`.
const CURRENT_VERSION: u8 = 5;

/// What the migration did, logged once logging runs (it runs before the settings are read).
#[derive(Debug, Default)]
pub struct Migrated {
    /// the notes files written
    pub notes: Vec<PathBuf>,
    /// what failed without stopping the migration (zigbee2mqtt's `console.error`)
    pub errors: Vec<String>,
}

/// zigbee2mqtt `migrateIfNecessary`: migrates the file at `path` to the current version.
/// Another `version` than zigbee2mqtt's supported ones is an error.
pub fn migrate_if_necessary(path: &Path) -> ConfigResult<Migrated> {
    migrate(path, CURRENT_VERSION)
}

/// [`migrate_if_necessary`] up to `last` (zigbee2mqtt's tests stop at each version).
fn migrate(path: &Path, last: u8) -> ConfigResult<Migrated> {
    let mut raw = read_raw(path)?;
    let mut migrated = Migrated::default();
    // not settings at all: reading them says so
    if !raw.is_mapping() {
        return Ok(migrated);
    }
    let mut version = supported(&raw)?;
    if version >= last {
        return Ok(migrated);
    }
    let data_dir = path.parent().unwrap_or(Path::new("."));
    while version < last {
        backup(path, version)?;
        let step = steps::step(version, &raw);
        let notes = step.run(&mut raw, data_dir, &mut migrated.errors)?;
        let file = data_dir.join(format!("migration-{version}-to-{}.log", version + 1));
        if !notes.is_empty() {
            write_notes(&file, notes)?;
            migrated.notes.push(file);
        }
        version += 1;
    }
    let yaml = serde_yaml::to_string(&raw).map_err(anyhow::Error::from)?;
    FileWrite::new(path.to_path_buf(), yaml)
        .write()
        .map_err(|e| ConfigError::file(FileOp::Write, path, e))?;
    Ok(migrated)
}

/// zigbee2mqtt `SUPPORTED_VERSIONS`: none (1.x), 2, 3, 4 and the current one.
fn supported(raw: &Value) -> ConfigResult<u8> {
    let Some(v) = raw.get("version") else {
        return Ok(1);
    };
    let number = v.as_f64();
    (2..=CURRENT_VERSION)
        .find(|&n| number == Some(f64::from(n)))
        .ok_or_else(|| {
            let shown = serde_json::to_value(v).map_or_else(|_| "?".to_owned(), |j| js::string(&j));
            ConfigError::Other(anyhow::anyhow!(
                "Your configuration.yaml has an unsupported version {shown}, expected one of \
                 undefined,2,3,4,{CURRENT_VERSION}."
            ))
        })
}

/// zigbee2mqtt `backupSettings`: the file as it is, before the migration writes it.
fn backup(path: &Path, version: u8) -> ConfigResult<()> {
    let name = path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("configuration.yaml");
    let copy = path.with_file_name(name.replacen(".yaml", &format!("_backup_v{version}.yaml"), 1));
    std::fs::copy(path, &copy).map_err(|e| ConfigError::file(FileOp::Write, &copy, e))?;
    Ok(())
}

fn write_notes(file: &Path, mut notes: Vec<String>) -> ConfigResult<()> {
    notes.push(
        "For more details, see https://github.com/Koenkk/zigbee2mqtt/discussions/24198".into(),
    );
    FileWrite::new(file.to_path_buf(), notes.join("\r\n\r\n"))
        .write()
        .map_err(|e| ConfigError::file(FileOp::Write, file, e))
}

/// A path of keys into the document.
type KeyPath = Vec<String>;

/// The name JavaScript gives a key of the document (a group's `1:` is `"1"`).
fn key_name(key: &Value) -> Option<String> {
    match key {
        Value::String(s) => Some(s.clone()),
        Value::Number(n) => Some(n.to_string()),
        Value::Bool(b) => Some(b.to_string()),
        _ => None,
    }
}

/// The key of `map` named `name`.
fn find_key(map: &Mapping, name: &str) -> Option<Value> {
    map.keys()
        .find(|k| key_name(k).as_deref() == Some(name))
        .cloned()
}

fn child<'v>(value: &'v Value, name: &str) -> Option<&'v Value> {
    let map = value.as_mapping()?;
    map.get(find_key(map, name)?)
}

/// JavaScript's truthiness of a value.
fn truthy(v: &Value) -> bool {
    match v {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64().is_some_and(|n| n != 0.0 && !n.is_nan()),
        Value::String(s) => !s.is_empty(),
        Value::Sequence(_) | Value::Mapping(_) | Value::Tagged(_) => true,
    }
}

/// zigbee2mqtt `getValue`: whether the path is there (its last key, even with `null`), and the
/// value. A missing or falsy step on the way makes the path invalid.
fn get<'v>(root: &'v Value, path: &[String]) -> Option<&'v Value> {
    let (last, parents) = path.split_last()?;
    let mut current = root;
    for key in parents {
        current = child(current, key).filter(|v| truthy(v))?;
    }
    child(current, last)
}

/// zigbee2mqtt `setValue`: sets the value at the path; with `create`, a missing or falsy step on
/// the way becomes an empty object. Whether it was set.
fn set(root: &mut Value, path: &[String], value: Value, create: bool) -> bool {
    let Some((last, parents)) = path.split_last() else {
        return false;
    };
    let mut current = root;
    for name in parents {
        let Some(map) = current.as_mapping_mut() else {
            return false;
        };
        let key = find_key(map, name).unwrap_or_else(|| Value::String(name.clone()));
        if !map.get(&key).is_some_and(truthy) {
            if !create {
                return false;
            }
            map.insert(key.clone(), Value::Mapping(Mapping::new()));
        }
        let Some(next) = map.get_mut(&key) else {
            return false;
        };
        current = next;
    }
    let Some(map) = current.as_mapping_mut() else {
        return false;
    };
    let key = find_key(map, last).unwrap_or_else(|| Value::String(last.clone()));
    map.insert(key, value);
    true
}

/// Removes the last key of the path (zigbee2mqtt sets it to `undefined`, which its writing
/// leaves out).
fn remove(root: &mut Value, path: &[String]) {
    let Some((last, parents)) = path.split_last() else {
        return;
    };
    let mut current = root;
    for name in parents {
        let Some(next) = current.as_mapping_mut().and_then(|m| {
            let key = find_key(m, name)?;
            m.get_mut(key)
        }) else {
            return;
        };
        current = next;
    }
    if let Some(map) = current.as_mapping_mut()
        && let Some(key) = find_key(map, last)
    {
        map.shift_remove(key);
    }
}
