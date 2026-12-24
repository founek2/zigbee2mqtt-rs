use serde_json::json;

use super::*;
use crate::extends;

#[test]
fn electricity_meter_like_herdsman() {
    let reg = registry();
    let def = reg.find(Some("EM Mini"), None).expect("S4EM-001PXCEU16");
    let dev = shelly_device("EM Mini", "0x8c65a3fffe000011");
    let mut with_divisors = dev.test_copy();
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
            } => reporting_of(action).map(|(cluster, _, item)| {
                (cluster.into(), item.attribute.clone(), divisor.clone())
            }),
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
        |a| matches!(a, Action::Optional(inner) if matches!(&**inner, Action::WithOptions { .. }))
    ));
}

/// herdsman's configure reads the divisor and multiplier, then asserts the values of the endpoint
/// it configures: a value cached on another endpoint doesn't count.
#[test]
fn electricity_meter_checks_the_divisor_of_the_endpoint_configured() {
    let reg = registry();
    let def = reg.find(Some("EM Mini"), None).expect("S4EM-001PXCEU16");
    let dev = shelly_device("EM Mini", "0x8c65a3fffe000011");
    let read = (flat_configure(&def).into_iter())
        .find(|a| matches!(a, Action::ReadThen(r) if r.read.is_some()))
        .expect("the divisor read")
        .with_default_endpoint(1);
    let cached_on = |ep| {
        let mut dev = dev.test_copy();
        dev.endpoint_mut(ep).cache_attributes(
            "haElectricalMeasurement",
            &data(json!({"acPowerMultiplier": 1, "acPowerDivisor": 10})),
        );
        dev
    };
    let check = |dev: &DeviceRecord| {
        resume(&reg, &def, dev, &Payload::new(), &read, &Payload::new()).map(drop)
    };
    assert_eq!(
        check(&cached_on(2))
            .expect_err("endpoint 1 has no divisor")
            .to_string(),
        "'acPowerDivisor' is not a number, got undefined (undefined)"
    );
    check(&cached_on(1)).expect("endpoint 1 has them cached");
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
            Action::ScaledReporting { action, .. } => {
                reporting_of(action).map(|(cluster, _, item)| {
                    (
                        cluster.into(),
                        item.attribute.clone(),
                        item.change.to_string(),
                    )
                })
            }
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

/// The attributes `configure` reports, in order, with the divisor scaling each (if any).
fn reported_attributes(configure: &[Action]) -> Vec<(String, Option<String>)> {
    fn flat(a: &Action, out: &mut Vec<(String, Option<String>)>) {
        match a {
            Action::ForEachEndpoint { actions, .. } => actions.iter().for_each(|a| flat(a, out)),
            Action::ScaledReporting {
                divisor, action, ..
            } => {
                if let Some((_, _, item)) = reporting_of(action) {
                    out.push((item.attribute.clone(), Some(divisor.clone())));
                }
            }
            Action::Zcl(z) => {
                if let Some((_, _, item)) = reporting_of(z) {
                    out.push((item.attribute.clone(), None));
                }
            }
            _ => {}
        }
    }
    let mut out = vec![];
    configure.iter().for_each(|a| flat(a, &mut out));
    out
}

/// `m.electricityMeter({threePhase: true, powerFactor: true, apparentPower: true})`: herdsman's
/// `configureLookup` order, power factor reported unscaled, phases B / C after the base
/// property's exposes.
#[test]
fn electricity_meter_three_phase_like_herdsman() {
    let ext = extends::electricity_meter(extends::MeterArgs {
        configure_reporting: true,
        three_phase: true,
        power_factor: true,
        apparent_power: true,
        ..Default::default()
    });
    let scaled = |a: &str, d: &str| (a.to_string(), Some(d.to_string()));
    assert_eq!(
        reported_attributes(&ext.configure),
        [
            scaled("activePower", "acPowerDivisor"),
            scaled("activePowerPhB", "acPowerDivisor"),
            scaled("activePowerPhC", "acPowerDivisor"),
            scaled("rmsCurrent", "acCurrentDivisor"),
            scaled("rmsCurrentPhB", "acCurrentDivisor"),
            scaled("rmsCurrentPhC", "acCurrentDivisor"),
            ("powerFactor".to_string(), None),
            scaled("apparentPower", "acPowerDivisor"),
            scaled("rmsVoltage", "acVoltageDivisor"),
            scaled("rmsVoltagePhB", "acVoltageDivisor"),
            scaled("rmsVoltagePhC", "acVoltageDivisor"),
            scaled("currentSummDelivered", "divisor"),
        ]
    );
    let names: Vec<_> = ext.exposes.iter().filter_map(|e| e.name.clone()).collect();
    assert_eq!(
        names,
        [
            "power",
            "voltage",
            "power_factor",
            "power_apparent",
            "current",
            "energy",
            "power_phase_b",
            "power_phase_c",
            "voltage_phase_b",
            "voltage_phase_c",
            "current_phase_b",
            "current_phase_c",
        ]
    );
    assert!(ext.to_zigbee.iter().any(|t| t.keys == ["current_phase_c"]));
}

/// `electricalMeasurementType: "dc"` (msh.ina226): only the DC attributes of
/// haElectricalMeasurement, each scaled by its own divisor.
#[test]
fn electricity_meter_dc_like_herdsman() {
    let ext = extends::electricity_meter(extends::MeterArgs {
        configure_reporting: true,
        measurement_type: extends::MeasurementType::Dc,
        disabled: vec!["energy".into()],
        ..Default::default()
    });
    let scaled = |a: &str, d: &str| (a.to_string(), Some(d.to_string()));
    assert_eq!(
        reported_attributes(&ext.configure),
        [
            scaled("dcPower", "dcPowerDivisor"),
            scaled("dcVoltage", "dcVoltageDivisor"),
            scaled("dcCurrent", "dcCurrentDivisor"),
        ]
    );
}

/// `fz.electrical_measurement`: phases and phase power factors (converters/fromZigbee.ts).
#[test]
fn electrical_measurement_phases() {
    let reg = registry();
    let def = reg.find(Some("EM Mini"), None).expect("S4EM-001PXCEU16");
    let dev = shelly_device("EM Mini", "0x8c65a3fffe000011");
    let data = json!({"rmsVoltagePhB": 231, "activePowerPhC": 50, "powerFactorPhB": 97});
    assert_eq!(
        convert(
            &reg,
            &def,
            &dev,
            msg("haElectricalMeasurement", "attributeReport", data)
        ),
        json!({"voltage_phase_b": 231, "power_phase_c": 50, "power_factor_phase_b": 0.97})
    );
}
