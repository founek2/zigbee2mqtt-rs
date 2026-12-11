//! Sinopé's local converters (devices/sinop/base/local.rhai): expected values from
//! herdsman-converters 26.125.0, run in node on the same messages.

use serde_json::json;

use super::*;

fn set(
    reg: &Registry,
    def: &Definition,
    dev: &DeviceRecord,
    key: &str,
    value: Json,
) -> anyhow::Result<SetResult> {
    set_with(reg, def, dev, json!({}), json!({ key: value }), key)
}

/// The written attribute and value, and the published state.
fn written(r: &SetResult) -> (String, Json, Json) {
    let (_, (attribute, _, value), _) = write_of(&r.actions[0]);
    (
        attribute.clone(),
        value.clone(),
        Json::Object(r.state.clone()),
    )
}

#[test]
fn thermostat_attributes_and_backlight_of_the_g2() {
    let reg = registry();
    let dev = device("TH1123ZB");
    let def = def_of(&reg, &dev, "TH1123ZB");
    let report = json!({"localTemp": 2150, "sinopeOccupancy": 1, "sinopeBacklight": 1, "pIHeatingDemand": 25,
                        "systemMode": 4, "occupiedHeatingSetpoint": 2050, "sinopeMainCycleOutput": 900});
    assert_eq!(
        convert(
            &reg,
            &def,
            &dev,
            msg("hvacThermostat", "attributeReport", report)
        ),
        json!({"thermostat_occupancy": "occupied", "main_cycle_output": "15_min", "backlight_auto_dim": "sensing",
               "local_temperature": 21.5, "occupied_heating_setpoint": 20.5, "system_mode": "heat",
               "pi_heating_demand": 25, "running_state": "heat"})
    );
    let r = set(&reg, &def, &dev, "backlight_auto_dim", json!("sensing")).unwrap();
    assert_eq!(
        written(&r),
        (
            "sinopeBacklight".into(),
            json!(1),
            json!({"backlight_auto_dim": "sensing"})
        )
    );
    let r = set(&reg, &def, &dev, "thermostat_occupancy", json!("occupied")).unwrap();
    assert_eq!(
        written(&r),
        (
            "sinopeOccupancy".into(),
            json!(1),
            json!({"thermostat_occupancy": "occupied"})
        )
    );
    let err = set(&reg, &def, &dev, "main_cycle_output", json!("bogus")).unwrap_err();
    assert!(
        err.to_string()
            .contains("Key 'bogus' not found in: [15_sec, 5_min, 10_min, 15_min, 20_min, 30_min]"),
        "{err}"
    );

    // sinopeAlternateBacklightAutoDim: 1 is "off", "sensing" is 2
    let dev = device("TH1124ZB-G2");
    let def = def_of(&reg, &dev, "TH1124ZB-G2");
    let report = json!({"sinopeBacklight": 1, "pIHeatingDemand": 5});
    assert_eq!(
        convert(
            &reg,
            &def,
            &dev,
            msg("hvacThermostat", "attributeReport", report)
        ),
        json!({"backlight_auto_dim": "off", "pi_heating_demand": 5, "running_state": "idle"})
    );
    let r = set(&reg, &def, &dev, "backlight_auto_dim", json!("sensing")).unwrap();
    assert_eq!(written(&r).1, json!(2));
}

#[test]
fn display_settings_and_time() {
    let reg = registry();
    let dev = device("TH1123ZB");
    let def = def_of(&reg, &dev, "TH1123ZB");
    let r = set(
        &reg,
        &def,
        &dev,
        "thermostat_outdoor_temperature",
        json!("21.5"),
    )
    .unwrap();
    assert_eq!(
        written(&r),
        (
            "outdoorTempToDisplay".into(),
            json!(2150),
            json!({"thermostat_outdoor_temperature": 21.5})
        )
    );
    let r = set(&reg, &def, &dev, "enable_outdoor_temperature", json!("OFF")).unwrap();
    assert_eq!(
        written(&r),
        (
            "outdoorTempToDisplayTimeout".into(),
            json!(12),
            json!({"enable_outdoor_temperature": "OFF"})
        )
    );
    // out of range: no write, nothing published
    let r = set(&reg, &def, &dev, "outdoor_temperature_timeout", json!(10)).unwrap();
    assert!(r.actions.is_empty() && r.state.is_empty(), "{r:?}");
    let r = set(&reg, &def, &dev, "eco_mode", json!(null)).unwrap();
    assert_eq!(
        written(&r),
        ("ecoMode".into(), json!(-128), json!({"eco_mode": -12.8}))
    );
    let r = set(&reg, &def, &dev, "eco_mode", json!(2.5)).unwrap();
    assert_eq!(
        written(&r),
        ("ecoMode".into(), json!(25), json!({"eco_mode": 2.5}))
    );
    let r = set(&reg, &def, &dev, "thermostat_time", json!(1000)).unwrap();
    assert_eq!(
        written(&r),
        ("currentTimeToDisplay".into(), json!(1000), json!({}))
    );
    // "": the local time when the write is sent
    let r = set(&reg, &def, &dev, "thermostat_time", json!("")).unwrap();
    let Action::WriteLocalTime(write) = &r.actions[0] else {
        panic!("not the local time: {:?}", r.actions);
    };
    assert_eq!(write_of(write).0, "manuSpecificSinope");
    assert_eq!(write_of(write).1.0, "currentTimeToDisplay");
}

