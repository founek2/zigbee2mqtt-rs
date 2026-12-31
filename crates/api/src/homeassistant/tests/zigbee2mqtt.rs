//! Discovery against zigbee2mqtt's own extension: the fixtures hold what zigbee2mqtt 2.14.4
//! publishes for the devices and groups of these tests. Every message (the bridge's included)
//! must be identical, key order included. The `ha-discovery` skill in `.claude/skills/`
//! generates them, and describes when and how to do it again.

use std::collections::BTreeMap;

use super::*;

/// IEEE address, Zigbee model, manufacturer, endpoints.
type TestDevice = (&'static str, &'static str, &'static str, &'static [u8]);

/// Group ID, name, members as (index into the devices, endpoint).
type TestGroup = (u16, &'static str, &'static [(usize, u8)]);

/// Two lights with different color support, two endpoints of a multi gang switch, a cover, an
/// empty group and a group of a light and a cover.
#[tokio::test]
async fn groups_match_zigbee2mqtt() {
    let devices: [TestDevice; 4] = [
        (
            "0x00158d0000000100",
            "ABL-LIGHT-Z-202",
            "Acuity Brands Lighting (ABL)",
            &[1],
        ),
        (
            "0x00158d0000000101",
            "ABL-LIGHT-Z-001",
            "Acuity Brands Lighting (ABL)",
            &[1],
        ),
        ("0x00158d0000000102", "ZGA003", "Aeotec", &[1, 2, 3, 4]),
        ("0x00158d0000000103", "SIN-4-RS-20_LEX", "ADEO", &[1]),
    ];
    let groups: [TestGroup; 5] = [
        (1, "Lights", &[(0, 1), (1, 1)]),
        (2, "Switches", &[(2, 1), (2, 2)]),
        (3, "Covers", &[(3, 1)]),
        (4, "Empty", &[]),
        (5, "Mixed", &[(0, 1), (3, 1)]),
    ];
    let fixture = include_str!("../fixtures/groups_zigbee2mqtt.json");
    assert_matches_zigbee2mqtt("groups", &devices, &groups, fixture).await;
}

/// Real devices that together take the branches of the fan, climate, cover, lock, siren and text
/// configs.
#[tokio::test]
async fn devices_match_zigbee2mqtt() {
    let devices: [TestDevice; 20] = [
        // fans: the one zigbee2mqtt makes an exception for (99432)
        ("0x00158d0000000200", "HDC52EastwindFan", "", &[1]),
        // ... a mode with presets, on a thermostat that heats and cools
        ("0x00158d0000000201", "AC201", "OWON", &[1]),
        // ... a speed
        ("0x00158d0000000202", "TS0601", "_TZE200_lawxy9e2", &[1]),
        // thermostats: fan mode, swing mode and preset
        (
            "0x00158d0000000203",
            "Adapter Zigbee FUJITSU",
            "Atlantic Group",
            &[1],
        ),
        // ... emergency heating, running state
        ("0x00158d0000000204", "3156105", "Centralite", &[1]),
        // ... one setpoint, calibration
        ("0x00158d0000000205", "TS0601", "_TZE200_xixlazkg", &[1]),
        // ... humidity
        ("0x00158d0000000206", "SQ610NH", "Salus Controls", &[1]),
        // ... a settable heating demand
        (
            "0x00158d0000000207",
            "Thermostat",
            "Schneider Electric",
            &[1],
        ),
        // ... heating and cooling demand, a temperature sensor instead of the local temperature
        ("0x00158d0000000208", "S520619", "Schneider Electric", &[1]),
        // ... on the third endpoint, temperature and humidity sensors on the second
        ("0x00158d0000000209", "L101Z-SBI", "Lytko", &[1, 2, 3]),
        // ... the `away_mode` switch, which has a config of its own
        ("0x00158d000000020a", "TS0601", "_TZE200_wv90ladg", &[1]),
        // covers: tilt only, state only
        (
            "0x00158d000000020b",
            "Tilt Only 50 WF TiltOnly",
            "Somfy",
            &[1],
        ),
        ("0x00158d000000020c", "TS0601", "_TZE204_pxbjch8m", &[1]),
        // ... the motor's state (which wins over `running`), `running` alone
        ("0x00158d000000020d", "lumi.curtain", "LUMI", &[1]),
        ("0x00158d000000020e", "lumi.curtain.aq2", "LUMI", &[1]),
        // ... two endpoints with position and tilt
        ("0x00158d000000020f", "FB56+CUR18SB2.0", "Feibit", &[15, 14]),
        // a lock, a siren
        ("0x00158d0000000210", "Ford", "Wyze", &[1]),
        ("0x00158d0000000211", "SZ-SRN12N", "SmartThings", &[1]),
        // texts: settable without state and the other way round, settable on two endpoints
        ("0x00158d0000000212", "ZB-RS232", "easyiot", &[1]),
        (
            "0x00158d0000000213",
            "TS0601",
            "_TZE28C1000000_gheewd2t",
            &[1],
        ),
    ];
    let fixture = include_str!("../fixtures/devices_zigbee2mqtt.json");
    assert_matches_zigbee2mqtt("devices", &devices, &[], fixture).await;
}

