//! Base modules of a vendor (`devices/<vendor>/base/<name>.rhai`) imported by its scripts:
//! scoped as `name::`, closures created in them called long after loading, imports only by name
//! from the same vendor, external scripts falling back to the bundled base modules.

use serde_json::json;

use super::*;

fn definition(reg: &Registry, model: &str) -> Arc<Definition> {
    reg.find(Some(model), None).expect("definition")
}

fn load_error(name: &str, files: &[(&str, &str)]) -> String {
    let dir = scripts_dir(name, files);
    let err = match Registry::load_dir(&dir) {
        Ok(_) => panic!("{name}: loaded"),
        Err(e) => format!("{e:#}"),
    };
    let _ = std::fs::remove_dir_all(dir);
    err
}

const DEVICE: &str =
    r#"zigbee_model: ["ACME1"], model: "ACME1", vendor: "Acme", description: "Test""#;

/// A converter closure created inside a base module, with the module's own imports and
/// `global::` constants; the script's own function of the same name stays its own; the alias
/// form; a base function called without `name::` still works.
#[test]
fn base_modules_are_scoped_and_their_closures_work() {
    let conv = r#"
        import "common";
        const DIV = 10;
        fn helper(v) { v + common::offset() }
        fn humidity10() {
            #{ cluster: "msRelativeHumidity", types: ["attributeReport"],
               convert: |msg, meta| #{ humidity: helper(msg.data.measuredValue) / global::DIV } }
        }
    "#;
    let script = format!(
        r#"
        import "conv";
        import "common" as c;
        fn helper(v) {{ -1 }}
        device(#{{ {DEVICE},
            from_zigbee: [conv::humidity10(), #{{ cluster: "genOnOff", types: ["attributeReport"],
                convert: |msg, meta| #{{ own: helper(0), aliased: c::offset(), unscoped: offset() }} }}],
        }});
    "#
    );
    let dir = scripts_dir(
        "imports-scoped",
        &[
            ("acme/base/conv.rhai", conv),
            ("acme/base/common.rhai", "fn offset() { 1 }"),
            ("acme/acme1.rhai", &script),
        ],
    );
    let reg = Registry::load_dir(&dir).unwrap();
    // the base modules are not definitions
    assert_eq!(reg.index().len(), 1);
    let def = definition(&reg, "ACME1");
    let dev = device("ACME1");
    let report = msg(
        "msRelativeHumidity",
        "attributeReport",
        json!({"measuredValue": 99}),
    );
    assert_eq!(convert(&reg, &def, &dev, report), json!({"humidity": 10}));
    let report = msg("genOnOff", "attributeReport", json!({"onOff": 1}));
    assert_eq!(
        convert(&reg, &def, &dev, report),
        json!({"own": -1, "aliased": 1, "unscoped": 1})
    );
    let _ = std::fs::remove_dir_all(dir);
}

