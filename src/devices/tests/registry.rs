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

/// herdsman's other fingerprint fields: `manufacturerID` and `dateCode` must match too
/// (resolutions taken from herdsman-converters' `findByDevice`).
#[test]
fn fingerprint_manufacturer_id_and_date_code() {
    let reg = registry();
    let model = |dev: &DeviceRecord| reg.find_device(dev).map(|d| d.model.clone());
    let dimmer = |manuf_id| DeviceRecord {
        manuf_id,
        ..device("Dimmer-Switch-ZB3.0")
    };
    assert_eq!(model(&dimmer(Some(4098))).as_deref(), Some("C210"));
    assert_eq!(model(&dimmer(Some(4099))), None);
    assert_eq!(model(&dimmer(None)), None);

    let paulmann = |date_code: Option<&str>| DeviceRecord {
        date_code: date_code.map(Into::into),
        ..tuya_device("CCT", "Paulmann Licht GmbH")
    };
    assert_eq!(
        model(&paulmann(Some("20190515"))).as_deref(),
        Some("500.46")
    );
    assert_eq!(model(&paulmann(Some("20200101"))).as_deref(), Some("50064"));
    assert_eq!(model(&paulmann(None)).as_deref(), Some("50064"));
}

/// Every fingerprint of the built-in definitions identifies one definition. With two, the
/// first script loaded silently wins (as `nous/dz.rhai` and the Tuya
/// `TS011F_din_smart_relay_polling` white label once did for `_TZ3000_2iiimqs9`).
#[test]
fn bundled_fingerprints_are_unique() {
    let reg = Registry::load_dirs(&[(Location::Bundled, Source::Native)], None).unwrap();
    let mut owners: std::collections::BTreeMap<String, Vec<String>> = Default::default();
    for entry in &reg.index {
        let owner = format!("{} ({})", entry.model, entry.script.name());
        for fp in &entry.fingerprint {
            let key = serde_json::to_string(fp).unwrap();
            owners.entry(key).or_default().push(owner.clone());
        }
    }
    let duplicates: Vec<String> = owners
        .iter()
        .filter(|(_, o)| o.len() > 1)
        .map(|(fp, o)| format!("{fp}: {}", o.join(", ")))
        .collect();
    assert!(
        duplicates.is_empty(),
        "{} fingerprints in more than one definition:\n{}",
        duplicates.len(),
        duplicates.join("\n")
    );
}
