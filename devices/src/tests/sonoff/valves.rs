//! SONOFF water valves. Expected frames and states come from herdsman's converters
//! (`tzLocal.on_off_fixed_on_time`, `cyclicTimedIrrigation`, `fz.flow`).

use serde_json::json;

use super::*;

#[test]
fn swv_on_time_flow_and_cyclic_programs() {
    let reg = registry();
    let dev = sonoff_device("SWV", "0x00124b0000005701");
    let def = reg.find_device(&dev).expect("SWV");

    // on_time 50 → tz.on_off gets 5 s → onWithTimedOff ontime 50 (tenths)
    let r = set_with(
        &reg,
        &def,
        &dev,
        json!({}),
        json!({"state": "ON", "on_time": 50}),
        "state",
    )
    .unwrap();
    assert_eq!(
        command_of(&r.actions[0]),
        ("genOnOff", 0x42, &[0, 50, 0, 0, 0][..])
    );
    let r = set_with(
        &reg,
        &def,
        &dev,
        json!({}),
        json!({"state": "OFF"}),
        "state",
    )
    .unwrap();
    assert_eq!(command_of(&r.actions[0]), ("genOnOff", 0x00, &[][..]));
    assert!(
        set_with(
            &reg,
            &def,
            &dev,
            json!({}),
            json!({"state": "ON", "on_time": "x"}),
            "state"
        )
        .is_err()
    );

    assert_eq!(
        convert(
            &reg,
            &def,
            &dev,
            msg(
                "msFlowMeasurement",
                "attributeReport",
                json!({"measuredValue": 25})
            )
        ),
        json!({"flow": 2.5})
    );

    let mut report = msg(
        "customClusterEwelink",
        "attributeReport",
        json!({"20488": "x"}),
    );
    report.raw = vec![
        0x08, 0x2b, 0x0a, 0x08, 0x50, 0x42, 0x0a, 0x01, 0x01, 0x00, 0x00, 0x00, 0xef, 0x00, 0x00,
        0x00, 0x64,
    ];
    assert_eq!(
        convert(&reg, &def, &dev, report),
        json!({"cyclic_timed_irrigation": {"current_count": 1, "total_number": 1,
               "irrigation_duration": 239, "irrigation_interval": 100}})
    );

    let program = json!({"total_number": 2, "irrigation_duration": 300, "irrigation_interval": 60});
    let r = set_with(
        &reg,
        &def,
        &dev,
        json!({}),
        json!({"cyclic_timed_irrigation": program}),
        "cyclic_timed_irrigation",
    )
    .unwrap();
    let Action::Zcl(ZclAction::Write { attributes, .. }) = &r.actions[0] else {
        panic!("{:?}", r.actions)
    };
    assert_eq!(
        attributes[0],
        (
            "20488".to_string(),
            Some(0x42),
            json!([0x0a, 0, 2, 0, 0, 0x01, 0x2c, 0, 0, 0, 0x3c])
        )
    );
    assert_eq!(r.state, data(json!({"cyclic_timed_irrigation": program})));
}
