//! `device/generate_external_definition`: the generated scripts load and expose what
//! herdsman-converters' `generateDefinition` exposes for the same devices (expected lists from
//! herdsman-converters 26.125.0 with mock devices).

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

fn exposes_of(dev: &DeviceRecord, source: &str) -> Vec<String> {
    let dir = std::env::temp_dir().join(format!(
        "z2m-rs-generate-{}",
        dev.model_id.as_deref().unwrap()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("generated.rhai"), source).unwrap();
    let reg = Registry::load_dir(&dir).expect("the generated script loads");
    let def = reg
        .find_device(dev)
        .expect("generated definition matches the device");
    let exposes = def.payload(Some(dev))["exposes"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(flat)
        .filter(|n| n != "linkquality")
        .collect();
    // scripts compile on first use
    std::fs::remove_dir_all(&dir).ok();
    exposes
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
