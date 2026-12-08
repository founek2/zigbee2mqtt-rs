//! Network parameters (`advanced.pan_id` / `ext_pan_id` / `network_key`) and zigbee2mqtt's
//! `!secret`-style value references.

use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};
use serde_json::Value as Json;

use super::env::{Applied, EnvOverrides, EnvVars, var_name};
use super::{Config, Settings};
use crate::util::FileWrite;

/// Network parameters taken from `advanced`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NetworkSettings {
    pub pan_id: u16,
    pub ext_pan_id: [u8; 8],
    pub network_key: [u8; 16],
    pub channel: u8,
}

impl Config {
    /// Network parameters like zigbee2mqtt: missing values are its defaults, `GENERATE` values are
    /// generated and written back (a generated `network_key` given as `!secret` reference to the
    /// referenced file), anything else invalid is an error (never silently replaced).
    pub fn network(&mut self) -> Result<NetworkSettings> {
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
                    Some((file, ref_key)) => write_ref(&file, &ref_key, value)?,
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
        Ok(NetworkSettings {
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

/// Typed settings of the raw document, with `!secret`-style references resolved (the raw document
/// keeps the references, so write-backs never copy secrets into configuration.yaml), and the
/// `ZIGBEE2MQTT_CONFIG_*` variables applied over them (also only to the typed settings).
pub(super) fn settings_of(
    raw: &serde_yaml::Value,
    config: &Path,
    env: &EnvVars,
) -> Result<(Settings, Vec<Applied>)> {
    let mut resolved = raw.clone();
    let mut env = env.clone();
    for (section, key) in VALUE_REFS {
        if let Some(value) = resolved.get_mut(section).and_then(|s| s.get_mut(key))
            && let Some(referenced) = value
                .as_str()
                .map(|text| resolve_ref(text, &format!("{section}.{key}"), config))
                .transpose()?
                .flatten()
        {
            *value = referenced;
        }
        // a variable can be a reference too (zigbee2mqtt writes it to the file, then reads it)
        let var = var_name(&[section, key]);
        if let Some(referenced) = env
            .get(&var)
            .map(|text| resolve_ref(text, &var, config))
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
    let mut settings: Settings = serde_yaml::from_value(resolved)?;
    let applied = EnvOverrides::apply(&env, &mut settings)?;
    Ok((settings, applied))
}

/// The value `text` refers to (`'!secret network_key'`), `None` when it is no reference; `label`
/// names the setting in errors.
fn resolve_ref(text: &str, label: &str, config: &Path) -> Result<Option<serde_yaml::Value>> {
    let Some((file, ref_key)) = parse_value_ref(text) else {
        return Ok(None);
    };
    let path = data_dir(config).join(&file);
    let content = std::fs::read_to_string(&path)
        .with_context(|| format!("{label}: reading {}", path.display()))?;
    let doc: serde_yaml::Value = serde_yaml::from_str(&content)
        .with_context(|| format!("{label}: parsing {}", path.display()))?;
    doc.get(ref_key.as_str())
        .cloned()
        .map(Some)
        .with_context(|| format!("{label}: no '{ref_key}' in {}", path.display()))
}

/// Writes `key` of a referenced YAML file (zigbee2mqtt `yaml.updateIfChanged`).
fn write_ref(file: &Path, key: &str, value: serde_yaml::Value) -> Result<()> {
    let mut doc: serde_yaml::Value = match std::fs::read_to_string(file) {
        Ok(text) => {
            serde_yaml::from_str(&text).with_context(|| format!("parsing {}", file.display()))?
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
        .with_context(|| format!("writing {}", file.display()))
}

/// A network parameter: `None` for `GENERATE`, an error for anything `parse` rejects (the value
/// is not printed, it may be the network key).
fn network_value<T>(v: &Json, key: &str, parse: impl Fn(&Json) -> Option<T>) -> Result<Option<T>> {
    if v.as_str() == Some("GENERATE") {
        return Ok(None);
    }
    match parse(v) {
        Some(v) => Ok(Some(v)),
        None => bail!(
            "invalid advanced.{key} in configuration.yaml: expected {} or 'GENERATE'",
            match key {
                "pan_id" => "a number (0 - 65535)",
                "ext_pan_id" => "a list of 8 bytes",
                _ => "a list of 16 bytes",
            }
        ),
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
        cfg.ensure_device(crate::types::Ieee(0x11)).unwrap();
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
