//! zigbee2mqtt's settings schema (`util/settings.schema.json`, which zigbee2mqtt checks with
//! ajv): the `validator` attributes on the settings structs (`#[validate(range(..))]`, and the
//! checks below for what a range can't say), their errors worded as ajv words them
//! (`advanced/channel must be <= 26`), the required keys, and zigbee2mqtt's other start checks
//! (`settings.ts` `validate`). `reference/tests.rs` checks the attributes against the schema.

use std::borrow::Cow;
use std::collections::{BTreeMap, HashMap};

use serde_json::Value as Json;
use validator::{Validate, ValidationError, ValidationErrors, ValidationErrorsKind};

use super::{Config, ConfigError, ConfigResult, DeviceSettings, GroupSettings, Settings};
use protocol::js;

/// The schema's `frontend.base_url` pattern.
pub(super) const BASE_URL_PATTERN: &str = r"^\/.*";
/// The schema's pattern of the keys of `devices`.
pub(super) const DEVICE_KEY_PATTERN: &str = r"^0x[\d\w]{16}$";
/// The schema's pattern of the keys of `groups`.
pub(super) const GROUP_KEY_PATTERN: &str = r"^[\w].*$";
/// The schema's `serial.adapter` values.
pub(super) const ADAPTERS: [&str; 7] = [
    "deconz", "zstack", "zigate", "ezsp", "ember", "zboss", "zoh",
];
/// The sections in the schema's order, the order ajv reports errors in.
const SECTIONS: [&str; 14] = [
    "homeassistant",
    "availability",
    "mqtt",
    "serial",
    "blocklist",
    "passlist",
    "map_options",
    "ota",
    "frontend",
    "devices",
    "groups",
    "device_options",
    "advanced",
    "health",
];

/// A check of ours that failed: its errors as ajv words them, without the path.
fn failed(messages: &[&str]) -> ValidationError {
    let mut e = ValidationError::new("messages");
    e.add_param(Cow::from("messages"), &messages);
    e
}

/// `frontend.base_url`: `^\/.*`.
pub(super) fn base_url(url: &str) -> Result<(), ValidationError> {
    if url.starts_with('/') {
        return Ok(());
    }
    Err(failed(&[&format!(
        "must match pattern \"{BASE_URL_PATTERN}\""
    )]))
}

/// `serial.adapter`: one of the schema's names.
pub(super) fn adapter(name: &str) -> Result<(), ValidationError> {
    if ADAPTERS.contains(&name) {
        return Ok(());
    }
    Err(failed(&["must be equal to one of the allowed values"]))
}

/// `advanced.pan_id`: a string (`GENERATE`) or a number from 1 to 65534 (`oneOf`).
pub(super) fn pan_id(value: &Json) -> Result<(), ValidationError> {
    const ONE_OF: &str = "must match exactly one schema in oneOf";
    match value {
        Json::String(_) => Ok(()),
        Json::Number(n) => match n.as_f64() {
            Some(n) if n < 1.0 => Err(failed(&["must be string", "must be >= 1", ONE_OF])),
            Some(n) if n > 65534.0 => Err(failed(&["must be string", "must be <= 65534", ONE_OF])),
            _ => Ok(()),
        },
        _ => Err(failed(&["must be string", "must be number", ONE_OF])),
    }
}

/// ajv's two errors of each key of `map` (the section `section`) that doesn't match the
/// `propertyNames` pattern.
fn property_names<T>(
    section: &str,
    map: &BTreeMap<String, T>,
    pattern: &str,
    matches: impl Fn(&str) -> bool,
    out: &mut Vec<PathError>,
) {
    for _ in map.keys().filter(|k| !matches(k)) {
        let path = vec![section.to_owned()];
        out.push((path.clone(), format!("must match pattern \"{pattern}\"")));
        out.push((path, "property name must be valid".to_owned()));
    }
}

/// JavaScript's `\w`.
fn word(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}

/// The keys of `devices`: `^0x[\d\w]{16}$`.
fn device_keys(devices: &BTreeMap<String, DeviceSettings>, out: &mut Vec<PathError>) {
    let matches = |key: &str| {
        key.strip_prefix("0x")
            .is_some_and(|rest| rest.chars().count() == 16 && rest.chars().all(word))
    };
    property_names("devices", devices, DEVICE_KEY_PATTERN, matches, out);
}

