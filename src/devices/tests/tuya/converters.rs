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
    let m = tuya_meta(&reg, &def, &dev, &empty, None);
    let from = |name: &str, v: Json| {
        ValueConverter::named(name)
            .unwrap()
            .decode(&v, &m)
            .unwrap()
            .value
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
    let m = tuya_meta(&reg, &def, &dev, &empty, None);
    // utf16BEHexString: "Ab" <-> "00410062"
    let c = ValueConverter::named("utf16BEHexString").unwrap();
    assert_eq!(c.decode(&json!("00410062"), &m).unwrap().value, json!("Ab"));
    assert!(
        matches!(c.encode(&json!(" Ab "), &m).unwrap(), Some(vendors::tuya::DpValue::Str(s)) if s == "00410062")
    );
    // M8Pro names: every UTF-8 byte as 4 hex digits; "ä" is c3 a4
    let c = ValueConverter::HexUtf8 { truncate: Some(2) };
    assert_eq!(c.decode(&json!("00c300a4"), &m).unwrap().value, json!("ä"));
    assert!(
        matches!(c.encode(&json!("Light"), &m).unwrap(), Some(vendors::tuya::DpValue::Str(s)) if s == "004c0069")
    );
}
