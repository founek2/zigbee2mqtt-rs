//! Tuya devices with herdsman's local converters (`fzLocal` / `tzLocal` of `src/devices/tuya.ts`):
//! the ones shared by several devices are in the base module `devices/tuya/base/local.rhai`
//! (`local::fz_ts0201_battery()`, ..), the others script closures of the device; some call a
//! native converter (`fz::humidity().convert(msg, meta)`, `tz::..().convert_set(..)`).

use serde_json::{Value as Json, json};

use super::*;

fn find(reg: &Registry, dev: &DeviceRecord, model: &str) -> Arc<Definition> {
    let def = reg.find_device(dev).expect("definition");
    assert_eq!(def.model, model);
    def
}

fn write_of(a: &Action) -> (&str, &(String, Option<u8>, Json)) {
    match a {
        Action::Zcl(ZclAction::Write {
            cluster,
            attributes,
            ..
        }) => (cluster.as_str(), &attributes[0]),
        other => panic!("not a write: {other:?}"),
    }
}

/// `fzLocal.TS0201_battery`: a 200 % report below 3 V is dropped, except for SEDEA eTH730.
#[test]
fn ts0201_battery_drops_bogus_reports() {
    let reg = registry();
    let report = || {
        msg(
            "genPowerCfg",
            "attributeReport",
            json!({"batteryPercentageRemaining": 200, "batteryVoltage": 29}),
        )
    };
    let dev = device("TS0201");
    let def = find(&reg, &dev, "TS0201");
    assert_eq!(convert(&reg, &def, &dev, report()), json!({}));
    let ok = msg(
        "genPowerCfg",
        "attributeReport",
        json!({"batteryPercentageRemaining": 200, "batteryVoltage": 30}),
    );
    assert_eq!(
        convert(&reg, &def, &dev, ok),
        json!({"battery": 100, "voltage": 3000})
    );

    // SEDEA eTH730, a white label of TS0201
    let dev = tuya_device("TS0201", "_TZ3000_lqmvrwa2");
    let def = find(&reg, &dev, "eTH730");
    assert_eq!(
        convert(&reg, &def, &dev, report()),
        json!({"battery": 100, "voltage": 2900})
    );
}

/// `fzLocal.TS0201_humidity`: five manufacturers report a tenth of the ZCL unit; the script
/// scales `msg.data` and hands it to the native `fz.humidity`.
#[test]
fn ts0201_humidity_scaled_for_some_manufacturers() {
    let reg = registry();
    let report = || {
        msg(
            "msRelativeHumidity",
            "attributeReport",
            json!({"measuredValue": 456}),
        )
    };
    let dev = tuya_device("TS0201", "_TZ3000_ywagc4rj");
    let def = find(&reg, &dev, "TS0201");
    assert_eq!(
        convert(&reg, &def, &dev, report()),
        json!({"humidity": 45.6})
    );
    let dev = device("TS0201");
    let def = find(&reg, &dev, "TS0201");
    assert_eq!(
        convert(&reg, &def, &dev, report()),
        json!({"humidity": 4.56})
    );
}

/// KCTW1Z: humidity in tenths (dropped above 100 %) and the display unit, attribute 0xE00B of
/// `manuSpecificTuya2`.
#[test]
fn kctw1z_humidity_and_temperature_unit() {
    let reg = registry();
    let dev = tuya_device("TS0201", "_TZ3000_itnrsufe");
    let def = find(&reg, &dev, "KCTW1Z");
    let humidity = |v: u32| {
        msg(
            "msRelativeHumidity",
            "attributeReport",
            json!({"measuredValue": v}),
        )
    };
    assert_eq!(
        convert(&reg, &def, &dev, humidity(456)),
        json!({"humidity": 45.6})
    );
    assert_eq!(convert(&reg, &def, &dev, humidity(1001)), json!({}));
    let unit = msg("manuSpecificTuya2", "attributeReport", json!({"57355": 1}));
    assert_eq!(
        convert(&reg, &def, &dev, unit),
        json!({"temperature_unit": "fahrenheit"})
    );

    let set = |value: Json| {
        set_with(
            &reg,
            &def,
            &dev,
            json!({}),
            json!({"temperature_unit": value}),
            "temperature_unit",
        )
    };
    let r = set(json!("fahrenheit")).unwrap();
    assert_eq!(
        write_of(&r.actions[0]),
        ("manuSpecificTuya2", &("57355".into(), Some(0x30), json!(1)))
    );
    assert!(r.state.is_empty());
    let err = set(json!(1)).unwrap_err().to_string();
    assert!(
        err.contains("'temperature_unit' is not a string, got number (1)"),
        "{err}"
    );
}

