//! Tuya value and name converters.

use serde_json::{Value as Json, json};

use super::*;

#[test]
fn tuya_value_converters_from_herdsman() {
    use crate::vendors::tuya::ValueConverter;
    let reg = registry();
    let def = reg.find(Some("TS011F"), Some("_TZ3000_2iiimqs9")).unwrap();
    let dev = tuya_device("TS011F", "_TZ3000_2iiimqs9");
    let empty = Payload::new();
    let dev = &Arc::new(dev.test_copy());
    let m = tuya_meta(&reg, &def, dev, &empty, None);
    let from = |name: &str, v: Json| {
        ValueConverter::named(name)
            .unwrap()
            .decode(&v, &m.meta)
            .unwrap()
            .value
            .unwrap()
    };
    // power: above 0x0fffffff -> (0x1999999c - v) * -1
    assert_eq!(from("power", json!(0x1999_9990u32)), json!(-12));
    assert_eq!(from("power", json!(1500)), json!(1500));
    // twosComplement8Bit: 250 -> -6
    assert_eq!(from("twosComplement8Bit", json!(250)), json!(-6));
    assert_eq!(from("twosComplement8BitScaled10x", json!(255)), json!(-0.1));
    assert_eq!(from("onOffNotStrict", json!(2)), json!("ON"));
    assert_eq!(from("plus1", json!(4)), json!(5));
    // phaseVariant3: 230.0 V, 1.234 A, 300 W
    assert_eq!(
        from(
            "phaseVariant3",
            json!([0x08, 0xfc, 0, 0x04, 0xd2, 0, 0x01, 0x2c])
        ),
        json!({"voltage": 230, "current": 1.234, "power": 300})
    );
    // generated lookup
    assert_eq!(from("switchMode", json!(1)), json!("scene"));
}

#[test]
fn tuya_name_converters() {
    use crate::vendors::tuya::ValueConverter;
    let reg = registry();
    let def = reg.find(Some("TS011F"), Some("_TZ3000_2iiimqs9")).unwrap();
    let dev = tuya_device("TS011F", "_TZ3000_2iiimqs9");
    let empty = Payload::new();
    let dev = &Arc::new(dev.test_copy());
    let m = tuya_meta(&reg, &def, dev, &empty, None);
    // utf16BEHexString: "Ab" <-> "00410062"
    let c = ValueConverter::named("utf16BEHexString").unwrap();
    assert_eq!(
        c.decode(&json!("00410062"), &m.meta)
            .unwrap()
            .value
            .unwrap(),
        json!("Ab")
    );
    assert!(
        matches!(c.encode(&json!(" Ab "), &m).unwrap(), Some(vendors::tuya::DpValue::Str(s)) if s == "00410062")
    );
    // M8Pro names: every UTF-8 byte as 4 hex digits; "ä" is c3 a4
    let c = ValueConverter::HexUtf8 { truncate: Some(2) };
    assert_eq!(
        c.decode(&json!("00c300a4"), &m.meta)
            .unwrap()
            .value
            .unwrap(),
        json!("ä")
    );
    assert!(
        matches!(c.encode(&json!("Light"), &m).unwrap(), Some(vendors::tuya::DpValue::Str(s)) if s == "004c0069")
    );
}

