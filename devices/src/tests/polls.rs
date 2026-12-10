//! herdsman's `m.poll`: a poll declared inside an extend, with the device option that overrides
//! its interval (`option.expose`, `optionKey`), and its actions.

use serde_json::json;

use super::*;

/// namron.ts 4512785: reads three clusters every 300 s unless `temperature_poll_interval` says
/// otherwise (`-1` disables it).
#[test]
fn namron_relay_polls_its_temperatures() {
    let reg = registry();
    let dev = device("4512785");
    let def = def_of(&reg, &dev, "4512785");
    let [poll] = def.poll.as_slice() else {
        panic!("one poll: {:?}", def.poll);
    };
    assert_eq!(poll.option.as_deref(), Some("temperature_poll_interval"));
    assert_eq!(poll.interval(&EMPTY), Some(300));
    assert_eq!(
        poll.interval(&data(json!({"temperature_poll_interval": 60}))),
        Some(60)
    );
    assert_eq!(
        poll.interval(&data(json!({"temperature_poll_interval": -1}))),
        None
    );
    let read = |cluster: &str, attrs: &[&str]| native_read(cluster, attrs).with_default_endpoint(1);
    assert_eq!(
        poll.actions,
        [
            read("genOnOff", &["onOff"]),
            read("msTemperatureMeasurement", &["measuredValue"]),
            read(
                "namronPrivate04E0",
                &[
                    "ntc2Temperature",
                    "waterSensorValue",
                    "waterConditionAlarm",
                    "ntcConditionAlarm",
                    "isExecuteCondition"
                ]
            ),
        ]
    );
    let options = serde_json::to_value(&def.options).unwrap();
    assert!(names(&options).contains(&"temperature_poll_interval"));
}

/// The temperatures' `fzConvert`: 0x8000 is no reading and publishes nothing.
#[test]
fn namron_relay_skips_invalid_temperatures() {
    let reg = registry();
    let dev = device("4512785");
    let def = def_of(&reg, &dev, "4512785");
    let report = |cluster: &str, data: Json| {
        convert(&reg, &def, &dev, msg(cluster, "attributeReport", data))
    };
    assert_eq!(
        report("genDeviceTempCfg", json!({"currentTemperature": 235})),
        // 23.5, then herdsman's `device_temperature_precision` (0 by default)
        json!({"device_temperature": 24})
    );
    assert_eq!(
        report("msTemperatureMeasurement", json!({"measuredValue": 2150})),
        json!({"ntc1_temperature": 21.5})
    );
    assert_eq!(
        report("msTemperatureMeasurement", json!({"measuredValue": -32768})),
        json!({})
    );
    assert_eq!(
        report("namronPrivate04E0", json!({"ntc2Temperature": -32768})),
        json!({})
    );
}

/// tuya.ts ZY-ZHPS01-24G: a `dataQuery` command every 60 s (`measurement_poll_interval`).
#[test]
fn tuya_presence_sensor_polls_with_a_data_query() {
    let reg = registry();
    let dev = tuya_device("TS0601", "_TZE204_bvfld3xc");
    let def = def_of(&reg, &dev, "ZY-ZHPS01-24G");
    let [poll] = def.poll.as_slice() else {
        panic!("one poll: {:?}", def.poll);
    };
    assert_eq!(poll.option.as_deref(), Some("measurement_poll_interval"));
    assert_eq!(poll.interval(&EMPTY), Some(60));
    let [action] = poll.actions.as_slice() else {
        panic!("one action: {:?}", poll.actions);
    };
    let data_query = protocol::zcl::command_id("manuSpecificTuya", "dataQuery").unwrap();
    assert_eq!(
        command_of(action),
        ("manuSpecificTuya", data_query, &[][..])
    );
    let Action::Zcl(ZclAction::Command(ZclCommand { endpoint, .. })) = action else {
        unreachable!("a command");
    };
    assert_eq!(*endpoint, Some(1));
}

/// gledopto.ts gledoptoOnOff: reads on/off every 5 s, with no option for the interval; a failed
/// read is ignored.
#[test]
fn gledopto_switch_polls_its_state() {
    let reg = registry();
    let dev = device("GL-SD-002");
    let def = def_of(&reg, &dev, "GL-SD-002");
    let [poll] = def.poll.as_slice() else {
        panic!("one poll: {:?}", def.poll);
    };
    assert_eq!(poll.option, None);
    assert_eq!(
        poll.interval(&data(json!({"interval_poll_interval": 60}))),
        Some(5)
    );
    assert_eq!(
        poll.actions,
        [Action::Optional(Box::new(native_read(
            "genOnOff",
            &["onOff"]
        )))]
    );
}
