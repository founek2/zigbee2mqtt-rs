//! Tuya datapoint devices. Expected states and frames were produced by running
//! zigbee-herdsman-converters 26.125.0's `tuya.fz.datapoints` / `tuya.tz.datapoints`.

use serde_json::{Value as Json, json};

use super::*;

#[test]
fn nous_e13_lookups_both_ways() {
    let (reg, def, dev) = nous_tuya("E13", "_TZE284_1di7ujzp", "0x00124b0000000e13");
    let report = tuya_report(
        1,
        &[
            (1, 4, &[1]),
            (4, 2, &[0, 0, 0, 80]),
            (101, 4, &[1]),
            (103, 4, &[2]),
        ],
    );
    assert_eq!(
        convert(&reg, &def, &dev, report.clone()),
        json!({"water": true, "battery": 80, "alarm_mode": "water_absence", "ringtone": "tone_2"})
    );
    // the same transaction again is a duplicate
    assert_eq!(convert(&reg, &def, &dev, report), json!({}));
    let r = set_with(
        &reg,
        &def,
        &dev,
        json!({}),
        json!({"ringtone": "tone_3", "alarm_mode": "water_absence"}),
        "ringtone",
    )
    .unwrap();
    assert_eq!(
        datapoint_requests(&r.actions),
        [(103, 4, vec![3]), (101, 4, vec![1])]
    );
    assert_eq!(
        Json::Object(r.state),
        json!({"ringtone": "tone_3", "alarm_mode": "water_absence"})
    );
    // a key without a datapoint (or a read-only one) fails the message
    assert!(
        set_with(
            &reg,
            &def,
            &dev,
            json!({}),
            json!({"ringtone": "muted", "water": true}),
            "ringtone"
        )
        .is_err()
    );
}

#[test]
fn nous_d5z_phase_faults_thresholds_and_inching() {
    let (reg, def, dev) = nous_tuya("D5Z", "_TZE204_t9ffmdin", "0x00124b0000000d05");
    let report = tuya_report(
        1,
        &[
            (16, 1, &[0]),
            (6, 0, &[9, 38, 0, 1, 44, 0, 1, 144]),
            (9, 5, &[0, 0, 64, 5]),
            (18, 0, &[1, 1, 0, 160, 3, 0, 1, 4]),
            (109, 0, &[1, 0, 90]),
        ],
    );
    // onOffWithZeros publishes zero power / current and the countdown reset with the state
    assert_eq!(
        convert_with(&reg, &def, &dev, json!({"state": "ON"}), report),
        json!({"status": "off", "countdown": 0, "state": "OFF", "voltage": 234.2, "current": 0.3, "power": 400,
               "faults": ["short_circuit", "overload", "magnetism"],
               "alarm_set_2": {"over_current_alarm": "ON", "over_current_threshold": 16, "over_voltage_alarm": "OFF", "over_voltage_threshold": 260},
               "inching": {"state": "ON", "minutes": 1, "seconds": 30}})
    );
    let message = json!({"alarm_set_2": {"over_current_threshold": 16, "over_current_alarm": "ON"}, "inching": {"state": "ON", "minutes": 2},
                         "energy_balance_add": 5.5, "energy_balance_reset": "RESET"});
    let state =
        json!({"alarm_set_2": {"over_voltage_alarm": "OFF", "over_voltage_threshold": 260}});
    let r = set_with(&reg, &def, &dev, state, message.clone(), "alarm_set_2").unwrap();
    assert_eq!(
        datapoint_requests(&r.actions),
        [
            (18, 0, vec![1, 1, 0, 160, 3, 0, 1, 4]),
            (109, 3, vec![65, 81, 66, 52]),
            (14, 2, vec![0, 0, 2, 38]),
            (12, 1, vec![0])
        ]
    );
    assert_eq!(Json::Object(r.state), message);
}

