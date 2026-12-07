//! Modern extends local to herdsman-converters' vendor files (vsmart.ts, yandex.ts, gledopto.ts,
//! bacchus.ts, pushok.ts, lib/nodon.ts, ewelink.ts, heiman.ts, lifecontrol.ts, linxura.ts),
//! ported to vendor base modules or local extends. Expected values follow herdsman-converters
//! 26.125.0.

use serde_json::{Value as Json, json};

use super::*;

fn load(reg: &Registry, model_id: &str, model: &str) -> (DeviceRecord, Arc<Definition>) {
    let dev = device(model_id);
    let def = def_of(reg, &dev, model);
    (dev, def)
}

fn set(model_id: &str, model: &str, message: Json, key: &str) -> anyhow::Result<SetResult> {
    let reg = registry();
    let (dev, def) = load(&reg, model_id, model);
    set_with(&reg, &def, &dev, json!({}), message, key)
}

fn command(
    cluster: &str,
    command: u8,
    payload: &[u8],
    mfr: Option<u16>,
    no_response: bool,
) -> Action {
    Action::Zcl(ZclAction::Command(ZclCommand {
        endpoint: None,
        cluster: cluster.into(),
        command,
        payload: payload.to_vec(),
        manufacturer_code: mfr,
        disable_response: no_response,
    }))
}

fn write(cluster: &str, attribute: &str, ty: u8, value: Json) -> Action {
    Action::Zcl(ZclAction::Write {
        endpoint: None,
        cluster: cluster.into(),
        attributes: vec![(attribute.into(), Some(ty), value)],
        manufacturer_code: None,
        disable_response: false,
    })
}

fn read_mfr(cluster: &str, attrs: &[&str], mfr: u16) -> Action {
    Action::Zcl(ZclAction::Read {
        endpoint: None,
        cluster: cluster.into(),
        attributes: attrs.iter().map(ToString::to_string).collect(),
        manufacturer_code: Some(mfr),
    })
}

/// The message a script threw (the error also names the script position).
fn error_of(r: anyhow::Result<SetResult>) -> String {
    let e = format!("{:#}", r.expect_err("an error"));
    let start = e
        .find("Runtime error: ")
        .map_or(0, |i| i + "Runtime error: ".len());
    e[start..]
        .split(" @ ")
        .next()
        .unwrap_or_default()
        .to_string()
}

/// vsmart.ts mLocal: manufacturer specific LIST_UINT8 commands with disableDefaultResponse.
#[test]
fn vsmart_led_and_periods() {
    let m = ("HS-SWL100ZB-VNM", "HS-SW100ZB-VNM");
    let vsmart = |id, data: &[u8]| command("vsmartSwitchControl", id, data, Some(0x1379), true);

    let r = set(
        m.0,
        m.1,
        json!({"led_indicator_color_on": " #FF8000 "}),
        "led_indicator_color_on",
    )
    .unwrap();
    assert_eq!(r.actions, vec![vsmart(0xf3, &[255, 128, 0, 1])]);
    assert_eq!(
        Json::Object(r.state),
        json!({"led_indicator_color_on": "#ff8000"})
    );
    let r = set(
        m.0,
        m.1,
        json!({"led_indicator_color_off": "00ff0a"}),
        "led_indicator_color_off",
    )
    .unwrap();
    assert_eq!(r.actions, vec![vsmart(0xf3, &[0, 255, 10, 0])]);
    assert_eq!(
        error_of(set(
            m.0,
            m.1,
            json!({"led_indicator_color_on": "#12345"}),
            "led_indicator_color_on"
        )),
        "Invalid color format. Expected hex format: #RRGGBB (e.g., #ff0000)"
    );

    let r = set(
        m.0,
        m.1,
        json!({"vibration_intensity": 50}),
        "vibration_intensity",
    )
    .unwrap();
    assert_eq!(r.actions, vec![vsmart(0xf0, &[128])]);
    let r = set(
        m.0,
        m.1,
        json!({"evening_led_intensity": "10"}),
        "evening_led_intensity",
    )
    .unwrap();
    assert_eq!(r.actions, vec![vsmart(0xf2, &[26, 1, 0])]);
    assert_eq!(Json::Object(r.state), json!({"evening_led_intensity": 10}));
    assert_eq!(
        error_of(set(
            m.0,
            m.1,
            json!({"night_led_intensity": 101}),
            "night_led_intensity"
        )),
        "Invalid night LED intensity. Expected: 0-100%"
    );

    let periods =
        json!({"morning_start_hour": 6, "evening_start_hour": 18, "night_start_hour": 22});
    let r = set(m.0, m.1, json!({ "time_periods": periods }), "time_periods").unwrap();
    assert_eq!(r.actions, vec![vsmart(0xf5, &[24, 72, 88])]);
    assert_eq!(Json::Object(r.state), json!({ "time_periods": periods }));
    let bad = json!({"time_periods": {"morning_start_hour": 8, "evening_start_hour": 8, "night_start_hour": 22}});
    assert_eq!(
        error_of(set(m.0, m.1, bad, "time_periods")),
        "Morning period (8:00) must start before evening period (8:00)"
    );
    let missing = json!({"time_periods": {"morning_start_hour": 8, "evening_start_hour": 9}});
    assert_eq!(
        error_of(set(m.0, m.1, missing, "time_periods")),
        "Invalid night start hour. Expected: 0-23"
    );

    let levels = json!({"low_brightness_percent": 10, "medium_brightness_percent": 50, "high_brightness_percent": 90});
    let r = set(
        m.0,
        m.1,
        json!({ "led_brightness_levels": levels }),
        "led_brightness_levels",
    )
    .unwrap();
    let delayed = |ms, a| Action::Delayed {
        ms,
        action: Box::new(a),
    };
    assert_eq!(
        r.actions,
        vec![
            vsmart(0xf4, &[0, 230]),
            delayed(100, vsmart(0xf4, &[1, 128])),
            delayed(200, vsmart(0xf4, &[2, 26])),
        ]
    );
}

