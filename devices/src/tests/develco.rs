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

/// `develcoModernExtend.airQuality()` and `develco.voc()` (AQSZB-110): the VOC level by the
/// manual's ppb table, the VOC in µg/m³ (ppb * 4.5, `voc` rounded to herdsman's default
/// precision 0).
#[test]
fn develco_air_quality() {
    let reg = registry();
    let def = reg.find(Some("AQSZB-110"), None).expect("AQSZB-110");
    let dev = device("AQSZB-110");
    let report = |ppb: u32| {
        let data = json!({"measuredValue": ppb});
        convert(
            &reg,
            &def,
            &dev,
            msg("manuSpecificDevelcoAirQuality", "attributeReport", data),
        )
    };
    assert_eq!(report(65), json!({"air_quality": "excellent", "voc": 293}));
    assert_eq!(report(66)["air_quality"], "good");
    assert_eq!(report(2200)["air_quality"], "poor");
    assert_eq!(report(5501)["air_quality"], "out_of_range");
}

/// `develcoModernExtend.customPulseTrigger({endpointNames: ["l11", "l12"]})` (IOMZB-110): the
/// duration is kept in the state; a press sends `onWithTimedOff` of it in tenths (1 s unset).
#[test]
fn develco_custom_pulse_trigger() {
    use crate::converters::cluster_command;
    use protocol::zcl::specific::gen_on_off::OnWithTimedOff;
    let reg = registry();
    let def = reg.find(Some("IOMZB-110"), None).expect("IOMZB-110");
    let dev = device("IOMZB-110");
    // the converter as publish.ts calls it for `<key>_<endpoint>`
    let dev = Arc::new(dev);
    let set = |state: Json, key: &str, value: Json| {
        let (key, ep) = key.split_once('_').unwrap();
        let (state, message) = (data(state), data(json!({ key: value })));
        let meta = Meta::new(&def, &dev, reg.store(), &EMPTY, &state)
            .for_set(&message)
            .with_endpoint(Some(ep));
        let index = reg.find_converter(&def, key).expect("converter");
        reg.run_set(&def, index, key, &value, &meta).unwrap()
    };
    let r = set(json!({}), "duration_l12", json!("2.5"));
    assert_eq!(Json::Object(r.state), json!({"duration": 2.5}));
    let unset = set(json!({}), "duration_l12", Json::Null);
    assert_eq!(Json::Object(unset.state), json!({"duration": 1}));
    let timed = |ontime: u16| {
        let command = OnWithTimedOff {
            ctrlbits: 0,
            ontime,
            offwaittime: 0,
        };
        vec![cluster_command(command)]
    };
    let r = set(
        json!({"duration_l12": 2.5, "duration_l11": 9}),
        "trigger_l12",
        json!("press"),
    );
    assert_eq!(r.actions, timed(25));
    assert_eq!(Json::Object(r.state), json!({"trigger": null}));
    assert_eq!(
        set(json!({}), "trigger_l11", json!("press")).actions,
        timed(10)
    );
    assert_eq!(set(json!({}), "trigger_l11", json!("other")).actions, []);
}
