use serde_json::json;

use super::*;

/// `develco.readGenBasicPrimaryVersions()` (lib/develco.ts): the octet strings become
/// `softwareBuildID = bytes.join(".")` and `hardwareVersion = parseInt(bytes.join(""))`.
#[test]
fn develco_primary_versions() {
    let reg = registry();
    let def = reg.find(Some("SMSZB-120"), None).expect("SMSZB-120");
    let dev = device("SMSZB-120");
    let dev = Arc::new(dev);
    let meta = Meta::new(&def, &dev, reg.store(), &EMPTY, &EMPTY);
    let response = msg(
        "genBasic",
        "readResponse",
        json!({"develcoPrimarySwVersion": [4, 0, 6], "develcoPrimaryHwVersion": [1, 2]}),
    );
    assert_eq!(
        reg.respond(&def, &response, &meta),
        [
            Action::set_device_field(DeviceField::SwBuildId, json!("4.0.6")),
            Action::set_device_field(DeviceField::HwVersion, json!(12)),
        ]
    );
    // `Number.parseInt("", 10)` is NaN
    let empty = msg(
        "genBasic",
        "readResponse",
        json!({"develcoPrimaryHwVersion": []}),
    );
    assert_eq!(
        reg.respond(&def, &empty, &meta),
        [Action::set_device_field(DeviceField::HwVersion, Json::Null)]
    );
    // configure reads them with Develco's manufacturer code, failures ignored
    let read = ZclAction::read(
        "genBasic",
        ["develcoPrimarySwVersion", "develcoPrimaryHwVersion"],
    )
    .manufacturer(0x1015);
    assert!(flat_configure(&def).contains(&Action::Optional(Box::new(Action::Zcl(read)))));
}

/// `develco.faultStatus()` (lib/develco.ts): genBinaryInput reliability and statusFlags.
#[test]
fn develco_fault_status() {
    let reg = registry();
    let def = reg.find(Some("SMSZB-120"), None).expect("SMSZB-120");
    let dev = device("SMSZB-120");
    let report = |data: Json| {
        convert(
            &reg,
            &def,
            &dev,
            msg("genBinaryInput", "attributeReport", data),
        )
    };
    assert_eq!(
        report(json!({"reliability": 7, "statusFlags": 1})),
        json!({"reliability": "unreliable_other", "fault": true})
    );
    assert_eq!(
        report(json!({"reliability": 0, "statusFlags": 0})),
        json!({"reliability": "no_fault_detected", "fault": false})
    );
}

/// `develco.batteryLowAA()` (lib/develco.ts): low at 2.5 V and below, 255 is invalid.
#[test]
fn develco_battery_low_aa() {
    let reg = registry();
    let def = reg.find(Some("HMSZB-110"), None).expect("HMSZB-110");
    let dev = device("HMSZB-110");
    let low = |v: u64| {
        convert(
            &reg,
            &def,
            &dev,
            msg(
                "genPowerCfg",
                "attributeReport",
                json!({"batteryVoltage": v}),
            ),
        )
        .get("battery_low")
        .cloned()
    };
    assert_eq!(low(25), Some(json!(true)));
    assert_eq!(low(26), Some(json!(false)));
    assert_eq!(low(255), None);
}

/// `develco.fz.metering` (devices/develco.ts): `fz.metering`, except that a message with
/// `currentSummDelivered === 0` is dropped whole. Without multiplier / divisor the values pass
/// through unscaled.
#[test]
fn develco_metering_skips_zero_summation() {
    let reg = registry();
    let def = reg.find(Some("SPLZB-131"), None).expect("SPLZB-131");
    let dev = device("SPLZB-131");
    let report = |tsn: u8, data: Json| {
        convert(
            &reg,
            &def,
            &dev,
            cmd("seMetering", "attributeReport", 2, tsn, data),
        )
    };
    assert_eq!(
        report(
            1,
            json!({"instantaneousDemand": 15, "currentSummDelivered": 0})
        ),
        json!({})
    );
    assert_eq!(
        report(
            2,
            json!({"instantaneousDemand": 15, "currentSummDelivered": 1234})
        ),
        json!({"power": 15, "energy": 1234})
    );
    assert_eq!(
        report(3, json!({"instantaneousDemand": 7})),
        json!({"power": 7})
    );
}
