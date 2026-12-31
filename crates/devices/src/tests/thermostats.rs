//! The generic ZCL thermostat converters (converters/fromZigbee.ts, toZigbee.ts): fan,
//! user interface, setpoint limits, raise / lower, weekly schedules.

use serde_json::{Value as Json, json};

use super::*;
use protocol::zcl::specific::ThermoTransition;
use protocol::zcl::specific::hvac_thermostat::{
    ClearWeeklySchedule, GetRelayStatusLog, GetWeeklySchedule, SetWeeklySchedule,
    SetpointRaiseLower,
};

/// The definition of a modelID (3157100 is matched with its manufacturer).
fn find(reg: &Registry, model_id: &str) -> (Arc<Definition>, DeviceRecord) {
    let dev = match model_id {
        "3157100" => tuya_device(model_id, "Centralite"),
        _ => device(model_id),
    };
    let def = reg.find_device(&dev).expect(model_id);
    (def, dev)
}

fn set(model_id: &str, key: &str, value: Json) -> anyhow::Result<SetResult> {
    let reg = registry();
    let (def, dev) = find(&reg, model_id);
    set_with(&reg, &def, &dev, json!({}), json!({ key: value }), key)
}

fn get(model_id: &str, key: &str) -> Vec<Action> {
    let reg = registry();
    let (def, dev) = find(&reg, model_id);
    let message = data(json!({ key: "" }));
    let dev = Arc::new(dev.test_copy());
    let meta = Meta::new(&def, &dev, reg.store(), &EMPTY, &EMPTY).for_set(&message);
    reg.convert_get(&def, key, &meta).unwrap()
}

fn write(cluster: &str, attribute: &str, value: Json) -> Action {
    Action::Zcl(ZclAction::write(
        cluster,
        vec![(attribute.into(), None, value)],
    ))
}

fn command<C: protocol::zcl::specific::ClusterCommand>(c: C) -> Action {
    Action::Zcl(ZclAction::cluster_command(&c))
}

/// `fz.fan` / `tz.fan_mode` (Salus FC600): `constants.fanMode`.
#[test]
fn fan_mode() {
    let reg = registry();
    let (def, dev) = find(&reg, "FC600");
    let report = |mode: u64| {
        let data = json!({"fanMode": mode});
        convert(
            &reg,
            &def,
            &dev,
            msg("hvacFanCtrl", "attributeReport", data),
        )
    };
    assert_eq!(report(4), json!({"fan_mode": "on", "fan_state": "ON"}));
    assert_eq!(report(0), json!({"fan_mode": "off", "fan_state": "OFF"}));
    assert_eq!(report(9), json!({"fan_state": "ON"}));

    let r = set("FC600", "fan_mode", json!("Auto")).unwrap();
    assert_eq!(r.actions, [write("hvacFanCtrl", "fanMode", json!(5))]);
    assert_eq!(
        Json::Object(r.state),
        json!({"fan_mode": "auto", "fan_state": "ON"})
    );
    assert_eq!(
        set("FC600", "fan_mode", json!("turbo"))
            .unwrap_err()
            .to_string(),
        "Key 'turbo' not found in: [off, low, medium, high, on, auto, smart]"
    );
    assert_eq!(
        get("FC600", "fan_mode"),
        [native_read("hvacFanCtrl", &["fanMode"])]
    );
}

/// `fz.hvac_user_interface` / `tz.thermostat_keypad_lockout` (Yali Parada Plus): names of
/// `keypadLockoutMode`, unknown values as they are.
#[test]
fn keypad_lockout() {
    let reg = registry();
    let dev = tuya_device("PUMM01102", "computime");
    let def = reg.find_device(&dev).expect("Yali Parada Plus");
    let report = |data: Json| {
        convert(
            &reg,
            &def,
            &dev,
            msg("hvacUserInterfaceCfg", "readResponse", data),
        )
    };
    assert_eq!(
        report(json!({"keypadLockout": 1, "tempDisplayMode": 1})),
        json!({"keypad_lockout": "lock1", "temperature_display_mode": "fahrenheit"})
    );
    assert_eq!(
        report(json!({"keypadLockout": 9})),
        json!({"keypad_lockout": 9})
    );

    let set = |value: Json| {
        let message = json!({ "keypad_lockout": value });
        set_with(&reg, &def, &dev, json!({}), message, "keypad_lockout").unwrap()
    };
    let r = set(json!("lock2"));
    let lockout = |v: u64| write("hvacUserInterfaceCfg", "keypadLockout", json!(v));
    assert_eq!(r.actions, [lockout(2)]);
    assert_eq!(Json::Object(r.state), json!({"keypad_lockout": "lock2"}));
    assert_eq!(set(json!(3)).actions, [lockout(3)]);
}

