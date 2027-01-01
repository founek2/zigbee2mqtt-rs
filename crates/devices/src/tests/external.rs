//! The user's own definitions (`--external-devices`, zigbee2mqtt's external converters): a script
//! that doesn't load is set aside like zigbee2mqtt's (`<file>.invalid`) and the others load; the
//! helpers of docs/device-support/support-new-devices.md.

use serde_json::json;

use super::*;

const GOOD: &str = r#"
log_info("loading my device");
log_debug("details");
device(#{ zigbee_model: ["MINE1"], model: "MINE1", vendor: "Me", description: "Test",
          extend: [on_off()] });
"#;

#[test]
fn invalid_external_script_is_set_aside() {
    let dir = scripts_dir(
        "external-invalid",
        &[("me/good.rhai", GOOD), ("me/bad.rhai", "device(#{ model: ")],
    );
    // the bundled definitions must load: a broken one is an error
    assert!(Registry::load_dir(&dir).is_err());
    let reg = Registry::load_dirs(&[(Location::Dir(&dir), Source::External)]).unwrap();
    assert_eq!(reg.find(Some("MINE1"), None).unwrap().model, "MINE1");
    assert!(!dir.join("me/bad.rhai").exists());
    assert!(dir.join("me/bad.rhai.invalid").exists());
    // not tried again
    let again = Registry::load_dirs(&[(Location::Dir(&dir), Source::External)]).unwrap();
    assert_eq!(again.index().len(), 1);
    let _ = std::fs::remove_dir_all(dir);
}

/// `legacy.toZigbee.tuya_data_point_test`: `"<type>,<dp>,<data>"`.
#[test]
fn tuya_data_point_test_sends_any_datapoint() {
    let script = r#"
        device(#{ fingerprint: [#{ model_id: "TS0601", manufacturer_name: "_TZE200_mine" }],
                  model: "MINE2", vendor: "Me", description: "Test",
                  from_zigbee: [], to_zigbee: [tuya::tz_data_point_test()], exposes: [] });
    "#;
    let dir = scripts_dir("external-dp-test", &[("me/mine.rhai", script)]);
    let reg = Registry::load_dirs(&[(Location::Dir(&dir), Source::External)]).unwrap();
    let dev = tuya_device("TS0601", "_TZE200_mine");
    let def = reg.find_device(&dev).unwrap();
    let send = |value: &str| {
        let message = data(json!({ "tuya_data_point_test": value }));
        let dev = &Arc::new(dev.test_copy());
        let meta = Meta::new(&def, dev, reg.store(), &EMPTY, &EMPTY).for_set(&message);
        let index = reg.find_converter(&def, "tuya_data_point_test").unwrap();
        reg.run_set(&def, index, "tuya_data_point_test", &json!(value), &meta)
            .map(|r| {
                r.actions
                    .iter()
                    .map(|a| command_of(a).2[2..].to_vec())
                    .collect::<Vec<_>>()
            })
    };
    // after the sequence number: [dp, type, length (2 bytes), data]
    assert_eq!(
        send("raw,101,1,2,300").unwrap(),
        [vec![101, 0, 0, 3, 1, 2, 44]]
    );
    assert_eq!(send("bool,1,1").unwrap(), [vec![1, 1, 0, 1, 1]]);
    assert_eq!(send("bool,1,true").unwrap(), [vec![1, 1, 0, 1, 0]]);
    assert_eq!(
        send("value,2,215").unwrap(),
        [vec![2, 2, 0, 4, 0, 0, 0, 215]]
    );
    assert_eq!(send("enum,4,2").unwrap(), [vec![4, 4, 0, 1, 2]]);
    assert_eq!(send("bitmap,9,5").unwrap(), [vec![9, 5, 0, 1, 5]]);
    // an unknown type sends nothing
    assert_eq!(send("string,3,x").unwrap(), Vec::<Vec<u8>>::new());
    assert!(send("value,2").is_err());
    let _ = std::fs::remove_dir_all(dir);
}

/// docs/device-support/support-new-devices.md, whose examples must keep working.
const GUIDE: &str = include_str!("../../../../docs/device-support/support-new-devices.md");

/// The guide's `rhai` code blocks, in order.
fn guide_blocks() -> Vec<&'static str> {
    GUIDE
        .split("```rhai\n")
        .skip(1)
        .map(|b| b.split("\n```").next().expect("a closed code block"))
        .collect()
}

