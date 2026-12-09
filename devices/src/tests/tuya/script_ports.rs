//! Datapoint value converters written in scripts (herdsman's inline `from` / `to` functions) of
//! the ported Tuya-protocol devices. Expected values are herdsman-converters 26.125.0's own
//! converters run on the same input; a `to` frame is how `tuya.tz.datapoints` sends its result.

use serde_json::{Value as Json, json};

use super::*;

/// (model, manufacturer, datapoint, state, published payload)
#[rustfmt::skip]
fn from_cases() -> Vec<(&'static str, &'static str, Json, Json, Json)> {
    vec![
        ("1443ZK", "_TZE284_16m4bgsv", json!({"dp": 4, "datatype": 2, "data": [0, 0, 0, 215]}), json!({}), json!({"current_heating_setpoint": 21.5})),
        ("1443ZK", "_TZE284_16m4bgsv", json!({"dp": 4, "datatype": 2, "data": [255, 255, 255, 255]}), json!({}), json!({})),
        ("288WZ", "_TZE204_kgaxpvxr", json!({"dp": 1, "datatype": 4, "data": [2]}), json!({}), json!({"smoke": false, "smoke_state": "detecting"})),
        ("APRM-04-005", "_TZE284_fziifcxj", json!({"dp": 2, "datatype": 4, "data": [5]}), json!({}), json!({"system_mode": "off", "preset": "antifrost"})),
        ("AR331", "_TZE284_noixx2uz", json!({"dp": 5, "datatype": 2, "data": [0, 0, 255, 220]}), json!({}), json!({"local_temperature": -3.6})),
        ("AR331", "_TZE284_noixx2uz", json!({"dp": 28, "datatype": 0, "data": [1, 6, 30, 0, 215, 8, 0, 0, 180, 17, 0, 0, 210, 22, 0, 0, 170]}), json!({}), json!({"schedule_monday": "06:30/21.5 08:00/18.0 17:00/21.0 22:00/17.0"})),
        ("B08LRT-Z10T", "_TZE284_cipobaav", json!({"dp": 104, "datatype": 4, "data": [1]}), json!({}), json!({"action": "double_click", "scene_switch": "double_click"})),
        ("BOT-R9V-ZB", "_TZE204_wc2w9t1s", json!({"dp": 36, "datatype": 1, "data": [1]}), json!({}), json!({"valve_state": "open", "running_state": "heat"})),
        ("CTL-Mini-DTP-TYZ/AC", "_TZE284_5qfrnbqs", json!({"dp": 111, "datatype": 4, "data": [14]}), json!({}), json!({"program_function": "presence_3min"})),
        ("CTL-Mini-DTP-TYZ/AC", "_TZE284_5qfrnbqs", json!({"dp": 119, "datatype": 3, "data": [32, 118, 49, 46, 50, 0, 0]}), json!({}), json!({"system_info": "v1.2"})),
        ("FWJZCEH18A001", "_TZE284_qoi1aqxg", json!({"dp": 13, "datatype": 3, "data": [65, 65, 65, 65, 87, 103, 61, 61]}), json!({}), json!({"battery": 90})),
        ("HY607W-3A", "_TZE200_khah2lkr", json!({"dp": 128, "datatype": 0, "data": [3]}), json!({}), json!({"mode_state": "temp_override"})),
        ("SGPO2TZ", "_TZE200_lq0ffndf", json!({"dp": 20, "datatype": 2, "data": [0, 0, 0, 250]}), json!({"energy": 1.5}), json!({"energy": 1.75})),
        ("SGPO2TZ", "_TZE200_lq0ffndf", json!({"dp": 107, "datatype": 0, "data": [1, 80, 0, 120, 3, 232, 10, 0, 240, 3, 232, 100, 1, 44, 1, 244, 5, 0, 0, 0, 0]}), json!({}), json!({"backlight_color": {"mode": "multi", "socket1": {"on_brightness": 80, "on_hue": 120, "on_saturation": 1000, "off_brightness": 10, "off_hue": 240, "off_saturation": 1000}, "socket2": {"on_brightness": 100, "on_hue": 300, "on_saturation": 500, "off_brightness": 5, "off_hue": 0, "off_saturation": 0}}})),
        ("MSA201Z", "_TZE284_ajuasrmx", json!({"dp": 1, "datatype": 4, "data": [2]}), json!({}), json!({"state": "disabled", "presence": false})),
        ("MTD285-ZB", "_TZE284_aai5grix", json!({"dp": 1, "datatype": 4, "data": [2]}), json!({}), json!({"presence": true, "state": "move"})),
        ("NAS-PS10B2", "_TZE204_1youk3hj", json!({"dp": 12, "datatype": 2, "data": [0, 0, 2, 188]}), json!({}), json!({})),
        ("SP107E-Zigbee", "_TZE204_zajeikkt", json!({"dp": 113, "datatype": 3, "data": [48, 48, 55, 56, 48, 51, 101, 56, 48, 51, 101, 56]}), json!({}), json!({"falling_dot_color": {"hue": 120, "saturation": 100}})),
        ("THAH202001", "_TZE204_m5r5nlxc", json!({"dp": 2, "datatype": 4, "data": [4]}), json!({}), json!({"system_mode": "off"})),
        ("TO-DM-W/B", "_TZE284_5yah8qx4", json!({"dp": 2, "datatype": 2, "data": [0, 0, 1, 244]}), json!({}), json!({"brightness": 126})),
        ("TO-Q-SYS-JZT", "_TZE284_6ocnqlhn", json!({"dp": 32, "datatype": 2, "data": [0, 0, 19, 136]}), json!({}), json!({"ac_frequency": 50})),
        ("TO-WK-1W/B", "_TZE284_3xnyj4ga", json!({"dp": 19, "datatype": 3, "data": [65, 81, 65, 75]}), json!({}), json!({"inching_l1": 10})),
        ("TO-WK-2W/B", "_TZE284_exfilann", json!({"dp": 19, "datatype": 3, "data": [65, 81, 65, 75, 65, 119, 65, 85]}), json!({}), json!({"inching_l1": 10, "inching_l2": 20})),
        ("TS0601_smoke_co", "_TZE284_6ycgarab", json!({"dp": 1, "datatype": 4, "data": [1]}), json!({}), json!({"smoke": false, "smoke_state": "none"})),
        ("TS0601_water_meter", "_TZE284_ajlu4cud", json!({"dp": 5, "datatype": 2, "data": [0, 0, 0, 5]}), json!({}), json!({"faults": "battery_alarm,cover_alarm"})),
        ("TS0601_water_meter", "_TZE284_ajlu4cud", json!({"dp": 2, "datatype": 0, "data": [0, 0, 0, 1, 0, 0, 48, 57]}), json!({}), json!({"month_consumption": 12.345})),
        ("TS0601_water_valve", "_TZE284_vuwtqx0t", json!({"dp": 18, "datatype": 0, "data": [0, 0, 0, 0, 255, 0, 0, 1]}), json!({}), json!({"reverse_water_consumed": 0})),
        ("ZBN-JT-63", "_TZE204_jcwbwckh", json!({"dp": 18, "datatype": 0, "data": [0, 1, 226, 64]}), json!({}), json!({"meter_id": 123456})),
        ("ZG-205Z", "_TZE204_dapwryy7", json!({"dp": 1, "datatype": 4, "data": [3]}), json!({}), json!({"presence": true, "presence_state": "small_movement"})),
        ("ZS-SR-EUC", "_TZE204_srmahpwl", json!({"dp": 2, "datatype": 2, "data": [0, 0, 0, 120]}), json!({}), json!({"position": 100})),
        ("ZSD20", "_TZE284_uqzwwjas", json!({"dp": 11, "datatype": 2, "data": [0, 0, 0, 6]}), json!({}), json!({"fault": "sensor fault, probe fault"})),
        ("ZWT100", "_TZE204_aaeaifez", json!({"dp": 109, "datatype": 0, "data": [6, 0, 0, 200, 8, 30, 0, 150, 12, 0, 0, 160, 14, 0, 0, 170, 18, 0, 0, 210, 22, 0, 0, 160, 8, 0, 0, 210, 22, 30, 0, 160]}), json!({}), json!({"weekly_schedule": {"workday_hour_1": 6, "workday_minute_1": 0, "workday_temp_1": 20, "workday_hour_2": 8, "workday_minute_2": 30, "workday_temp_2": 15, "workday_hour_3": 12, "workday_minute_3": 0, "workday_temp_3": 16, "workday_hour_4": 14, "workday_minute_4": 0, "workday_temp_4": 17, "workday_hour_5": 18, "workday_minute_5": 0, "workday_temp_5": 21, "workday_hour_6": 22, "workday_minute_6": 0, "workday_temp_6": 16, "weekend_hour_1": 8, "weekend_minute_1": 0, "weekend_temp_1": 21, "weekend_hour_2": 22, "weekend_minute_2": 30, "weekend_temp_2": 16}})),
        ("ZY-M100-S_2", "_TZE204_qasjif9e", json!({"dp": 1, "datatype": 4, "data": [1]}), json!({}), json!({"presence": true})),
        ("ZY-N1", "_TZE204_r6kfl9ta", json!({"dp": 101, "datatype": 4, "data": [4]}), json!({}), json!({"noise_detected": false, "noise_state": "no_noise_2min"})),
    ]
}

