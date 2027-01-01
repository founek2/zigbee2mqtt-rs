//! `device/generate_external_definition`: the generated scripts load and expose what
//! herdsman-converters' `generateDefinition` exposes for the same devices (expected lists from
//! herdsman-converters 26.125.0 with mock devices; `fixtures/generate.json`: what
//! herdsman-converters 26.139.0 generates for the mock devices of `fixtures/generate.spec.json`,
//! regenerated with `node .claude/skills/migrate-converter/scripts/js/generate-fixture.js
//! crates/devices/src/tests/fixtures/generate.spec.json --out
//! crates/devices/src/tests/fixtures/generate.json`).

use serde_json::{Value as Json, json};

use super::*;
use crate::generate::generate_source;
use model::database::EndpointRecord;

fn mock(
    model: &str,
    vendor: &str,
    manuf_id: u16,
    endpoints: &[(u8, &[u16], &[u16], Json)],
) -> DeviceRecord {
    let mut dev = DeviceRecord {
        model_id: Some(model.into()),
        manuf_name: Some(vendor.into()),
        manuf_id: Some(manuf_id),
        interview_completed: true,
        ..device(model)
    };
    for (id, inputs, outputs, attrs) in endpoints {
        dev.ep_list.push(*id);
        let mut ep = EndpointRecord {
            ep_id: *id,
            in_cluster_list: inputs.to_vec(),
            out_cluster_list: outputs.to_vec(),
            ..Default::default()
        };
        if let Some(m) = attrs.as_object() {
            for (cluster, values) in m {
                ep.cache_attributes(cluster, values.as_object().unwrap());
            }
        }
        dev.endpoints.insert(*id, ep);
    }
    dev
}

/// herdsman's flattening in the probe: composites as their property (or type), then features
fn flat(e: &Json) -> Vec<String> {
    let own = e
        .get("property")
        .or_else(|| {
            if e.get("features").is_some() {
                e.get("type")
            } else {
                e.get("name")
            }
        })
        .and_then(Json::as_str)
        .unwrap_or_default()
        .to_string();
    let mut out = vec![own];
    for f in e
        .get("features")
        .and_then(Json::as_array)
        .into_iter()
        .flatten()
    {
        out.extend(flat(f));
    }
    out
}

/// The `bridge/devices` definition of the script generated for the device (`name` names its
/// temporary directory).
fn payload_of(dev: &DeviceRecord, source: &str, name: &str) -> Json {
    let dir = std::env::temp_dir().join(format!("z2m-rs-generate-{name}"));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("generated.rhai"), source).unwrap();
    let reg = Registry::load_dir(&dir).expect("the generated script loads");
    let def = reg
        .find_device(dev)
        .expect("generated definition matches the device");
    // scripts compile on first use
    let payload = def.payload(Some(dev));
    std::fs::remove_dir_all(&dir).ok();
    payload
}

