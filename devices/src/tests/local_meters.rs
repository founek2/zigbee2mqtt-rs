//! Meter converters local to a herdsman device file, ported into the vendor's base module
//! (`devices/<vendor>/base/local.rhai`) and used with `electricity_meter(#{ fz_metering: false })`
//! & co, so the extend adds no converter of its own.

use serde_json::json;

use super::*;

/// Bituo Technik `bituo_fz.electrical_measurement`: the power attributes (not the power factor)
/// are multiplied by the cached acPowerDivisor first, so `fz.electrical_measurement` publishes
/// them as reported.
#[test]
fn bituo_power_in_watts() {
    let reg = registry();
    let dev = cached(
        device("SPM01-E0"),
        "haElectricalMeasurement",
        json!({"acPowerDivisor": 1000, "acPowerMultiplier": 1}),
    );
    let def = def_of(&reg, &dev, "SPM01-U00");
    let p = convert(
        &reg,
        &def,
        &dev,
        msg(
            "haElectricalMeasurement",
            "attributeReport",
            json!({"activePower": 5, "reactivePower": 2}),
        ),
    );
    assert_eq!((&p["power"], &p["power_reactive"]), (&json!(5), &json!(2)));
}

/// Develco EMIZB-132: energy with the fixed factor 1 / 1000 (a currentSummDelivered of 0 drops
/// the message, a repeated transaction is skipped), currents scaled by the cached
/// acCurrentDivisor over the `interface_mode` state's divisor.
#[test]
fn develco_emizb132() {
    let reg = registry();
    let dev = cached(
        device("EMIZB-132"),
        "haElectricalMeasurement",
        json!({"acCurrentDivisor": 1000, "acCurrentMultiplier": 1}),
    );
    let def = def_of(&reg, &dev, "EMIZB-132");
    let energy = msg(
        "seMetering",
        "attributeReport",
        json!({"currentSummDelivered": 12340, "currentSummReceived": 500}),
    );
    assert_eq!(
        convert(&reg, &def, &dev, energy.clone()),
        json!({"energy": 12.34, "produced_energy": 0.5})
    );
    assert_eq!(convert(&reg, &def, &dev, energy), json!({}));
    let zero = msg(
        "seMetering",
        "attributeReport",
        json!({"currentSummDelivered": 0, "currentSummReceived": 500}),
    );
    assert_eq!(convert(&reg, &def, &dev, zero), json!({}));
    let current = || {
        msg(
            "haElectricalMeasurement",
            "attributeReport",
            json!({"rmsCurrent": 52}),
        )
    };
    // 52 / 1000 * 1000 / 10 (norwegian_han), / 1000 for kaifa_and_kamstrup
    assert_eq!(
        convert_in(&reg, &def, &dev, json!({}), current())["current"],
        json!(5.2)
    );
    assert_eq!(
        convert_in(
            &reg,
            &def,
            &dev,
            json!({"interface_mode": "kaifa_and_kamstrup"}),
            current()
        )["current"],
        json!(0.05)
    );
}

/// Datek HSE2905E `fzLocal.metering_datek`: `fz.metering` (which skips a repeated
/// transaction) without an energy of 0.
#[test]
fn datek_drops_zero_energy() {
    let reg = registry();
    let dev = cached(
        device("Meter Reader"),
        "seMetering",
        json!({"divisor": 1000, "multiplier": 1}),
    );
    let def = def_of(&reg, &dev, "HSE2905E");
    let report = |v| {
        msg(
            "seMetering",
            "attributeReport",
            json!({"currentSummDelivered": v}),
        )
    };
    let m = report(2500);
    assert_eq!(convert(&reg, &def, &dev, m.clone())["energy"], json!(2.5));
    assert_eq!(convert(&reg, &def, &dev, m).get("energy"), None);
    assert_eq!(convert(&reg, &def, &dev, report(0)).get("energy"), None);
}

/// Salus SP600 `fzLocal.SP600_power`: date code 20160120 reports W and Wh without divisor and
/// multiplier; other devices use `fz.metering`.
#[test]
fn salus_sp600_by_date_code() {
    let reg = registry();
    let report = || {
        msg(
            "seMetering",
            "attributeReport",
            json!({"instantaneousDemand": 42, "currentSummDelivered": 2500}),
        )
    };
    let old = DeviceRecord {
        date_code: Some("20160120".into()),
        ..device("SP600")
    };
    let def = def_of(&reg, &old, "SP600");
    assert_eq!(
        convert(&reg, &def, &old, report()),
        json!({"power": 42, "energy": 2.5})
    );
    let new = cached(
        DeviceRecord {
            date_code: Some("20170220".into()),
            ..device("SP600")
        },
        "seMetering",
        json!({"divisor": 10000, "multiplier": 1}),
    );
    assert_eq!(
        convert(&reg, &def, &new, report()),
        json!({"power": 4.2, "energy": 0.25})
    );
}