/// One example as an external definition. It is compiled when a device needs it, so its
/// directory goes into `dirs`, removed at the end of the test.
fn load_example(dirs: &mut Vec<std::path::PathBuf>, script: &str) -> Registry {
    let dir = scripts_dir(
        &format!("guide-{}", dirs.len()),
        &[("guide/example.rhai", script)],
    );
    let reg = Registry::load_dirs(&[(Location::Dir(&dir), Source::External)]).unwrap();
    assert_eq!(reg.index().len(), 1, "{script}");
    dirs.push(dir);
    reg
}

fn tuya_report(dp: u8, datatype: u8, value: &[u8]) -> ZclMessage {
    msg(
        "manuSpecificTuya",
        "commandDataReport",
        json!({"seq": 1, "dpValues": [{"dp": dp, "datatype": datatype, "data": value}]}),
    )
}

#[test]
fn guide_examples_work() {
    let blocks = guide_blocks();
    let [
        generated,
        tuya_discover,
        plug,
        from_zigbee,
        to_zigbee,
        tuya_sensor,
    ] = blocks.as_slice()
    else {
        panic!("the guide's examples changed: {blocks:#?}");
    };
    let mut dirs = Vec::new();

    // the generated definition, saved as it is
    let reg = load_example(&mut dirs, generated);
    assert!(reg.find_device(&device("SP-120")).is_some());

    // the extends: the manufacturer attribute of the debug log becomes `led_indicator`
    let reg = load_example(&mut dirs, plug);
    let dev = device("SP-120");
    let def = reg.find_device(&dev).unwrap();
    let report = json!({"onOff": 1, "32769": 1});
    assert_eq!(
        convert(&reg, &def, &dev, msg("genOnOff", "attributeReport", report)),
        json!({"state": "ON", "led_indicator": "ON"})
    );

    // the script converters, with the expose the guide names
    let script = format!(
        r#"device(#{{ zigbee_model: ["SP-121"], model: "SP-121", vendor: "Acme", description: "x",
            exposes: [e::enum_("mode", access::ALL, ["comfort", "eco"])],
            {from_zigbee}
            {to_zigbee} }});"#
    );
    let reg = load_example(&mut dirs, &script);
    let dev = device("SP-121");
    let def = reg.find_device(&dev).unwrap();
    let report = msg("genOnOff", "attributeReport", json!({"32770": 1}));
    assert_eq!(convert(&reg, &def, &dev, report), json!({"mode": "eco"}));
    let set = set_with(
        &reg,
        &def,
        &dev,
        json!({}),
        json!({"mode": "comfort"}),
        "mode",
    )
    .unwrap();
    assert_eq!(set.state, data(json!({"mode": "comfort"})));
    let (cluster, (attribute, data_type, value), _) = write_of(&set.actions[0]);
    assert_eq!(
        (cluster, attribute.as_str(), *data_type, value),
        ("genOnOff", "32770", Some(0x30), &json!(0))
    );

    // Tuya: the discovery definition converts nothing and sends any datapoint
    let dev = tuya_device("TS0601", "_TZE204_abcdefgh");
    let reg = load_example(&mut dirs, tuya_discover);
    let def = reg.find_device(&dev).unwrap();
    let converted = convert(&reg, &def, &dev, tuya_report(1, 2, &[0, 0, 0, 235]));
    assert_eq!(converted.get("temperature"), None);
    assert!(reg.find_converter(&def, "tuya_data_point_test").is_some());

    // .. and the finished one
    let reg = load_example(&mut dirs, tuya_sensor);
    let def = reg.find_device(&dev).unwrap();
    let converted = convert(&reg, &def, &dev, tuya_report(1, 2, &[0, 0, 0, 235]));
    assert_eq!(converted["temperature"], json!(23.5));
    let converted = convert(&reg, &def, &dev, tuya_report(9, 4, &[1]));
    assert_eq!(converted["temperature_unit"], json!("fahrenheit"));
    let message = json!({"temperature_unit": "celsius"});
    let set = set_with(&reg, &def, &dev, json!({}), message, "temperature_unit").unwrap();
    // after the sequence number: [dp, type (enum), length (2 bytes), value]
    assert_eq!(command_of(&set.actions[0]).2[2..], [9, 4, 0, 1, 0]);
    for dir in dirs {
        let _ = std::fs::remove_dir_all(dir);
    }
}

