use serde_json::json;

use super::*;

#[test]
fn electricity_meter_like_herdsman() {
    let reg = registry();
    let def = reg.find(Some("EM Mini"), None).expect("S4EM-001PXCEU16");
    let dev = shelly_device("EM Mini", "0x8c65a3fffe000011");
    let mut with_divisors = dev.clone();
    with_divisors.endpoint_mut(1).cache_attributes(
        "haElectricalMeasurement",
        &data(json!({"acPowerMultiplier": 1, "acPowerDivisor": 10, "acFrequencyMultiplier": 1, "acFrequencyDivisor": 100})),
    );
    assert_eq!(
        convert(
            &reg,
            &def,
            &with_divisors,
            msg(
                "haElectricalMeasurement",
                "attributeReport",
                json!({"activePower": 1234, "acFrequency": 4998})
            )
        ),
        json!({"power": 123.4, "ac_frequency": 49.98})
    );
    // configure: divisor / multiplier reads, bind, scaled reporting per attribute, then reads
    let reporting: Vec<(String, String, String)> = flat_configure(&def)
        .iter()
        .filter_map(|a| match a {
            Action::ScaledReporting {
                divisor, action, ..
            } => match &**action {
                ZclAction::ConfigureReporting {
                    cluster, attribute, ..
                } => Some((cluster.clone(), attribute.clone(), divisor.clone())),
                _ => None,
            },
            _ => None,
        })
        .collect();
    let r = |c: &str, a: &str, d: &str| (c.to_string(), a.to_string(), d.to_string());
    assert_eq!(
        reporting,
        vec![
            r("haElectricalMeasurement", "activePower", "acPowerDivisor"),
            r("haElectricalMeasurement", "rmsCurrent", "acCurrentDivisor"),
            r(
                "haElectricalMeasurement",
                "acFrequency",
                "acFrequencyDivisor"
            ),
            r("haElectricalMeasurement", "rmsVoltage", "acVoltageDivisor"),
            r("seMetering", "currentSummDelivered", "divisor"),
            r("seMetering", "currentSummReceived", "divisor"),
        ]
    );
    // the Wi-Fi refresh is part of configure too
    assert!(flat_configure(&def).iter().any(
        |a| matches!(a, Action::Optional(inner) if matches!(&**inner, Action::WithProfile { .. }))
    ));
}

/// `m.electricityMeter({cluster: "metering"})`: power from `instantaneousDemand`, energy, all
/// from seMetering.
#[test]
fn electricity_meter_metering_cluster_like_herdsman() {
    let reg = registry();
    let def = reg.find(Some("E21-N14A"), None).expect("E21-N14A");
    let exposes = def.exposes_for(None);
    let props: Vec<_> = exposes.iter().filter_map(|e| e.property.clone()).collect();
    assert!(props.contains(&"power".to_string()) && props.contains(&"energy".to_string()));
    assert!(!props.contains(&"voltage".to_string()));
    let reported: Vec<(String, String, String)> = flat_configure(&def)
        .iter()
        .filter_map(|a| match a {
            Action::ScaledReporting { action, .. } => match &**action {
                ZclAction::ConfigureReporting {
                    cluster,
                    attribute,
                    change,
                    ..
                } => Some((cluster.clone(), attribute.clone(), change.to_string())),
                _ => None,
            },
            _ => None,
        })
        .collect();
    let r = |a: &str, c: &str| ("seMetering".to_string(), a.to_string(), c.to_string());
    assert_eq!(
        reported,
        vec![
            r("instantaneousDemand", "0.005"),
            r("currentSummDelivered", "0.1")
        ]
    );
}

/// `m.commandsScenes({endpointNames})`: `recall_<scene>` / `store_<scene>`, `add`, `remove`,
/// `remove_all`, postfixed with the endpoint name.
#[test]
fn commands_scenes_like_herdsman() {
    let reg = registry();
    let def = reg.find(Some("ZG2819S-DIM"), None).expect("SR-ZG2819S-DIM");
    let dev = device("ZG2819S-DIM");
    let scene = |command: &str, endpoint: u8, data: serde_json::Value| {
        let mut m = msg("genScenes", command, data);
        m.endpoint = endpoint;
        m.tsn = endpoint + 10;
        convert(&reg, &def, &dev, m)
    };
    assert_eq!(
        scene("commandRecall", 2, json!({"groupid": 0, "sceneid": 3})),
        json!({"action": "recall_3_2"})
    );
    assert_eq!(
        scene("commandRemoveAll", 1, json!({"groupid": 0})),
        json!({"action": "remove_all_1"})
    );
    // the extends' action enums are merged into one expose (herdsman `processExtensions`)
    let actions = def
        .exposes_for(None)
        .into_iter()
        .find(|e| e.name.as_deref() == Some("action"))
        .and_then(|e| e.values)
        .expect("action expose");
    assert!(actions.contains(&json!("recall_1")) && actions.contains(&json!("remove_all_4")));
}

/// `m.skipDefaultResponse()`: the controller answers the device's frames without a default
/// response.
#[test]
fn skip_default_response_extend() {
    let reg = registry();
    let def = reg.find(Some("ZB-SW03"), None).expect("ZB-SW03");
    assert!(def.skip_default_response);
    let other = reg.find(Some("E21-N14A"), None).expect("E21-N14A");
    assert!(!other.skip_default_response);
}
