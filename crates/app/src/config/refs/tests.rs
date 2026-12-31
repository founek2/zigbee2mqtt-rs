//! zigbee2mqtt `settings.ts`: a changed value of a referenced setting goes to the referenced
//! file and the reference stays; `bridge/info` shows the resolved values.

use std::path::PathBuf;

use serde_json::{Value as Json, json};

use super::*;

const YAML: &str = "mqtt:\n  server: '!secret server'\n  password: '!secret password'\n";
const SECRET: &str = "server: mqtt://broker\npassword: pw\n";

/// A configuration referring to `secret.yaml`, in a directory of its own.
fn config(name: &str) -> (PathBuf, Config) {
    let dir = std::env::temp_dir().join(format!("z2m-rs-refs-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("configuration.yaml"), YAML).unwrap();
    std::fs::write(dir.join("secret.yaml"), SECRET).unwrap();
    let c = Config::load(&dir.join("configuration.yaml")).unwrap();
    (dir, c)
}

fn options(v: Json) -> Map<String, Json> {
    v.as_object().unwrap().clone()
}

fn password(c: &Config) -> Option<&str> {
    c.settings().mqtt.password.as_deref()
}

/// Writes the files `take_dirty` gives; their contents, by file name.
fn written(c: &mut Config) -> BTreeMap<String, serde_yaml::Value> {
    let writes = c.take_dirty().unwrap();
    let file = |w: &FileWrite| w.path().file_name().unwrap().to_string_lossy().into_owned();
    let read = |w: &FileWrite| {
        w.write().unwrap();
        serde_yaml::from_str(&std::fs::read_to_string(w.path()).unwrap()).unwrap()
    };
    writes.iter().map(|w| (file(w), read(w))).collect()
}

#[test]
fn the_referenced_value_unchanged_changes_nothing() {
    let (dir, mut c) = config("same");
    let same = json!({"mqtt": {"server": "mqtt://broker", "password": "pw"}});
    let changed = c.apply_options(&options(same)).unwrap();
    assert!(changed.paths.is_empty(), "{:?}", changed.paths);
    assert!(written(&mut c).is_empty());
    assert_eq!(c.raw["mqtt"]["password"], "!secret password");
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn a_changed_referenced_value_goes_to_the_referenced_file() {
    let (dir, mut c) = config("changed");
    let new = json!({"mqtt": {"server": "mqtt://broker", "password": "new", "base_topic": "z"}});
    let changed = c.apply_options(&options(new)).unwrap();
    assert_eq!(changed.paths, ["mqtt.password", "mqtt.base_topic"]);
    assert_eq!(password(&c), Some("new"));
    let files = written(&mut c);
    assert_eq!(files["secret.yaml"]["password"], "new");
    assert_eq!(files["secret.yaml"]["server"], "mqtt://broker");
    let yaml = &files["configuration.yaml"]["mqtt"];
    assert_eq!(yaml["password"], "!secret password");
    assert_eq!(yaml["base_topic"], "z");

    let again = Config::load(&c.path).unwrap();
    assert_eq!(password(&again), Some("new"));
    let text = std::fs::read_to_string(&c.path).unwrap();
    assert!(
        text.contains("!secret password") && !text.contains("new"),
        "{text}"
    );
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn a_new_reference_or_null_replaces_the_reference() {
    let (dir, mut c) = config("replaced");
    let other = dir.join("other.yaml");
    c.add_ref_files(vec![(other, serde_yaml::from_str("pw: other").unwrap())]);
    let reference = json!({"mqtt": {"password": "!other pw"}});
    assert_eq!(
        c.apply_options(&options(reference)).unwrap().paths,
        ["mqtt.password"]
    );
    assert_eq!(c.raw["mqtt"]["password"], "!other pw");
    assert_eq!(password(&c), Some("other"));

    let removed = json!({"mqtt": {"server": null}});
    assert_eq!(
        c.apply_options(&options(removed)).unwrap().paths,
        ["mqtt.server"]
    );
    assert!(c.raw["mqtt"].get("server").is_none());
    let files = written(&mut c);
    assert!(!files.contains_key("secret.yaml"), "the file is left alone");
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn a_refused_change_leaves_the_referenced_file_alone() {
    let (dir, mut c) = config("refused");
    let invalid = json!({"mqtt": {"password": "new"}, "advanced": {"log_level": "loud"}});
    assert!(c.apply_options(&options(invalid)).is_err());
    assert_eq!(password(&c), Some("pw"));
    assert!(written(&mut c).is_empty());
    // the next change writes only what it changed
    let valid = json!({"advanced": {"log_level": "debug"}});
    c.apply_options(&options(valid)).unwrap();
    assert!(!written(&mut c).contains_key("secret.yaml"));
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn bridge_info_shows_the_resolved_values() {
    let (dir, c) = config("info");
    let info = c.info_json();
    assert_eq!(info["mqtt"]["server"], "mqtt://broker");
    assert!(info["mqtt"].get("password").is_none());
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
