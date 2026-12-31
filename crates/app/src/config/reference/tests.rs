use std::collections::{BTreeMap, BTreeSet};

use serde_json::json;

use super::*;

fn setting(path: &str) -> SettingReference {
    settings_reference()
        .into_iter()
        .find(|s| s.path == path)
        .unwrap_or_else(|| panic!("no {path}"))
}

/// A map's entry (`devices.<ieee>`) or a flattened map's keys are described by their parent.
fn is_entry(path: &str) -> bool {
    path.rsplit('.').next().is_some_and(|k| k.starts_with('<')) && !path.ends_with("<option>")
}

/// The reference is the documentation: every setting zigbee2mqtt-rs acts on says what it does.
#[test]
fn every_setting_has_a_doc_comment() {
    let missing: Vec<String> = settings_reference()
        .into_iter()
        .filter(|s| s.status != Status::Unsupported && !is_entry(&s.path) && s.doc.is_empty())
        .map(|s| s.path)
        .collect();
    assert!(
        missing.is_empty(),
        "settings without a doc comment: {missing:?}"
    );
}

#[test]
fn settings_carry_type_default_restart_and_variable() {
    let s = setting("advanced.log_output");
    assert_eq!(s.kind, "list of `console`, `file`, `syslog`");
    assert_eq!(s.default, Some(json!(["console"])));
    assert!(s.restart);
    assert_eq!(
        s.env.as_deref(),
        Some("ZIGBEE2MQTT_CONFIG_ADVANCED_LOG_OUTPUT")
    );
    assert_eq!(s.status, Status::Supported);

    let s = setting("advanced.last_seen");
    assert_eq!(
        s.kind,
        "one of `disable`, `ISO_8601`, `ISO_8601_local`, `epoch`"
    );
    assert_eq!(s.default, Some(json!("disable")));
    assert!(!s.restart, "live in zigbee2mqtt's schema");

    let s = setting("advanced.pan_id");
    assert_eq!(s.kind, "number or `GENERATE`");
    assert_eq!(s.default, Some(json!(6754)));

    let s = setting("mqtt");
    assert_eq!(
        (s.kind.as_str(), s.env, s.restart),
        ("object", None, false),
        "a section"
    );
    assert_eq!(setting("mqtt.client_id").default, None, "unset by default");
    // one variable for all of `log_syslog`, as JSON
    let syslog = setting("advanced.log_syslog");
    assert_eq!(
        syslog.env.as_deref(),
        Some("ZIGBEE2MQTT_CONFIG_ADVANCED_LOG_SYSLOG")
    );
    assert_eq!(setting("advanced.log_syslog.host").env, None);
    // defaults decided where the setting is used
    let log_directory = setting("advanced.log_directory").default;
    assert_eq!(log_directory, Some(json!("<data>/log/%TIMESTAMP%")));
    assert_eq!(setting("serial.baudrate").default, Some(json!(115_200)));
    assert_eq!(
        setting("advanced.log_syslog.port").default,
        Some(json!(514))
    );
    assert_eq!(setting("mqtt.enabled").status, Status::Own);
    assert_eq!(setting("serial.disable_led").status, Status::Unsupported);
    assert!(
        setting("availability.active.timeout").restart,
        "below a flagged object"
    );
    assert_eq!(
        setting("map_options.graphviz.colors.fill.router").default,
        Some(json!("#4ea3e0"))
    );
}

/// `devices` and `groups` are maps: their entries' settings, without variables.
#[test]
fn map_entries_are_described_below_a_placeholder() {
    let s = setting("devices.<ieee>.friendly_name");
    assert_eq!((s.env, s.restart), (None, false));
    assert!(setting("devices.<ieee>.disabled").restart);
    let option = setting("devices.<ieee>.<option>");
    assert_eq!((option.kind.as_str(), option.default), ("any", None));
    assert_eq!(setting("groups.<id>.friendly_name").kind, "string");
}

/// A value of the setting's type, as a variable's text.
fn sample(s: &SettingReference) -> String {
    match &s.default {
        Some(Json::String(text)) if !text.starts_with('<') => text.clone(),
        Some(value) if !value.is_string() => value.to_string(),
        _ if s.kind.starts_with("one of `") => s.kind["one of `".len()..]
            .split('`')
            .next()
            .unwrap_or_default()
            .to_string(),
        _ => match s.kind.as_str() {
            "number" => "1".into(),
            "boolean" => "true".into(),
            "object" => "{}".into(),
            _ => "x".into(),
        },
    }
}