fn exposes_of(dev: &DeviceRecord, source: &str) -> Vec<String> {
    payload_of(dev, source, dev.model_id.as_deref().unwrap())["exposes"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(flat)
        .filter(|n| n != "linkquality")
        .collect()
}

/// A device of `fixtures/generate.spec.json`.
fn spec_device(spec: &Json) -> DeviceRecord {
    let mut dev = DeviceRecord {
        model_id: spec["model_id"].as_str().map(Into::into),
        manuf_name: spec["manufacturer"].as_str().map(Into::into),
        manuf_id: spec["manufacturer_id"]
            .as_u64()
            .map(|m| u16::try_from(m).unwrap()),
        interview_completed: true,
        meta: spec["meta"].as_object().cloned().unwrap_or_default(),
        ..device("")
    };
    let clusters = |list: &Json| -> Vec<u16> {
        (list.as_array().into_iter().flatten())
            .map(|c| protocol::zcl::resolve_cluster(c.as_str().unwrap()).unwrap())
            .collect()
    };
    for e in spec["endpoints"].as_array().unwrap() {
        let id = e["id"].as_u64().map_or(1, |i| u8::try_from(i).unwrap());
        let mut ep = EndpointRecord {
            ep_id: id,
            prof_id: e["profile"].as_u64().map(|p| u16::try_from(p).unwrap()),
            dev_id: e["device"].as_u64().map(|d| u16::try_from(d).unwrap()),
            in_cluster_list: clusters(&e["inputs"]),
            out_cluster_list: clusters(&e["outputs"]),
            ..Default::default()
        };
        for (cluster, values) in e["attributes"].as_object().into_iter().flatten() {
            ep.cache_attributes(cluster, values.as_object().unwrap());
        }
        dev.ep_list.push(id);
        dev.endpoints.insert(id, ep);
    }
    dev
}

#[test]
fn generated_definitions_match_herdsman() {
    let fixture: Json =
        serde_json::from_str(include_str!("fixtures/generate.json")).expect("the fixture parses");
    for (i, case) in fixture.as_array().unwrap().iter().enumerate() {
        let name = case["name"].as_str().unwrap();
        let dev = spec_device(case);
        let source = generate_source(&dev);
        let payload = payload_of(&dev, &source, &format!("fixture-{i}"));
        let exposes: Vec<&Json> = (payload["exposes"].as_array().unwrap().iter())
            .filter(|e| e["name"] != "linkquality")
            .collect();
        let expected = &case["expected"];
        assert_eq!(
            json!(exposes),
            expected["exposes"],
            "{name}: the exposes of\n{source}"
        );
        assert_eq!(
            payload["supports_ota"], expected["ota"],
            "{name}: ota of\n{source}"
        );
        assert_eq!(
            payload["model"],
            json!(dev.model_id.unwrap_or_default()),
            "{name}"
        );
    }
}

fn extends(source: &str) -> Vec<&str> {
    let start = source.find("extend: [").unwrap() + "extend: [".len();
    source[start..source.rfind(']').unwrap()]
        .lines()
        .map(|l| l.trim().trim_end_matches(','))
        .filter(|l| !l.is_empty())
        .collect()
}

#[test]
fn generated_light_matches_herdsman() {
    let dev = mock(
        "LIGHT1",
        "Acme",
        0x1234,
        &[(
            1,
            &[0, 3, 6, 8, 768, 1026],
            &[25],
            json!({"lightingColorCtrl": {"colorCapabilities": 25, "colorTempPhysicalMin": 153,
                                         "colorTempPhysicalMax": 454}}),
        )],
    );
    let source = generate_source(&dev);
    // m.identify(), m.light({colorTemp: {range: [153, 454]}, color: {modes: ["xy", "hs"]}}),
    // m.temperature()
    assert_eq!(
        extends(&source),
        [
            "identify()",
            "light(#{ color_temp: #{ range: [153, 454] }, color: #{ modes: [\"xy\", \"hs\"] } })",
            "temperature()",
        ]
    );
    assert_eq!(
        exposes_of(&dev, &source),
        [
            "identify",
            "light",
            "state",
            "brightness",
            "color_temp",
            "color_temp_startup",
            "color",
            "x",
            "y",
            "color",
            "hue",
            "saturation",
            "effect",
            "power_on_behavior",
            "temperature",
        ]
    );
}

#[test]
fn generated_multi_endpoint_switch_matches_herdsman() {
    let dev = mock(
        "SWITCH2",
        "Acme",
        0x1234,
        &[
            (1, &[0, 6], &[6], json!({})),
            (2, &[6, 1794, 2820], &[], json!({})),
        ],
    );
    let source = generate_source(&dev);
    assert_eq!(
        extends(&source),
        [
            "device_endpoints(#{ endpoints: [[\"1\", 1], [\"2\", 2]], multi_endpoint_skip: [\"on\", \"off\", \"toggle\"] })",
            "on_off(#{ endpoint_names: [\"1\", \"2\"] })",
            "electricity_meter(#{ endpoint_names: [\"2\"] })",
            "commands_on_off()",
        ]
    );
    assert_eq!(
        exposes_of(&dev, &source),
        [
            "switch",
            "state_1",
            "switch",
            "state_2",
            "power_on_behavior_1",
            "power_on_behavior_2",
            "power_2",
            "voltage_2",
            "current_2",
            "energy_2",
            "action",
        ]
    );
}

#[test]
fn generated_hue_and_sensor_match_herdsman() {
    let hue = mock(
        "HUE1",
        "Signify Netherlands B.V.",
        0x100b,
        &[
            (
                11,
                &[0, 3, 6, 8, 768, 0xfc03],
                &[],
                json!({"lightingColorCtrl": {"colorCapabilities": 31, "colorTempPhysicalMin": 153,
                                             "colorTempPhysicalMax": 500}}),
            ),
            (242, &[], &[33], json!({})),
        ],
    );
    let source = generate_source(&hue);
    assert_eq!(
        exposes_of(&hue, &source),
        [
            "identify",
            "light",
            "state",
            "brightness",
            "color_temp",
            "color_temp_startup",
            "color",
            "x",
            "y",
            "color",
            "hue",
            "saturation",
            "power_on_behavior",
            "effect",
            "effect_speed",
            "effect_color",
        ]
    );
    let sensor = mock(
        "SENSOR1",
        "Acme",
        0x1234,
        &[(1, &[0, 1, 3, 1026, 1029, 1037, 1280], &[3], json!({}))],
    );
    let source = generate_source(&sensor);
    assert_eq!(
        exposes_of(&sensor, &source),
        [
            "battery",
            "identify",
            "temperature",
            "humidity",
            "co2",
            "alarm_1",
            "alarm_2",
            "tamper",
            "battery_low",
        ]
    );
}

#[test]
fn generated_lock_matches_herdsman() {
    let lock = mock(
        "LOCK1",
        "Acme",
        0x1234,
        &[(
            1,
            &[0, 1, 3, 0x0101],
            &[3],
            json!({"closuresDoorLock": {"numOfPinUsersSupported": 30}}),
        )],
    );
    let source = generate_source(&lock);
    assert_eq!(
        extends(&source),
        ["battery()", "identify()", "lock(#{ pin_code_count: 30 })"]
    );
    assert_eq!(
        exposes_of(&lock, &source),
        [
            "battery",
            "identify",
            "lock",
            "state",
            "lock_state",
            "pin_code",
            "user",
            "user_type",
            "user_enabled",
            "pin_code",
            "action_source_name",
            "action_user",
            "auto_relock_time",
            "sound_volume",
            "action",
        ]
    );
}

#[test]
fn unknown_devices_get_a_cached_generated_definition() {
    let reg = registry();
    let mut dev = mock(
        "NOT-A-REAL-MODEL",
        "Acme",
        0x1234,
        &[(1, &[0, 3, 6], &[], json!({}))],
    );
    assert!(reg.find_device(&dev).is_none());
    let def = reg.find_or_generate(&dev).expect("generated");
    assert!(!def.is_supported());
    assert_eq!(def.payload(Some(&dev))["source"], "generated");
    assert_eq!(def.model, "NOT-A-REAL-MODEL");
    // kept while the device is the same, regenerated when its clusters change
    assert!(Arc::ptr_eq(&def, &reg.find_or_generate(&dev).unwrap()));
    dev.endpoints
        .get_mut(&1)
        .unwrap()
        .in_cluster_list
        .push(0x0402);
    let again = reg.find_or_generate(&dev).unwrap();
    assert!(!Arc::ptr_eq(&def, &again));
    assert_eq!(
        names(&again.payload(Some(&dev))["exposes"]).last(),
        Some(&"linkquality")
    );
    assert!(names(&again.payload(Some(&dev))["exposes"]).contains(&"temperature"));
    // what the generator doesn't read doesn't count
    dev.last_seen = Some(1);
    dev.endpoint_mut(1)
        .cache_attributes("genOnOff", &data(json!({"onOff": 1})));
    assert!(Arc::ptr_eq(&again, &reg.find_or_generate(&dev).unwrap()));
}

/// The analog and binary endpoints of herdsman's "x2 endpoints" device: each endpoint's name and
/// precision (from `resolution`: 0.1 on endpoint 10, none on 11), as herdsman's `m.numeric` /
/// `m.binary` convert them.
#[test]
fn generated_analog_endpoints_convert_like_herdsman() {
    let fixture: Json = serde_json::from_str(include_str!("fixtures/generate.json")).unwrap();
    let case = (fixture.as_array().unwrap().iter())
        .find(|c| c["name"].as_str().unwrap().ends_with("x2 endpoints"))
        .unwrap();
    let dev = spec_device(case);
    let dir = scripts_dir(
        "generated-analog",
        &[("generated.rhai", &generate_source(&dev))],
    );
    let reg = Registry::load_dir(&dir).unwrap();
    let def = reg.find_device(&dev).unwrap();
    let report = |cluster: &str, endpoint: u8, value: Json| {
        let mut m = msg(cluster, "attributeReport", json!({"presentValue": value}));
        m.endpoint = endpoint;
        convert(&reg, &def, &dev, m)
    };
    assert_eq!(
        report("genAnalogInput", 10, json!(15.06)),
        json!({"analog_in_temperature_10": 15.1})
    );
    assert_eq!(
        report("genAnalogInput", 11, json!(15.06)),
        json!({"analog_input_11": 15.06})
    );
    assert_eq!(
        report("genBinaryInput", 11, json!(1)),
        json!({"binary_input_11": "ON"})
    );
    let set = |key: &str, value: Json| {
        let message = data(json!({ key: value }));
        let (r, routed) =
            set_routed_with(&reg, &def, &dev, None, &Payload::new(), &message, key).unwrap();
        let (cluster, (attribute, _, written), _) = write_of(&r.actions[0]);
        (
            cluster.to_string(),
            attribute.clone(),
            written.clone(),
            routed.endpoint,
        )
    };
    assert_eq!(
        set("analog_out_temperature_10", json!(21.37)),
        (
            "genAnalogOutput".into(),
            "presentValue".into(),
            json!(21.4),
            Some(10)
        )
    );
    assert_eq!(
        set("analog_output_11", json!(21.37)),
        (
            "genAnalogOutput".into(),
            "presentValue".into(),
            json!(21.37),
            Some(11)
        )
    );
    std::fs::remove_dir_all(&dir).ok();
}