/// `valueConverterBasic.lookup(map, fallbackValue)`, `thermostatSystemModeAndPresetMap` and
/// `inverse` (tuya.ts).
#[test]
fn tuya_lookup_fallback_mode_map_and_inverse() {
    use crate::vendors::tuya::{LookupValue, ModeMap, ModeState, ValueConverter};
    let reg = registry();
    let def = reg.find(Some("TS011F"), Some("_TZ3000_2iiimqs9")).unwrap();
    let dev = tuya_device("TS011F", "_TZ3000_2iiimqs9");
    let empty = Payload::new();
    let dev = &Arc::new(dev.test_copy());
    let m = tuya_meta(&reg, &def, dev, &empty, None);
    let table = vec![("RGB".to_string(), LookupValue::Enum(0))];
    let lookup = |fallback| ValueConverter::Lookup {
        table: table.clone(),
        fallback,
    };
    assert_eq!(
        lookup(Some(json!("unknown")))
            .decode(&json!(7), &m.meta)
            .unwrap()
            .value
            .unwrap(),
        json!("unknown")
    );
    assert_eq!(
        lookup(None)
            .decode(&json!(7), &m.meta)
            .unwrap_err()
            .to_string(),
        "Value '7' is not allowed, expected one of 0"
    );

    let modes = ValueConverter::SystemModeAndPresetMap(ModeMap {
        from: vec![(
            "3".into(),
            ModeState {
                running_mode: Some("eco".into()),
                system_mode: Some("heat".into()),
                preset: Some("eco".into()),
            },
        )],
        to: vec![("eco".into(), LookupValue::Enum(3))],
    });
    assert_eq!(
        modes.decode(&json!(3), &m.meta).unwrap().value.unwrap(),
        json!({"running_mode": "eco", "system_mode": "heat", "preset": "eco"})
    );
    // `fromMap[v].deviceMode` of a mode outside the map
    assert!(modes.decode(&json!(4), &m.meta).is_err());
    assert!(matches!(
        modes.encode(&json!("eco"), &m).unwrap(),
        Some(vendors::tuya::DpValue::Enum(3))
    ));

    let inverse = ValueConverter::named("inverse").unwrap();
    assert_eq!(
        inverse
            .decode(&json!(true), &m.meta)
            .unwrap()
            .value
            .unwrap(),
        json!(false)
    );
    assert!(matches!(
        inverse.encode(&json!(false), &m).unwrap(),
        Some(vendors::tuya::DpValue::Bool(true))
    ));
}

/// TS0601_GTZ10: one datapoint as running mode, system mode and preset; presets written through
/// `toMap`.
#[test]
fn ts0601_gtz10_mode_map_datapoint() {
    let reg = registry();
    let dev = tuya_device("TS0601", "_TZE200_pbo8cj0z");
    let def = reg.find_device(&dev).expect("TS0601_GTZ10");
    let enum_dp = |dp: u8, v: u8| json!({"dp": dp, "datatype": 4, "data": [v]});
    assert_eq!(
        convert(&reg, &def, &dev, report(json!([enum_dp(2, 4)]))),
        json!({"running_mode": "eco", "system_mode": "heat", "preset": "eco"})
    );
    let r = set_with(
        &reg,
        &def,
        &dev,
        json!({}),
        json!({"preset": "comfort"}),
        "preset",
    )
    .unwrap();
    assert_eq!(frames(&r.actions), [vec![2, 4, 0, 1, 3]]);
}

/// `tuya.modernExtend.tuyaLedIndicator()`: backlight off / normal / inverted.
#[test]
fn tuya_led_indicator() {
    let reg = registry();
    let def = reg.find(Some("70E838TY"), None).expect("70E838TY");
    let dev = device("70E838TY");
    assert_eq!(
        convert(
            &reg,
            &def,
            &dev,
            msg(
                "genOnOff",
                "attributeReport",
                json!({"tuyaBacklightMode": 2})
            )
        ),
        json!({"backlight_mode": "inverted"})
    );
}

/// `tuya::enum_(n)` (`#{ tuya_enum: n }`) is recognised only as that one-key map.
#[test]
fn tuya_enum_marker() {
    use crate::vendors::tuya::enum_of;
    assert_eq!(enum_of(&json!({"tuya_enum": 3})).unwrap().unwrap(), 3);
    assert!(enum_of(&json!({"tuya_enum": 300})).unwrap().is_err());
    assert!(enum_of(&json!({"tuya_enum": 1, "x": 2})).is_none());
    assert!(enum_of(&json!(3)).is_none());
}

/// `tuya.valueConverter.ZWT198_schedule` on Moes ZHT-S03 (datapoints 67 and 68): a report of
/// datapoint 67 publishes both schedules; a set sends both, the other from the state, always
/// to datapoint 109, as herdsman's `to` hard-codes it.
#[test]
fn zwt198_schedule_goes_to_datapoint_109() {
    let reg = registry();
    let dev = tuya_device("TS0601", "_TZE204_zxkwaztm");
    let def = reg.find_device(&dev).expect("ZHT-S03");
    let raw: Vec<u8> = (0..8u8).flat_map(|i| [6 + i, 0, 0, 200]).collect();
    let report = json!({"dpValues": [{"dp": 67, "datatype": 0, "data": raw}], "seq": 1});
    let state = convert(
        &reg,
        &def,
        &dev,
        msg("manuSpecificTuya", "commandDataReport", report),
    );
    assert_eq!(state["schedule_holiday"], "12:00/20.0°C 13:00/20.0°C");
    let weekday = "06:00/20 08:00/16 11:30/16 13:30/16 17:00/21 22:00/16";
    let state = json!({"schedule_holiday": "08:00/21 23:00/16"});
    let message = json!({"schedule_weekday": weekday});
    let r = set_with(&reg, &def, &dev, state, message, "schedule_weekday").unwrap();
    let [action] = r.actions.as_slice() else {
        panic!("{:?}", r.actions);
    };
    let (_, _, payload) = command_of(action);
    // [seq (2), dp, type raw, length (2)]
    assert_eq!(payload[2..6], [109, 0, 0, 32]);
    assert_eq!(payload[6..10], [6, 0, 0, 200]);
}

