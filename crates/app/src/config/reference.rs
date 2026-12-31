//! The settings reference of the documentation site (`zigbee2mqtt-rs print-definition --settings`): every
//! setting with its doc comment, type, default, whether a change needs a restart and its
//! `ZIGBEE2MQTT_CONFIG_*` variable. Settings structs derive [`SettingsDoc`]
//! (`#[derive(SettingsDoc)]`); the fields' doc comments are the reference's text.

use std::collections::BTreeMap;
use std::path::PathBuf;

use serde::Serialize;
use serde_json::{Map, Value as Json};

use super::{RequiresRestart, Settings, env};

/// A setting, or a struct of settings, the reference describes.
pub(crate) trait SettingsDoc {
    /// The type as the reference shows it (`string`, `number`, `object`, ..).
    fn kind() -> String;

    /// The settings below this one (a struct's fields).
    fn fields() -> Vec<DocField> {
        vec![]
    }

    /// The default shown (`None` for a struct, whose settings show theirs, and for a setting that
    /// is unset by default).
    fn default_value(&self) -> Option<Json> {
        None
    }
}

/// A node of the settings tree, as `#[derive(SettingsDoc)]` describes it.
#[derive(Debug, Clone)]
pub struct DocField {
    key: &'static str,
    doc: &'static str,
    pub(crate) kind: String,
    default: Option<Json>,
    /// overridden by a `ZIGBEE2MQTT_CONFIG_*` variable
    env: bool,
    /// a struct whose variable sets all of it, as JSON
    env_json: bool,
    /// zigbee2mqtt's schema `minimum` / `maximum` (`#[validate(range(..))]`)
    minimum: Option<f64>,
    maximum: Option<f64>,
    status: Status,
    children: Vec<DocField>,
}

impl DocField {
    pub(crate) fn new<T: SettingsDoc>(
        key: &'static str,
        doc: &'static str,
        default: &T,
        env: bool,
        own: bool,
    ) -> Self {
        Self {
            key,
            doc,
            kind: T::kind(),
            default: default.default_value(),
            env,
            env_json: false,
            minimum: None,
            maximum: None,
            status: if own { Status::Own } else { Status::Supported },
            children: T::fields(),
        }
    }

    /// A zigbee2mqtt setting that is read but has no effect.
    pub(crate) fn unsupported(key: &'static str) -> Self {
        Self {
            key,
            doc: "",
            kind: String::new(),
            default: None,
            env: false,
            env_json: false,
            minimum: None,
            maximum: None,
            status: Status::Unsupported,
            children: vec![],
        }
    }

    /// `#[settings_doc(env_json)]`: one variable for the whole struct (`log_syslog`).
    pub(crate) fn env_json(&mut self) {
        self.env_json = true;
    }

    /// `#[validate(range(min = .., max = ..))]`: the values the setting takes.
    pub(crate) fn range(&mut self, minimum: Option<f64>, maximum: Option<f64>) {
        (self.minimum, self.maximum) = (minimum, maximum);
    }

    /// `#[settings_doc(default = "..")]`: JSON text, else a string.
    pub(crate) fn default_text(&mut self, text: &str) {
        let value = serde_json::from_str(text).unwrap_or_else(|_| Json::from(text));
        self.default = Some(value);
    }

    /// The key a map's entries are shown with (`devices.<ieee>`), or, for a flattened map
    /// (no settings below it), the key of its keys (`<option>`).
    pub(crate) fn entry(&mut self, key: &'static str) {
        if self.children.is_empty() {
            self.key = key;
            self.kind = "any".into();
            self.default = None;
        }
        for child in &mut self.children {
            child.key = key;
        }
    }
}

/// Whether zigbee2mqtt-rs acts on a setting.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Status {
    /// as in zigbee2mqtt
    Supported,
    /// a setting of zigbee2mqtt-rs only
    Own,
    /// a zigbee2mqtt setting that is read but has no effect
    Unsupported,
}

/// A setting of the reference.
#[derive(Debug, Clone, Serialize)]
pub struct SettingReference {
    /// `advanced.log_output`; a map's entries as `devices.<ieee>`
    pub path: String,
    /// `object` for a section
    pub kind: String,
    pub doc: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default: Option<Json>,
    /// the lowest value allowed (zigbee2mqtt's schema `minimum`)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub minimum: Option<Json>,
    /// the highest value allowed (zigbee2mqtt's schema `maximum`)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub maximum: Option<Json>,
    /// a change takes effect after a restart (settings only, not sections)
    pub restart: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub env: Option<String>,
    pub status: Status,
}

/// Every setting, depth first in the order of the settings structs.
pub fn settings_reference() -> Vec<SettingReference> {
    let mut out = vec![];
    walk(&Settings::fields(), &mut vec![], true, &mut out);
    out
}

fn walk(
    fields: &[DocField],
    path: &mut Vec<&'static str>,
    env: bool,
    out: &mut Vec<SettingReference>,
) {
    for field in fields {
        path.push(field.key);
        let env = env && field.env && field.status != Status::Unsupported;
        let leaf = field.children.is_empty();
        out.push(SettingReference {
            path: path.join("."),
            kind: field.kind.clone(),
            doc: field.doc.to_string(),
            default: field.default.clone(),
            minimum: field.minimum.map(protocol::js::number_json),
            maximum: field.maximum.map(protocol::js::number_json),
            restart: leaf
                && field.status != Status::Unsupported
                && Settings::requires_restart(path),
            env: (env && (leaf || field.env_json)).then(|| env::var_name(path)),
            status: field.status,
        });
        walk(&field.children, path, env && !field.env_json, out);
        path.pop();
    }
}

/// Values: their type, and their default as serialized.
macro_rules! values {
    ($($t:ty => $kind:literal),* $(,)?) => {$(
        impl SettingsDoc for $t {
            fn kind() -> String {
                $kind.into()
            }

            fn default_value(&self) -> Option<Json> {
                serde_json::to_value(self).ok()
            }
        }
    )*};
}

values!(
    String => "string",
    PathBuf => "string",
    bool => "boolean",
    u8 => "number",
    u16 => "number",
    u32 => "number",
    u64 => "number",
    i8 => "number",
    f64 => "number",
    Json => "any",
    Vec<String> => "list of strings",
    Map<String, Json> => "object",
);

/// `one of `a`, `b``: an enum setting's names.
pub(crate) fn one_of(names: &[&str]) -> String {
    let names: Vec<String> = names.iter().map(|n| format!("`{n}`")).collect();
    format!("one of {}", names.join(", "))
}

impl<T: SettingsDoc> SettingsDoc for Option<T> {
    fn kind() -> String {
        T::kind()
    }

    fn fields() -> Vec<DocField> {
        T::fields()
    }

    fn default_value(&self) -> Option<Json> {
        self.as_ref().and_then(T::default_value)
    }
}

/// `devices`, `groups`: an entry's settings below `<key>` ([`DocField::entry`] names it).
impl<T: SettingsDoc + Default> SettingsDoc for BTreeMap<String, T> {
    fn kind() -> String {
        "object".into()
    }

    fn fields() -> Vec<DocField> {
        vec![DocField::new::<T>("<key>", "", &T::default(), false, false)]
    }
}

#[cfg(test)]
mod tests;
