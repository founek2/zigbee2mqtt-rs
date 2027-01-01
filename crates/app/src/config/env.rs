//! Settings overridden by `ZIGBEE2MQTT_CONFIG_*` environment variables (zigbee2mqtt
//! `applyEnvironmentVariables`): `ZIGBEE2MQTT_CONFIG_SERIAL_PORT` sets `serial.port`.
//!
//! The variable of a setting is its path, upper case, joined by `_`. The structs of the settings
//! derive `EnvOverride` (crate `zigbee2mqtt-rs-derive`), which walks their fields; the value
//! types below parse a variable like zigbee2mqtt does by the schema type of the setting.
//!
//! Unlike zigbee2mqtt, the overrides are applied to the typed settings only and never written to
//! configuration.yaml: removing a variable brings back the value of the file.

use std::collections::BTreeMap;
use std::path::PathBuf;

use anyhow::Result;
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::Value as Json;

const PREFIX: &str = "ZIGBEE2MQTT_CONFIG";

/// The variable of the setting at `path`: `["serial", "port"]` -> `ZIGBEE2MQTT_CONFIG_SERIAL_PORT`.
pub(super) fn var_name(path: &[&str]) -> String {
    let mut name = PREFIX.to_string();
    for key in path {
        name.push('_');
        name.push_str(&key.to_uppercase());
    }
    name
}

/// The non-empty `ZIGBEE2MQTT_CONFIG_*` variables (zigbee2mqtt ignores empty ones).
#[derive(Debug, Clone, Default)]
pub struct EnvVars(BTreeMap<String, String>);

impl EnvVars {
    pub fn from_process() -> Self {
        Self::from_vars(
            std::env::vars_os()
                .filter_map(|(k, v)| Some((k.into_string().ok()?, v.into_string().ok()?))),
        )
    }

    pub fn from_vars<K: Into<String>, V: Into<String>>(
        vars: impl IntoIterator<Item = (K, V)>,
    ) -> Self {
        let prefix = format!("{PREFIX}_");
        Self(
            vars.into_iter()
                .map(|(k, v)| (k.into(), v.into()))
                .filter(|(k, v)| k.starts_with(&prefix) && !v.is_empty())
                .collect(),
        )
    }

    pub(super) fn get(&self, name: &str) -> Option<&str> {
        self.0.get(name).map(String::as_str)
    }

    pub(super) fn set(&mut self, name: &str, value: String) {
        self.0.insert(name.to_string(), value);
    }

    /// Variables no setting took (misspelled, or a setting this program doesn't use).
    pub(super) fn unused<'a>(&'a self, applied: &'a [Applied]) -> impl Iterator<Item = &'a str> {
        self.0
            .keys()
            .map(String::as_str)
            .filter(|name| !applied.iter().any(|a| a.var == *name))
    }
}

/// A setting taken from its variable, and its value as applied.
#[derive(Debug, Clone, PartialEq)]
pub struct Applied {
    pub(super) path: Vec<&'static str>,
    pub(super) var: String,
    pub(super) value: Json,
}

/// The variables, and the settings taken from them so far.
pub struct EnvOverrides {
    vars: EnvVars,
    applied: Vec<Applied>,
}

impl EnvOverrides {
    /// Applies the variables to `settings`; returns the settings taken from them.
    pub(super) fn apply<T: EnvField>(vars: &EnvVars, settings: &mut T) -> Result<Vec<Applied>> {
        let mut env = Self {
            vars: vars.clone(),
            applied: vec![],
        };
        settings.apply_env(&mut env, &mut vec![])?;
        Ok(env.applied)
    }