/// `converter/save` / `converter/remove`: the script is checked before it is written, the
/// registry indexed again keeps the converters' store.
#[test]
fn external_scripts_are_saved_and_removed() {
    let dir = scripts_dir("external-save", &[("me/good.rhai", GOOD)]);
    let reg = Registry::load_dirs(&[(Location::Dir(&dir), Source::External)]).unwrap();
    assert_eq!(
        reg.external_files(),
        [ExternalFile {
            name: "me/good.rhai".into(),
            code: GOOD.into()
        }]
    );

    let plug = GOOD.replace("MINE1", "MINE2");
    let saved = reg.save_external("plug.rhai", &plug).unwrap();
    assert_eq!(saved.find(Some("MINE2"), None).unwrap().model, "MINE2");
    assert!(Arc::ptr_eq(&saved.shared_store(), &reg.shared_store()));
    let names: Vec<_> = saved.external_files().into_iter().map(|f| f.name).collect();
    assert_eq!(names, ["me/good.rhai", "plug.rhai"]);

    // a script that doesn't load is not written
    let bad = saved.save_external("bad.rhai", "device(#{ model: ");
    assert!(
        matches!(bad, Err(ExternalError::InvalidCode(_))),
        "{:?}",
        bad.err()
    );
    assert!(!dir.join("bad.rhai").exists());
    // nor one that defines no device, unless it is a vendor's base module
    let none = saved.save_external("none.rhai", "let x = 1;");
    let error = none.err().map(|e| e.to_string()).unwrap_or_default();
    assert!(error.contains("defines no device"), "{error}");
    assert!(!dir.join("none.rhai").exists());
    let base = saved.save_external("me/base/shared.rhai", "fn f() { 1 }");
    assert!(base.is_ok(), "{:?}", base.err());
    let names = ["../x.rhai", "/tmp/x.rhai", ""];
    for name in names {
        let r = saved.save_external(name, GOOD);
        assert!(
            matches!(r, Err(ExternalError::InvalidName(_))),
            "{name}: {:?}",
            r.err()
        );
    }
    let r = saved.save_external("x.js", GOOD);
    assert!(matches!(r, Err(ExternalError::NotRhai(_))), "{:?}", r.err());

    let removed = saved.remove_external("plug.rhai").unwrap();
    assert!(removed.find(Some("MINE2"), None).is_none());
    assert!(!dir.join("plug.rhai").exists());
    let r = removed.remove_external("plug.rhai");
    assert!(
        matches!(r, Err(ExternalError::NotFound(_))),
        "{:?}",
        r.err()
    );
    let _ = std::fs::remove_dir_all(dir);

    // without an external directory
    let bundled = registry();
    assert!(bundled.external_files().is_empty());
    let r = bundled.save_external("x.rhai", GOOD);
    assert!(matches!(r, Err(ExternalError::Disabled)), "{:?}", r.err());
}

/// zigbee2mqtt calibrates and rounds what a converter gives to `publish`, like what it returns.
#[test]
fn published_by_a_responder_is_calibrated() {
    let script = r#"
        device(#{ zigbee_model: ["MINE4"], model: "MINE4", vendor: "Me", description: "Test",
                  exposes: [e::temperature()], to_zigbee: [],
                  from_zigbee: [extend(#{
                      from_zigbee: [#{ cluster: "genBasic", types: ["attributeReport"], convert: |msg, meta| () }],
                      responders: [#{ cluster: "genBasic", types: ["attributeReport"],
                          respond: |msg, meta| [zcl::publish_before(#{ temperature: 20.34 })] }],
                  })] });
    "#;
    let dir = scripts_dir("external-publish", &[("me/mine.rhai", script)]);
    let reg = Registry::load_dirs(&[(Location::Dir(&dir), Source::External)]).unwrap();
    let dev = Arc::new(device("MINE4"));
    let def = reg.find_device(&dev).unwrap();
    let options = data(json!({"temperature_calibration": 1.5, "temperature_precision": 1}));
    let state = Payload::new();
    let meta = Meta::new(&def, &dev, reg.store(), &options, &state);
    let published = reg.respond(&def, &msg("genBasic", "attributeReport", json!({})), &meta);
    let expected = data(json!({"temperature": 21.8}));
    assert_eq!(published, [Action::PublishBefore(expected)]);
    let _ = std::fs::remove_dir_all(dir);
}