/// A `dataReport` of one datapoint.
fn dp_report(dp: u8, datatype: u8, data: Json) -> ZclMessage {
    let report = json!({"dpValues": [{"dp": dp, "datatype": datatype, "data": data}], "seq": 1});
    msg("manuSpecificTuya", "commandDataReport", report)
}

/// `waterConsumption`, the inline fault and flow rate converters of TS0601_heat_meter.
#[test]
fn tuya_heat_meter_values() {
    let reg = registry();
    let dev = tuya_device("TS0601", "_TZE200_jt50ea5d");
    let def = reg.find_device(&dev).expect("TS0601_heat_meter");
    let state = |msg| convert(&reg, &def, &dev, msg);
    // raw: bytes 4..8 / 1000, 0 when shorter; the first byte is an int32's high byte
    let consumption = dp_report(2, 0, json!([0, 0, 0, 0, 0, 0, 0x30, 0x39]));
    assert_eq!(
        state(consumption),
        json!({"monthly_water_consumption": 12.345})
    );
    let negative = dp_report(3, 0, json!([0, 0, 0, 0, 0xff, 0xff, 0xff, 0xff]));
    assert_eq!(state(negative), json!({"daily_water_consumption": -0.001}));
    assert_eq!(
        state(dp_report(3, 0, json!([1, 2]))),
        json!({"daily_water_consumption": 0})
    );
    // bitmap: names in bit order
    let fault = |v: u32| state(dp_report(5, 5, json!(v.to_be_bytes())))["fault"].clone();
    assert_eq!(fault(0), "OK");
    assert_eq!(
        fault(1 | 4 | 4096),
        "battery_alarm, cover_alarm, transduce_alarm"
    );
    assert_eq!(fault(8192), "");
    let flow = dp_report(19, 0, json!([0, 0, 0x13, 0x88]));
    assert_eq!(state(flow), json!({"instantaneous_flow_rate": 5}));
}

/// `localTemperatureCalibration_256` (Moes ZHT-SR): above 200 is negative, written as 256 + v.
#[test]
fn tuya_local_temperature_calibration_256() {
    let reg = registry();
    let dev = tuya_device("TS0601", "_TZE204_lpedvtvr");
    let def = reg.find_device(&dev).expect("ZHT-SR");
    let report = |v: u32| {
        let msg = dp_report(101, 2, json!(v.to_be_bytes()));
        convert(&reg, &def, &dev, msg)["local_temperature_calibration"].clone()
    };
    assert_eq!(report(253), json!(-3));
    assert_eq!(report(200), json!(200));
    let message = json!({"local_temperature_calibration": -2});
    let key = "local_temperature_calibration";
    let r = set_with(&reg, &def, &dev, json!({}), message, key).unwrap();
    let (_, _, payload) = command_of(&r.actions[0]);
    // [seq (2), dp, type value, length (2), u32 BE]
    assert_eq!(payload[2..], [101, 2, 0, 4, 0, 0, 0, 254]);
}

/// `thermostatScheduleDayMultiDPWithTransitionCount(6)` (Engo E25-BATB): day byte 0.
#[test]
fn tuya_schedule_with_transition_count() {
    let reg = registry();
    let dev = tuya_device("TS0601", "_TZE204_cg8hdnjv");
    let def = reg.find_device(&dev).expect("E25-BATB");
    let schedule = "06:00/21 08:00/16 12:00/21 13:30/16 17:00/22 22:00/16.5";
    let message = json!({"schedule_monday": schedule});
    let r = set_with(&reg, &def, &dev, json!({}), message, "schedule_monday").unwrap();
    let (_, _, payload) = command_of(&r.actions[0]);
    assert_eq!(payload[2..6], [109, 0, 0, 25]);
    assert_eq!(payload[6..11], [0, 6, 0, 0, 210]);
    assert_eq!(payload[27..], [22, 0, 0, 165]);
}