/// The keys of `groups`: `^[\w].*$` (`.` matches no line terminator).
fn group_keys(groups: &BTreeMap<String, GroupSettings>, out: &mut Vec<PathError>) {
    let matches = |key: &str| {
        let mut chars = key.chars();
        let terminator = |c: char| matches!(c, '\n' | '\r' | '\u{2028}' | '\u{2029}');
        chars.next().is_some_and(word) && !chars.any(terminator)
    };
    property_names("groups", groups, GROUP_KEY_PATTERN, matches, out);
}

/// An error at a path of keys.
type PathError = (Vec<String>, String);

/// ajv's texts of a failed check.
fn messages(e: &ValidationError) -> Vec<String> {
    let param = |name: &str| e.params.get(name);
    match e.code.as_ref() {
        "range" => {
            let value = param("value").map_or(f64::NAN, js::number);
            match (param("min"), param("max")) {
                (Some(min), _) if value < js::number(min) => {
                    vec![format!("must be >= {}", js::string(min))]
                }
                (_, Some(max)) => vec![format!("must be <= {}", js::string(max))],
                (Some(min), None) => vec![format!("must be >= {}", js::string(min))],
                (None, None) => vec![],
            }
        }
        "messages" => (param("messages")
            .and_then(Json::as_array)
            .into_iter()
            .flatten())
        .filter_map(|m| m.as_str().map(str::to_owned))
        .collect(),
        other => vec![format!("is invalid ({other})")],
    }
}

fn collect(errors: &ValidationErrors, path: &mut Vec<String>, out: &mut Vec<PathError>) {
    for (field, kind) in &errors.0 {
        path.push(field.to_string());
        match kind {
            ValidationErrorsKind::Field(list) => {
                for message in list.iter().flat_map(messages) {
                    out.push((path.clone(), message));
                }
            }
            ValidationErrorsKind::Struct(inner) => collect(inner, path, out),
            ValidationErrorsKind::List(items) => {
                for (index, inner) in items {
                    path.push(index.to_string());
                    collect(inner, path, out);
                    path.pop();
                }
            }
        }
        path.pop();
    }
}

/// `errors` in the schema's order (sections as in the schema, settings in a section as in the
/// settings structs), worded `${instancePath} ${message}` with the path `/`-separated.
fn ordered(mut errors: Vec<PathError>) -> Vec<String> {
    let reference: HashMap<String, usize> = (super::settings_reference().into_iter())
        .enumerate()
        .map(|(i, s)| (s.path, i))
        .collect();
    let key = |path: &[String]| {
        let section = path.first().map_or(0, |s| {
            SECTIONS
                .iter()
                .position(|x| x == s)
                .map_or(SECTIONS.len(), |i| i + 1)
        });
        (
            section,
            reference
                .get(&path.join("."))
                .copied()
                .unwrap_or(usize::MAX),
        )
    };
    errors.sort_by_key(|(path, _)| key(path));
    (errors.into_iter())
        .map(|(path, message)| format!("{} {message}", path.join("/")))
        .collect()
}

/// `homeassistant`, `frontend` and `availability` given as anything but an object (zigbee2mqtt
/// 1.x took `true` / `false`; the settings migration turns them into objects).
fn object_sections(raw: &serde_yaml::Value) -> Vec<PathError> {
    ["homeassistant", "frontend", "availability"]
        .into_iter()
        .filter(|section| raw.get(section).is_some_and(|v| !v.is_mapping()))
        .map(|section| (vec![section.to_owned()], "must be object".to_owned()))
        .collect()
}

/// The schema errors of `settings` and its document `raw` (not the required keys, which [`Config::required_errors`]
/// finds in the document).
fn schema_errors(settings: &Settings, raw: &serde_yaml::Value) -> Vec<PathError> {
    let mut out = object_sections(raw);
    if let Err(errors) = settings.validate() {
        collect(&errors, &mut vec![], &mut out);
    }
    device_keys(&settings.devices, &mut out);
    group_keys(&settings.groups, &mut out);
    out
}

