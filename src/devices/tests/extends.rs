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