/// yandex.ts enumLookupWithSetCommand / binaryWithSetCommand: the custom command, then a read.
#[test]
fn yandex_set_commands() {
    let r = set(
        "YNDX-00530",
        "YNDX_00530",
        json!({"button_mode": "alternative"}),
        "button_mode",
    )
    .unwrap();
    assert_eq!(
        r.actions,
        vec![
            command("manuSpecificYandex", 0x08, &[1], Some(0x140a), false),
            read_mfr("manuSpecificYandex", &["buttonMode"], 0x140a),
        ]
    );
    assert_eq!(Json::Object(r.state), json!({"button_mode": "alternative"}));
    let r = set(
        "YNDX-00518",
        "YNDX-00518",
        json!({"window_detection": "ON"}),
        "window_detection",
    )
    .unwrap();
    assert_eq!(
        r.actions[0],
        command("manuSpecificYandex", 0x0a, &[1], Some(0x132f), false)
    );
    let r = set(
        "YNDX-00518",
        "YNDX-00518",
        json!({"calibrated": "OFF"}),
        "calibrated",
    )
    .unwrap();
    assert_eq!(
        r.actions[0],
        command("hvacThermostat", 0x00, &[0], Some(0x132f), false)
    );
}

/// gledoptoConfigureReadModelID: configure reads genBasic modelId.
#[test]
fn gledopto_configure_reads_model_id() {
    let reg = registry();
    let (_, def) = load(&reg, "GL-C-006P", "GL-C-006P");
    assert!(flat_configure(&def).contains(&native_read("genBasic", &["modelId"])));
}

/// bacchus.ts timeHHMM, energy and binaryWithOnOffCommand.
#[test]
fn bacchus_extends() {
    let reg = registry();
    let (dev, def) = load(&reg, "Presence_Sensor_v2", "Presence_Sensor_v2");
    let time = |tsn, data| {
        convert(
            &reg,
            &def,
            &dev,
            cmd("genTime", "readResponse", 1, tsn, data),
        )
    };
    assert_eq!(
        time(1, json!({"localTime": 3725})),
        json!({"local_time": "01:02"})
    );
    assert_eq!(
        time(2, json!({"dstStart": 86400 + 59})),
        json!({"min_time": "00:00"})
    );
    let r = set(
        "Presence_Sensor_v2",
        "Presence_Sensor_v2",
        json!({"min_time": "07:30"}),
        "min_time",
    )
    .unwrap();
    assert_eq!(
        r.actions,
        vec![write("genTime", "dstStart", 0x23, json!(27000))]
    );
    assert_eq!(Json::Object(r.state), json!({"min_time": "07:30"}));

    let station = tuya_device("Water_Station", "Bacchus");
    let def = def_of(&reg, &station, "Water_Station");
    let pump = |value: Json| {
        set_with(
            &reg,
            &def,
            &station,
            json!({}),
            json!({ "pump_1": value }),
            "pump_1",
        )
    };
    let r = pump(json!("ON")).unwrap();
    assert_eq!(
        r.actions,
        vec![
            command("genOnOff", 1, &[], None, false),
            native_read("genOnOff", &["onOff"])
        ]
    );
    assert_eq!(Json::Object(r.state), json!({"pump_1": "ON"}));
    assert_eq!(
        error_of(pump(json!("maybe"))),
        "'maybe' not allowed, choose between: toggle,off,on"
    );

    let (dev, def) = load(&reg, "Mercury_Counter", "Mercury_Counter");
    let meter = |tsn, data| {
        convert(
            &reg,
            &def,
            &dev,
            cmd("seMetering", "attributeReport", 1, tsn, data),
        )
    };
    assert_eq!(
        meter(1, json!({"currentTier1SummDelivered": 12345})),
        json!({"energy_t1": 123.45})
    );
    assert_eq!(
        meter(2, json!({"currentTier2SummDelivered": 0xffff_ffff_u32})),
        json!({"energy_t2": -0.01})
    );
}

