//! Generic legacy `fz.*` / `tz.*` converters (`fz.co2`, `fz.soil_moisture`, `tz.identify`, ..),
//! through definitions that use them.

use serde_json::{Value as Json, json};

use super::*;

fn set_options(
    reg: &Registry,
    def: &Definition,
    dev: &DeviceRecord,
    options: Json,
    message: Json,
    key: &str,
) -> anyhow::Result<SetResult> {
    let (options, message) = (data(options), data(message));
    let dev = Arc::new(dev.test_copy());
    let meta = Meta::new(def, &dev, reg.store(), &options, &EMPTY).for_set(&message);
    let index = reg.find_converter(def, key).expect("converter");
    Ok(reg.run_set(def, index, key, &message[key], &meta)?)
}

/// `fz.co2` (`Math.floor(v * 1000000)`), `fz.soil_moisture` (`v / 100`),
/// `fz.occupancy_timeout`, `fz.hw_version`.
#[test]
fn measurement_converters() {
    let reg = registry();
    let dev = device("HS3AQ-EFA-3.0");
    let def = def_of(&reg, &dev, "HS3AQ");
    let p = convert(
        &reg,
        &def,
        &dev,
        msg(
            "msCO2",
            "attributeReport",
            json!({"measuredValue": 0.000412}),
        ),
    );
    assert_eq!(p["co2"], json!(412));

    let dev = device("DIYRuZ_Flower");
    let def = def_of(&reg, &dev, "DIYRuZ_Flower");
    let p = convert(
        &reg,
        &def,
        &dev,
        msg(
            "msSoilMoisture",
            "attributeReport",
            json!({"measuredValue": 4567}),
        ),
    );
    assert_eq!(p["soil_moisture"], json!(45.67));

    let dev = device("PIR323-PTH");
    let def = def_of(&reg, &dev, "PIR323-PTH");
    let p = convert(
        &reg,
        &def,
        &dev,
        msg(
            "msOccupancySensing",
            "readResponse",
            json!({"pirOToUDelay": 30}),
        ),
    );
    assert_eq!(p["occupancy_timeout"], json!(30));

    let dev = device("Meter Reader");
    let def = def_of(&reg, &dev, "HSE2905E");
    let p = convert(
        &reg,
        &def,
        &dev,
        msg("genBasic", "readResponse", json!({"hwVersion": 3})),
    );
    assert_eq!(p["hw_version"], json!(3));
}

/// `fz.command_on_state` / `fz.command_off_state`: the command is the state.
#[test]
fn command_state() {
    let reg = registry();
    let dev = device("43095");
    let def = def_of(&reg, &dev, "43095");
    let on = convert(&reg, &def, &dev, msg("genOnOff", "commandOn", json!({})));
    let off = convert(&reg, &def, &dev, msg("genOnOff", "commandOff", json!({})));
    assert_eq!((&on["state"], &off["state"]), (&json!("ON"), &json!("OFF")));
}

/// `fz.curtain_position_analog_output`: rounded to 2 decimals, `100 - position` (as JavaScript
/// computes it) with `invert_cover`.
#[test]
fn curtain_position_analog_output() {
    let reg = registry();
    let dev = device("093199ff04984948b4c78167c8e7f47e");
    let def = def_of(&reg, &dev, "W40CZ");
    let report = || {
        msg(
            "genAnalogOutput",
            "attributeReport",
            json!({"presentValue": 30.456}),
        )
    };
    assert_eq!(
        convert(&reg, &def, &dev, report())["position"],
        json!(30.46)
    );
    let p = convert_with(&reg, &def, &dev, json!({"invert_cover": true}), report());
    assert_eq!(p["position"], json!(69.53999999999999));
}

/// `fz.on_off_force_multiendpoint`: `state_<endpoint name>` (the definition names its endpoints),
/// with the action for `state_action`.
#[test]
fn on_off_force_multiendpoint() {
    let reg = registry();
    let dev = tuya_device("TS011F", "_TZ3000_c7nc9w3c");
    let def = def_of(&reg, &dev, "WP30-EU");
    let report = || msg("genOnOff", "attributeReport", json!({"onOff": 1}));
    assert_eq!(convert(&reg, &def, &dev, report())["state_l1"], json!("ON"));
    let p = convert_with(&reg, &def, &dev, json!({"state_action": true}), report());
    assert_eq!(
        (&p["state_l1"], &p["action"]),
        (&json!("ON"), &json!("on_l1"))
    );
}

