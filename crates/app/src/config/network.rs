//! Network parameters (`advanced.pan_id` / `ext_pan_id` / `network_key`) and zigbee2mqtt's
//! `!secret`-style value references.

use std::collections::BTreeMap;
use std::collections::btree_map::Entry;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use serde_json::Value as Json;
use serde_path_to_error::Segment;

use super::env::{Applied, EnvOverrides, EnvVars, var_name};
use super::values::NOT_ALLOWED;
use super::{Config, ConfigError, ConfigResult, FileOp, Settings};
use adapter::NetworkConfig;
use model::util::FileWrite;

impl Config {
    /// Network parameters like zigbee2mqtt: missing values are its defaults, `GENERATE` values are
    /// generated and written back (a generated `network_key` given as `!secret` reference to the
    /// referenced file), anything else invalid is an error (never silently replaced).
    pub fn network(&mut self) -> ConfigResult<NetworkConfig> {
        let a = self.settings.advanced.clone();
        let pan_id = network_value(&a.pan_id, "pan_id", |v| {
            v.as_u64().and_then(|v| u16::try_from(v).ok())
        })?;
        let ext_pan_id = network_value(&a.ext_pan_id, "ext_pan_id", |v| {
            serde_json::from_value::<[u8; 8]>(v.clone()).ok()
        })?;
        let network_key = network_value(&a.network_key, "network_key", |v| {
            serde_json::from_value::<[u8; 16]>(v.clone()).ok()
        })?;
        let mut generated: Vec<(&str, serde_yaml::Value)> = vec![];
        let pan_id = pan_id.unwrap_or_else(|| {
            let v = rand::random_range(0x0001..0xfff7);
            generated.push(("pan_id", v.into()));
            v
        });
        let ext_pan_id = ext_pan_id.unwrap_or_else(|| {
            let v: [u8; 8] = rand::random();
            generated.push(("ext_pan_id", v.iter().map(|b| u64::from(*b)).collect()));
            v
        });
        let network_key = network_key.unwrap_or_else(|| {
            let v: [u8; 16] = rand::random();
            generated.push(("network_key", v.iter().map(|b| u64::from(*b)).collect()));
            v
        });
        if !generated.is_empty() {
            let names: Vec<&str> = generated.iter().map(|(k, _)| *k).collect();
            for (key, value) in generated {
                match self.value_ref("advanced", key) {
                    Some((file, ref_key)) => {
                        let doc = write_ref(&file, &ref_key, value)?;
                        self.refs.0.insert(file, doc);
                    }
                    None => {
                        self.section("advanced").insert(key.into(), value);
                    }
                }
            }
            // before the network is formed with them
            self.changed()?;
            self.write_now()?;
            tracing::info!(
                "Generated new network parameters ({}) and saved them",
                names.join(", ")
            );
        }
        Ok(NetworkConfig {
            pan_id,
            ext_pan_id,
            network_key,
            channel: a.channel,
        })
    }

    /// The file a setting given as a `!file key` reference points to (relative to the data
    /// directory), with the key.
    fn value_ref(&self, section: &str, key: &str) -> Option<(PathBuf, String)> {
        let text = self.raw.get(section)?.get(key)?.as_str()?;
        let (file, key) = parse_value_ref(text)?;
        Some((data_dir(&self.path).join(file), key))
    }
}

