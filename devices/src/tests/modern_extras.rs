//! Extends and meta of modernExtend.ts that the Tuya translator maps since phase A of the porting
//! plan: `m.linkQuality`, `m.thermostatUi`, `m.gasMeter`, the `tariffs` of `m.electricityMeter`,
//! and meta `disableActionGroup`.

use serde_json::json;

use super::*;

fn reports(def: &Definition) -> Vec<(String, String)> {
    let mut out = vec![];
    for a in flat_configure(def) {
        let reporting = match &a {
            Action::Zcl(z) => Some(z),
            Action::ScaledReporting { action, .. } => Some(action.as_ref()),
            _ => None,
        };
        if let Some(ZclAction::ConfigureReporting {
            cluster, attribute, ..
        }) = reporting
        {
            out.push((cluster.clone(), attribute.clone()));
        }
    }
    out
}

fn reports_attribute(def: &Definition, cluster: &str, attribute: &str) -> bool {
    reports(def)
        .iter()
        .any(|(c, a)| c == cluster && a == attribute)
}

/// `m.linkQuality({reporting: true})`: any genBasic report publishes the link quality, and
/// configure reports `zclVersion` every 1 to 4 hours.
#[test]
fn link_quality_reporting() {
    let reg = registry();
    let dev = device("TRADFRI signal repeater");
    let def = def_of(&reg, &dev, "E1746");
    let m = ZclMessage {
        linkquality: 87,
        ..msg("genBasic", "readResponse", json!({"zclVersion": 3}))
    };
    assert_eq!(convert(&reg, &def, &dev, m)["linkquality"], json!(87));
    assert!(
        flat_configure(&def).contains(&Action::Zcl(ZclAction::ConfigureReporting {
            endpoint: None,
            cluster: "genBasic".into(),
            attribute: "zclVersion".into(),
            min: 3600,
            max: 14400,
            change: json!(0),
        }))
    );
}

/// `m.thermostatUi`: `fz.hvac_user_interface`, the display mode / keypad lockout setters, and
/// keypadLockout reporting.
#[test]
fn thermostat_ui() {
    let reg = registry();
    let dev = device("100052992400");
    let def = def_of(&reg, &dev, "100052992400");
    let p = convert(
        &reg,
        &def,
        &dev,
        msg(
            "hvacUserInterfaceCfg",
            "attributeReport",
            json!({"keypadLockout": 1, "tempDisplayMode": 1}),
        ),
    );
    assert_eq!(
        (&p["keypad_lockout"], &p["temperature_display_mode"]),
        (&json!("lock1"), &json!("fahrenheit"))
    );
    assert!(reports_attribute(
        &def,
        "hvacUserInterfaceCfg",
        "keypadLockout"
    ));
    assert!(reg.find_converter(&def, "keypad_lockout").is_some());
    assert!(
        reg.find_converter(&def, "temperature_display_mode")
            .is_some()
    );
}

/// `m.gasMeter`: `fz.gas_metering` (flow rate and consumption rounded to 2 decimals, status as
/// reported), with status and extendedStatus reporting.
#[test]
fn gas_meter() {
    let reg = registry();
    let dev = cached(
        device("MiCASAGasCounter"),
        "seMetering",
        json!({"divisor": 1000, "multiplier": 1}),
    );
    let def = def_of(&reg, &dev, "MiCASAGasCounter");
    let p = convert(
        &reg,
        &def,
        &dev,
        msg(
            "seMetering",
            "attributeReport",
            json!({"currentSummDelivered": 123456, "status": 0}),
        ),
    );
    assert_eq!(p, json!({"gas": 123.46, "status": 0}));
    assert!(reports_attribute(&def, "seMetering", "status"));
    assert!(reports_attribute(&def, "seMetering", "extendedStatus"));
}

/// `m.electricityMeter({tariffs: true})`: the tier summations are reported and published with
/// the metering divisor; without `tariffs` they aren't configured.
#[test]
fn electricity_meter_tariffs() {
    let reg = registry();
    let dev = cached(
        device("EMIZB-151"),
        "seMetering",
        json!({"divisor": 1000, "multiplier": 1}),
    );
    let def = def_of(&reg, &dev, "EMIZB-151");
    for attribute in [
        "currentTier1SummDelivered",
        "currentTier2SummDelivered",
        "currentTier1SummReceived",
        "currentTier2SummReceived",
    ] {
        assert!(
            reports_attribute(&def, "seMetering", attribute),
            "{attribute}"
        );
    }
    let p = convert(
        &reg,
        &def,
        &dev,
        msg(
            "seMetering",
            "attributeReport",
            json!({"currentTier1SummDelivered": 12340, "currentTier2SummReceived": 500}),
        ),
    );
    assert_eq!(
        (&p["energy_tier_1"], &p["produced_energy_tier_2"]),
        (&json!(12.34), &json!(0.5))
    );

    let dev = device("SPM01-E0");
    let def = def_of(&reg, &dev, "SPM01-U00");
    assert!(
        !reports(&def)
            .iter()
            .any(|(_, a)| a.starts_with("currentTier"))
    );
}

/// Meta `disableActionGroup`: no `action_group` for a command sent to a group, which
/// `m.commandsOnOff` adds otherwise.
#[test]
fn disable_action_group() {
    let reg = registry();
    let to_group = || ZclMessage {
        group_id: 5,
        ..msg("genOnOff", "commandOn", json!({}))
    };
    let dev = device("TRADFRI SHORTCUT Button");
    let def = def_of(&reg, &dev, "E1812");
    assert_eq!(
        convert(&reg, &def, &dev, to_group()),
        json!({"action": "on"})
    );
    let dev = device("SIN-4-1-20_EQU");
    let def = def_of(&reg, &dev, "SIN-4-1-20_EQU");
    assert_eq!(
        convert(&reg, &def, &dev, to_group()),
        json!({"action": "on", "action_group": 5})
    );
}