/// (model, manufacturer, key, value, state, datapoint frames or herdsman's error)
#[rustfmt::skip]
#[expect(clippy::type_complexity, reason = "a table of test cases")]
fn to_cases() -> Vec<(&'static str, &'static str, &'static str, Json, Json, Result<Vec<Vec<u8>>, &'static str>)> {
    vec![
        ("1443ZK", "_TZE284_16m4bgsv", "current_heating_setpoint", json!(21.5), json!({}), Ok(vec![vec![4, 2, 0, 4, 0, 0, 0, 215]])),
        ("_TZE284_grxx6qek", "_TZE284_grxx6qek", "state", json!("TOGGLE"), json!({"state": "ON"}), Ok(vec![vec![2, 1, 0, 1, 0]])),
        ("AR331", "_TZE284_noixx2uz", "current_heating_setpoint", json!(21.5), json!({"preset": "leave"}), Ok(vec![vec![4, 2, 0, 4, 0, 0, 0, 150]])),
        ("AR331", "_TZE284_noixx2uz", "schedule_tuesday", json!("06:30/21.5 08:00/18 17:00/21 22:05/17"), json!({}), Ok(vec![vec![29, 0, 0, 17, 2, 6, 30, 0, 215, 8, 0, 0, 180, 17, 0, 0, 210, 22, 5, 0, 170]])),
        ("BVRF-L001", "_TZE204_6ewjlefg", "current_heating_setpoint", json!(21), json!({}), Ok(vec![vec![16, 2, 0, 4, 0, 0, 0, 210]])),
        ("BVRF-L001", "_TZE204_6ewjlefg", "current_heating_setpoint", json!(33), json!({}), Err("current_heating_setpoint must be an integer from 16 to 32 °C: 33")),
        ("HY607W-3A", "_TZE200_khah2lkr", "mode_state", json!("auto"), json!({}), Ok(vec![vec![128, 0, 0, 1, 1]])),
        ("SGPO2TZ", "_TZE200_lq0ffndf", "backlight_color", json!({"mode": "multi", "socket2": {"on_hue": 359.6, "off_brightness": 150}}), json!({"backlight_color": {"socket1": {"on_hue": 60}}}), Ok(vec![vec![107, 0, 0, 21, 1, 100, 0, 60, 3, 232, 10, 0, 240, 3, 232, 100, 1, 103, 3, 232, 100, 0, 240, 3, 232]])),
        ("MSA201Z", "_TZE284_ajuasrmx", "fast_setting", json!("Small"), json!({}), Ok(vec![vec![105, 2, 0, 4, 0, 0, 0, 3]])),
        ("Pro Line X10", "_TZE284_rfpyqax9", "system_mode", json!("heat"), json!({}), Ok(vec![vec![111, 4, 0, 1, 1]])),
        ("SDM01", "_TZE204_ugekduaj", "data_report_duration", json!(30.4), json!({}), Ok(vec![vec![18, 0, 0, 32, 1, 1, 0, 60, 2, 0, 0, 10, 3, 1, 0, 253, 4, 0, 0, 180, 5, 1, 0, 0, 7, 1, 0, 0, 8, 1, 0, 60, 9, 0, 0, 0]])),
        ("SP107E-Zigbee", "_TZE204_zajeikkt", "falling_dot_color", json!({"hue": 120, "saturation": 55.5}), json!({}), Ok(vec![vec![113, 3, 0, 12, 48, 48, 55, 56, 48, 50, 50, 98, 48, 51, 101, 56]])),
        ("SPM01V2", "_TZE200_qhlxve78", "data_report_duration", json!(10), json!({}), Ok(vec![vec![18, 0, 0, 24, 1, 1, 0, 60, 3, 1, 0, 253, 4, 0, 0, 180, 7, 1, 0, 0, 8, 1, 0, 30, 9, 0, 0, 0]])),
        ("TO-DM-W/B", "_TZE284_5yah8qx4", "brightness", json!(127), json!({}), Ok(vec![vec![2, 2, 0, 4, 0, 0, 1, 249]])),
        ("TO-DM-W/B", "_TZE284_5yah8qx4", "brightness_min", json!(0), json!({}), Ok(vec![vec![3, 2, 0, 4, 0, 0, 0, 10]])),
        ("TO-WK-1W/B", "_TZE284_3xnyj4ga", "inching_l1", json!(90), json!({}), Ok(vec![vec![19, 3, 0, 4, 65, 81, 66, 97]])),
        ("TO-WK-2W/B", "_TZE284_exfilann", "inching_l2", json!(30), json!({}), Ok(vec![vec![19, 3, 0, 4, 65, 119, 65, 101]])),
        ("TO-WK-2W/B", "_TZE284_exfilann", "inching_l2", json!(0), json!({}), Ok(vec![vec![19, 3, 0, 4, 65, 103, 65, 66]])),
        ("TS0601_fan_5_levels_and_light_5_levels", "_TZE284_ikul00sx", "brightness", json!(100), json!({}), Ok(vec![vec![105, 2, 0, 4, 0, 0, 2, 8]])),
        ("ZHT-002", "_TZE204_xalsoe3m", "programming_mode", json!({"1": 5, "47": 9}), json!({"programming_mode": {"0": 2, "1": 3}}), Ok(vec![vec![68, 0, 0, 48, 2, 5, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 9]])),
        ("ZWT100", "_TZE204_aaeaifez", "weekly_schedule", json!({"workday_hour_1": 7, "workday_minute_1": 15, "workday_temp_1": 21.5, "weekend_temp_2": 16}), json!({}), Ok(vec![vec![109, 0, 0, 32, 7, 15, 0, 215, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 160]])),
    ]
}