/// pushokExtend.extendedTemperature and pulseCounter.
#[test]
fn pushok_extends() {
    let reg = registry();
    let (dev, def) = load(&reg, "POK014", "POK014");
    let m = msg(
        "msTemperatureMeasurement",
        "attributeReport",
        json!({"measuredValue": 2150, "61441": 3}),
    );
    assert_eq!(convert(&reg, &def, &dev, m), json!({"temperature": 21.8}));

    let (dev, def) = load(&reg, "POK021", "POK021");
    let m = msg(
        "genAnalogOutput",
        "readResponse",
        json!({"presentValue": 1.5, "applicationType": 42}),
    );
    assert_eq!(
        convert(&reg, &def, &dev, m),
        json!({"pulse_frequency": 1.5, "pulse_count": 42})
    );
    let meta = Meta::new(&def, &dev, reg.store(), &EMPTY, &EMPTY).for_set(&EMPTY);
    assert_eq!(
        reg.convert_get(&def, "pulse_count", &meta).unwrap(),
        vec![native_read("genAnalogOutput", &["applicationType"])]
    );
}

/// nodonPilotWire: mode reports through the lookup ("unknown" otherwise), setMode (0x00).
#[test]
fn nodon_pilot_wire() {
    let reg = registry();
    let (dev, def) = load(&reg, "SIN-4-FP-21", "SIN-4-FP-21");
    let report = |tsn, mode| {
        let m = cmd(
            "customClusterNodOnPilotWire",
            "attributeReport",
            1,
            tsn,
            json!({ "mode": mode }),
        );
        convert(&reg, &def, &dev, m)
    };
    assert_eq!(report(1, 2), json!({"pilot_wire_mode": "eco"}));
    assert_eq!(report(2, 9), json!({"pilot_wire_mode": "unknown"}));
    let r = set(
        "SIN-4-FP-21",
        "SIN-4-FP-21",
        json!({"pilot_wire_mode": "comfort_-1"}),
        "pilot_wire_mode",
    )
    .unwrap();
    assert_eq!(
        r.actions,
        vec![command("customClusterNodOnPilotWire", 0, &[4], None, false)]
    );
    assert!(
        flat_configure(&def).contains(&Action::Zcl(ZclAction::ConfigureReporting {
            endpoint: Some(1),
            cluster: "customClusterNodOnPilotWire".into(),
            attribute: "mode".into(),
            min: 1,
            max: 3600,
            change: json!(0),
        }))
    );
}

/// ewelinkExtend.countdown and sirenAlarm.
#[test]
fn ewelink_countdown_and_siren() {
    let m = ("CK-BL702-MSW-01(7010)", "CZV20");
    let r = set(m.0, m.1, json!({"countdown": 12.4}), "countdown").unwrap();
    assert_eq!(
        command_of(&r.actions[0]),
        ("genOnOff", 0x42, &[0u8, 120, 0, 0, 0][..])
    );
    assert_eq!(
        Json::Object(r.state),
        json!({"state": "ON", "countdown": 12})
    );
    let r = set(m.0, m.1, json!({"countdown": 7000}), "countdown").unwrap();
    assert_eq!(
        command_of(&r.actions[0]),
        ("genOnOff", 0x42, &[0u8, 0xfe, 0xff, 0, 0][..])
    );
    assert_eq!(
        Json::Object(r.state),
        json!({"state": "ON", "countdown": 6553})
    );
    let r = set(m.0, m.1, json!({"countdown": 0}), "countdown").unwrap();
    assert_eq!(command_of(&r.actions[0]), ("genOnOff", 0, &[][..]));
    assert_eq!(
        Json::Object(r.state),
        json!({"state": "OFF", "countdown": 0})
    );

    let r = set("NAS-AB03B3", "NAS-AB03B3", json!({"alarm": "ON"}), "alarm").unwrap();
    assert_eq!(command_of(&r.actions[0]), ("genOnOff", 1, &[][..]));
    assert_eq!(Json::Object(r.state), json!({"alarm": true}));
    let reg = registry();
    let (_, def) = load(&reg, "NAS-AB03B3", "NAS-AB03B3");
    assert!(
        def.configure
            .iter()
            .any(|a| matches!(a, Action::Try { .. }))
    );
}