/// `tz.thermostat_min_heat_setpoint_limit` / `max_heat_setpoint_limit` (OWON PCT512): half
/// degrees in hundredths; min doesn't name the property in its error.
#[test]
fn setpoint_limits() {
    let r = set("PCT512", "max_heat_setpoint_limit", json!(30.3)).unwrap();
    assert_eq!(
        r.actions,
        [write("hvacThermostat", "maxHeatSetpointLimit", json!(3050))]
    );
    assert_eq!(
        Json::Object(r.state),
        json!({"max_heat_setpoint_limit": 30.3})
    );
    assert_eq!(
        set("PCT512", "min_heat_setpoint_limit", json!("x"))
            .unwrap_err()
            .to_string(),
        "Value is not a number, got string (x)"
    );
    assert_eq!(
        set("PCT512", "max_heat_setpoint_limit", json!("x"))
            .unwrap_err()
            .to_string(),
        "'max_heat_setpoint_limit' is not a number, got string (x)"
    );
}

/// `tz.thermostat_setpoint_raise_lower`, `relay_status_log`, `temperature_setpoint_hold`
/// (Centralite 3157100).
#[test]
fn raise_lower_and_hold() {
    let r = set(
        "3157100",
        "setpoint_raise_lower",
        json!({"mode": 0, "amount": 1.4}),
    )
    .unwrap();
    let raise = SetpointRaiseLower {
        mode: 0,
        amount: 100,
    };
    assert_eq!(r.actions, [command(raise)]);
    assert!(r.state.is_empty());
    assert_eq!(
        set(
            "3157100",
            "setpoint_raise_lower",
            json!({"mode": 0, "amount": 2})
        )
        .unwrap_err()
        .to_string(),
        "The value of \"value\" is out of range. It must be >= -128 and <= 127. Received 200"
    );
    assert_eq!(
        get("3157100", "relay_status_log"),
        [command(GetRelayStatusLog)]
    );
    let r = set("3157100", "temperature_setpoint_hold", json!(1)).unwrap();
    assert_eq!(
        r.actions,
        [write("hvacThermostat", "tempSetpointHold", json!(1))]
    );
    assert!(r.state.is_empty());
}

fn transition(time: u16, heat: Option<i16>, cool: Option<i16>) -> ThermoTransition {
    ThermoTransition {
        transition_time: time,
        heat_setpoint: heat,
        cool_setpoint: cool,
    }
}

/// `tz.thermostat_weekly_schedule` (Leviton RC-2000WH) with the two formats of herdsman's
/// comment; `tz.thermostat_clear_weekly_schedule`.
#[test]
fn weekly_schedule_set() {
    let simple = json!({
        "dayofweek": ["monday", "tuesday"],
        "transitions": [
            {"heatSetpoint": 16, "transitionTime": "0:00"},
            {"heatSetpoint": 20, "transitionTime": "18:00"},
            {"heatSetpoint": 16, "transitionTime": "19:30"},
        ],
    });
    let r = set("65A01-1", "weekly_schedule", simple).unwrap();
    let expected = SetWeeklySchedule {
        numoftrans: 3,
        dayofweek: 0b110,
        mode: 1,
        transitions: vec![
            transition(0, Some(1600), None),
            transition(1080, Some(2000), None),
            transition(1170, Some(1600), None),
        ],
    };
    assert_eq!(r.actions, [command(expected)]);
    assert!(r.state.is_empty());

    let verbose = json!({
        "dayofweek": [{"day": "Saturday"}, {"day": "away_or_vacation"}],
        "transitions": [
            {"heat_setpoint": 21.5, "cool_setpoint": 25, "transitionTime": {"hour": 6, "minute": 30}},
        ],
    });
    let r = set("65A01-1", "weekly_schedule", verbose).unwrap();
    let expected = SetWeeklySchedule {
        numoftrans: 1,
        dayofweek: 0b1100_0000,
        mode: 3,
        transitions: vec![transition(390, Some(2150), Some(2500))],
    };
    assert_eq!(r.actions, [command(expected)]);

    let bad_time = json!({"dayofweek": "monday", "transitions": [{"time": {"hour": 6}}]});
    assert_eq!(
        set("65A01-1", "weekly_schedule", bad_time)
            .unwrap_err()
            .to_string(),
        "weekly_schedule: expected 24h time object (e.g. {\"hour\": 19, \"minute\": 30}), but got '{\"hour\":6}'!"
    );
    // transitions not an array: logged, nothing sent
    let r = set("65A01-1", "weekly_schedule", json!({"transitions": 1})).unwrap();
    assert!(r.actions.is_empty());

    let get_all = GetWeeklySchedule {
        daystoreturn: 0xff,
        modetoreturn: 3,
    };
    assert_eq!(get("65A01-1", "weekly_schedule"), [command(get_all)]);
    let r = set("65A01-1", "clear_weekly_schedule", json!("")).unwrap();
    assert_eq!(r.actions, [command(ClearWeeklySchedule)]);
}

/// `fz.thermostat_weekly_schedule` (Hive SLR2c): days of `thermostatDayOfWeek`, setpoints in
/// degrees.
#[test]
fn weekly_schedule_report() {
    let reg = registry();
    let (def, dev) = find(&reg, "SLR2c");
    let data = json!({
        "dayofweek": 0b1000_0001,
        "numoftrans": 2,
        "mode": 1,
        "transitions": [
            {"transitionTime": 360, "heatSetpoint": 2150},
            {"transitionTime": 1320, "heatSetpoint": 1700},
        ],
    });
    let message = msg("hvacThermostat", "commandGetWeeklyScheduleRsp", data);
    assert_eq!(
        convert(&reg, &def, &dev, message),
        json!({"weekly_schedule": {
            "days": ["sunday", "away_or_vacation"],
            "transitions": [
                {"time": 360, "heating_setpoint": 21.5},
                {"time": 1320, "heating_setpoint": 17},
            ],
        }})
    );
}

