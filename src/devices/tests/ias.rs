//! herdsman's legacy IAS zone converters (`fz.ias_*`) and `m.iasZoneAlarm({zoneStatusReporting})`.

use serde_json::json;

use super::*;

fn status_change(zonestatus: u16) -> ZclMessage {
    msg(
        "ssIasZone",
        "commandStatusChangeNotification",
        json!({"zonestatus": zonestatus, "extendedstatus": 0}),
    )
}

fn by_model(reg: &Registry, model_id: &str) -> (Arc<Definition>, DeviceRecord) {
    let def = reg.find(Some(model_id), None).expect(model_id);
    (def, device(model_id))
}

/// `fz.ias_carbon_monoxide_alarm_1_gas_alarm_2`: `ac_connected` is the negated bit 7.
#[test]
fn ias_carbon_monoxide_alarm_1_gas_alarm_2_like_herdsman() {
    let reg = registry();
    let (def, dev) = by_model(&reg, "OJB-CR701-YZ");
    // bits 0, 1, 6, 8
    assert_eq!(
        convert(&reg, &def, &dev, status_change(0b1_0100_0011)),
        json!({
            "carbon_monoxide": true, "gas": true, "tamper": false, "battery_low": false,
            "trouble": true, "ac_connected": true, "test": true, "battery_defect": false,
        })
    );
    // bits 2, 3, 7, 9
    assert_eq!(
        convert(&reg, &def, &dev, status_change(0b10_1000_1100)),
        json!({
            "carbon_monoxide": false, "gas": false, "tamper": true, "battery_low": true,
            "trouble": false, "ac_connected": false, "test": false, "battery_defect": true,
        })
    );
}

/// `fz.ias_occupancy_alarm_2`: occupancy on alarm 2 (bit 1), not alarm 1.
#[test]
fn ias_occupancy_alarm_2_like_herdsman() {
    let reg = registry();
    let (def, dev) = by_model(&reg, "3305-S");
    assert_eq!(
        convert(&reg, &def, &dev, status_change(0b10)),
        json!({"occupancy": true, "tamper": false, "battery_low": false})
    );
    assert_eq!(
        convert(&reg, &def, &dev, status_change(0b1001)),
        json!({"occupancy": false, "tamper": false, "battery_low": true})
    );
}

/// `fz.ias_no_alarm`: `zonestatus` or `zoneStatus`, nothing without one.
#[test]
fn ias_no_alarm_like_herdsman() {
    let reg = registry();
    let (def, dev) = by_model(&reg, "AV2010/23");
    let report = |data| convert(&reg, &def, &dev, msg("ssIasZone", "attributeReport", data));
    assert_eq!(
        report(json!({"zoneStatus": 0b1100})),
        json!({"tamper": true, "battery_low": true})
    );
    assert_eq!(report(json!({"zoneState": 1})), json!({}));
    assert_eq!(
        convert(&reg, &def, &dev, status_change(0b100)),
        json!({"tamper": true, "battery_low": false})
    );
}

/// `fz.ias_enroll`: `enrolled: zoneState !== 0`, the CIE address and zone ID as they are.
#[test]
fn ias_enroll_like_herdsman() {
    let reg = registry();
    let (def, dev) = by_model(&reg, "Contact Switch");
    let read = |data| convert(&reg, &def, &dev, msg("ssIasZone", "readResponse", data));
    assert_eq!(
        read(json!({"zoneState": 1, "iasCieAddr": "0x00124b0012345678", "zoneId": 23})),
        json!({"enrolled": true, "ias_cie_address": "0x00124b0012345678", "zone_id": 23})
    );
    assert_eq!(
        read(json!({"zoneState": 0})),
        json!({"enrolled": false, "ias_cie_address": null, "zone_id": null})
    );
}

/// `zoneStatusReporting: true`: `setupAttributes` of `zoneStatus` with MIN / MAX / 0.
#[test]
fn ias_zone_alarm_zone_status_reporting() {
    let reg = registry();
    let (def, _) = by_model(&reg, "BADRING Water Leakage Sensor");
    let configure = flat_configure(&def);
    let reporting = configure.iter().find_map(|a| match a {
        Action::Zcl(ZclAction::ConfigureReporting {
            cluster,
            attribute,
            min,
            max,
            change,
            ..
        }) if cluster == "ssIasZone" => Some((attribute.clone(), *min, *max, change.clone())),
        _ => None,
    });
    assert_eq!(reporting, Some(("zoneStatus".into(), 0, 65000, json!(0))));
    assert!(configure.iter().any(|a| matches!(
        a,
        Action::Zcl(ZclAction::Bind { cluster, .. }) if cluster == "ssIasZone"
    )));
}
