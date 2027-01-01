use serde_json::json;

use super::*;

fn devices_file(name: &str) -> String {
    std::fs::read_to_string(Path::new(DEFINITIONS_DIR).join(name)).unwrap()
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
    assert_eq!(reg.index().len(), 2);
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

/// herdsman-converters 26.139.0 `getFromIndex` / `findDefinition`: a modelID padded with a NUL
/// (and what follows) or whitespace is looked up in its normalized form, and the zigbee models
/// are compared case-insensitively.
#[test]
fn padded_and_mixed_case_model_ids_match() {
    let reg = registry();
    let model = |id: &str| reg.find(Some(id), None).map(|d| d.model.clone());
    assert_eq!(model("100052992500\0").as_deref(), Some("100052992500"));
    // the definition, without the white label, whose fingerprints list the exact modelIDs
    assert_eq!(
        model("100052992500\0\u{1}x").as_deref(),
        Some("100052992400")
    );
    assert_eq!(model(" 100052992500 ").as_deref(), Some("100052992400"));
    assert_eq!(model("snzb-02b").as_deref(), Some("SNZB-02B"));
}

#[test]
fn definitions_are_compiled_lazily_and_indexed_from_their_text() {
    let dir = scripts_dir(
        "lazy",
        &[
            ("zbmini.rhai", &devices_file("sonoff/zbmini.rhai")),
            ("snzb04.rhai", &devices_file("sonoff/snzb_04.rhai")),
            ("dz.rhai", &devices_file("nous/dz.rhai")),
        ],
    );
    let reg = Registry::load_dir(&dir).unwrap();
    assert_eq!(reg.index().len(), 3);
    assert_eq!(
        reg.loaded_files(),
        0,
        "nothing compiled before a device needs it"
    );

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

    // a changed script is indexed again
    std::fs::write(
        dir.join("zbmini.rhai"),
        devices_file("sonoff/zbmini.rhai").replace("\"01MINIZB\"", "\"01MINIZB\", \"ZBMINI-X\""),
    )
    .unwrap();
    let reg = Registry::load_dir(&dir).unwrap();
    assert_eq!(reg.find(Some("ZBMINI-X"), None).unwrap().model, "ZBMINI");
    let _ = std::fs::remove_dir_all(dir);
}

/// A native script whose index fields aren't literals is evaluated to index it.
#[test]
fn computed_index_fields_are_indexed_by_evaluating_the_script() {
    let script = r#"
        fn models() { ["C1", "C2"] }
        device(#{ zigbee_model: models(), model: "C", vendor: "Me", description: "Computed" });"#;
    let dir = scripts_dir("computed", &[("me/c.rhai", script)]);
    let reg = Registry::load_dir(&dir).unwrap();
    assert_eq!(reg.index()[0].zigbee_model.as_ref(), ["C1", "C2"]);
    assert_eq!(reg.find(Some("C2"), None).unwrap().model, "C");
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
    let reg = Registry::load_dirs(&[
        (Location::Dir(&ext_dir), Source::External),
        (Location::Dir(&native_dir), Source::Native),
    ])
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
    let reg = Registry::load_dirs(&[(Location::Dir(&native_dir), Source::Native)]).unwrap();
    assert_eq!(
        reg.find(Some("01MINIZB"), Some("SONOFF")).unwrap().model,
        "ZBMINI"
    );
    // a missing external directory is fine, a missing native one is not
    let missing = native_dir.join("does-not-exist");
    let reg = Registry::load_dirs(&[
        (Location::Dir(&missing), Source::External),
        (Location::Dir(&native_dir), Source::Native),
    ])
    .unwrap();
    assert_eq!(
        reg.find(Some("01MINIZB"), Some("SONOFF")).unwrap().model,
        "ZBMINI"
    );
    assert!(Registry::load_dirs(&[(Location::Dir(&missing), Source::Native)]).is_err());
    let _ = std::fs::remove_dir_all(ext_dir);
    let _ = std::fs::remove_dir_all(native_dir);
}

/// A link to a directory isn't followed (a loop would repeat every script); a link to a
/// script is.
#[test]
fn script_links_are_followed_directory_links_are_not() {
    let root = std::env::temp_dir().join(format!("z2m-rs-rhai-links-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let (dir, outside) = (root.join("devices"), root.join("outside"));
    std::fs::create_dir_all(dir.join("brand")).unwrap();
    std::fs::create_dir_all(&outside).unwrap();
    std::fs::write(dir.join("brand/a.rhai"), "").unwrap();
    std::fs::write(outside.join("b.rhai"), "").unwrap();
    std::os::unix::fs::symlink(outside.join("b.rhai"), dir.join("brand/b.rhai")).unwrap();
    std::os::unix::fs::symlink(&dir, dir.join("brand/loop")).unwrap();
    std::os::unix::fs::symlink(&outside, dir.join("other")).unwrap();

    let files = rhai_files(&dir).unwrap();
    assert_eq!(files, [dir.join("brand/a.rhai"), dir.join("brand/b.rhai")]);
    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn bundled_definitions_match_the_definitions_directory() {
    let names: Vec<&str> = bundled::BUNDLED.iter().map(|(n, _)| *n).collect();
    let dir = Path::new(DEFINITIONS_DIR);
    let files: Vec<String> = rhai_files(dir)
        .unwrap()
        .iter()
        .map(|p| {
            let rel = p.strip_prefix(dir).unwrap();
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
    let bundled = Registry::load_dirs(&[(Location::Bundled, Source::Native)]).unwrap();
    let from_dir = Registry::load_dir(dir).unwrap();
    // the same index, read by the build and from the directory
    let fields = |r: &Registry| -> Vec<_> {
        (r.index().iter())
            .map(|e| {
                let names = (e.model.clone(), e.zigbee_model.clone(), e.position);
                (names, e.fingerprint.clone(), e.white_label.clone())
            })
            .collect()
    };
    assert!(fields(&bundled) == fields(&from_dir));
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
    let reg = Registry::load_dirs(&[
        (Location::Dir(&ext_dir), Source::External),
        (Location::Bundled, Source::Native),
    ])
    .unwrap();
    assert_eq!(reg.find(Some("01MINIZB"), None).unwrap().model, "Mine");
    let _ = std::fs::remove_dir_all(ext_dir);
}

/// The bundled definitions' index is the static data the build wrote, borrowed, not copied to
/// the heap; a directory's scripts are evaluated and their entries owned.
#[test]
fn bundled_index_entries_are_borrowed() {
    let external = r#"device(#{ zigbee_model: ["01MINIZB"], model: "Mine", vendor: "Me", description: "x" });"#;
    let dir = scripts_dir("borrowed-index", &[("mine.rhai", external)]);
    let reg = Registry::load_dirs(&[
        (Location::Dir(&dir), Source::External),
        (Location::Bundled, Source::Native),
    ])
    .unwrap();
    let (owned, bundled) = reg.index().split_at(1);
    assert!(matches!(owned[0], crate::registry::Indexed::Owned(_)));
    assert!(
        (bundled.iter()).all(|e| matches!(e, crate::registry::Indexed::Static(_))),
        "a bundled entry was copied"
    );
    // a model listed by both sets: the external definition comes first, as in herdsman's index
    let listing: Vec<u32> = (reg.models().into_iter())
        .filter(|(m, _)| m == "01minizb")
        .map(|(_, i)| i)
        .collect();
    assert_eq!(listing.first(), Some(&0));
    assert!(listing.len() > 1, "{listing:?}");
    let _ = std::fs::remove_dir_all(dir);
}

/// The index the build reads from the bundled scripts' text, and its model index, are the ones
/// evaluating every script with Rhai gives.
#[test]
fn index_read_from_text_matches_the_evaluated_scripts() {
    let sets = [(Location::Bundled, Source::Native)];
    let from_text = Registry::load_dirs(&sets).unwrap();
    let evaluated = Registry::load_evaluated(&sets).unwrap();
    assert!(
        from_text.models() == evaluated.models(),
        "the model index differs"
    );
    assert_eq!(from_text.index().len(), evaluated.index().len());
    let differences: Vec<String> = (from_text.index().iter())
        .zip(evaluated.index())
        .filter(|(text, evaluated)| text != evaluated)
        .map(|(text, evaluated)| {
            let name = text.script.name();
            format!("{name}:\n  from the text: {text:?}\n  evaluated:     {evaluated:?}")
        })
        .collect();
    assert!(
        differences.is_empty(),
        "{} definitions differ:\n{}",
        differences.len(),
        differences.join("\n")
    );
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
    let reg = Registry::load_dirs(&[(Location::Bundled, Source::Native)]).unwrap();
    let mut owners: std::collections::BTreeMap<String, Vec<String>> = Default::default();
    for entry in reg.index() {
        let owner = format!("{} ({})", entry.model, entry.script.name());
        for fp in entry.fingerprint.iter() {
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

/// zigbee2mqtt `publish.ts`: a device's key may carry an endpoint name (`state_l1`), a group's
/// can't (its list of endpoint names is empty), and for a group the converter's `endpoints` don't
/// count: the Gewiss GWA1522's `on_off`, limited to `l1` and `l2`, takes a group's `state`.
#[test]
fn a_group_takes_its_keys_as_they_are() {
    let reg = registry();
    let mut dev = device("GWA1522_Actuator_2_CH");
    dev.ep_list = vec![1, 2];
    let def = reg.find_device(&dev).expect("GWA1522");
    let on_off = reg.route(&def, &dev, None, "state_l1").unwrap().converter;
    assert!(on_off.is_some(), "a device's state_l1 is state of l1");
    assert_eq!(
        reg.route(&def, &dev, None, "state").unwrap().converter,
        None
    );
    assert_eq!(reg.find_converter_for_group(&def, "state"), on_off);
    assert_eq!(reg.find_converter_for_group(&def, "state_l1"), None);
}

/// zigbee2mqtt `receive.ts` catches a converter's exception and runs the other converters, and
/// `publish.ts` fails the key: a panicking converter is contained in the same way (S1).
#[test]
fn a_panicking_converter_is_contained() {
    let reg = registry();
    let dev = device("01MINIZB");
    let def = def_of(&reg, &dev, "ZBMINI");
    let mut body = (*def.body).clone();
    let on_off = (body.from_zigbee.iter())
        .position(|fz| fz.cluster == "genOnOff")
        .expect("genOnOff converter");
    let panicking = body.from_zigbee[on_off]
        .clone()
        .with_convert(|_, _| panic!("converter bug"));
    body.from_zigbee.insert(on_off, panicking);
    body.to_zigbee.insert(
        0,
        ToZigbee::new(["state"])
            .on_set(|_, _, _| panic!("set bug"))
            .on_get(|_, _| panic!("get bug")),
    );
    body.dynamic_exposes.push(DynamicExposes {
        index: 0,
        exposes: Arc::new(|_, _| panic!("exposes bug")),
    });
    let broken = Definition {
        body: Arc::new(body),
        ..(*def).clone()
    };
    for _ in 0..2 {
        let report = msg("genOnOff", "attributeReport", json!({"onOff": 1}));
        assert_eq!(convert(&reg, &broken, &dev, report), json!({"state": "ON"}));
    }
    let set = set_with(
        &reg,
        &broken,
        &dev,
        json!({}),
        json!({"state": "ON"}),
        "state",
    );
    assert_eq!(set.err().map(|e| e.to_string()).as_deref(), Some("set bug"));
    let meta_dev = Arc::new(dev.test_copy());
    let meta = Meta::new(&broken, &meta_dev, reg.store(), &EMPTY, &EMPTY).for_set(&EMPTY);
    let get = reg.run_get(&broken, 0, "state", &meta);
    assert_eq!(get.err().map(|e| e.to_string()).as_deref(), Some("get bug"));
    assert_eq!(broken.exposes_for(None).len(), def.exposes_for(None).len());
}

/// herdsman `getFromIndex(zigbeeModel)`: `zigbeeModel ? zigbeeModel.toLowerCase() : "null"`, so
/// an empty modelID finds the fingerprints without one, like a missing one (Salus KL08RF).
#[test]
fn an_empty_model_id_is_no_model_id() {
    let reg = registry();
    let centre = |model_id: Option<&str>| {
        let mut dev = DeviceRecord {
            model_id: model_id.map(String::from),
            manuf_name: Some("Computime".into()),
            ..with_endpoints(device("x"), &[(8, &[0, 0xfc00], &[])])
        };
        dev.endpoint_mut(8).prof_id = Some(260);
        reg.find_device(&dev).map(|d| d.model.clone())
    };
    assert_eq!(centre(None).as_deref(), Some("KL08RF"));
    assert_eq!(centre(Some("")).as_deref(), Some("KL08RF"));
}