    /// A whole section from its variable (`ZIGBEE2MQTT_CONFIG_FRONTEND='{"port": 9000}'`):
    /// zigbee2mqtt `JSON.parse`s it in place of the file's section, and fills in the defaults.
    /// The variables of its settings apply after it. Settings structs call it through
    /// `#[derive(EnvOverride)]`.
    pub(crate) fn section<T: DeserializeOwned>(
        &mut self,
        section: &mut T,
        path: &[&'static str],
    ) -> Result<()> {
        let var = var_name(path);
        let Some(text) = self.vars.get(&var).filter(|_| !path.is_empty()) else {
            return Ok(());
        };
        let invalid =
            |e: String| anyhow::Error::new(super::ConfigError::invalid(format!("{var}: {e}")));
        let value: Json = json(text).map_err(invalid)?;
        *section = serde_json::from_value(value.clone()).map_err(|e| invalid(e.to_string()))?;
        self.applied.push(Applied {
            path: path.to_vec(),
            var,
            value,
        });
        Ok(())
    }

    fn value<T: FromEnv>(&mut self, field: &mut T, path: &[&'static str]) -> Result<()> {
        let var = var_name(path);
        let Some(text) = self.vars.get(&var) else {
            return Ok(());
        };
        *field = T::from_env(text)
            .map_err(|e| anyhow::Error::new(super::ConfigError::invalid(format!("{var}: {e}"))))?;
        let value = serde_json::to_value(&*field)?;
        self.applied.push(Applied {
            path: path.to_vec(),
            var,
            value,
        });
        Ok(())
    }
}

/// A setting (or a struct of settings) that a variable can override. Settings structs derive it
/// with `#[derive(EnvOverride)]`.
pub(crate) trait EnvField {
    /// Overrides the setting at `path` from its variable (a struct: each of its fields).
    fn apply_env(&mut self, env: &mut EnvOverrides, path: &mut Vec<&'static str>) -> Result<()>;
}

/// A setting value parsed from a variable.
trait FromEnv: Sized + Serialize {
    fn from_env(text: &str) -> Result<Self, String>;
}

macro_rules! value_fields {
    ($($t:ty),* $(,)?) => {$(
        impl EnvField for $t {
            fn apply_env(
                &mut self,
                env: &mut EnvOverrides,
                path: &mut Vec<&'static str>,
            ) -> Result<()> {
                env.value(self, path)
            }
        }
    )*};
}

value_fields!(
    String,
    PathBuf,
    bool,
    u8,
    u16,
    u32,
    u64,
    i8,
    f64,
    Json,
    Vec<String>,
    serde_json::Map<String, Json>,
    super::Output,
    super::LogLevel,
    super::LastSeen,
    BTreeMap<String, super::LogLevel>,
    Vec<super::LogOutput>,
);

impl<T: FromEnv> EnvField for Option<T> {
    fn apply_env(&mut self, env: &mut EnvOverrides, path: &mut Vec<&'static str>) -> Result<()> {
        env.value(self, path)
    }
}

impl<T: FromEnv> FromEnv for Option<T> {
    fn from_env(text: &str) -> Result<Self, String> {
        T::from_env(text).map(Some)
    }
}

impl FromEnv for String {
    fn from_env(text: &str) -> Result<Self, String> {
        Ok(text.to_string())
    }
}

impl FromEnv for PathBuf {
    fn from_env(text: &str) -> Result<Self, String> {
        Ok(text.into())
    }
}

/// zigbee2mqtt: `value.toLowerCase() === "true"`, anything else is `false`.
impl FromEnv for bool {
    fn from_env(text: &str) -> Result<Self, String> {
        Ok(text.eq_ignore_ascii_case("true"))
    }
}

/// zigbee2mqtt `value * 1` (JavaScript `Number`: `0x1f90`, ` 12 `, `1e3`); what would be `NaN`
/// there is an error here.
fn number(text: &str) -> Result<f64, String> {
    let n = protocol::js::number(&Json::String(text.to_string()));
    if n.is_nan() {
        return Err(format!("'{text}' is not a number"));
    }
    Ok(n)
}

impl FromEnv for f64 {
    fn from_env(text: &str) -> Result<Self, String> {
        number(text)
    }
}

macro_rules! integers {
    ($($t:ty),*) => {$(
        impl FromEnv for $t {
            fn from_env(text: &str) -> Result<Self, String> {
                protocol::js::number_to_string(number(text)?)
                    .parse()
                    .map_err(|_| format!("'{text}' is not a valid {}", stringify!($t)))
            }
        }
    )*};
}

integers!(u8, u16, u32, u64, i8);

/// A setting of several types or an object / array (`pan_id`, `network_key`): zigbee2mqtt
/// `JSON.parse`, the text itself when that fails (`GENERATE`).
impl FromEnv for Json {
    fn from_env(text: &str) -> Result<Self, String> {
        Ok(serde_json::from_str(text).unwrap_or_else(|_| Json::String(text.to_string())))
    }
}

impl FromEnv for serde_json::Map<String, Json> {
    fn from_env(text: &str) -> Result<Self, String> {
        json(text)
    }
}

/// Enum settings (`advanced.output`, ...): their value as text.
macro_rules! names {
    ($($t:ty),*) => {$(
        impl FromEnv for $t {
            fn from_env(text: &str) -> Result<Self, String> {
                text.parse().map_err(|e| format!("'{text}' {e}"))
            }
        }
    )*};
}

names!(super::Output, super::LogLevel, super::LastSeen);

impl FromEnv for Vec<String> {
    fn from_env(text: &str) -> Result<Self, String> {
        json(text)
    }
}

/// `["console","file"]`, as zigbee2mqtt `JSON.parse`s an array.
impl FromEnv for Vec<super::LogOutput> {
    fn from_env(text: &str) -> Result<Self, String> {
        json(text)
    }
}

/// `log_namespaced_levels` as a JSON object.
impl FromEnv for BTreeMap<String, super::LogLevel> {
    fn from_env(text: &str) -> Result<Self, String> {
        json(text)
    }
}

/// `log_syslog` as a JSON object.
impl FromEnv for super::SyslogSettings {
    fn from_env(text: &str) -> Result<Self, String> {
        json(text)
    }
}

fn json<T: DeserializeOwned>(text: &str) -> Result<T, String> {
    serde_json::from_str(text).map_err(|e| format!("'{text}' is not valid: {e}"))
}

/// Sets the value at `path` of the JSON object `config` (objects created on the way).
pub(super) fn set_path(config: &mut Json, path: &[&str], value: Json) {
    let Some((last, parents)) = path.split_last() else {
        return;
    };
    let mut node = config;
    for key in parents {
        if !node.get(*key).is_some_and(Json::is_object) {
            node[*key] = Json::Object(serde_json::Map::new());
        }
        node = &mut node[*key];
    }
    if node.is_object() {
        node[*last] = value;
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::super::tests::config_env;

    /// zigbee2mqtt `applyEnvironmentVariables`: a section's variable is `JSON.parse`d in place
    /// of the file's section (the defaults fill in the rest), the variables of its settings
    /// apply after it.
    #[test]
    fn a_section_variable_replaces_the_section() {
        let c = config_env(
            "section",
            "frontend:\n  port: 8080\n  auth_token: secret\n  base_url: /z2m\n",
            &[
                (
                    "ZIGBEE2MQTT_CONFIG_FRONTEND",
                    r#"{"enabled":true,"port":9000}"#,
                ),
                ("ZIGBEE2MQTT_CONFIG_FRONTEND_PORT", "9001"),
            ],
        );
        let f = &c.settings().frontend;
        assert!(f.enabled);
        assert_eq!(f.port, 9001);
        assert_eq!(f.auth_token, None);
        assert_eq!(f.base_url, "/");
        let info = &c.info_json()["frontend"];
        assert_eq!(
            (&info["enabled"], &info["port"], &info["base_url"]),
            (&json!(true), &json!(9001), &json!("/"))
        );
        assert_eq!(
            c.env_notes().applied,
            [
                "ZIGBEE2MQTT_CONFIG_FRONTEND",
                "ZIGBEE2MQTT_CONFIG_FRONTEND_PORT"
            ]
        );
    }

    /// A section's variable that isn't a valid section stops the start (zigbee2mqtt keeps the
    /// text, which its schema refuses).
    #[test]
    fn an_invalid_section_variable_is_an_error() {
        let dir = std::env::temp_dir().join(format!("z2m-rs-env-section-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("configuration.yaml");
        std::fs::write(&path, "").unwrap();
        for text in ["not json", r#"{"port":"abc"}"#] {
            let env = super::EnvVars::from_vars([("ZIGBEE2MQTT_CONFIG_FRONTEND", text)]);
            let err = super::super::Config::load_with_env(&path, env)
                .err()
                .unwrap();
            assert!(
                format!("{err:#}").contains("ZIGBEE2MQTT_CONFIG_FRONTEND: "),
                "{err:#}"
            );
        }
        let _ = std::fs::remove_dir_all(dir);
    }

    /// The notes of the variables, logged once the log is set up.
    #[test]
    fn the_notes_are_returned() {
        let c = config_env(
            "notes",
            "",
            &[
                ("ZIGBEE2MQTT_CONFIG_SERIAL_PORT", "/dev/x"),
                ("ZIGBEE2MQTT_CONFIG_NOT_A_SETTING", "x"),
            ],
        );
        assert_eq!(
            c.env_notes(),
            super::super::EnvNotes {
                applied: vec!["ZIGBEE2MQTT_CONFIG_SERIAL_PORT".into()],
                unused: vec!["ZIGBEE2MQTT_CONFIG_NOT_A_SETTING".into()],
            }
        );
    }
}