/// zigbee2mqtt `apply`: the first schema error of the changed settings, required keys left
/// out (zigbee2mqtt's filter of the `required` keyword).
pub(super) fn first_error(settings: &Settings, raw: &serde_yaml::Value) -> ConfigResult<()> {
    match ordered(schema_errors(settings, raw)).into_iter().next() {
        Some(error) => Err(ConfigError::invalid(error)),
        None => Ok(()),
    }
}

impl Config {
    /// zigbee2mqtt `settings.validate()` at start: every error of the schema; when there is
    /// none, its other checks (friendly names, device icons, MQTT retention).
    pub fn validate(&self) -> ConfigResult<()> {
        let mut errors = schema_errors(&self.settings, &self.raw);
        errors.extend(self.required_errors());
        let errors = ordered(errors);
        if !errors.is_empty() {
            return Err(ConfigError::Invalid(errors));
        }
        let mut errors = self.entity_errors();
        if let Err(ConfigError::Invalid(retention)) = self.check_mqtt_retention() {
            errors.extend(retention);
        }
        if errors.is_empty() {
            Ok(())
        } else {
            Err(ConfigError::Invalid(errors))
        }
    }

    /// Whether `path` is in the document, or set by a `ZIGBEE2MQTT_CONFIG_*` variable
    /// (zigbee2mqtt applies them before it validates).
    fn given(&self, path: &[&str]) -> bool {
        let in_file = path.iter().try_fold(&self.raw, |v, k| v.get(k)).is_some();
        in_file || self.applied.iter().any(|a| a.path.starts_with(path))
    }

    /// The schema's `required` keys missing from the document. `mqtt.server` is required only
    /// with MQTT (`mqtt.enabled: false` is zigbee2mqtt-rs's own).
    fn required_errors(&self) -> Vec<PathError> {
        let mut out = vec![];
        let mut missing = |path: &[&str], key: &str| {
            let message = format!("must have required property '{key}'");
            out.push((path.iter().map(|k| (*k).to_owned()).collect(), message));
        };
        if !self.given(&["mqtt"]) {
            missing(&[], "mqtt");
        } else if self.settings.mqtt.enabled && !self.given(&["mqtt", "server"]) {
            missing(&["mqtt"], "server");
        }
        for kind in ["active", "passive"] {
            let section = ["availability", kind];
            let object = section.iter().try_fold(&self.raw, |v, k| v.get(k));
            if object.is_some_and(serde_yaml::Value::is_mapping)
                && !self.given(&["availability", kind, "timeout"])
            {
                missing(&section, "timeout");
            }
        }
        for section in ["devices", "groups"] {
            let Some(entries) = self
                .raw
                .get(section)
                .and_then(serde_yaml::Value::as_mapping)
            else {
                continue;
            };
            for (key, entry) in entries {
                if entry.get("friendly_name").is_none()
                    && let Some(key) = key
                        .as_str()
                        .map(str::to_owned)
                        .or_else(|| key.as_u64().map(|n| n.to_string()))
                {
                    out.push((
                        vec![section.to_owned(), key],
                        "must have required property 'friendly_name'".into(),
                    ));
                }
            }
        }
        out
    }

    /// zigbee2mqtt `validate`'s checks of every device and group: unique and valid friendly
    /// names, a device icon from `device_icons/` or the web.
    fn entity_errors(&self) -> Vec<String> {
        let mut names: Vec<&str> = vec![];
        let mut errors = vec![];
        let devices = (self.settings.devices.values())
            .map(|d| (d.friendly_name.as_deref(), d.options.get("icon")));
        let groups = self
            .settings
            .groups
            .values()
            .map(|g| (g.friendly_name.as_deref(), None));
        for (name, icon) in devices.chain(groups) {
            let Some(name) = name else { continue };
            if names.contains(&name) {
                errors.push(format!("Duplicate friendly_name '{name}' found"));
            }
            errors.extend(super::friendly_name_errors(name));
            names.push(name);
            if let Some(Json::String(icon)) = icon
                && !icon.is_empty()
                && !["http://", "https://", "device_icons/"]
                    .iter()
                    .any(|p| icon.starts_with(p))
            {
                errors.push(format!(
                    "Device icon of '{name}' should start with 'device_icons/', got '{icon}'"
                ));
            }
        }
        errors
    }
}

#[cfg(test)]
mod tests;