/// Imports are by name, from the script's own vendor only.
#[test]
fn imports_stay_within_the_vendor() {
    let script = |import: &str| format!(r#"import "{import}"; device(#{{ {DEVICE} }});"#);
    let other = ("other/base/secret.rhai", "fn x() { 1 }");
    let err = load_error(
        "imports-path",
        &[
            other,
            ("acme/acme1.rhai", &script("../../other/base/secret")),
        ],
    );
    assert!(
        err.contains("base modules are imported by name, from devices/acme/base/<name>.rhai"),
        "{err}"
    );
    let err = load_error(
        "imports-vendor",
        &[other, ("acme/acme1.rhai", &script("secret"))],
    );
    assert!(
        err.contains("import \"secret\": no base module devices/acme/base/secret.rhai"),
        "{err}"
    );
    let err = load_error("imports-root", &[("acme1.rhai", &script("secret"))]);
    assert!(
        err.contains("only scripts in a vendor folder can import"),
        "{err}"
    );
}

/// A base module defines no devices and can't import itself back.
#[test]
fn base_module_errors() {
    let script = format!(r#"import "a"; device(#{{ {DEVICE} }});"#);
    let err = load_error(
        "imports-device",
        &[
            ("acme/base/a.rhai", &format!("device(#{{ {DEVICE} }});")),
            ("acme/acme1.rhai", &script),
        ],
    );
    assert!(err.contains("a base module can't call device()"), "{err}");
    let err = load_error(
        "imports-cycle",
        &[
            ("acme/base/a.rhai", r#"import "b";"#),
            ("acme/base/b.rhai", r#"import "a";"#),
            ("acme/acme1.rhai", &script),
        ],
    );
    assert!(err.contains("import cycle"), "{err}");
}

/// An external script imports the bundled base module of its vendor, unless its own directory
/// has one of the same name.
#[test]
fn external_scripts_import_bundled_base_modules() {
    let script = r#"import "local";
        device(#{ zigbee_model: ["EXT1"], model: "EXT1", vendor: "Tuya", description: "Test",
                  from_zigbee: [local::fz_ts0726_action()] });"#;
    let press = || {
        cmd(
            "genOnOff",
            "commandTuyaAction",
            2,
            1,
            json!({"value": 0, "data": [1]}),
        )
    };

    let dir = scripts_dir("imports-bundled", &[("tuya/ext1.rhai", script)]);
    let reg = Registry::load_dir(&dir).unwrap();
    let def = definition(&reg, "EXT1");
    assert_eq!(
        convert(&reg, &def, &device("EXT1"), press()),
        json!({"action": "scene_2"})
    );
    let _ = std::fs::remove_dir_all(dir);

    let own = r#"fn fz_ts0726_action() {
        #{ cluster: "genOnOff", types: ["commandTuyaAction"], convert: |msg, meta| #{ action: "own" } } }"#;
    let dir = scripts_dir(
        "imports-own",
        &[("tuya/base/local.rhai", own), ("tuya/ext1.rhai", script)],
    );
    let reg = Registry::load_dir(&dir).unwrap();
    let def = definition(&reg, "EXT1");
    assert_eq!(
        convert(&reg, &def, &device("EXT1"), press()),
        json!({"action": "own"})
    );
    let _ = std::fs::remove_dir_all(dir);
}

/// The index cache of a script is invalidated when a base module it imported changes.
#[test]
fn index_cache_follows_base_modules() {
    let script = r#"import "names";
        device(#{ zigbee_model: [names::model()], model: names::model(), vendor: "Acme", description: "Test" });"#;
    let dir = scripts_dir(
        "imports-cache",
        &[
            ("acme/base/names.rhai", r#"fn model() { "A" }"#),
            ("acme/acme1.rhai", script),
        ],
    );
    let cache = dir.join("index.json");
    let load = || {
        let reg =
            Registry::load_dirs(&[(Location::Dir(&dir), Source::External)], Some(&cache)).unwrap();
        reg.index()[0].model.to_string()
    };
    assert_eq!(load(), "A");
    std::fs::write(dir.join("acme/base/names.rhai"), r#"fn model() { "BB" }"#).unwrap();
    assert_eq!(load(), "BB");
    let _ = std::fs::remove_dir_all(dir);
}

/// A native converter called only inside a base module's closure gets the converter's context,
/// although the importing script itself calls none.
#[test]
fn native_calls_in_base_modules_have_a_context() {
    let base = r#"
        fn humidity_or_nothing() {
            #{ cluster: "msRelativeHumidity", types: ["attributeReport"],
               convert: |msg, meta| if msg.data.measuredValue < 0 { () } else { fz::humidity().convert(msg, meta) } }
        }
    "#;
    let script = format!(
        r#"
        import "conv";
        device(#{{ {DEVICE}, from_zigbee: [conv::humidity_or_nothing()] }});
    "#
    );
    let dir = scripts_dir(
        "imports-native",
        &[("acme/base/conv.rhai", base), ("acme/acme1.rhai", &script)],
    );
    let reg = Registry::load_dir(&dir).unwrap();
    let def = definition(&reg, "ACME1");
    let report = msg(
        "msRelativeHumidity",
        "attributeReport",
        json!({"measuredValue": 4550}),
    );
    assert_eq!(
        convert(&reg, &def, &device("ACME1"), report),
        json!({"humidity": 45.5})
    );
    let _ = std::fs::remove_dir_all(dir);
}