/// `tz.identify`: `value ?? identify_timeout ?? 3` seconds.
#[test]
fn identify_time() {
    let reg = registry();
    let dev = device("HC-IWSWI-1");
    let def = def_of(&reg, &dev, "HC-IWSWI-1");
    for (options, value, seconds) in [
        (json!({}), json!(5), 5u16),
        (json!({"identify_timeout": 10}), json!(null), 10),
        (json!({}), json!(null), 3),
    ] {
        let r = set_options(
            &reg,
            &def,
            &dev,
            options,
            json!({"identify": value}),
            "identify",
        )
        .unwrap();
        assert_eq!(
            command_of(&r.actions[0]),
            ("genIdentify", 0, &seconds.to_le_bytes()[..])
        );
        assert!(r.state.is_empty());
    }
}

/// `tz.squawk`: state, strobe (bit 4) and level (bits 6-7, `very_high` by default).
#[test]
fn squawk() {
    let reg = registry();
    let dev = device("AV2010/29A");
    let def = def_of(&reg, &dev, "AV2010/29A");
    for (value, info) in [
        (
            json!({"state": "system_is_armed", "level": "low", "strobe": true}),
            0x10u8,
        ),
        (json!({"state": "system_is_disarmed"}), 0xc1),
    ] {
        let r = set_with(
            &reg,
            &def,
            &dev,
            json!({}),
            json!({"squawk": value}),
            "squawk",
        )
        .unwrap();
        assert_eq!(command_of(&r.actions[0]), ("ssIasWd", 1, &[info][..]));
    }
}

/// `tz.TYZB01_on_off`: on / off, then `onWithTimedOff` for `time_in_seconds`.
#[test]
fn tyzb01_on_off_timed() {
    let reg = registry();
    let dev = tuya_device("TS0003", "_TYZB01_ncutbjdi");
    let def = def_of(&reg, &dev, "QS-Zigbee-S05-LN");
    let r = set_with(
        &reg,
        &def,
        &dev,
        json!({}),
        json!({"state": "ON", "time_in_seconds": 10}),
        "state",
    )
    .unwrap();
    assert_eq!(r.actions.len(), 2);
    assert_eq!(command_of(&r.actions[0]), ("genOnOff", 1, &[][..]));
    // ctrlbits 0, ontime 0, offwaittime 10
    assert_eq!(
        command_of(&r.actions[1]),
        ("genOnOff", 0x42, &[0, 0, 0, 10, 0][..])
    );
    let r = set_with(
        &reg,
        &def,
        &dev,
        json!({}),
        json!({"state": "OFF", "time_in_seconds": 10}),
        "state",
    )
    .unwrap();
    assert_eq!(
        command_of(&r.actions[1]),
        ("genOnOff", 0x42, &[0, 10, 0, 0, 0][..])
    );
    let r = set_with(&reg, &def, &dev, json!({}), json!({"state": "ON"}), "state").unwrap();
    assert_eq!(r.actions.len(), 1);
    let err = set_with(
        &reg,
        &def,
        &dev,
        json!({}),
        json!({"state": "ON", "time_in_seconds": 1.5}),
        "state",
    )
    .unwrap_err();
    assert!(format!("{err:#}").contains("<0x0000, 0xFFFE>"), "{err:#}");
}

/// `tz.thermostat_ac_louver_position`: by name, `fully_closed` is 1.
#[test]
fn ac_louver_position() {
    let script = r#"
        device(#{
            zigbee_model: ["LOUVER1"], model: "LOUVER1", vendor: "Acme", description: "Test",
            to_zigbee: [tz::thermostat_ac_louver_position()],
            exposes: [e::enum_("ac_louver_position", access::ALL, ["fully_open", "fully_closed", "half_open"])],
        });
    "#;
    let dir = scripts_dir("ac-louver-position", &[("acme/louver1.rhai", script)]);
    let reg = Registry::load_dir(&dir).unwrap();
    let dev = device("LOUVER1");
    let def = def_of(&reg, &dev, "LOUVER1");
    for (name, value) in [("fully_closed", 1), ("fully_open", 2), ("half_open", 4)] {
        let message = json!({"ac_louver_position": name});
        let r = set_with(
            &reg,
            &def,
            &dev,
            json!({}),
            message.clone(),
            "ac_louver_position",
        )
        .unwrap();
        let (cluster, (attribute, _, written), _) = write_of(&r.actions[0]);
        assert_eq!(
            (cluster, attribute.as_str(), written),
            ("hvacThermostat", "acLouverPosition", &json!(value))
        );
        assert_eq!(Json::Object(r.state), message);
    }
    let _ = std::fs::remove_dir_all(dir);
}