/// HS2WD-E / HS2WD-EF: e.warning() with features removed and another `mode`.
#[test]
fn heiman_siren_warning_features() {
    let reg = registry();
    for (model, features) in [
        (
            "HS2WD-E",
            vec!["strobe", "strobe_duty_cycle", "duration", "mode"],
        ),
        (
            "HS2WD-EF",
            vec!["level", "strobe", "strobe_duty_cycle", "duration", "mode"],
        ),
    ] {
        let (dev, def) = load(
            &reg,
            if model == "HS2WD-E" {
                "WarningDevice"
            } else {
                "WarningDevice-EFA1-3.0"
            },
            model,
        );
        let exposes = serde_json::to_value(def.exposes_for(Some(&dev))).unwrap();
        let warning = exposes
            .as_array()
            .unwrap()
            .iter()
            .find(|e| e["name"] == "warning")
            .unwrap();
        assert_eq!(names(&warning["features"]), features, "{model}");
    }
}

/// lifecontrol.ts airQuality: all values in msTemperatureMeasurement; temperatures below -1000
/// are `-(v + 32767) * 5 / 3` (-512.78333.., rounded to the default temperature precision 2).
#[test]
fn lifecontrol_air_quality() {
    let reg = registry();
    let (dev, def) = load(&reg, "VOC_Sensor", "MCLH-08");
    let data = json!({"measuredValue": -2000, "minMeasuredValue": 4550, "maxMeasuredValue": 600, "tolerance": 120});
    assert_eq!(
        convert(
            &reg,
            &def,
            &dev,
            msg("msTemperatureMeasurement", "attributeReport", data)
        ),
        json!({"temperature": -512.78, "humidity": 45.5, "eco2": 600, "voc": 120})
    );
}

/// linxuraButton: 6 zone status values per button, offsets 0 / 2 / 4.
#[test]
fn linxura_button_actions() {
    let reg = registry();
    let dev = DeviceRecord {
        manuf_name: Some("Linxura".into()),
        ..device("Smart Controller")
    };
    let def = def_of(&reg, &dev, "SCHA-1-MO");
    let zone = |tsn, z: u32| {
        convert(
            &reg,
            &def,
            &dev,
            cmd(
                "ssIasZone",
                "commandStatusChangeNotification",
                1,
                tsn,
                json!({ "zonestatus": z }),
            ),
        )
    };
    assert_eq!(zone(1, 9), json!({"action": "button_2_double_click"}));
    assert_eq!(zone(2, 23), json!({"action": "button_4_hold"}));
    assert_eq!(zone(3, 8), json!({}));
    assert_eq!(zone(4, 24), json!({}));
}

/// PushOk POK001 (pushok.ts): the valve status is a genMultistateInput lookup, `inverted` a
/// genBinaryOutput presentValue.
#[test]
fn pushok_valve_status_and_inverted() {
    let reg = registry();
    let (dev, def) = load(&reg, "POK001", "POK001");
    let status = msg(
        "genMultistateInput",
        "attributeReport",
        json!({"presentValue": 3}),
    );
    assert_eq!(
        convert(&reg, &def, &dev, status),
        json!({"status": "STUCK"})
    );
    let r = set("POK001", "POK001", json!({"inverted": "ON"}), "inverted").expect("set");
    let expected = ZclAction::Write {
        endpoint: None,
        cluster: "genBinaryOutput".into(),
        attributes: vec![("presentValue".into(), None, json!(1))],
        manufacturer_code: None,
        disable_response: false,
    };
    assert_eq!(r.actions, [Action::Zcl(expected)]);
}
