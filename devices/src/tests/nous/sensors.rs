//! Tuya IAS sensors and buttons.

use serde_json::json;

use super::*;

#[test]
fn nous_e3_contact_and_battery_curve_lz4_button() {
    let reg = registry();
    let def = reg
        .find(Some("TS0203"), Some("_TZ3000_v7chgqso"))
        .expect("E3");
    assert_eq!(def.model, "E3");
    let dev = tuya_device("TS0203", "_TZ3000_v7chgqso");
    // zone status bits 0 (alarm 1 = open), 2 (tamper), 3 (battery low)
    let notification = cmd(
        "ssIasZone",
        "commandStatusChangeNotification",
        1,
        1,
        json!({"zonestatus": 13}),
    );
    assert_eq!(
        convert(&reg, &def, &dev, notification),
        json!({"contact": false, "tamper": true, "battery_low": true})
    );
    let report = msg("ssIasZone", "attributeReport", json!({"zoneStatus": 0}));
    assert_eq!(
        convert(&reg, &def, &dev, report),
        json!({"contact": true, "tamper": false, "battery_low": false})
    );
    // "3V_1500_2800": 235 - 370000 / (mV + 1), clamped; the percentage attribute is ignored
    let battery = |v: u32| {
        msg(
            "genPowerCfg",
            "attributeReport",
            json!({"batteryVoltage": v, "batteryPercentageRemaining": 200}),
        )
    };
    assert_eq!(
        convert(&reg, &def, &dev, battery(25)),
        json!({"voltage": 2500, "battery": 87})
    );
    assert_eq!(
        convert(&reg, &def, &dev, battery(30)),
        json!({"voltage": 3000, "battery": 100})
    );

    let def = reg
        .find(Some("TS0041"), Some("_TZ3000_6km7djcm"))
        .expect("LZ4");
    let dev = DeviceRecord {
        ieee_addr: protocol::types::Ieee(0x00124b00000001f4),
        ..tuya_device("TS0041", "_TZ3000_6km7djcm")
    };
    let click = |tsn: u8, value: u8| {
        cmd(
            "genOnOff",
            "commandTuyaAction",
            1,
            tsn,
            json!({"value": value, "data": []}),
        )
    };
    assert_eq!(
        convert(&reg, &def, &dev, click(1, 1)),
        json!({"action": "double"})
    );
    assert_eq!(
        convert(&reg, &def, &dev, click(1, 1)),
        json!({}),
        "duplicate"
    );
    assert_eq!(
        convert(&reg, &def, &dev, click(2, 2)),
        json!({"action": "hold"})
    );
}