#[test]
fn script_value_converters_from_device() {
    let reg = registry();
    for (tsn, (model, manufacturer, dp, state, expected)) in (1u8..).zip(from_cases()) {
        let dev = tuya_device("TS0601", manufacturer);
        let def = def_of(&reg, &dev, model);
        let state = data(state);
        let dev = Arc::new(dev);
        let meta = Meta::new(&def, &dev, reg.store(), &EMPTY, &state);
        let msg = ZclMessage {
            tsn,
            ..report(json!([dp]))
        };
        let payload = Json::Object(reg.convert_from_zigbee(&def, &msg, &meta));
        assert_eq!(payload, expected, "{model}: {dp}");
    }
}

#[test]
fn script_value_converters_to_device() {
    let reg = registry();
    for (model, manufacturer, key, value, state, expected) in to_cases() {
        let dev = tuya_device("TS0601", manufacturer);
        let def = def_of(&reg, &dev, model);
        let state = data(state);
        let message = data(json!({ key: value }));
        let dev = Arc::new(dev);
        let meta = Meta::new(&def, &dev, reg.store(), &EMPTY, &state).for_set(&message);
        let index = reg.find_converter(&def, key).expect("converter");
        let result = reg.run_set(&def, index, key, &message[key], &meta);
        match expected {
            Ok(frames_expected) => {
                let r = result.unwrap_or_else(|e| panic!("{model} {key}: {e:#}"));
                assert_eq!(frames(&r.actions), frames_expected, "{model} {key}");
            }
            Err(error) => {
                let e = result
                    .err()
                    .unwrap_or_else(|| panic!("{model} {key}: no error"));
                assert!(format!("{e:#}").contains(error), "{model} {key}: {e:#}");
            }
        }
    }
}