/// `tz.thermostat_programming_operation_mode` (no ported device lists it yet): the key of
/// `thermostatProgrammingOperationModes`, else herdsman's error.
#[test]
fn programming_operation_mode() {
    let reg = registry();
    let (def, dev) = find(&reg, "FC600");
    let tz = converters::thermostat::tz_programming_operation_mode();
    let convert_set = tz.native_set().expect("native convertSet");
    let run = |value: Json| {
        let message = data(json!({ "programming_operation_mode": value.clone() }));
        let dev = Arc::new(dev.test_copy());
        let meta = Meta::new(&def, &dev, reg.store(), &EMPTY, &EMPTY).for_set(&message);
        convert_set("programming_operation_mode", &value, &meta)
    };
    let r = run(json!("schedule_with_preheat")).unwrap();
    assert_eq!(
        r.actions,
        [write("hvacThermostat", "programingOperMode", json!(3))]
    );
    assert_eq!(
        Json::Object(r.state),
        json!({"programming_operation_mode": "schedule_with_preheat"})
    );
    assert_eq!(
        run(json!("away")).unwrap_err().to_string(),
        "Programming operation mode invalid, must be one of: setpoint, schedule, schedule_with_preheat, eco, schedule_with_eco"
    );
}

/// OS_Thermostat_r01 (Slacky-DIY, herdsman-converters 26.139.0): `m.thermostat`'s
/// `setpointsLimit` writes the limit like a setpoint; the per endpoint `brightness` numeric is
/// set with its `tzConvertSet` (`moveToLevelWithOnOff`, `currentLevel` isn't writable).
#[test]
fn os_thermostat_limits_and_brightness() {
    let r = set("OS_Thermostat_r01", "max_heat_setpoint_limit", json!(30)).unwrap();
    assert_eq!(
        r.actions,
        [write("hvacThermostat", "maxHeatSetpointLimit", json!(3000))]
    );
    assert_eq!(r.state, data(json!({"max_heat_setpoint_limit": 30})));

    let r = set("OS_Thermostat_r01", "brightness", json!(5)).unwrap();
    // moveToLevelWithOnOff (0x04): level 5, transtime 0, optionsMask 0, optionsOverride 0
    assert_eq!(
        command_of(&r.actions[0]),
        ("genLevelCtrl", 0x04, &[5, 0, 0, 0, 0][..])
    );
    assert_eq!(r.state, data(json!({"brightness": 5})));
    let err = set("OS_Thermostat_r01", "brightness", json!("x")).unwrap_err();
    assert!(err.to_string().contains("brightness"), "{err}");
}

/// Atlantic 100050072300 / 100040070400 (hc 26.139.0): running_state from the heating duty
/// cycle (the device's runningState is unsupported). Herdsman's payloads, run through node.
#[test]
fn atlantic_running_state_from_heating_demand() {
    let reg = registry();
    for model in ["100050072300", "100040070400"] {
        let dev = device(model);
        let def = def_of(&reg, &dev, model);
        let report = |demand: u8| {
            msg(
                "hvacThermostat",
                "attributeReport",
                json!({ "heatingDemand": demand }),
            )
        };
        assert_eq!(
            convert(&reg, &def, &dev, report(30)),
            json!({"running_state": "heat", "pi_heating_demand": 30})
        );
        assert_eq!(
            convert(&reg, &def, &dev, report(0)),
            json!({"running_state": "idle", "pi_heating_demand": 0})
        );
        let get = reg.convert_get(
            &def,
            "running_state",
            &Meta::new(
                &def,
                &Arc::new(dev.test_copy()),
                reg.store(),
                &EMPTY,
                &EMPTY,
            )
            .for_set(&EMPTY),
        );
        assert_eq!(
            get.unwrap(),
            [native_read("hvacThermostat", &["heatingDemand"])],
            "{model}"
        );
    }
}

/// The frames of S2 (docs/notes/hardening-plan.md), int48 −2^47 and int64 `i64::MIN`, used to
/// panic in `fz.thermostat`. The timestamp is no time and left out, the rest is published.
#[test]
fn a_setpoint_change_timestamp_that_is_no_time_is_left_out() {
    let reg = registry();
    let (def, dev) = find(&reg, "ALCANTARA3");
    for timestamp in [json!(-(1_i64 << 47)), json!(i64::MIN)] {
        let report = msg(
            "hvacThermostat",
            "attributeReport",
            json!({"localTemp": 2150, "setpointChangeSourceTimeStamp": timestamp}),
        );
        assert_eq!(
            convert(&reg, &def, &dev, report),
            json!({"local_temperature": 21.5}),
            "{timestamp}"
        );
    }
}