/// LCZ030: alarm thresholds passed through, alarm states looked up, thresholds written by id as
/// int16.
#[test]
fn lcz030_alarms() {
    let reg = registry();
    let dev = tuya_device("TS0201", "_TZ3000_qaaysllp");
    let def = find(&reg, &dev, "LCZ030");
    let report = msg(
        "manuSpecificTuya2",
        "attributeReport",
        json!({"alarmTemperatureMax": 30, "alarmHumidityMin": 20, "alarmHumidity": 1, "alarmTemperature": 5}),
    );
    assert_eq!(
        convert(&reg, &def, &dev, report),
        json!({"alarm_temperature_max": 30, "alarm_humidity_min": 20, "alarm_humidity": "over_humidity"})
    );
    let r = set_with(
        &reg,
        &def,
        &dev,
        json!({}),
        json!({"alarm_temperature_min": -5}),
        "alarm_temperature_min",
    )
    .unwrap();
    assert_eq!(
        write_of(&r.actions[0]),
        (
            "manuSpecificTuya2",
            &("53259".into(), Some(0x29), json!(-5))
        )
    );
    assert!(r.state.is_empty());
}

/// M3TYW-2.0-13: the position inverted with `cover_position_percent_fix`, then the native
/// `legacy.toZigbee.tuya_cover_control` (datapoint 2).
#[test]
fn m3tyw_position_percent_fix() {
    let reg = registry();
    let dev = tuya_device("TS0601", "_TZE204_xu4a5rhj");
    let def = find(&reg, &dev, "M3TYW-2.0-13");
    let set = |options: Json| {
        let (options, message) = (data(options), data(json!({"position": 30})));
        let dev = Arc::new(dev.test_copy());
        let meta = Meta::new(&def, &dev, reg.store(), &options, &EMPTY).for_set(&message);
        let index = reg.find_converter(&def, "position").expect("converter");
        reg.run_set(&def, index, "position", &json!(30), &meta)
            .unwrap()
    };
    let r = set(json!({}));
    assert_eq!(frames(&r.actions), [vec![2, 2, 0, 4, 0, 0, 0, 30]]);
    let r = set(json!({"cover_position_percent_fix": true}));
    assert_eq!(frames(&r.actions), [vec![2, 2, 0, 4, 0, 0, 0, 70]]);
}

/// TLSR82xx_2btn_remote: `on_<endpoint>` / `off_<endpoint>` from `onOff` reports.
#[test]
fn tlsr82xx_actions() {
    let reg = registry();
    let dev = DeviceRecord {
        manuf_name: Some("TELINK".into()),
        app_version: Some(0),
        ..device("TLSR82xx")
    };
    let mut dev = with_endpoints(
        dev,
        &[(1, &[0, 3, 1, 6], &[4, 5, 4096]), (2, &[0, 3, 6], &[])],
    );
    for id in [1, 2] {
        let ep = dev.endpoint_mut(id);
        (ep.prof_id, ep.dev_id) = (Some(260), Some(0));
    }
    let def = find(&reg, &dev, "TLSR82xx_2btn_remote");
    let report = cmd("genOnOff", "attributeReport", 2, 1, json!({"onOff": 1}));
    assert_eq!(convert(&reg, &def, &dev, report), json!({"action": "on_2"}));
    let report = cmd("genOnOff", "attributeReport", 1, 2, json!({"onOff": 0}));
    assert_eq!(
        convert(&reg, &def, &dev, report),
        json!({"action": "off_1"})
    );
}

