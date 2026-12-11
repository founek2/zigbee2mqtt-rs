//! Tuya datapoint value converters of thermostats and meters that send or decode their own
//! shape: `TV02SystemMode`, `TV02FrostProtection`, `thermostatHolidayStartStop`,
//! `phaseVariant5` (lib/tuya.ts `valueConverter`).

use serde_json::json;

use super::*;

const SCRIPT: &str = r#"
    device(#{
        fingerprint: [#{ model_id: "TS0601", manufacturer_name: "_TZE200_values" }],
        model: "VALUES1", vendor: "Acme", description: "Test",
        extend: [
            tuya::base(),
            tuya::datapoints([
                [10, (), "TV02FrostProtection"],
                [10, "frost_protection", "TV02FrostProtection"],
                [46, "holiday_start_stop", "thermostatHolidayStartStop"],
                [6, (), "phaseVariant5"],
                [107, (), "TV02SystemMode"],
                [107, "system_mode", "TV02SystemMode"],
                [107, "heating_stop", "TV02SystemMode"],
            ]),
        ],
    });
"#;

fn load(name: &str) -> (Registry, Arc<Definition>, DeviceRecord) {
    let dir = scripts_dir(name, &[("acme/values1.rhai", SCRIPT)]);
    let reg = Registry::load_dir(&dir).unwrap();
    let dev = tuya_device("TS0601", "_TZE200_values");
    let def = reg.find_device(&dev).expect("definition");
    (reg, def, dev)
}

fn set_frames(
    reg: &Registry,
    def: &Definition,
    dev: &DeviceRecord,
    message: Json,
    key: &str,
) -> (Vec<Vec<u8>>, Payload) {
    let r = set_with(reg, def, dev, json!({}), message, key).unwrap();
    (frames(&r.actions), r.state)
}

/// `TV02SystemMode` / `TV02FrostProtection.from`: `false` is heating / `OFF`, published keyless.
#[test]
fn tv02_from() {
    let (reg, def, dev) = load("tuya-tv02-from");
    let dps = json!([
        {"dp": 107, "datatype": 1, "data": [0]},
        {"dp": 10, "datatype": 1, "data": [1]},
    ]);
    assert_eq!(
        convert(&reg, &def, &dev, report(dps)),
        json!({"system_mode": "heat", "heating_stop": "OFF", "frost_protection": "ON"})
    );
}

/// `TV02SystemMode.to`: off / `ON` sends datapoint 107 `true`, anything else the preset `manual`
/// (datapoint 2, enum 1); `system_mode` of the message decides even for the key `heating_stop`,
/// and each key of the message sends (`tuya.tz.datapoints` loops over the message).
#[test]
fn tv02_system_mode_to() {
    let (reg, def, dev) = load("tuya-tv02-mode");
    let stop = vec![107, 1, 0, 1, 1];
    let manual = vec![2, 4, 0, 1, 1];
    let (sent, state) = set_frames(
        &reg,
        &def,
        &dev,
        json!({"system_mode": "off"}),
        "system_mode",
    );
    assert_eq!(sent, std::slice::from_ref(&stop));
    assert_eq!(state, data(json!({"system_mode": "off"})));
    let (sent, _) = set_frames(
        &reg,
        &def,
        &dev,
        json!({"system_mode": "heat"}),
        "system_mode",
    );
    assert_eq!(sent, std::slice::from_ref(&manual));
    let (sent, _) = set_frames(
        &reg,
        &def,
        &dev,
        json!({"heating_stop": "ON"}),
        "heating_stop",
    );
    assert_eq!(sent, [stop]);
    let message = json!({"system_mode": "heat", "heating_stop": "ON"});
    let (sent, _) = set_frames(&reg, &def, &dev, message, "heating_stop");
    assert_eq!(sent, [manual.clone(), manual]);
}

/// `TV02FrostProtection.to`: `ON` sends datapoint 10 `true`, anything else the preset `manual`.
#[test]
fn tv02_frost_protection_to() {
    let (reg, def, dev) = load("tuya-tv02-frost");
    let (sent, state) = set_frames(
        &reg,
        &def,
        &dev,
        json!({"frost_protection": "ON"}),
        "frost_protection",
    );
    assert_eq!(sent, [vec![10, 1, 0, 1, 1]]);
    assert_eq!(state, data(json!({"frost_protection": "ON"})));
    let (sent, _) = set_frames(
        &reg,
        &def,
        &dev,
        json!({"frost_protection": "OFF"}),
        "frost_protection",
    );
    assert_eq!(sent, [vec![2, 4, 0, 1, 1]]);
}

/// `thermostatHolidayStartStop`, with the example of TV02-Zigbee's expose description.
#[test]
fn holiday_start_stop() {
    let (reg, def, dev) = load("tuya-holiday");
    let digits = "202210011630202210211810";
    let dp = json!([{"dp": 46, "datatype": 3, "data": digits.as_bytes()}]);
    assert_eq!(
        convert(&reg, &def, &dev, report(dp)),
        json!({"holiday_start_stop": "2022/10/01 16:30 | 2022/10/21 18:10"})
    );
    let message = json!({"holiday_start_stop": "2022/10/01 16:30 | 2022/10/21 18:10"});
    let (sent, _) = set_frames(&reg, &def, &dev, message, "holiday_start_stop");
    let mut expected = vec![46, 3, 0, 24];
    expected.extend_from_slice(digits.as_bytes());
    assert_eq!(sent, [expected]);
    // `v.match(/\d+/g)` is `null` without digits
    let message = data(json!({"holiday_start_stop": "none"}));
    let err = set_with(
        &reg,
        &def,
        &dev,
        json!({}),
        Json::Object(message),
        "holiday_start_stop",
    )
    .unwrap_err();
    assert!(
        err.to_string().contains("Cannot read properties of null"),
        "{err}"
    );
}

/// `phaseVariant5`: voltage at bytes 2..4, current at 5..7, power at 8..10.
#[test]
fn phase_variant5() {
    let (reg, def, dev) = load("tuya-phase5");
    let dp =
        json!([{"dp": 6, "datatype": 0, "data": [0, 0, 0x08, 0xfc, 0, 0x03, 0xe8, 0, 0x01, 0x2c]}]);
    assert_eq!(
        convert(&reg, &def, &dev, report(dp)),
        json!({"voltage": 230, "current": 1, "power": 300})
    );
}