/// Every variable the reference names is one a setting takes.
#[test]
fn the_variables_named_are_read() {
    let vars: Vec<(String, String)> = settings_reference()
        .iter()
        .filter_map(|s| Some((s.env.clone()?, sample(s))))
        .collect();
    assert!(vars.len() > 80, "{}", vars.len());
    let dir = std::env::temp_dir().join(format!("z2m-rs-reference-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("configuration.yaml");
    std::fs::write(&path, "").unwrap();
    let env = super::super::EnvVars::from_vars(vars.iter().map(|(k, v)| (k.as_str(), v.as_str())));
    let config = super::super::Config::load_with_env(&path, env).unwrap();
    let unused: Vec<&str> = config.env.unused(&config.applied).collect();
    assert!(unused.is_empty(), "variables no setting takes: {unused:?}");
    std::fs::remove_dir_all(&dir).unwrap();
}

/// The settings of a JSON schema node: `properties`, or those of an object alternative
/// (`log_syslog` is `null` or an object).
fn schema_paths(node: &Json, path: &str, out: &mut BTreeSet<String>) {
    let alternatives = node.get("oneOf").and_then(Json::as_array);
    let properties = node
        .get("properties")
        .or_else(|| alternatives?.iter().find_map(|a| a.get("properties")));
    let Some(Json::Object(properties)) = properties else {
        return;
    };
    for (key, child) in properties {
        let child_path = if path.is_empty() {
            key.clone()
        } else {
            format!("{path}.{key}")
        };
        out.insert(child_path.clone());
        schema_paths(child, &child_path, out);
    }
}

/// Every setting of zigbee2mqtt's schema is in the reference (supported or not), and every
/// setting of the reference that isn't marked zigbee2mqtt-rs's own is in the schema. The schema
/// is fetched with the web UI (`scripts/fetch-assets.sh`); without it the test checks nothing.
#[test]
fn the_reference_covers_zigbee2mqtt_s_schema() {
    let file = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../assets/settings.schema.json"
    );
    let Ok(text) = std::fs::read_to_string(file) else {
        return;
    };
    let schema: Json = serde_json::from_str(&text).unwrap();
    let mut theirs = BTreeSet::new();
    schema_paths(&schema, "", &mut theirs);
    let reference = settings_reference();
    let ours: BTreeSet<String> = reference.iter().map(|s| s.path.clone()).collect();
    let missing: Vec<&String> = theirs.difference(&ours).collect();
    assert!(
        missing.is_empty(),
        "zigbee2mqtt settings missing: {missing:?}"
    );
    let not_theirs: Vec<&str> = reference
        .iter()
        .filter(|s| s.status != Status::Own && !s.path.contains('<'))
        .filter(|s| !theirs.contains(&s.path))
        .map(|s| s.path.as_str())
        .collect();
    assert!(
        not_theirs.is_empty(),
        "not in zigbee2mqtt's schema, mark them #[settings_doc(own)]: {not_theirs:?}"
    );
}

/// The `minimum` / `maximum` of each setting of a JSON schema node (as [`schema_paths`]).
fn schema_ranges(node: &Json, path: &str, out: &mut BTreeMap<String, (Json, Json)>) {
    let Some(Json::Object(properties)) = node.get("properties") else {
        return;
    };
    for (key, child) in properties {
        let child_path = if path.is_empty() {
            key.clone()
        } else {
            format!("{path}.{key}")
        };
        let (min, max) = (child.get("minimum"), child.get("maximum"));
        if min.is_some() || max.is_some() {
            let value = |v: Option<&Json>| v.cloned().unwrap_or(Json::Null);
            out.insert(child_path.clone(), (value(min), value(max)));
        }
        schema_ranges(child, &child_path, out);
    }
}

/// The ranges of `#[validate(range(..))]`, which the reference shows, are zigbee2mqtt's.
#[test]
fn the_ranges_are_zigbee2mqtt_s() {
    let file = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../assets/settings.schema.json"
    );
    let Ok(text) = std::fs::read_to_string(file) else {
        return;
    };
    let schema: Json = serde_json::from_str(&text).unwrap();
    let mut theirs = BTreeMap::new();
    schema_ranges(&schema, "", &mut theirs);
    // read but without effect, so not checked
    theirs.remove("advanced.adapter_delay");
    let value = |v: &Option<Json>| v.clone().unwrap_or(Json::Null);
    let ours: BTreeMap<String, (Json, Json)> = settings_reference()
        .into_iter()
        .filter(|s| s.minimum.is_some() || s.maximum.is_some())
        .map(|s| (s.path.clone(), (value(&s.minimum), value(&s.maximum))))
        .collect();
    assert_eq!(ours, theirs);
    let s = setting("advanced.channel");
    assert_eq!((s.minimum, s.maximum), (Some(json!(11)), Some(json!(26))));
}
