//! `zcl::read_then`: a converter's `await entity.read(..)` and the rest of the converter as a
//! closure, called long after the script ran, with the variables it captured.

use serde_json::json;

use super::*;
use crate::{GroupRead, ReadFailure, ReadThen, ZclAction, ZclOptions};

const DEVICE: &str =
    r#"zigbee_model: ["ACME1"], model: "ACME1", vendor: "Acme", description: "Test""#;

/// The `to_zigbee` converter's `convert_set` body, in a definition of its own.
fn load(name: &str, convert_set: &str) -> (Registry, Arc<Definition>, std::path::PathBuf) {
    let script = format!(
        r#"
        device(#{{ {DEVICE},
            to_zigbee: [#{{ key: ["state"], convert_set: |key, value, meta| {convert_set} }}],
        }});
    "#
    );
    let dir = scripts_dir(name, &[("acme/acme1.rhai", &script)]);
    let reg = Registry::load_dir(&dir).unwrap();
    let def = reg.find(Some("ACME1"), None).expect("definition");
    (reg, def, dir)
}

/// The `ReadThen` a `/set` of `state` returns.
fn read_then_of(
    name: &str,
    convert_set: &str,
) -> Result<(ReadThen, Registry, Arc<Definition>), String> {
    let (reg, def, dir) = load(name, convert_set);
    let r = set_with(
        &reg,
        &def,
        &device("ACME1"),
        json!({}),
        json!({"state": "ON"}),
        "state",
    );
    let _ = std::fs::remove_dir_all(dir);
    let mut r = r.map_err(|e| format!("{e:#}"))?;
    assert_eq!(r.actions.len(), 1);
    match r.actions.remove(0) {
        Action::ReadThen(r) => Ok((*r, reg, def)),
        other => panic!("{other:?}"),
    }
}

fn call(r: &ReadThen, reg: &Registry, def: &Definition, values: Json) -> anyhow::Result<SetResult> {
    let dev = Arc::new(device("ACME1"));
    let state = data(json!({"brightness": 7}));
    let meta = Meta::new(def, &dev, reg.store(), &EMPTY, &state);
    (r.then.0)(&data(values), &meta)
}

/// The read, its options, and the closure: it sees the values, the meta and what it captured,
/// and returns actions and state like a `/set` converter.
#[test]
fn the_closure_gets_the_values_and_its_captures() {
    let (r, reg, def) = read_then_of(
        "read-then-values",
        r#"{
            let wanted = value;
            zcl::read_then(zcl::read("genOnOff", ["onOff"], #{ endpoint: 2, manufacturer_code: 0x1234 }),
                |values, meta| #{
                    actions: if values.onOff == 1 { () } else { [zcl::command("genOnOff", "on", #{})] },
                    state: #{ state: wanted, was: values.onOff, brightness: meta.state.brightness },
                })
        }"#,
    )
    .unwrap();
    assert_eq!(
        r.read,
        ZclAction::Read {
            endpoint: Some(2),
            cluster: "genOnOff".into(),
            attributes: vec!["onOff".into()],
            manufacturer_code: Some(0x1234),
        }
    );
    assert_eq!(
        (r.on_failure, r.group, r.endpoint),
        (ReadFailure::Fail, GroupRead::Multicast, None)
    );

    let on = call(&r, &reg, &def, json!({"onOff": 1})).unwrap();
    assert!(on.actions.is_empty());
    assert_eq!(
        Json::Object(on.state),
        json!({"state": "ON", "was": 1, "brightness": 7})
    );

    let off = call(&r, &reg, &def, json!({"onOff": 0})).unwrap();
    assert_eq!(off.actions.len(), 1);
    assert!(matches!(&off.actions[0], Action::Zcl(ZclAction::Command(c)) if c.command == 1));
    assert_eq!(off.state["was"], json!(0));
}

/// `on_failure` and `group`, a read with request options, and the errors.
#[test]
fn options_and_errors() {
    let (r, ..) = read_then_of(
        "read-then-options",
        r#"zcl::read_then(zcl::read("genBasic", ["swBuildId"], #{ send_policy: "immediate" }),
               |values, meta| #{}, #{ on_failure: "continue", group: "member" })"#,
    )
    .unwrap();
    assert_eq!(
        (r.on_failure, r.group),
        (ReadFailure::Continue, GroupRead::Member)
    );
    assert_ne!(r.options, ZclOptions::default());

    let bad = |name, body| read_then_of(name, body).map(drop).unwrap_err();
    let e = bad(
        "read-then-bad-read",
        r#"zcl::read_then(zcl::command("genOnOff", "on", #{}), |v, m| #{})"#,
    );
    assert!(
        e.contains("read_then: the first argument must be zcl::read(..)"),
        "{e}"
    );
    let e = bad(
        "read-then-bad-failure",
        r#"zcl::read_then(zcl::read("genOnOff", ["onOff"]), |v, m| #{}, #{ on_failure: "ignore" })"#,
    );
    assert!(
        e.contains("read_then: on_failure 'ignore', use fail or continue"),
        "{e}"
    );
    let e = bad(
        "read-then-bad-group",
        r#"zcl::read_then(zcl::read("genOnOff", ["onOff"]), |v, m| #{}, #{ group: "all" })"#,
    );
    assert!(
        e.contains("read_then: group 'all', use multicast or member"),
        "{e}"
    );
}

/// A `throw` in the closure keeps Rhai's wrapper, which points to the script line, as a throw in
/// `convert_set` does.
#[test]
fn a_throw_in_the_closure_keeps_its_wrapper() {
    let (r, reg, def) = read_then_of(
        "read-then-throw",
        r#"zcl::read_then(zcl::read("genOnOff", ["onOff"]), |values, meta| { throw "Not supported" })"#,
    )
    .unwrap();
    let e = format!("{:#}", call(&r, &reg, &def, json!({})).unwrap_err());
    assert!(
        e.starts_with("Runtime error: Not supported (line 3, position"),
        "{e}"
    );
}