#[test]
fn manufacturer_cluster_reports() {
    let reg = registry();
    let dev = device("TH1400ZB");
    let def = def_of(&reg, &dev, "TH1400ZB");
    let report = json!({"outdoorTempToDisplayTimeout": 12, "ambiantMaxHeatSetpointLimit": -32768,
                        "floorMinHeatSetpointLimit": 550, "auxConnectedLoad": 65535, "pumpProtection": 255,
                        "ecoMode": -128, "floorTemperature": 2345, "timeFormatToDisplay": 1});
    assert_eq!(
        convert(
            &reg,
            &def,
            &dev,
            msg("manuSpecificSinope", "attributeReport", report)
        ),
        json!({"outdoor_temperature_timeout": 12, "enable_outdoor_temperature": "OFF",
               "ambiant_max_heat_setpoint": "off", "floor_min_heat_setpoint": 5.5, "floor_temperature": 23.45,
               "time_format": "12h", "aux_connected_load": "disabled", "pump_protection": "OFF", "eco_mode": -12.8})
    );
    // TH1400ZB reads the floor and room temperatures after each local temperature
    let dev_arc = Arc::new(dev.test_copy());
    let meta = Meta::new(&def, &dev_arc, reg.store(), &EMPTY, &EMPTY);
    let local = msg(
        "hvacThermostat",
        "attributeReport",
        json!({"localTemp": 2000}),
    );
    let reads = format!("{:?}", reg.respond(&def, &local, &meta));
    assert!(
        reads.contains("floorTemperature") && reads.contains("roomTemperature"),
        "{reads}"
    );

    let dev = device("SW2500ZB");
    let def = def_of(&reg, &dev, "SW2500ZB");
    let report = json!({"actionReport": 18, "ledIntensityOn": 50});
    assert_eq!(
        convert(
            &reg,
            &def,
            &dev,
            msg("manuSpecificSinope", "attributeReport", report)
        ),
        json!({"led_intensity_on": 50, "action": "down_single"})
    );
    let dev = device("RM3500ZB");
    let def = def_of(&reg, &dev, "RM3500ZB");
    let zone = msg("ssIasZone", "attributeReport", json!({"zoneStatus": 5}));
    assert_eq!(
        convert(&reg, &def, &dev, zone),
        json!({"water_leak": true, "tamper": true})
    );
    let dev = device("LM4110-ZB");
    let def = def_of(&reg, &dev, "LM4110ZB");
    for (value, level) in [(50, json!(80)), (200, json!(31.28)), (-1, json!(0))] {
        let report = msg(
            "genAnalogInput",
            "attributeReport",
            json!({"presentValue": value}),
        );
        assert_eq!(convert(&reg, &def, &dev, report)["tank_level"], level);
    }
}