/// TS0026: `scene_<id>` from genScenes recall commands and from cluster 65029 raw frames (the
/// last byte; the first for model `005f0c3b`).
#[test]
fn ts0026_scene_actions() {
    let reg = registry();
    let dev = device("TS0026");
    let def = find(&reg, &dev, "TS0026");
    let recall = cmd(
        "genScenes",
        "commandRecall",
        1,
        7,
        json!({"groupid": 0, "sceneid": 4}),
    );
    assert_eq!(
        convert(&reg, &def, &dev, recall.clone()),
        json!({"action": "scene_4"})
    );
    // a repeated transaction is dropped
    assert_eq!(convert(&reg, &def, &dev, recall), json!({}));

    let raw = ZclMessage {
        raw: vec![0x11, 3, 0xfd, 2, 5],
        ..msg("65029", "raw", json!({}))
    };
    assert_eq!(
        convert(&reg, &def, &dev, raw.clone()),
        json!({"action": "scene_5"})
    );
    let first = device("005f0c3b");
    assert_eq!(
        convert(&reg, &def, &first, raw),
        json!({"action": "scene_17"})
    );
    let report = msg("65029", "attributeReport", json!({"0": 3}));
    assert_eq!(
        convert(&reg, &def, &dev, report.clone()),
        json!({"action": "scene_undefined"})
    );
    assert_eq!(
        convert(&reg, &def, &first, report),
        json!({"action": "scene_3"})
    );
}

/// IH012-RT01 (`ZM35HQ_attr`): occupancy, sensitivity and keep time; writes by lookup.
#[test]
fn zm35hq_attributes() {
    let reg = registry();
    let dev = tuya_device("TS0202", "_TZ3000_mcxw5ehu");
    let def = find(&reg, &dev, "IH012-RT01");
    let report = msg(
        "ssIasZone",
        "attributeReport",
        json!({"zoneStatus": 1, "currentZoneSensitivityLevel": 2, "61441": 1}),
    );
    assert_eq!(
        convert(&reg, &def, &dev, report),
        json!({
            "occupancy": true, "tamper": false, "battery_low": false,
            "sensitivity": "high", "keep_time": 60,
        })
    );
    let set = |key: &str, value: Json| {
        set_with(&reg, &def, &dev, json!({}), json!({ key: value }), key).unwrap()
    };
    let r = set("sensitivity", json!("medium"));
    assert_eq!(
        write_of(&r.actions[0]),
        (
            "ssIasZone",
            &("currentZoneSensitivityLevel".into(), Some(0x20), json!(1))
        )
    );
    let r = set("keep_time", json!(120));
    assert_eq!(
        write_of(&r.actions[0]),
        ("ssIasZone", &("61441".into(), Some(0x20), json!(2)))
    );
    assert!(r.state.is_empty());
}

/// TS0004_fan_light_switch: the backlight mode of genOnOff `tuyaBacklightMode`.
#[test]
fn ts0004_backlight_mode() {
    let reg = registry();
    let dev = tuya_device("TS0004", "_TZ3000_ncb6mkx8");
    let def = find(&reg, &dev, "TS0004_fan_light_switch");
    let report = msg(
        "genOnOff",
        "attributeReport",
        json!({"tuyaBacklightMode": 2}),
    );
    assert_eq!(
        convert(&reg, &def, &dev, report),
        json!({"backlight_mode": "red_on_blue_off"})
    );
    let set = |value: &str| {
        set_with(
            &reg,
            &def,
            &dev,
            json!({}),
            json!({"backlight_mode": value}),
            "backlight_mode",
        )
    };
    let r = set("pink_when_on").unwrap();
    assert_eq!(
        write_of(&r.actions[0]),
        (
            "genOnOff",
            &("tuyaBacklightMode".into(), Some(0x30), json!(1))
        )
    );
    assert_eq!(
        Json::Object(r.state),
        json!({"backlight_mode": "pink_when_on"})
    );
    let err = set("blue").unwrap_err().to_string();
    assert!(
        err.contains(
            "Key 'blue' not found in: [red_when_on, pink_when_on, red_on_blue_off, pink_on_blue_off]"
        ),
        "{err}"
    );
}