/// The setting value references zigbee2mqtt resolves (`'!secret network_key'` reads
/// `network_key` from `secret.yaml` in the data directory).
const VALUE_REFS: [(&str, &str); 5] = [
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
#[derive(Default)]
pub(super) struct RefFiles(BTreeMap<PathBuf, serde_yaml::Value>);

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
            if let Entry::Vacant(entry) = files.0.entry(path) {
                let path = entry.key();
                let doc = parse_ref_file(&label, path, std::fs::read_to_string(path))?;
                entry.insert(doc);
            }
        }
        Ok(files)
    }

    pub(super) fn extend(&mut self, files: Vec<(PathBuf, serde_yaml::Value)>) {
        self.0.extend(files);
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
    pub fn unread_refs(&self, options: &serde_json::Map<String, Json>) -> Vec<(String, PathBuf)> {
        let Ok(options) = serde_yaml::to_value(options) else {
            return vec![];
        };
        referenced_files(&options, None, &self.path)
            .into_iter()
            .filter(|(_, path)| !self.refs.0.contains_key(path))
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

/// Typed settings of the raw document, with `!secret`-style references resolved from `files`
/// (the raw document keeps the references, so write-backs never copy secrets into
/// configuration.yaml), and the `ZIGBEE2MQTT_CONFIG_*` variables applied over them (also only to
/// the typed settings).
pub(super) fn settings_of(
    raw: &serde_yaml::Value,
    config: &Path,
    env: &EnvVars,
    files: &RefFiles,
) -> Result<(Settings, Vec<Applied>)> {
    let resolve = |text: &str, label: &str| resolve_ref(text, label, config, files);
    let mut resolved = raw.clone();
    let mut env = env.clone();
    for (section, key) in VALUE_REFS {
        if let Some(value) = resolved.get_mut(section).and_then(|s| s.get_mut(key))
            && let Some(referenced) = value
                .as_str()
                .map(|text| resolve(text, &format!("{section}.{key}")))
                .transpose()?
                .flatten()
        {
            *value = referenced;
        }
        // a variable can be a reference too (zigbee2mqtt writes it to the file, then reads it)
        let var = var_name(&[section, key]);
        if let Some(referenced) = env
            .get(&var)
            .map(|text| resolve(text, &var))
            .transpose()?
            .flatten()
        {
            let text = match referenced {
                serde_yaml::Value::String(s) => s,
                other => serde_json::to_string(&other)?,
            };
            env.set(&var, text);
        }
    }
    let mut settings: Settings = serde_path_to_error::deserialize(resolved)
        .map_err(|e| ConfigError::invalid(invalid_setting(&e)))?;
    let applied = EnvOverrides::apply(&env, &mut settings)?;
    Ok((settings, applied))
}

/// An invalid setting worded like zigbee2mqtt (`${instancePath} ${message}` of ajv): the path
/// `/`-separated, `advanced/last_seen must be equal to one of the allowed values`. serde's
/// messages (wrong types) follow the path after a colon.
fn invalid_setting(e: &serde_path_to_error::Error<serde_yaml::Error>) -> String {
    let path: Vec<String> = e
        .path()
        .iter()
        .map(|segment| match segment {
            Segment::Seq { index } => index.to_string(),
            Segment::Map { key } => key.clone(),
            Segment::Enum { variant } => variant.clone(),
            Segment::Unknown => "?".into(),
        })
        .collect();
    let path = path.join("/");
    let message = e.inner().to_string();
    match (path.is_empty(), message == NOT_ALLOWED) {
        (true, _) => message,
        (false, true) => format!("{path} {message}"),
        (false, false) => format!("{path}: {message}"),
    }
}

/// The value `text` refers to (`'!secret network_key'`), `None` when it is no reference; `label`
/// names the setting in errors.
fn resolve_ref(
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
        .0
        .get(&path)
        .with_context(|| format!("{label}: {} was not read", path.display()))?;
    doc.get(ref_key.as_str()).cloned().map(Some).ok_or_else(|| {
        let message = format!("{label}: no '{ref_key}' in {}", path.display());
        ConfigError::invalid(message).into()
    })
}

/// Writes `key` of a referenced YAML file (zigbee2mqtt `yaml.updateIfChanged`), returns the
/// written document. At startup only: it reads and writes with `std::fs`.
fn write_ref(file: &Path, key: &str, value: serde_yaml::Value) -> Result<serde_yaml::Value> {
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

/// A network parameter: `None` for `GENERATE`, an error for anything `parse` rejects (the value
/// is not printed, it may be the network key).
fn network_value<T>(
    v: &Json,
    key: &str,
    parse: impl Fn(&Json) -> Option<T>,
) -> ConfigResult<Option<T>> {
    if v.as_str() == Some("GENERATE") {
        return Ok(None);
    }
    match parse(v) {
        Some(v) => Ok(Some(v)),
        None => Err(ConfigError::invalid(format!(
            "invalid advanced.{key} in configuration.yaml: expected {} or 'GENERATE'",
            match key {
                "pan_id" => "a number (0 - 65535)",
                "ext_pan_id" => "a list of 8 bytes",
                _ => "a list of 16 bytes",
            }
        ))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn config_in(name: &str, files: &[(&str, &str)]) -> (PathBuf, Config) {
        let dir = std::env::temp_dir().join(format!("z2m-config-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        for (f, text) in files {
            std::fs::write(dir.join(f), text).unwrap();
        }
        let cfg = Config::load(&dir.join("configuration.yaml")).unwrap();
        (dir, cfg)
    }

    #[test]
    fn missing_network_settings_are_zigbee2mqtt_defaults() {
        let yaml = "mqtt:\n  server: mqtt://broker\n";
        let (dir, mut cfg) = config_in("defaults", &[("configuration.yaml", yaml)]);
        let n = cfg.network().unwrap();
        assert_eq!(n.pan_id, 0x1a62);
        assert_eq!(n.ext_pan_id, [0xdd; 8]);
        assert_eq!(
            n.network_key,
            [1, 3, 5, 7, 9, 11, 13, 15, 0, 2, 4, 6, 8, 10, 12, 13]
        );
        let after = std::fs::read_to_string(dir.join("configuration.yaml")).unwrap();
        assert_eq!(after, yaml, "nothing written back");
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn only_generate_values_are_generated_and_written_back() {
        let yaml = "advanced:\n  pan_id: 6754\n  ext_pan_id: GENERATE\n  network_key: GENERATE\n";
        let (dir, mut cfg) = config_in("generate", &[("configuration.yaml", yaml)]);
        let n = cfg.network().unwrap();
        assert_eq!(n.pan_id, 6754);
        let mut again = Config::load(&dir.join("configuration.yaml")).unwrap();
        assert_eq!(again.network().unwrap(), n, "generated values were saved");
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn invalid_network_settings_are_an_error_and_not_replaced() {
        for (name, yaml) in [
            ("quoted", "advanced:\n  pan_id: '6754'\n"),
            ("short", "advanced:\n  network_key: [1, 2, 3]\n"),
            (
                "byte",
                "advanced:\n  ext_pan_id: [1, 2, 3, 4, 5, 6, 7, 300]\n",
            ),
        ] {
            let (dir, mut cfg) = config_in(name, &[("configuration.yaml", yaml)]);
            assert!(cfg.network().is_err(), "{name}");
            let after = std::fs::read_to_string(dir.join("configuration.yaml")).unwrap();
            assert_eq!(after, yaml, "{name}: file untouched");
            let _ = std::fs::remove_dir_all(dir);
        }
    }

    #[test]
    fn secret_references_are_resolved_and_kept() {
        let key = "[2, 4, 6, 8, 10, 12, 14, 16, 1, 3, 5, 7, 9, 11, 13, 15]";
        let yaml = "mqtt:\n  password: '!secret mqtt_password'\nadvanced:\n  pan_id: 6754\n  ext_pan_id: [1, 2, 3, 4, 5, 6, 7, 8]\n  network_key: '!secret network_key'\n";
        let secret = format!("network_key: {key}\nmqtt_password: pw\n");
        let (dir, mut cfg) = config_in(
            "secret",
            &[("configuration.yaml", yaml), ("secret.yaml", &secret)],
        );
        assert_eq!(cfg.settings.mqtt.password.as_deref(), Some("pw"));
        let n = cfg.network().unwrap();
        assert_eq!(
            n.network_key,
            [2, 4, 6, 8, 10, 12, 14, 16, 1, 3, 5, 7, 9, 11, 13, 15]
        );
        // a write-back keeps the references
        cfg.ensure_device(protocol::types::Ieee(0x11)).unwrap();
        let after = std::fs::read_to_string(dir.join("configuration.yaml")).unwrap();
        assert!(after.contains("!secret network_key") && after.contains("!secret mqtt_password"));
        assert_eq!(cfg.settings.mqtt.password.as_deref(), Some("pw"));
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn generated_secret_network_key_goes_to_the_secret_file() {
        let yaml = "advanced:\n  network_key: '!secret network_key'\n";
        let (dir, mut cfg) = config_in(
            "secret-gen",
            &[
                ("configuration.yaml", yaml),
                ("secret.yaml", "network_key: GENERATE\n"),
            ],
        );
        let n = cfg.network().unwrap();
        assert!(
            std::fs::read_to_string(dir.join("configuration.yaml"))
                .unwrap()
                .contains("!secret network_key")
        );
        let mut again = Config::load(&dir.join("configuration.yaml")).unwrap();
        assert_eq!(again.network().unwrap().network_key, n.network_key);
        // a missing secret file is an error, not a new key
        std::fs::remove_file(dir.join("secret.yaml")).unwrap();
        assert!(Config::load(&dir.join("configuration.yaml")).is_err());
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn value_refs_parse_like_zigbee2mqtt() {
        assert_eq!(
            parse_value_ref("!secret network_key"),
            Some(("secret.yaml".into(), "network_key".into()))
        );
        assert_eq!(
            parse_value_ref("!creds.yml user"),
            Some(("creds.yml".into(), "user".into()))
        );
        assert_eq!(parse_value_ref("plain"), None);
        assert_eq!(parse_value_ref("!nokey"), None);
    }
}