#[test]
fn floor_limits_and_names() {
    let reg = registry();
    let dev = device("TH1400ZB");
    let def = def_of(&reg, &dev, "TH1400ZB");
    let r = set(&reg, &def, &dev, "floor_control_mode", json!("Floor")).unwrap();
    assert_eq!(
        written(&r),
        (
            "floorControlMode".into(),
            json!(2),
            json!({"floor_control_mode": "floor"})
        )
    );
    let r = set(&reg, &def, &dev, "ambiant_max_heat_setpoint", json!("off")).unwrap();
    assert_eq!(
        written(&r),
        (
            "ambiantMaxHeatSetpointLimit".into(),
            json!(-32768),
            json!({"ambiant_max_heat_setpoint": "off"})
        )
    );
    let r = set(&reg, &def, &dev, "ambiant_max_heat_setpoint", json!(40)).unwrap();
    assert!(r.actions.is_empty() && r.state.is_empty(), "{r:?}");
    let r = set(&reg, &def, &dev, "floor_min_heat_setpoint", json!("12")).unwrap();
    assert_eq!(
        written(&r),
        (
            "floorMinHeatSetpointLimit".into(),
            json!(1200),
            json!({"floor_min_heat_setpoint": "12"})
        )
    );
    let r = set(&reg, &def, &dev, "pump_protection", json!("off")).unwrap();
    assert_eq!(
        written(&r),
        (
            "pumpProtection".into(),
            json!(255),
            json!({"pump_protection": "off"})
        )
    );
    let r = set(&reg, &def, &dev, "aux_cycle_output", json!("off")).unwrap();
    assert_eq!(
        written(&r),
        (
            "sinopeAuxCycleOutput".into(),
            json!(65535),
            json!({"aux_cycle_output": "off"})
        )
    );
}

#[test]
fn dimmer_settings() {
    let reg = registry();
    let dev = device("DM2500ZB");
    let def = def_of(&reg, &dev, "DM2500ZB");
    // herdsman publishes it as minimumBrightness
    let r = set(&reg, &def, &dev, "minimum_brightness", json!(500)).unwrap();
    assert_eq!(
        written(&r),
        (
            "minimumBrightness".into(),
            json!(500),
            json!({"minimumBrightness": 500})
        )
    );
    let r = set(
        &reg,
        &def,
        &dev,
        "led_color_on",
        json!({"r": 255, "g": 0, "b": 10}),
    )
    .unwrap();
    assert_eq!(
        written(&r),
        ("ledColorOn".into(), json!(655_615), json!({}))
    );
    let r = set(&reg, &def, &dev, "led_intensity_on", json!(150)).unwrap();
    assert!(r.actions.is_empty(), "{r:?}");
    assert_eq!(Json::Object(r.state), json!({"led_intensity_on": 150}));
}

#[test]
fn ouellet_load_and_mini_split() {
    let reg = registry();
    let dev = cached(
        device("OTH3600-GA-ZB"),
        "haElectricalMeasurement",
        json!({"rmsVoltage": 240, "rmsCurrent": 750}),
    );
    let mut dev = dev;
    dev.endpoint_mut(1).cache_attributes(
        "hvacThermostat",
        json!({"pIHeatingDemand": 30}).as_object().unwrap(),
    );
    let def = def_of(&reg, &dev, "OTH3600-GA-ZB");
    let current = msg(
        "haElectricalMeasurement",
        "attributeReport",
        json!({"rmsCurrent": 812}),
    );
    let out = convert(&reg, &def, &dev, current);
    assert_eq!(
        (&out["voltage"], &out["current"], &out["power"]),
        (&json!(240), &json!(8.12), &json!(1949))
    );
    let demand = msg(
        "hvacThermostat",
        "attributeReport",
        json!({"pIHeatingDemand": 0}),
    );
    let out = convert(&reg, &def, &dev, demand);
    assert_eq!(
        (&out["running_state"], &out["current"], &out["power"]),
        (&json!("idle"), &json!(0), &json!(0))
    );

    let dev = device("HP6000ZB-GE");
    let def = def_of(&reg, &dev, "HP6000ZB");
    let report = json!({"localTemp": 2156, "systemMode": 3, "occupiedHeatingSetpoint": 0, "occupiedCoolingSetpoint": 2249});
    assert_eq!(
        convert(
            &reg,
            &def,
            &dev,
            msg("hvacThermostat", "attributeReport", report)
        ),
        json!({"local_temperature": 21.6, "system_mode": "cool", "occupied_heating_setpoint": 22.5})
    );
    let report = json!({"610": 1, "613": 0, "currentSetpoint": 2100});
    assert_eq!(
        convert(
            &reg,
            &def,
            &dev,
            msg("manuSpecificSinope", "attributeReport", report)
        ),
        json!({"swing_mode": "ON", "display_led": "OFF", "occupied_heating_setpoint": 21})
    );
    let r = set(&reg, &def, &dev, "swing_mode", json!("ON")).unwrap();
    let (_, (attribute, data_type, value), code) = write_of(&r.actions[0]);
    assert_eq!(
        (attribute.as_str(), *data_type, value, code),
        ("610", Some(0x30), &json!(1), Some(0x119c))
    );
}