#[test]
fn nous_d4z_m_phase_variant2_and_rs485_config() {
    let (reg, def, dev) = nous_tuya("D4Z-M", "_TZE204_agjqiu4h", "0x00124b0000000d4d");
    let report = tuya_report(
        1,
        &[
            (6, 0, &[9, 38, 0, 0, 146, 153, 153, 134]),
            (17, 0, &[3, 1, 0, 3, 5, 1, 0, 82]),
            (32, 2, &[0, 0, 19, 136]),
            (102, 2, &[0, 0, 0, 30]),
        ],
    );
    assert_eq!(
        convert(&reg, &def, &dev, report),
        json!({"voltage_a": 234.2, "current_a": 0.146, "power_a": -20,
               "alarm_set_1": {"rs485_baud_rate_enabled": "ON", "rs485_baud_rate": 9600, "rs485_data_format_enabled": "ON", "rs485_data_format": "E81"},
               "ac_frequency": 50, "update_frequency": 30})
    );
    let message = json!({"alarm_set_1": {"rs485_baud_rate": 9600, "rs485_baud_rate_enabled": "ON", "rs485_data_format": "E81", "rs485_data_format_enabled": "ON"},
                         "update_frequency": 60, "device_locating": "ON"});
    let r = set_with(&reg, &def, &dev, json!({}), message, "alarm_set_1").unwrap();
    assert_eq!(
        datapoint_requests(&r.actions),
        [
            (17, 0, vec![3, 1, 0, 3, 5, 1, 0, 82]),
            (102, 2, vec![0, 0, 0, 60]),
            (101, 1, vec![1])
        ]
    );
}

#[test]
fn nous_c2_fingerbot_and_e12_warm_up_timer() {
    let (reg, def, dev) = nous_tuya("C2", "_TZE284_pislt0wa", "0x00124b0000000c02");
    assert_eq!(
        convert(
            &reg,
            &def,
            &dev,
            tuya_report(1, &[(1, 1, &[1]), (3, 2, &[0, 0, 0, 15])])
        ),
        json!({"switch_states": "idle", "state": "ON", "button_hold_duration": 1.5})
    );
    let message =
        json!({"switch_states": "SWITCH", "button_hold_duration": 1.2, "auto_adjustment": "START"});
    let r = set_with(
        &reg,
        &def,
        &dev,
        json!({"state": "ON"}),
        message,
        "switch_states",
    )
    .unwrap();
    assert_eq!(
        datapoint_requests(&r.actions),
        [
            (102, 1, vec![0]),
            (3, 2, vec![0, 0, 0, 12]),
            (101, 1, vec![1])
        ]
    );

    // E12: preheating is reported as over 120 s after it started
    let (reg, def, dev) = nous_tuya("E12", "_TZE284_sonkaxrd", "0x00124b0000000e12");
    let report = tuya_report(1, &[(10, 1, &[1]), (11, 5, &[0, 0, 0, 0]), (12, 1, &[0])]);
    assert_eq!(
        convert(&reg, &def, &dev, report.clone()),
        json!({"warming_up": true, "fault": false, "end_of_life": true})
    );
    let meta = Meta {
        store: reg.store(),
        target: ConvertTarget::None,
        endpoint_name: None,
        endpoints: &def.endpoints,
        model: &def.model,
        device: &dev,
        options: &Payload::new(),
        state: &Payload::new(),
        message: &Payload::new(),
    };
    assert_eq!(
        reg.respond(&def, &report, &meta),
        [Action::Timer {
            key: "warming_up".into(),
            ms: 120_000,
            action: Box::new(Action::PublishState(data(json!({"warming_up": false})))),
        }]
    );
}

#[test]
fn nous_l14_units_depend_on_the_manufacturer() {
    let (_reg, def, dev) = nous_tuya("L14", "_TZE204_nnhwcvbk", "0x00124b0000000114");
    let unit = |device: Option<&DeviceRecord>| {
        def.exposes_for(device)
            .into_iter()
            .find(|e| e.name.as_deref() == Some("water_total"))
            .and_then(|e| e.unit)
    };
    // gallons on the L14, liters for herdsman's dummy device (documentation)
    assert_eq!(unit(Some(&dev)).as_deref(), Some("gal"));
    assert_eq!(unit(None).as_deref(), Some("L"));
    let names = |device: Option<&DeviceRecord>| -> Vec<String> {
        def.exposes_for(device)
            .into_iter()
            .filter_map(|e| e.name)
            .collect()
    };
    assert!(names(Some(&dev)).contains(&"on_with_countdown".to_string()));
    let other = tuya_device("TS0601", "_TZE204_4fblxpma");
    assert!(!names(Some(&other)).contains(&"on_with_countdown".to_string()));
}