/// Discovers the devices and groups and compares what is published with the fixture.
///
/// With `Z2M_HA_FIXTURE_INPUT=<directory>` the devices' exposes and the groups are first written
/// to `<name>.json` there, the input from which the fixture is generated.
async fn assert_matches_zigbee2mqtt(
    name: &str,
    devices: &[TestDevice],
    groups: &[TestGroup],
    fixture: &str,
) {
    let mut records: Vec<String> = devices.iter().map(device_record).collect();
    let mut config = String::from(
        "homeassistant:\n  enabled: true\nmqtt:\n  enabled: false\navailability:\n  enabled: true\nadvanced:\n  last_seen: ISO_8601\nfrontend:\n  url: http://z2m.local\ngroups:\n",
    );
    for (id, name, members) in groups {
        config.push_str(&format!("  '{id}':\n    friendly_name: {name}\n"));
        let members: Vec<Json> = members
            .iter()
            .map(|(d, e)| json!({"deviceIeeeAddr": devices[*d].0, "endpointID": e}))
            .collect();
        records.push(
            json!({"id": 100 + id, "type": "Group", "groupID": id, "meta": {}, "members": members})
                .to_string(),
        );
    }
    let setup_name = format!("{name}-z2m");
    let mut s = setup_with_bus(&setup_name, &config, &records, Bus::with_capacity(1 << 12));
    s.spawn();
    wait().await;
    // the payloads as published
    let ours: BTreeMap<String, String> = s.external().into_iter().collect();

    if let Ok(dir) = std::env::var("Z2M_HA_FIXTURE_INPUT") {
        let input = serde_json::to_string_pretty(&fixture_input(&s.app, devices, groups)).unwrap();
        std::fs::write(
            std::path::Path::new(&dir).join(format!("{name}.json")),
            input,
        )
        .unwrap();
    }

    let fixture: Json = serde_json::from_str(fixture).unwrap();
    // byte for byte: zigbee2mqtt published `stringify(payload)`
    let expected: BTreeMap<String, String> = fixture["messages"]
        .as_object()
        .unwrap()
        .iter()
        .map(|(topic, payload)| (topic.clone(), protocol::js::stable_stringify(payload)))
        .collect();
    for (topic, payload) in &expected {
        assert_eq!(ours.get(topic), Some(payload), "{topic}");
    }
    let extra: Vec<&String> = ours.keys().filter(|t| !expected.contains_key(*t)).collect();
    assert!(extra.is_empty(), "zigbee2mqtt doesn't publish {extra:?}");
    let _ = std::fs::remove_dir_all(&s.dir);
}

/// The database line of a device, its endpoints all like the first one of [`record`].
fn device_record((ieee, model, manufacturer, endpoints): &TestDevice) -> String {
    let mut r: Json = serde_json::from_str(&record(ieee, model, manufacturer)).unwrap();
    let first = r["endpoints"]["1"].clone();
    r["epList"] = json!(endpoints);
    r["endpoints"] = endpoints
        .iter()
        .map(|id| {
            let mut endpoint = first.clone();
            endpoint["epId"] = json!(id);
            (id.to_string(), endpoint)
        })
        .collect::<Map<_, _>>()
        .into();
    r.to_string()
}

/// What the skill's `fixture.js` gives zigbee2mqtt's extension.
fn fixture_input(app: &App, devices: &[TestDevice], groups: &[TestGroup]) -> Json {
    let exported: Vec<Json> = devices
        .iter()
        .map(|(addr, ..)| {
            let dev = app.zigbee().device(ieee(addr)).unwrap();
            let def = app.zigbee().definition_for(&dev).unwrap();
            json!({
                "ieee": addr,
                "friendly_name": app.friendly_name(ieee(addr)),
                "model": def.model, "vendor": def.vendor, "description": def.description,
                "ota": def.ota.is_some(), "sw_build_id": dev.sw_build_id,
                "ep_list": dev.ep_list,
                "endpoint_map": def.endpoints.resolve(Some(&dev)),
                "exposes": def.exposes_with_linkquality(Some(&dev), &Default::default()),
            })
        })
        .collect();
    let groups: Vec<Json> = groups
        .iter()
        .map(|(id, name, members)| {
            let members: Vec<Json> = members
                .iter()
                .map(|(d, e)| json!([devices[*d].0, e]))
                .collect();
            json!({"id": id, "friendly_name": name, "members": members})
        })
        .collect();
    json!({"devices": exported, "groups": groups})
}
