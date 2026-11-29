use serde_json::json;

use super::*;

/// A temporary definitions directory with the given scripts.
fn scripts_dir(name: &str, files: &[(&str, &str)]) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("z2m-rs-test-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    for (file, content) in files {
        let path = dir.join(file);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, content).unwrap();
    }
    dir
}

fn devices_file(name: &str) -> String {
    std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("devices")
            .join(name),
    )
    .unwrap()
}

#[test]
fn scripts_in_brand_folders_are_found() {
    let dir = scripts_dir(
        "nested",
        &[
            ("sonoff/zbmini.rhai", &devices_file("sonoff/zbmini.rhai")),
            ("nous/dz.rhai", &devices_file("nous/dz.rhai")),
            ("notes.txt", "not a script"),
        ],
    );
    let reg = Registry::load_dir(&dir).unwrap();
    assert_eq!(reg.index.len(), 2);
    assert_eq!(reg.find(Some("01MINIZB"), None).unwrap().model, "ZBMINI");
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn fingerprint_match_wins_over_zigbee_model() {
    // a generic definition matching only by zigbee model, indexed first
    let generic = r#"device(#{ zigbee_model: ["TS0205"], model: "TS0205", vendor: "Tuya", description: "Smoke sensor" });"#;
    let dir = scripts_dir(
        "fingerprint",
        &[
            ("a_generic.rhai", generic),
            ("b_smoke.rhai", &devices_file("tuya/ts0205_smoke_2.rhai")),
        ],
    );
    let reg = Registry::load_dir(&dir).unwrap();
    assert_eq!(
        reg.find(Some("TS0205"), Some("_TZ3210_up3pngle"))
            .unwrap()
            .model,
        "TS0205_smoke_2"
    );
    assert_eq!(
        reg.find(Some("TS0205"), Some("_TYZB01_x")).unwrap().model,
        "TS0205"
    );
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn definitions_are_compiled_lazily_and_indexed_from_cache() {
    let dir = scripts_dir(
        "lazy",
        &[
            ("zbmini.rhai", &devices_file("sonoff/zbmini.rhai")),
            ("snzb04.rhai", &devices_file("sonoff/snzb_04.rhai")),
            ("dz.rhai", &devices_file("nous/dz.rhai")),
        ],
    );
    let cache = dir.join("index.json");
    let reg = Registry::load_dirs(&[(Location::Dir(&dir), Source::Native)], Some(&cache)).unwrap();
    assert_eq!(reg.index.len(), 3);
    assert_eq!(
        reg.loaded_files(),
        0,
        "nothing compiled before a device needs it"
    );
    assert!(cache.exists());

    let snzb04 = reg.find(Some("SNZB-04"), Some("SONOFF")).unwrap();
    assert_eq!(reg.loaded_files(), 1);
    // white label: own name, shared body, created once
    let wl = reg.find(Some("SNZB-04"), Some("eWeLink")).unwrap();
    assert_eq!(
        (wl.model.as_str(), wl.vendor.as_str()),
        ("SNZB-04_eWeLink", "eWeLink")
    );
    assert!(Arc::ptr_eq(&wl.body, &snzb04.body));
    assert!(Arc::ptr_eq(
        &wl,
        &reg.find(Some("SNZB-04"), Some("eWeLink")).unwrap()
    ));
    assert!(reg.find(Some("unknown"), None).is_none());
    assert_eq!(reg.loaded_files(), 1);

    // second start: the index comes from the cache, a changed script is re-indexed
    let reg2 = Registry::load_dirs(&[(Location::Dir(&dir), Source::Native)], Some(&cache)).unwrap();
    assert_eq!(reg2.index, reg.index);
    std::fs::write(
        dir.join("zbmini.rhai"),
        devices_file("sonoff/zbmini.rhai").replace("\"01MINIZB\"", "\"01MINIZB\", \"ZBMINI-X\""),
    )
    .unwrap();
    let reg3 = Registry::load_dirs(&[(Location::Dir(&dir), Source::Native)], Some(&cache)).unwrap();
    assert_eq!(reg3.find(Some("ZBMINI-X"), None).unwrap().model, "ZBMINI");
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn external_definitions_take_precedence_and_are_marked_external() {
    let external = r#"device(#{ zigbee_model: ["01MINIZB"], model: "ZBMINI-custom", vendor: "Me", description: "My switch",
                                extend: [on_off(#{ power_on_behavior: false })] });"#;
    let ext_dir = scripts_dir("external-ext", &[("zbmini.rhai", external)]);
    let native_dir = scripts_dir(
        "external-native",
        &[
            ("zbmini.rhai", &devices_file("sonoff/zbmini.rhai")),
            ("dz.rhai", &devices_file("nous/dz.rhai")),
        ],
    );
    let reg = Registry::load_dirs(
        &[
            (Location::Dir(&ext_dir), Source::External),
            (Location::Dir(&native_dir), Source::Native),
        ],
        None,
    )
    .unwrap();
    let def = reg.find(Some("01MINIZB"), Some("SONOFF")).unwrap();
    assert_eq!(
        (def.model.as_str(), def.source),
        ("ZBMINI-custom", Source::External)
    );
    assert_eq!(def.payload(None)["source"], "external");
    let dz = reg.find(Some("TS011F"), Some("_TZ3000_2iiimqs9")).unwrap();
    assert_eq!(dz.payload(None)["source"], "native");
    // without the external directory the native definition is used
    let reg = Registry::load_dirs(&[(Location::Dir(&native_dir), Source::Native)], None).unwrap();
    assert_eq!(
        reg.find(Some("01MINIZB"), Some("SONOFF")).unwrap().model,
        "ZBMINI"
    );
    // a missing external directory is fine, a missing native one is not
    let missing = native_dir.join("does-not-exist");
    let reg = Registry::load_dirs(
        &[
            (Location::Dir(&missing), Source::External),
            (Location::Dir(&native_dir), Source::Native),
        ],
        None,
    )
    .unwrap();
    assert_eq!(
        reg.find(Some("01MINIZB"), Some("SONOFF")).unwrap().model,
        "ZBMINI"
    );
    assert!(Registry::load_dirs(&[(Location::Dir(&missing), Source::Native)], None).is_err());
    let _ = std::fs::remove_dir_all(ext_dir);
    let _ = std::fs::remove_dir_all(native_dir);
}

#[test]
fn bundled_definitions_match_the_devices_directory() {
    let names: Vec<&str> = bundled::BUNDLED.iter().map(|(n, _)| *n).collect();
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("devices");
    let files: Vec<String> = rhai_files(&dir)
        .unwrap()
        .iter()
        .map(|p| {
            let rel = p.strip_prefix(&dir).unwrap();
            rel.components()
                .map(|c| c.as_os_str().to_string_lossy())
                .collect::<Vec<_>>()
                .join("/")
        })
        .collect();
    assert_eq!(names, files);
    assert!(
        names.iter().all(|n| n.matches('/').count() == 1),
        "one folder per brand: {names:?}"
    );
    let bundled = Registry::load_dirs(&[(Location::Bundled, Source::Native)], None).unwrap();
    let from_dir = registry();
    assert_eq!(bundled.index.len(), from_dir.index.len());
    assert_eq!(bundled.loaded_files(), 0);
    let def = bundled
        .find(Some("TS011F"), Some("_TZ3000_2iiimqs9"))
        .unwrap();
    assert_eq!((def.model.as_str(), def.source), ("DZ", Source::Native));
    assert_eq!(
        def.payload(None),
        from_dir
            .find(Some("TS011F"), Some("_TZ3000_2iiimqs9"))
            .unwrap()
            .payload(None)
    );
    // an external directory still takes precedence over the bundled definitions
    let external = r#"device(#{ zigbee_model: ["01MINIZB"], model: "Mine", vendor: "Me", description: "x" });"#;
    let ext_dir = scripts_dir("bundled-ext", &[("mine.rhai", external)]);
    let reg = Registry::load_dirs(
        &[
            (Location::Dir(&ext_dir), Source::External),
            (Location::Bundled, Source::Native),
        ],
        None,
    )
    .unwrap();
    assert_eq!(reg.find(Some("01MINIZB"), None).unwrap().model, "Mine");
    let _ = std::fs::remove_dir_all(ext_dir);
}

#[test]
fn script_converters_survive_dropping_top_level_code() {
    // SP-EUC01 converters are Rhai closures calling script functions; only the functions are kept
    let reg = registry();
    let def = reg.find(Some("lumi.plug.maeu01"), None).unwrap();
    let dev = device("lumi.plug.maeu01");
    let out = convert(
        &reg,
        &def,
        &dev,
        msg("manuSpecificLumi", "attributeReport", json!({"513": 1})),
    );
    assert_eq!(out, json!({"power_outage_memory": true}));
}

/// Prints the `bridge/devices` definition payload of the device with `$Z2M_DEF_MODEL_ID` /
/// `$Z2M_DEF_MANUFACTURER` (used by the migrate-converter skill to compare with
/// herdsman-converters). Scripts come from `$Z2M_DEF_DIR` (default: devices/).
#[test]
#[ignore = "prints a definition, run with Z2M_DEF_MODEL_ID=<modelID>"]
fn print_definition_payload() {
    let Ok(model_id) = std::env::var("Z2M_DEF_MODEL_ID") else {
        return;
    };
    let manufacturer = std::env::var("Z2M_DEF_MANUFACTURER").ok();
    let dir = std::env::var("Z2M_DEF_DIR")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|_| Path::new(env!("CARGO_MANIFEST_DIR")).join("devices"));
    let reg = Registry::load_dir(&dir).expect("device scripts load");
    let mut dev = device(&model_id);
    dev.manuf_name = manufacturer;
    dev.app_version = std::env::var("Z2M_DEF_APP_VERSION")
        .ok()
        .and_then(|v| v.parse().ok());
    // a definition matching only by fingerprint endpoints is found by its model
    let by_model = || {
        let model = std::env::var("Z2M_DEF_MODEL").ok()?;
        let i = reg.index.iter().position(|e| e.model == model)?;
        reg.definition(i)
    };
    let def = reg
        .find_device(&dev)
        .or_else(by_model)
        .expect("no definition matches the device");
    let mut payload = def.payload(Some(&dev));
    payload["zigbee_model"] = json!(def.zigbee_model);
    println!("DEFINITION-JSON {payload}");
}

#[test]
fn script_converters_get_the_frame_of_raw_messages() {
    let script = r#"device(#{ zigbee_model: ["RAW1"], model: "RAW1", vendor: "Me", description: "Raw frames",
        from_zigbee: [#{ cluster: "genBasic", types: ["raw"],
                         convert: |msg, meta| #{ command: msg.data.raw[2], length: msg.data.raw.len() } }] });"#;
    let dir = scripts_dir("raw-frame", &[("raw1.rhai", script)]);
    let reg = Registry::load_dir(&dir).unwrap();
    let def = reg.find(Some("RAW1"), None).unwrap();
    let raw = ZclMessage {
        raw: vec![0x19, 0x07, 0x42, 0x01],
        ..msg("genBasic", "raw", json!({}))
    };
    let out = convert(&reg, &def, &device("RAW1"), raw);
    assert_eq!(out, json!({"command": 0x42, "length": 4}));
    let _ = std::fs::remove_dir_all(dir);
}
