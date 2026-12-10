//! elko.ts 4523430 (ESH Plus Super TR RF PH): `elkoExtend.elkoThermostat` (the air / floor
//! sensor, power status, relay and calibration attributes), `m.text` with `validate`, and a
//! reporting config with `change: null`.

use serde_json::json;

use super::*;

struct Elko {
    reg: Registry,
    def: Arc<Definition>,
    dev: DeviceRecord,
}

impl Elko {
    fn new() -> Self {
        let reg = registry();
        let dev = device("Super TR");
        let def = def_of(&reg, &dev, "4523430");
        Self { reg, def, dev }
    }

    fn report(&self, state: Json, data: Json) -> Json {
        let m = msg("hvacThermostat", "attributeReport", data);
        convert_in(&self.reg, &self.def, &self.dev, state, m)
    }

    fn set(&self, key: &str, value: Json) -> anyhow::Result<SetResult> {
        set_with(
            &self.reg,
            &self.def,
            &self.dev,
            json!({}),
            json!({ key: value }),
            key,
        )
    }
}

#[test]
fn local_temperature_follows_the_selected_sensor() {
    let elko = Elko::new();
    assert_eq!(
        elko.report(json!({}), json!({"localTemp": 2150})),
        json!({"air_temp": 21.5, "local_temperature": 21.5})
    );
    // floor sensor: the floor temperature, the last one known when only the air is reported
    let floor = json!({"sensor": "floor", "floor_temp": 24.5});
    assert_eq!(
        elko.report(floor.clone(), json!({"elkoExternalTemp": 2580})),
        json!({"floor_temp": 25.8, "local_temperature": 25.8})
    );
    assert_eq!(
        elko.report(floor, json!({"localTemp": 2150})),
        json!({"air_temp": 21.5, "local_temperature": 24.5})
    );
}

#[test]
fn power_is_the_load_while_heating() {
    let elko = Elko::new();
    assert_eq!(
        elko.report(json!({"load": 1000}), json!({"elkoRelayState": 1})),
        json!({"running_state": "heat", "power": 1000})
    );
    assert_eq!(
        elko.report(
            json!({"running_state": "heat"}),
            json!({"elkoLoad": 800, "elkoPowerStatus": 0})
        ),
        json!({"load": 800, "system_mode": "off", "power": 800})
    );
    assert_eq!(
        elko.report(
            json!({"load": 1000}),
            json!({"elkoRelayState": 0, "elkoCalibration": 15})
        ),
        json!({"running_state": "idle", "power": 0, "local_temperature_calibration": 2})
    );
}

#[test]
fn system_mode_and_calibration_write_elko_attributes() {
    let elko = Elko::new();
    let heat = elko.set("system_mode", json!("heat")).unwrap();
    let (cluster, (attribute, _, value), _) = write_of(&heat.actions[0]);
    assert_eq!(
        (cluster, attribute.as_str(), value),
        ("hvacThermostat", "elkoPowerStatus", &json!(1))
    );
    assert_eq!(heat.state, data(json!({"system_mode": "heat"})));
    let calibration = elko
        .set("local_temperature_calibration", json!(-1.5))
        .unwrap();
    let (_, (attribute, _, value), _) = write_of(&calibration.actions[0]);
    // Math.round(-15) after the float product
    assert_eq!(
        (attribute.as_str(), value.as_f64()),
        ("elkoCalibration", Some(-15.0))
    );
}

#[test]
fn display_text_is_validated_before_it_is_written() {
    let elko = Elko::new();
    let ok = elko.set("display_text", json!("Living room")).unwrap();
    let (_, (attribute, _, value), _) = write_of(&ok.actions[0]);
    assert_eq!(
        (attribute.as_str(), value),
        ("elkoDisplayText", &json!("Living room"))
    );
    assert_eq!(ok.state, data(json!({"display_text": "Living room"})));
    let long = elko
        .set("display_text", json!("Living room 123"))
        .unwrap_err()
        .to_string();
    assert!(long.contains("Length of text is greater than 14"), "{long}");
    let number = elko.set("display_text", json!(5)).unwrap_err().to_string();
    assert!(
        number.contains("Value is not a string, got number (5)"),
        "{number}"
    );
}

/// `reporting: {min: 0, max: "1_HOUR", change: null}`: herdsman sends (and records) a null
/// reportable change.
#[test]
fn a_null_reportable_change_is_kept() {
    let elko = Elko::new();
    let regulator_mode = flat_configure(&elko.def).into_iter().find_map(|a| match a {
        Action::Zcl(ZclAction::ConfigureReporting {
            attribute,
            max,
            change,
            ..
        }) if attribute == "elkoRegulatorMode" => Some((max, change)),
        _ => None,
    });
    assert_eq!(regulator_mode, Some((3600, Json::Null)));
}
