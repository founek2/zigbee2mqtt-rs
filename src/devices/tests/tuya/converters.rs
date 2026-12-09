//! Tuya value and name converters.

use serde_json::{Value as Json, json};

use super::*;

#[test]
fn tuya_value_converters_from_herdsman() {
    use crate::devices::vendors::tuya::ValueConverter;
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
    use crate::devices::vendors::tuya::ValueConverter;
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
    use crate::devices::vendors::tuya::{LookupValue, ModeMap, ModeState, ValueConverter};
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
    use crate::devices::vendors::tuya::enum_of;
    assert_eq!(enum_of(&json!({"tuya_enum": 3})).unwrap().unwrap(), 3);
    assert!(enum_of(&json!({"tuya_enum": 300})).unwrap().is_err());
    assert!(enum_of(&json!({"tuya_enum": 1, "x": 2})).is_none());
    assert!(enum_of(&json!(3)).is_none());
}
